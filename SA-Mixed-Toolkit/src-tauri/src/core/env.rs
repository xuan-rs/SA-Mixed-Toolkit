use std::path::PathBuf;

#[cfg(windows)]
use std::ffi::c_void;
#[cfg(windows)]
use std::os::windows::ffi::OsStringExt;
#[cfg(windows)]
use std::ptr;

#[cfg(windows)]
const CSIDL_PERSONAL: i32 = 0x0005;
#[cfg(windows)]
const SHGFP_TYPE_CURRENT: u32 = 0;
#[cfg(windows)]
const MAX_PATH: usize = 260;
#[cfg(windows)]
const COINIT_APARTMENTTHREADED: u32 = 0x2;
#[cfg(windows)]
const S_OK: i32 = 0;
#[cfg(windows)]
const S_FALSE: i32 = 1;

// Available since Win2000/XP; delegates to the Known Folder API on Vista+.
#[cfg(windows)]
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetFolderPathW(
        hwnd: *mut c_void,
        csidl: i32,
        htoken: *mut c_void,
        flags: u32,
        pszpath: *mut u16,
    ) -> i32;
}

#[cfg(windows)]
#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(pvreserved: *mut c_void, dwcoinit: u32) -> i32;
    fn CoUninitialize();
}

pub fn documents_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    unsafe {
        let hr = CoInitializeEx(ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let com_initialized_by_us = hr == S_OK || hr == S_FALSE;

        let mut buf = [0u16; MAX_PATH];
        let hr = SHGetFolderPathW(
            ptr::null_mut(),
            CSIDL_PERSONAL,
            ptr::null_mut(),
            SHGFP_TYPE_CURRENT,
            buf.as_mut_ptr(),
        );

        let result = (hr == S_OK).then(|| {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(MAX_PATH);
            PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]))
        });

        if com_initialized_by_us {
            CoUninitialize();
        }
        result
    }

    #[cfg(not(windows))]
    {
        None
    }
}

pub fn gtasa_user_files() -> Option<PathBuf> {
    documents_dir().map(|dir| dir.join("GTA San Andreas User Files"))
}
