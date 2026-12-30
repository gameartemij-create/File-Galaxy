use std::{
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::HWND,
        Storage::FileSystem::*,
        System::Com::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};
pub struct Drive {
    pub path: PathBuf,
    pub used: u64,
    pub capacity: u64,
}
pub fn drives() -> Vec<Drive> {
    let bits = unsafe { GetLogicalDrives() };
    (0..26)
        .filter(|n| bits & (1 << n) != 0)
        .filter_map(|n| {
            let path = PathBuf::from(format!("{}:\\", (b'A' + n) as char));
            let s = HSTRING::from(path.as_os_str());
            let (mut capacity, mut free) = (0, 0);
            unsafe {
                if !matches!(GetDriveTypeW(&s), 2 | 3 | 6) {
                    return None;
                }
                let _ = GetDiskFreeSpaceExW(&s, None, Some(&mut capacity), Some(&mut free));
            }
            Some(Drive {
                path,
                used: capacity.saturating_sub(free),
                capacity,
            })
        })
        .collect()
}
pub fn pick(owner: HWND) -> Result<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(
            dialog.GetOptions()?
                | FOS_PICKFOLDERS
                | FOS_FORCEFILESYSTEM
                | FOS_DONTADDTORECENT
                | FOS_NOCHANGEDIR,
        )?;
        dialog.SetTitle(w!("Выберите папку для сканирования"))?;
        dialog.Show(Some(owner))?;
        let ptr = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(OsString::from_wide(ptr.as_wide()));
        CoTaskMemFree(Some(ptr.0.cast()));
        Ok(path)
    }
}
pub fn open(path: &Path) -> bool {
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(path.as_os_str()),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 as usize
            > 32
    }
}
pub fn fatal(s: &str) {
    unsafe {
        let _ = MessageBoxW(None, &HSTRING::from(s), w!("File Galaxy"), MB_ICONERROR);
    }
}
pub fn timestamp(t: Option<std::time::SystemTime>) -> String {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    let Some(d) = t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) else {
        return "—".into();
    };
    let ticks = (d.as_secs() + 11644473600) * 10_000_000;
    let utc = FILETIME {
        dwHighDateTime: (ticks >> 32) as _,
        dwLowDateTime: ticks as _,
    };
    let mut local = FILETIME::default();
    let mut st = SYSTEMTIME::default();
    unsafe {
        if FileTimeToLocalFileTime(&utc, &mut local).is_err()
            || windows::Win32::System::Time::FileTimeToSystemTime(&local, &mut st).is_err()
        {
            return "—".into();
        }
    }
    format!(
        "{:04}-{:02}-{:02}   {:02}:{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute
    )
}
