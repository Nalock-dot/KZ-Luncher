//! A process and everything it started: listing, polite window close, and termination.

/// `root` followed by its living descendants.
#[cfg(windows)]
pub fn process_tree(root: u32) -> Vec<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut links: Vec<(u32, u32)> = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return vec![root];
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(snapshot, &mut entry);
        while more != 0 {
            links.push((entry.th32ProcessID, entry.th32ParentProcessID));
            more = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
    }

    let mut tree = vec![root];
    let mut next = 0;
    while next < tree.len() {
        let parent = tree[next];
        next += 1;
        // Windows reuses pids: a process older than its "parent" is not its child.
        let Some(parent_start) = start_time(parent) else {
            continue;
        };
        for (pid, _) in links.iter().filter(|(_, ppid)| *ppid == parent) {
            if !tree.contains(pid) && start_time(*pid).is_some_and(|t| t >= parent_start) {
                tree.push(*pid);
            }
        }
    }
    tree
}

#[cfg(windows)]
fn start_time(pid: u32) -> Option<u64> {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut times: [FILETIME; 4] = std::mem::zeroed();
        let base = times.as_mut_ptr();
        let ok = GetProcessTimes(handle, base, base.add(1), base.add(2), base.add(3));
        CloseHandle(handle);
        (ok != 0).then(|| (u64::from(times[0].dwHighDateTime) << 32) | u64::from(times[0].dwLowDateTime))
    }
}

/// Ask every visible window of these processes to close. Returns false when there is none.
#[cfg(windows)]
pub fn request_close(pids: &[u32]) -> bool {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    };

    struct Search<'a> {
        pids: &'a [u32],
        asked: bool,
    }
    unsafe extern "system" fn visit(hwnd: HWND, param: LPARAM) -> BOOL {
        let search = &mut *(param as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if search.pids.contains(&pid)
            && IsWindowVisible(hwnd) != 0
            && PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0
        {
            search.asked = true;
        }
        1
    }

    let mut search = Search { pids, asked: false };
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut Search as LPARAM);
    }
    search.asked
}

/// End a process. True when it is gone or ending.
#[cfg(windows)]
pub fn terminate(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return start_time(pid).is_none();
        }
        let ok = TerminateProcess(handle, 1) != 0;
        CloseHandle(handle);
        ok
    }
}

#[cfg(not(windows))]
pub fn process_tree(root: u32) -> Vec<u32> {
    vec![root]
}

#[cfg(not(windows))]
pub fn request_close(_pids: &[u32]) -> bool {
    false
}

#[cfg(not(windows))]
pub fn terminate(_pid: u32) -> bool {
    false
}
