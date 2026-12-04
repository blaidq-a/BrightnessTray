use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegSetValueExW, HKEY,
            HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
        },
    },
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("BrightnessTray");

pub fn enabled() -> windows::core::Result<bool> {
    let mut size = 0;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    status.ok()?;
    Ok(true)
}

pub fn set(enabled: bool) -> Result<(), Box<dyn std::error::Error>> {
    use std::os::windows::ffi::OsStrExt;

    let command = if enabled {
        let exe = std::env::current_exe()?;
        let mut bytes = Vec::new();
        for unit in std::iter::once(b'"' as u16)
            .chain(exe.as_os_str().encode_wide())
            .chain([b'"' as u16, 0])
        {
            bytes.extend(unit.to_le_bytes());
        }
        Some(bytes)
    } else {
        None
    };
    unsafe {
        let mut key = HKEY::default();
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            RUN,
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
        .ok()?;
        let status = match command {
            Some(bytes) => RegSetValueExW(key, NAME, 0, REG_SZ, Some(&bytes)),
            None => RegDeleteValueW(key, NAME),
        };
        let _ = RegCloseKey(key);
        if enabled || status != ERROR_FILE_NOT_FOUND {
            status.ok()?;
        }
    }
    Ok(())
}
