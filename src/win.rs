//! Thin, safe-ish wrappers around the Win32 APIs used by rbxclean.

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_SUCCESS, FILETIME, GetLastError, HANDLE, HWND, WAIT_TIMEOUT,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges, GetTokenInformation, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW,
    SE_BACKUP_NAME, SE_PRIVILEGE_ENABLED, SE_RESTORE_NAME, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_ELEVATION, TOKEN_PRIVILEGES, TOKEN_QUERY, TokenElevation,
};
use windows::Win32::Storage::FileSystem::{
    DeleteFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
    FIND_FIRST_EX_FLAGS, FIND_FIRST_EX_LARGE_FETCH, FindClose, FindExInfoBasic,
    FindExSearchNameMatch, FindFirstFileExW, FindNextFileW, GetFileAttributesExW,
    GetFileAttributesW, GetFileExInfoStandard, INVALID_FILE_ATTRIBUTES,
    MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW, RemoveDirectoryW, SetFileAttributesW,
    WIN32_FILE_ATTRIBUTE_DATA, WIN32_FIND_DATAW,
};
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, HKEY_USERS, KEY_READ, REG_EXPAND_SZ, REG_SZ,
    REG_VALUE_TYPE, RegCloseKey, RegDeleteTreeW, RegDeleteValueW, RegEnumKeyExW, RegEnumValueW,
    RegLoadKeyW, RegOpenKeyExW, RegQueryValueExW, RegUnLoadKeyW,
};
use windows::Win32::System::Threading::OpenProcessToken;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, GetCurrentProcess, GetExitCodeProcess, PROCESS_INFORMATION,
    STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{SHGetFolderPathW, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::PCWSTR;

pub const ATTR_DIRECTORY: u32 = FILE_ATTRIBUTE_DIRECTORY.0;
pub const ATTR_REPARSE_POINT: u32 = FILE_ATTRIBUTE_REPARSE_POINT.0;
pub const INVALID_ATTRS: u32 = INVALID_FILE_ATTRIBUTES;

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Root {
    Hkcu,
    Hku,
    Hklm,
}

impl Root {
    pub fn hkey(self) -> HKEY {
        match self {
            Root::Hkcu => HKEY_CURRENT_USER,
            Root::Hku => HKEY_USERS,
            Root::Hklm => HKEY_LOCAL_MACHINE,
        }
    }
}

/// Registry key handle that is closed on drop.
pub struct RegKey(HKEY);

impl RegKey {
    pub fn open(
        root: Root,
        sub: &str,
        access: windows::Win32::System::Registry::REG_SAM_FLAGS,
    ) -> Option<Self> {
        let w = to_wide(sub);
        let mut h = HKEY::default();
        let err = unsafe { RegOpenKeyExW(root.hkey(), PCWSTR(w.as_ptr()), None, access, &mut h) };
        if err == ERROR_SUCCESS {
            Some(RegKey(h))
        } else {
            None
        }
    }

    pub fn raw(&self) -> HKEY {
        self.0
    }
}

impl Drop for RegKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

pub fn reg_key_exists(root: Root, sub: &str) -> bool {
    RegKey::open(root, sub, KEY_READ).is_some()
}

pub fn reg_value_exists(key: HKEY, name: &str) -> bool {
    let w = to_wide(name);
    let err = unsafe { RegQueryValueExW(key, PCWSTR(w.as_ptr()), None, None, None, None) };
    err == ERROR_SUCCESS
}

pub fn reg_query_raw(key: HKEY, name: &str) -> Option<(REG_VALUE_TYPE, Vec<u8>)> {
    let w = to_wide(name);
    let mut ty = REG_VALUE_TYPE(0);
    let mut len: u32 = 0;
    let err = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(w.as_ptr()),
            None,
            Some(&mut ty),
            None,
            Some(&mut len),
        )
    };
    if err != ERROR_SUCCESS {
        return None;
    }
    let mut buf = vec![0u8; len as usize + 2];
    let err = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(w.as_ptr()),
            None,
            Some(&mut ty),
            Some(buf.as_mut_ptr()),
            Some(&mut len),
        )
    };
    if err != ERROR_SUCCESS {
        return None;
    }
    buf.truncate(len as usize);
    Some((ty, buf))
}

/// REG_SZ / REG_EXPAND_SZ value as a Rust string.
pub fn reg_query_string(key: HKEY, name: &str) -> Option<String> {
    let (ty, bytes) = reg_query_raw(key, name)?;
    if ty != REG_SZ && ty != REG_EXPAND_SZ {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    Some(from_wide(&units))
}

pub fn reg_enum_keys(key: HKEY) -> Vec<String> {
    let mut out = Vec::new();
    let mut index = 0u32;
    loop {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let err = unsafe {
            RegEnumKeyExW(
                key,
                index,
                Some(windows::core::PWSTR(buf.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };
        if err != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&buf[..len as usize]));
        index += 1;
    }
    out
}

pub struct RegValue {
    pub name: String,
    pub ty: REG_VALUE_TYPE,
    pub data: Vec<u8>,
}

impl RegValue {
    /// Value data decoded as a UTF-16 string (for REG_SZ / REG_EXPAND_SZ).
    pub fn as_string(&self) -> String {
        let units: Vec<u16> = self
            .data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        from_wide(&units)
    }
}

pub fn reg_enum_values(key: HKEY) -> Vec<RegValue> {
    let mut out = Vec::new();
    let mut index = 0u32;
    loop {
        let mut name = [0u16; 512];
        let mut name_len = name.len() as u32;
        let mut ty_raw = 0u32;
        let mut data = vec![0u8; 16384];
        let mut data_len = data.len() as u32;
        let err = unsafe {
            RegEnumValueW(
                key,
                index,
                Some(windows::core::PWSTR(name.as_mut_ptr())),
                &mut name_len,
                None,
                Some(&mut ty_raw),
                Some(data.as_mut_ptr()),
                Some(&mut data_len),
            )
        };
        if err != ERROR_SUCCESS {
            break;
        }
        data.truncate(data_len as usize);
        out.push(RegValue {
            name: String::from_utf16_lossy(&name[..name_len as usize]),
            ty: REG_VALUE_TYPE(ty_raw),
            data,
        });
        index += 1;
    }
    out
}

pub fn reg_delete_tree(root: Root, sub: &str) -> bool {
    let w = to_wide(sub);
    let err = unsafe { RegDeleteTreeW(root.hkey(), PCWSTR(w.as_ptr())) };
    err == ERROR_SUCCESS
}

pub fn reg_delete_value(key: HKEY, name: &str) -> bool {
    let w = to_wide(name);
    let err = unsafe { RegDeleteValueW(key, PCWSTR(w.as_ptr())) };
    err == ERROR_SUCCESS
}

pub fn reg_load_key(root: Root, sub: &str, file: &str) -> bool {
    let ws = to_wide(sub);
    let wf = to_wide(file);
    let err = unsafe { RegLoadKeyW(root.hkey(), PCWSTR(ws.as_ptr()), PCWSTR(wf.as_ptr())) };
    err == ERROR_SUCCESS
}

pub fn reg_unload_key(root: Root, sub: &str) {
    let w = to_wide(sub);
    unsafe {
        let _ = RegUnLoadKeyW(root.hkey(), PCWSTR(w.as_ptr()));
    }
}

#[derive(Clone, Debug)]
pub struct FindEntry {
    pub name: String,
    pub attrs: u32,
    pub size: u64,
    pub creation: FILETIME,
}

impl FindEntry {
    pub fn is_dir(&self) -> bool {
        self.attrs & ATTR_DIRECTORY != 0
    }
    pub fn is_reparse(&self) -> bool {
        self.attrs & ATTR_REPARSE_POINT != 0
    }
}

fn entry_from_fd(fd: &WIN32_FIND_DATAW) -> FindEntry {
    FindEntry {
        name: from_wide(&fd.cFileName),
        attrs: fd.dwFileAttributes,
        size: ((fd.nFileSizeHigh as u64) << 32) | fd.nFileSizeLow as u64,
        creation: fd.ftCreationTime,
    }
}

/// Enumerates a FindFirstFile-style pattern. Returns an empty list if nothing matches.
pub fn find_files(pattern: &str, large_fetch: bool) -> Vec<FindEntry> {
    let w = to_wide(pattern);
    let mut fd = WIN32_FIND_DATAW::default();
    let flags = if large_fetch {
        FIND_FIRST_EX_LARGE_FETCH
    } else {
        FIND_FIRST_EX_FLAGS(0)
    };
    let handle = unsafe {
        FindFirstFileExW(
            PCWSTR(w.as_ptr()),
            FindExInfoBasic,
            &mut fd as *mut _ as *mut c_void,
            FindExSearchNameMatch,
            None,
            flags,
        )
    };
    let Ok(handle) = handle else {
        return Vec::new();
    };
    let mut out = Vec::new();
    loop {
        out.push(entry_from_fd(&fd));
        fd = WIN32_FIND_DATAW::default();
        if unsafe { FindNextFileW(handle, &mut fd) }.is_err() {
            break;
        }
    }
    unsafe {
        let _ = FindClose(handle);
    }
    out
}

/// dwFileAttributes or None if the path does not exist / is inaccessible.
pub fn path_attrs(path: &str) -> Option<u32> {
    let w = to_wide(path);
    let a = unsafe { GetFileAttributesW(PCWSTR(w.as_ptr())) };
    if a == INVALID_ATTRS { None } else { Some(a) }
}

/// (attributes, size) for an existing path, like GetFileAttributesExW.
pub fn path_attrs_size(path: &str) -> Option<(u32, u64)> {
    let w = to_wide(path);
    let mut data = WIN32_FILE_ATTRIBUTE_DATA::default();
    let res = unsafe {
        GetFileAttributesExW(
            PCWSTR(w.as_ptr()),
            GetFileExInfoStandard,
            &mut data as *mut _ as *mut c_void,
        )
    };
    if res.is_ok() {
        Some((
            data.dwFileAttributes,
            ((data.nFileSizeHigh as u64) << 32) | data.nFileSizeLow as u64,
        ))
    } else {
        None
    }
}

pub fn set_normal_attr(path: &str) {
    let w = to_wide(path);
    unsafe {
        let _ = SetFileAttributesW(PCWSTR(w.as_ptr()), FILE_ATTRIBUTE_NORMAL);
    }
}

pub fn delete_file_raw(path: &str) -> bool {
    let w = to_wide(path);
    unsafe { DeleteFileW(PCWSTR(w.as_ptr())).is_ok() }
}

pub fn remove_dir_raw(path: &str) -> bool {
    let w = to_wide(path);
    unsafe { RemoveDirectoryW(PCWSTR(w.as_ptr())).is_ok() }
}

pub fn move_delay_until_reboot(path: &str) -> bool {
    let w = to_wide(path);
    unsafe {
        MoveFileExW(
            PCWSTR(w.as_ptr()),
            PCWSTR::null(),
            MOVEFILE_DELAY_UNTIL_REBOOT,
        )
        .is_ok()
    }
}

pub fn expand_env(src: &str) -> String {
    let w = to_wide(src);
    let need = unsafe { ExpandEnvironmentStringsW(PCWSTR(w.as_ptr()), None) };
    if need == 0 {
        return src.to_string();
    }
    let mut buf = vec![0u16; need as usize];
    let n = unsafe { ExpandEnvironmentStringsW(PCWSTR(w.as_ptr()), Some(&mut buf)) };
    if n == 0 || n > need {
        return src.to_string();
    }
    from_wide(&buf)
}

pub fn exe_path() -> String {
    let mut buf = vec![0u16; 1024];
    loop {
        let n = unsafe { GetModuleFileNameW(None, &mut buf) } as usize;
        if n == 0 {
            return String::new();
        }
        if n < buf.len() {
            return from_wide(&buf[..n]);
        }
        buf.resize(buf.len() * 2, 0);
    }
}

pub fn shell_folder(csidl: u32) -> Option<String> {
    let mut buf = [0u16; 260];
    let hr = unsafe { SHGetFolderPathW(None, csidl as i32, None, 0, &mut buf) };
    if hr.is_ok() {
        let s = from_wide(&buf);
        if s.is_empty() { None } else { Some(s) }
    } else {
        None
    }
}

pub fn is_elevated() -> bool {
    let mut tok = HANDLE::default();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok) }.is_err() {
        return false;
    }
    let mut elev = TOKEN_ELEVATION::default();
    let mut n = 0u32;
    let ok = unsafe {
        GetTokenInformation(
            tok,
            TokenElevation,
            Some(&mut elev as *mut _ as *mut c_void),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut n,
        )
    }
    .is_ok();
    unsafe {
        let _ = CloseHandle(tok);
    }
    ok && elev.TokenIsElevated != 0
}

pub fn enable_backup_privileges() {
    enable_priv(SE_BACKUP_NAME);
    enable_priv(SE_RESTORE_NAME);
}

fn enable_priv(name: PCWSTR) {
    let mut tok = HANDLE::default();
    let access =
        windows::Win32::Security::TOKEN_ACCESS_MASK(TOKEN_ADJUST_PRIVILEGES.0 | TOKEN_QUERY.0);
    if unsafe { OpenProcessToken(GetCurrentProcess(), access, &mut tok) }.is_err() {
        return;
    }
    let mut luid = windows::Win32::Foundation::LUID::default();
    if unsafe { LookupPrivilegeValueW(PCWSTR::null(), name, &mut luid) }.is_ok() {
        let tp = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        unsafe {
            let _ = AdjustTokenPrivileges(tok, false, Some(&tp), 0, None, None);
            let _ = GetLastError();
        }
    }
    unsafe {
        let _ = CloseHandle(tok);
    }
}

/// ShellExecuteW("runas", file, params, dir). True if the shell started the elevated process.
pub fn shell_execute_runas(file: &str, params: &str, dir: &str) -> bool {
    let op = to_wide("runas");
    let f = to_wide(file);
    let p = to_wide(params);
    let d = to_wide(dir);
    let h = unsafe {
        ShellExecuteW(
            None::<HWND>,
            PCWSTR(op.as_ptr()),
            PCWSTR(f.as_ptr()),
            PCWSTR(p.as_ptr()),
            PCWSTR(d.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    h.0 as isize > 32
}

/// CreateProcessW(NULL, cmdline, ..., CREATE_NO_WINDOW) and wait up to timeout_ms.
/// Returns the exit code, 1 on timeout (after terminating), or u32::MAX if it could not start.
pub fn create_process_wait(cmd: &str, timeout_ms: u32) -> u32 {
    let mut cmd_w: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
    let si = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    let res = unsafe {
        CreateProcessW(
            PCWSTR::null(),
            Some(windows::core::PWSTR(cmd_w.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            PCWSTR::null(),
            &si,
            &mut pi,
        )
    };
    if res.is_err() {
        return u32::MAX;
    }
    if unsafe { WaitForSingleObject(pi.hProcess, timeout_ms) } == WAIT_TIMEOUT {
        unsafe {
            let _ = TerminateProcess(pi.hProcess, 1);
        }
    }
    let mut ec = 1u32;
    unsafe {
        let _ = GetExitCodeProcess(pi.hProcess, &mut ec);
        let _ = CloseHandle(pi.hProcess);
        let _ = CloseHandle(pi.hThread);
    }
    ec
}
