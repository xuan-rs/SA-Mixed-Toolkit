// Resolves user folders for save files and application data on each platform.
// 用于按平台解析存档与应用数据所需的用户目录。

use std::path::PathBuf;

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::ptr;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        FOLDERID_RoamingAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    };

    const CSIDL_PERSONAL: i32 = 0x0005;
    const SHGFP_TYPE_CURRENT: u32 = 0;
    const MAX_PATH: usize = 260;
    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const S_OK: i32 = 0;
    const S_FALSE: i32 = 1;

    // Provides access to the legacy Windows Documents-folder API.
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

    // Provides access to COM initialization for the Windows shell API.
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(pvreserved: *mut c_void, dwcoinit: u32) -> i32;
        fn CoUninitialize();
    }

    // Returns the current user's Documents folder.
    // 返回当前用户的“文档”文件夹。
    pub fn documents_dir() -> Option<PathBuf> {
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
    }

    // Returns this application's roaming AppData directory.
    // 返回本应用在 Roaming AppData 下的目录。
    pub fn appdata() -> Option<PathBuf> {
        unsafe {
            let pwstr =
                SHGetKnownFolderPath(&FOLDERID_RoamingAppData, KF_FLAG_DEFAULT, None).ok()?;
            let path = pwstr.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(pwstr.0 as _));
            path.map(|dir| dir.join("sa-mixed-toolkit"))
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::path::PathBuf;

    // Returns the current user's Documents folder.
    // 返回当前用户的“文稿”文件夹。
    pub fn documents_dir() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Documents"))
    }

    // Returns this application's Application Support directory.
    // 返回本应用在 Application Support 下的目录。
    pub fn appdata() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("sa-mixed-toolkit")
        })
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod platform {
    use std::path::PathBuf;

    // Returns the current user's Documents folder when HOME is available.
    // HOME 可用时返回当前用户的 Documents 文件夹。
    pub fn documents_dir() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Documents"))
    }

    // Returns the application's per-user data directory when HOME is available.
    // HOME 可用时返回本应用的用户数据目录。
    pub fn appdata() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("sa-mixed-toolkit")
        })
    }
}

// Returns the GTA San Andreas user-files directory inside Documents.
// 返回“文档”中的 GTA San Andreas 用户文件目录。
pub fn gtasa_user_files() -> Option<PathBuf> {
    platform::documents_dir().map(|dir| dir.join("GTA San Andreas User Files"))
}

// Returns this application's per-user data directory.
// 返回本应用的用户数据目录。
pub fn appdata() -> Option<PathBuf> {
    platform::appdata()
}

// Returns the full path of the persisted config file.
// 返回持久化配置文件的完整路径。
pub fn config_file() -> Option<PathBuf> {
    appdata().map(|dir| dir.join("config.json"))
}
