//! Thin, safe-ish wrappers around the Win32 APIs used by rbxclean.

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::OnceLock;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_SUCCESS, FILETIME, GENERIC_WRITE, GetLastError, HANDLE, HWND, WAIT_OBJECT_0,
    WAIT_TIMEOUT,
};
use windows::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetOption, WinHttpSetTimeouts,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges, GetTokenInformation, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW,
    SE_BACKUP_NAME, SE_PRIVILEGE_ENABLED, SE_RESTORE_NAME, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_ELEVATION, TOKEN_PRIVILEGES, TOKEN_QUERY, TokenElevation,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, DeleteFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TYPE_CHAR,
    FILE_TYPE_DISK, FILE_TYPE_PIPE, FIND_FIRST_EX_FLAGS, FIND_FIRST_EX_LARGE_FETCH, FindClose,
    FindExInfoBasic, FindExSearchNameMatch, FindFirstFileExW, FindNextFileW, GetFileAttributesExW,
    GetFileAttributesW, GetFileExInfoStandard, GetFileType, INVALID_FILE_ATTRIBUTES,
    MOVEFILE_COPY_ALLOWED, MOVEFILE_DELAY_UNTIL_REBOOT, MOVEFILE_REPLACE_EXISTING,
    MOVEFILE_WRITE_THROUGH, MoveFileExW, OPEN_EXISTING, RemoveDirectoryW, SetFileAttributesW,
    WIN32_FILE_ATTRIBUTE_DATA, WIN32_FIND_DATAW, WriteFile,
};
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CONSOLE_MODE, GetConsoleMode, GetStdHandle,
    STD_ERROR_HANDLE, STD_HANDLE, STD_OUTPUT_HANDLE, WriteConsoleW,
};
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, HKEY_USERS, KEY_ALL_ACCESS, KEY_READ,
    REG_EXPAND_SZ, REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW,
    RegDeleteTreeW, RegDeleteValueW, RegEnumKeyExW, RegEnumValueW, RegLoadKeyW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, RegUnLoadKeyW,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::OpenProcessToken;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CreateProcessW, GetCurrentProcess, GetCurrentProcessId, GetExitCodeProcess,
    OpenProcess, PROCESS_INFORMATION, PROCESS_SYNCHRONIZE, STARTUPINFOW, TerminateProcess,
    WaitForSingleObject,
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

    pub fn code(self) -> u8 {
        match self {
            Root::Hkcu => 0,
            Root::Hku => 1,
            Root::Hklm => 2,
        }
    }

    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Root::Hkcu),
            1 => Some(Root::Hku),
            2 => Some(Root::Hklm),
            _ => None,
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

pub fn reg_create_key(root: Root, sub: &str) -> Option<RegKey> {
    let w = to_wide(sub);
    let mut h = HKEY::default();
    let err = unsafe {
        RegCreateKeyExW(
            root.hkey(),
            PCWSTR(w.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_ALL_ACCESS,
            None,
            &mut h,
            None,
        )
    };
    if err == ERROR_SUCCESS {
        Some(RegKey(h))
    } else {
        None
    }
}

pub fn reg_set_raw(key: HKEY, name: &str, ty: REG_VALUE_TYPE, data: &[u8]) -> bool {
    let w = to_wide(name);
    let err = unsafe { RegSetValueExW(key, PCWSTR(w.as_ptr()), None, ty, Some(data)) };
    err == ERROR_SUCCESS
}

/// Writes a REG_SZ value (UTF-16, null-terminated).
pub fn reg_set_string(root: Root, sub: &str, name: &str, data: &str) -> bool {
    let Some(key) = reg_create_key(root, sub) else {
        return false;
    };
    let bytes: Vec<u8> = data
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    reg_set_raw(key.raw(), name, REG_SZ, &bytes)
}

/// Local time as `(year, month, day, hour, minute, second)`.
pub fn local_time() -> (u16, u16, u16, u16, u16, u16) {
    let st = unsafe { GetLocalTime() };
    (
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond,
    )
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

/// Opens a file, folder or URL with the default shell handler.
pub fn shell_open_path(target: &str) -> bool {
    let op = to_wide("open");
    let f = to_wide(target);
    let h = unsafe {
        ShellExecuteW(
            None::<HWND>,
            PCWSTR(op.as_ptr()),
            PCWSTR(f.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    h.0 as isize > 32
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

/// Replaces `dest` with `src`, copying across volumes if needed.
pub fn move_replace(src: &str, dest: &str) -> bool {
    let s = to_wide(src);
    let d = to_wide(dest);
    unsafe {
        MoveFileExW(
            PCWSTR(s.as_ptr()),
            PCWSTR(d.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH | MOVEFILE_COPY_ALLOWED,
        )
        .is_ok()
    }
}

pub fn current_pid() -> u32 {
    unsafe { GetCurrentProcessId() }
}

/// Waits for `pid` to exit. Returns true when the process has exited (or no longer exists).
pub fn wait_process_exit(pid: u32, timeout_ms: u32) -> bool {
    let Ok(handle) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }) else {
        return true;
    };
    let wait = unsafe { WaitForSingleObject(handle, timeout_ms) };
    unsafe {
        let _ = CloseHandle(handle);
    }
    wait == WAIT_OBJECT_0
}

/// Starts a process without waiting for it. Arguments are quoted for Windows paths.
pub fn spawn_process(exe: &str, args: &[&str]) -> bool {
    let mut cmd: Vec<u16> = Vec::new();
    let push_quoted = |cmd: &mut Vec<u16>, arg: &str| {
        cmd.push(b'"' as u16);
        for c in arg.encode_utf16() {
            if c == b'"' as u16 {
                cmd.push(b'\\' as u16);
            }
            cmd.push(c);
        }
        cmd.push(b'"' as u16);
    };
    push_quoted(&mut cmd, exe);
    for a in args {
        cmd.push(b' ' as u16);
        push_quoted(&mut cmd, a);
    }
    cmd.push(0);
    let si = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut pi = PROCESS_INFORMATION::default();
    let res = unsafe {
        CreateProcessW(
            PCWSTR::null(),
            Some(windows::core::PWSTR(cmd.as_mut_ptr())),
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
        return false;
    }
    unsafe {
        let _ = CloseHandle(pi.hProcess);
        let _ = CloseHandle(pi.hThread);
    }
    true
}

struct WinHttpHandle(*mut c_void);

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

/// Fetches an `https://` URL with WinHTTP and returns the body as UTF-8 (max 512 KiB).
/// `headers` are CRLF-separated header lines without a trailing CRLF. Never panics.
pub fn http_get(url: &str, headers: &str, timeout_ms: i32) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if host.is_empty() || host.contains('@') || host.contains(' ') {
        return None;
    }
    let agent = to_wide("rbxclean");
    let host_w = to_wide(host);
    let verb = to_wide("GET");
    let path_w = to_wide(path);
    let mut headers_w: Vec<u16> = headers.encode_utf16().collect();
    if !headers.is_empty() {
        headers_w.extend("\r\n".encode_utf16());
    }
    unsafe {
        let session = WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let session = WinHttpHandle(session);
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let connect = WinHttpConnect(
            session.0,
            PCWSTR(host_w.as_ptr()),
            INTERNET_DEFAULT_HTTPS_PORT,
            0,
        );
        if connect.is_null() {
            return None;
        }
        let connect = WinHttpHandle(connect);
        let request = WinHttpOpenRequest(
            connect.0,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            return None;
        }
        let request = WinHttpHandle(request);
        let hdr = if headers_w.is_empty() {
            None
        } else {
            Some(&headers_w[..])
        };
        WinHttpSendRequest(request.0, hdr, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;
        let mut status = 0u32;
        let mut len = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
        .ok()?;
        if status != 200 {
            return None;
        }
        let mut body = Vec::new();
        loop {
            let mut avail = 0u32;
            WinHttpQueryDataAvailable(request.0, &mut avail).ok()?;
            if avail == 0 {
                break;
            }
            let mut buf = [0u8; 8192];
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut read,
            )
            .ok()?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buf[..read as usize]);
            if body.len() > 512 * 1024 {
                return None;
            }
        }
        Some(String::from_utf8_lossy(&body).into_owned())
    }
}

/// Downloads an `https://` URL to `dest` (following redirects) and reports byte progress.
/// On failure no partial file is left behind.
pub fn http_download(
    url: &str,
    headers: &str,
    timeout_ms: i32,
    dest: &str,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<u64, String> {
    let res = http_download_inner(url, headers, timeout_ms, dest, progress);
    if res.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    res
}

fn http_download_inner(
    url: &str,
    headers: &str,
    timeout_ms: i32,
    dest: &str,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<u64, String> {
    use std::io::Write;
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "unsupported URL".to_string())?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if host.is_empty() || host.contains('@') || host.contains(' ') {
        return Err("invalid URL".into());
    }
    let agent = to_wide("rbxclean");
    let host_w = to_wide(host);
    let verb = to_wide("GET");
    let path_w = to_wide(path);
    let mut headers_w: Vec<u16> = headers.encode_utf16().collect();
    if !headers.is_empty() {
        headers_w.extend("\r\n".encode_utf16());
    }
    unsafe {
        let session = WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("network error".into());
        }
        let session = WinHttpHandle(session);
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
        let connect = WinHttpConnect(
            session.0,
            PCWSTR(host_w.as_ptr()),
            INTERNET_DEFAULT_HTTPS_PORT,
            0,
        );
        if connect.is_null() {
            return Err("network error".into());
        }
        let connect = WinHttpHandle(connect);
        let request = WinHttpOpenRequest(
            connect.0,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            return Err("network error".into());
        }
        let request = WinHttpHandle(request);
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            Some(request.0 as *const c_void),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(&policy.to_le_bytes()),
        );
        let hdr = if headers_w.is_empty() {
            None
        } else {
            Some(&headers_w[..])
        };
        WinHttpSendRequest(request.0, hdr, None, 0, 0, 0)
            .map_err(|_| "network error".to_string())?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())
            .map_err(|_| "network error".to_string())?;
        let mut status = 0u32;
        let mut len = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut c_void),
            &mut len,
            std::ptr::null_mut(),
        )
        .ok();
        if status != 200 {
            return Err(format!("HTTP status {status}"));
        }
        let mut content_length: Option<u64> = None;
        let mut clen = 0u32;
        let mut clen_len = size_of::<u32>() as u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut clen as *mut u32 as *mut c_void),
            &mut clen_len,
            std::ptr::null_mut(),
        )
        .is_ok()
            && clen > 0
        {
            content_length = Some(clen as u64);
        }
        if let Some(parent) = std::path::Path::new(dest).parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|_| "write failed".to_string())?;
        }
        let mut file = std::fs::File::create(dest).map_err(|_| "write failed".to_string())?;
        let mut total = 0u64;
        let mut sent_any = false;
        loop {
            let mut avail = 0u32;
            WinHttpQueryDataAvailable(request.0, &mut avail)
                .map_err(|_| "network error".to_string())?;
            if avail == 0 {
                break;
            }
            let mut buf = [0u8; 64 * 1024];
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut read,
            )
            .map_err(|_| "network error".to_string())?;
            if read == 0 {
                break;
            }
            file.write_all(&buf[..read as usize])
                .map_err(|_| "write failed".to_string())?;
            total += read as u64;
            sent_any = true;
            progress(total, content_length);
        }
        if !sent_any && content_length.is_some_and(|n| n > 0) {
            return Err("download interrupted".into());
        }
        file.flush().map_err(|_| "write failed".to_string())?;
        Ok(total)
    }
}

#[derive(Clone, Copy)]
enum ConsoleTarget {
    Console(isize),
    Stream(isize),
    None,
}

static ATTACHED_CONSOLE: OnceLock<Option<isize>> = OnceLock::new();

fn attached_console() -> Option<isize> {
    *ATTACHED_CONSOLE.get_or_init(|| unsafe {
        if AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            return None;
        }
        let console = to_wide("CONOUT$");
        let h = CreateFileW(
            PCWSTR(console.as_ptr()),
            GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .ok()?;
        if h.is_invalid() {
            None
        } else {
            Some(h.0 as isize)
        }
    })
}

fn detect_console(std_id: u32) -> ConsoleTarget {
    unsafe {
        if let Ok(h) = GetStdHandle(STD_HANDLE(std_id))
            && !h.is_invalid()
        {
            let ft = GetFileType(h);
            if ft == FILE_TYPE_CHAR {
                let mut mode = CONSOLE_MODE(0);
                if GetConsoleMode(h, &mut mode).is_ok() {
                    return ConsoleTarget::Console(h.0 as isize);
                }
            } else if ft == FILE_TYPE_PIPE || ft == FILE_TYPE_DISK {
                return ConsoleTarget::Stream(h.0 as isize);
            }
        }
    }
    match attached_console() {
        Some(raw) => ConsoleTarget::Console(raw),
        None => ConsoleTarget::None,
    }
}

fn write_console_target(target: ConsoleTarget, s: &str) {
    match target {
        ConsoleTarget::Console(raw) => {
            let h = HANDLE(raw as *mut c_void);
            let wide: Vec<u16> = s.encode_utf16().collect();
            let mut off = 0usize;
            while off < wide.len() {
                let end = (off + 8192).min(wide.len());
                let mut written = 0u32;
                let res = unsafe { WriteConsoleW(h, &wide[off..end], Some(&mut written), None) };
                if res.is_err() || written == 0 {
                    break;
                }
                off += written as usize;
            }
        }
        ConsoleTarget::Stream(raw) => {
            let h = HANDLE(raw as *mut c_void);
            let mut bytes = s.as_bytes();
            while !bytes.is_empty() {
                let mut written = 0u32;
                let res = unsafe { WriteFile(h, Some(bytes), Some(&mut written), None) };
                if res.is_err() || written == 0 {
                    break;
                }
                bytes = &bytes[written as usize..];
            }
        }
        ConsoleTarget::None => {}
    }
}

/// Writes UTF-8 text to stdout: console via WriteConsoleW, otherwise via WriteFile
/// (pipes/files). For a GUI-subsystem process launched without redirection it attaches
/// to the parent console on first use.
pub fn console_write(s: &str) {
    static OUT: OnceLock<ConsoleTarget> = OnceLock::new();
    let target = *OUT.get_or_init(|| detect_console(STD_OUTPUT_HANDLE.0));
    write_console_target(target, s);
}

/// Like [`console_write`], but for stderr.
pub fn console_write_err(s: &str) {
    static ERR: OnceLock<ConsoleTarget> = OnceLock::new();
    let target = *ERR.get_or_init(|| detect_console(STD_ERROR_HANDLE.0));
    write_console_target(target, s);
}
