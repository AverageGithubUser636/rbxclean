//! Finding and closing Roblox / Bloxstrap / Fishstrap processes.

use std::mem::size_of;
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
};
use windows::core::{BOOL, PWSTR};

use crate::util;
use crate::win;

const TARGET_NAMES: [&str; 10] = [
    "RobloxPlayerBeta.exe",
    "RobloxPlayerLauncher.exe",
    "RobloxPlayerInstaller.exe",
    "RobloxStudioBeta.exe",
    "RobloxStudioLauncherBeta.exe",
    "RobloxStudioInstaller.exe",
    "RobloxCrashHandler.exe",
    "RobloxCrashHandler64.exe",
    "Bloxstrap.exe",
    "Fishstrap.exe",
];

const MAX_TARGETS: usize = 64;

fn is_target_proc(exe: &str, pid: u32, win_dir: &str) -> bool {
    let mut by_name = TARGET_NAMES.iter().any(|n| n.eq_ignore_ascii_case(exe));
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    let mut path = String::new();
    if let Ok(h) = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
        if unsafe {
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n)
        }
        .is_ok()
        {
            path = String::from_utf16_lossy(&buf[..n as usize]);
        }
        unsafe {
            let _ = CloseHandle(h);
        }
    }
    if !path.is_empty() {
        // Veto: never treat anything running from the Windows folder as Roblox.
        if util::starts_with_ignore_ascii_case(&path, win_dir) {
            return false;
        }
        if !by_name
            && (util::contains_ignore_ascii_case(&path, r"\AppData\Local\Roblox\")
                || util::contains_ignore_ascii_case(&path, r"\ROBLOXCORPORATION.ROBLOX_"))
        {
            by_name = true;
        }
    }
    by_name
}

fn windows_dir() -> String {
    let mut buf = [0u16; 260];
    let n = unsafe { GetWindowsDirectoryW(Some(&mut buf)) } as usize;
    String::from_utf16_lossy(&buf[..n.min(buf.len())])
}

pub fn find_targets() -> Vec<u32> {
    let mut out = Vec::new();
    let win_dir = windows_dir();
    let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return out;
    };
    let mut pe = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let own_pid = unsafe { GetCurrentProcessId() };
    if unsafe { Process32FirstW(snap, &mut pe) }.is_ok() {
        loop {
            let pid = pe.th32ProcessID;
            let exe = win::from_wide(&pe.szExeFile);
            if pid > 4
                && pid != own_pid
                && out.len() < MAX_TARGETS
                && is_target_proc(&exe, pid, &win_dir)
            {
                out.push(pid);
            }
            if unsafe { Process32NextW(snap, &mut pe) }.is_err() {
                break;
            }
        }
    }
    unsafe {
        let _ = CloseHandle(snap);
    }
    out
}

unsafe extern "system" fn enum_close_cb(w: HWND, lp: LPARAM) -> BOOL {
    let pids = unsafe { &*(lp.0 as *const Vec<u32>) };
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(w, Some(&mut pid));
    }
    if pids.contains(&pid) {
        unsafe {
            let _ = PostMessageW(Some(w), WM_CLOSE, Default::default(), Default::default());
        }
    }
    BOOL(1)
}

/// Politely asks Roblox windows to close, waits 1.5 s, then terminates whatever is left.
/// Returns the number of target processes found on the second pass (0 if none were running).
pub fn close_roblox() -> usize {
    let mut pids = find_targets();
    if pids.is_empty() {
        return 0;
    }
    unsafe {
        let _ = EnumWindows(
            Some(enum_close_cb),
            LPARAM(&pids as *const Vec<u32> as isize),
        );
    }
    std::thread::sleep(Duration::from_millis(1500));
    pids = find_targets();
    let n = pids.len();
    for pid in &pids {
        let access = PROCESS_ACCESS_RIGHTS(PROCESS_TERMINATE.0 | PROCESS_SYNCHRONIZE.0);
        if let Ok(h) = unsafe { OpenProcess(access, false, *pid) } {
            unsafe {
                let _ = TerminateProcess(h, 1);
                let _ = WaitForSingleObject(h, 3000);
                let _ = CloseHandle(h);
            }
        }
    }
    n
}
