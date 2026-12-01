// Copies, moves, and deletes save slots while keeping file operations safe.
// 用于复制、移动和删除存档槽位，并保证文件操作安全。

use std::path::Path;

use crate::core::error;

use super::format::{SaveStats, save_metadata};
use super::slots::get_save_path;

// Windows-only wrapper around SHFileOperationW so deleted saves stay restorable.
#[cfg(windows)]
mod recycle_bin {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use crate::core::error;

    const FO_DELETE: u32 = 0x0003;
    const FOF_SILENT: u16 = 0x0004;
    const FOF_NOCONFIRMATION: u16 = 0x0010;
    const FOF_ALLOWUNDO: u16 = 0x0040;
    const FOF_NOERRORUI: u16 = 0x0400;

    #[allow(dead_code)]
    #[repr(C)]
    struct ShellFileOpStructW {
        hwnd: *mut c_void,
        w_func: u32,
        p_from: *const u16,
        p_to: *const u16,
        f_flags: u16,
        f_any_operations_aborted: i32,
        h_name_mappings: *mut c_void,
        lpsz_progress_title: *const u16,
    }

    #[allow(non_snake_case)]
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHFileOperationW(file_op: *mut ShellFileOpStructW) -> i32;
    }

    // Sends a single path to the Windows Recycle Bin without extra prompts.
    // 将单个路径发送到 Windows 回收站，且不弹出额外确认。
    pub fn move_to_recycle_bin(path: &Path) -> Result<(), String> {
        let mut wide_path: Vec<u16> = path.as_os_str().encode_wide().collect();
        // SHFileOperationW expects a double null terminator for a single path.
        wide_path.push(0);
        wide_path.push(0);

        let mut file_op = ShellFileOpStructW {
            hwnd: std::ptr::null_mut(),
            w_func: FO_DELETE,
            p_from: wide_path.as_ptr(),
            p_to: std::ptr::null(),
            f_flags: FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI,
            f_any_operations_aborted: 0,
            h_name_mappings: std::ptr::null_mut(),
            lpsz_progress_title: std::ptr::null(),
        };

        let result = unsafe { SHFileOperationW(&mut file_op) };
        if result == 0 && file_op.f_any_operations_aborted == 0 {
            Ok(())
        } else {
            Err(String::from(error::RECYCLE_BIN))
        }
    }
}

// Removes a save through the Recycle Bin on Windows, with a plain delete elsewhere.
// Windows 下通过回收站删除存档，其他平台直接删除文件。
fn discard_file(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        recycle_bin::move_to_recycle_bin(path)
    }

    #[cfg(not(windows))]
    {
        std::fs::remove_file(path).map_err(|_| String::from(error::DELETE_SAVE))
    }
}

// Copies a save to another slot and applies edited metadata in one step.
// 将存档复制到目标槽位并同时写入修改后的元数据。
pub fn save_to_slot(
    source: &Path,
    target: &Path,
    title: &str,
    version: &str,
    stats: &SaveStats,
) -> Result<(), String> {
    if source != target {
        let data = std::fs::read(source).map_err(|_| String::from(error::READ_SOURCE_SAVE))?;
        if target.exists() {
            discard_file(target)?;
        }
        std::fs::write(target, data).map_err(|_| String::from(error::WRITE_TARGET_SLOT))?;
    }

    save_metadata(target, title, version, stats)
}

// Deletes one save slot after validating the slot ID.
// 校验槽位编号后删除对应存档槽位。
pub fn delete_save(id: &i8) -> Result<(), String> {
    if !(0..8).contains(id) {
        return Err(String::from(error::INVALID_SLOT));
    }

    let path = get_save_path(id);
    if !Path::new(&path).exists() {
        return Err(String::from(error::SAVE_NOT_FOUND));
    }

    discard_file(Path::new(&path))
}

// Shared copy/move implementation; optionally removes the source slot.
// 复制与移动的共用实现；可选删除源槽位。
fn transfer_save(source: &i8, target: &i8, remove_source: bool) -> Result<(), String> {
    if !(0..8).contains(source) || !(0..8).contains(target) {
        return Err(String::from(error::INVALID_SLOT));
    }
    if source == target {
        return Err(String::from(error::SAME_SLOT));
    }

    let source_path = get_save_path(source);
    let target_path = get_save_path(target);
    let data = std::fs::read(&source_path).map_err(|_| String::from(error::READ_SOURCE_SAVE))?;
    if Path::new(&target_path).exists() {
        discard_file(Path::new(&target_path))?;
    }
    std::fs::write(&target_path, data).map_err(|_| String::from(error::WRITE_TARGET_SLOT))?;

    if remove_source {
        discard_file(Path::new(&source_path))?;
    }
    Ok(())
}

// Moves a save to another slot and removes the source slot.
// 将存档移动到目标槽位并删除源槽位。
pub fn move_save(source: &i8, target: &i8) -> Result<(), String> {
    transfer_save(source, target, true)
}

// Copies a save to another slot without removing the source.
// 将存档复制到目标槽位并保留源槽位。
pub fn copy_save(source: &i8, target: &i8) -> Result<(), String> {
    transfer_save(source, target, false)
}

#[cfg(test)]
mod tests {
    use super::super::format::{TITLE_OFFSET, TITLE_WRITE_LENGTH, VERSION_PC_1_00_UM, title_bytes};
    use super::*;
    use crate::core::game::checksum::{CHECKSUM_LENGTH, calculate_checksum};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn save_to_slot_copies_source_and_applies_metadata() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let source = std::env::temp_dir().join(format!(
            "sa-mixed-toolkit-source-{}-{}.b",
            std::process::id(),
            unique
        ));
        let target = std::env::temp_dir().join(format!(
            "sa-mixed-toolkit-target-{}-{}.b",
            std::process::id(),
            unique
        ));
        // Keep block markers clear of metadata fields so writes do not erase them.
        const BLOCK_STRIDE: usize = 256;
        let mut data = vec![0u8; 8192];
        data[120] = 42;
        for index in 0..=16 {
            let start = index * BLOCK_STRIDE;
            data[start..start + 5].copy_from_slice(b"BLOCK");
        }
        let money_offset = 15 * BLOCK_STRIDE + 5 + 4;
        data[money_offset..money_offset + 4].copy_from_slice(&100u32.to_le_bytes());
        let prestige_offset = 16 * BLOCK_STRIDE + 5 + 64 * 4;
        data[prestige_offset..prestige_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let muscle_offset = 16 * BLOCK_STRIDE + 5 + 23 * 4;
        data[muscle_offset..muscle_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let max_health_offset = 16 * BLOCK_STRIDE + 5 + 24 * 4;
        data[max_health_offset..max_health_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let health_offset = 2 * BLOCK_STRIDE + 5 + 0x20;
        data[health_offset..health_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let armor_offset = 2 * BLOCK_STRIDE + 5 + 0x24;
        data[armor_offset..armor_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let stamina_offset = 16 * BLOCK_STRIDE + 5 + 22 * 4;
        data[stamina_offset..stamina_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let fat_offset = 16 * BLOCK_STRIDE + 5 + 21 * 4;
        data[fat_offset..fat_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let int_base = 16 * BLOCK_STRIDE + 5 + 82 * 4;
        let lung_offset = int_base + (225 - 120) * 4;
        data[lung_offset..lung_offset + 4].copy_from_slice(&1i32.to_le_bytes());
        let driving_offset = int_base + (160 - 120) * 4;
        data[driving_offset..driving_offset + 4].copy_from_slice(&1i32.to_le_bytes());
        let flying_offset = int_base + (223 - 120) * 4;
        data[flying_offset..flying_offset + 4].copy_from_slice(&1i32.to_le_bytes());
        let motorcycle_offset = int_base + (229 - 120) * 4;
        data[motorcycle_offset..motorcycle_offset + 4].copy_from_slice(&1i32.to_le_bytes());
        let bicycle_offset = int_base + (230 - 120) * 4;
        data[bicycle_offset..bicycle_offset + 4].copy_from_slice(&1i32.to_le_bytes());
        let sex_appeal_offset = 16 * BLOCK_STRIDE + 5 + 80 * 4;
        data[sex_appeal_offset..sex_appeal_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let gambling_offset = 16 * BLOCK_STRIDE + 5 + 81 * 4;
        data[gambling_offset..gambling_offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
        let minute_length_offset = 5 + 0x7c;
        data[minute_length_offset..minute_length_offset + 4]
            .copy_from_slice(&1000u32.to_le_bytes());
        std::fs::write(&source, &data).unwrap();

        save_to_slot(
            &source,
            &target,
            "新标题",
            VERSION_PC_1_00_UM,
            &SaveStats {
                wealth: Some(654_321),
                prestige: Some(888),
                muscle: Some(777),
                max_health: Some(150),
                health: Some(150),
                armor: Some(120),
                stamina: Some(600),
                fat: Some(300),
                lung_capacity: Some(900),
                sex_appeal: Some(400),
                gambling: Some(650),
                driving: Some(700),
                flying: Some(710),
                motorcycle: Some(720),
                bicycle: Some(730),
                minute_length: Some(6000),
                ..Default::default()
            },
        )
        .unwrap();

        let result = std::fs::read(&target).unwrap();
        assert_eq!(result[120], 42);
        assert_eq!(
            u32::from_le_bytes(result[money_offset..money_offset + 4].try_into().unwrap()),
            654_321
        );
        assert_eq!(
            u32::from_le_bytes(
                result[minute_length_offset..minute_length_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            6000
        );
        assert_eq!(
            f32::from_le_bytes(
                result[prestige_offset..prestige_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            888.0
        );
        assert_eq!(
            f32::from_le_bytes(result[muscle_offset..muscle_offset + 4].try_into().unwrap()),
            777.0
        );
        assert_eq!(
            f32::from_le_bytes(
                result[max_health_offset..max_health_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            150.0
        );
        assert_eq!(
            f32::from_le_bytes(result[health_offset..health_offset + 4].try_into().unwrap()),
            150.0
        );
        assert_eq!(
            f32::from_le_bytes(result[armor_offset..armor_offset + 4].try_into().unwrap()),
            120.0
        );
        assert_eq!(
            f32::from_le_bytes(
                result[stamina_offset..stamina_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            600.0
        );
        assert_eq!(
            f32::from_le_bytes(result[fat_offset..fat_offset + 4].try_into().unwrap()),
            300.0
        );
        assert_eq!(
            i32::from_le_bytes(result[lung_offset..lung_offset + 4].try_into().unwrap()),
            900
        );
        assert_eq!(
            f32::from_le_bytes(
                result[sex_appeal_offset..sex_appeal_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            400.0
        );
        assert_eq!(
            f32::from_le_bytes(
                result[gambling_offset..gambling_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            650.0
        );
        assert_eq!(
            i32::from_le_bytes(
                result[driving_offset..driving_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            700
        );
        assert_eq!(
            i32::from_le_bytes(result[flying_offset..flying_offset + 4].try_into().unwrap()),
            710
        );
        assert_eq!(
            i32::from_le_bytes(
                result[motorcycle_offset..motorcycle_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            720
        );
        assert_eq!(
            i32::from_le_bytes(
                result[bicycle_offset..bicycle_offset + 4]
                    .try_into()
                    .unwrap()
            ),
            730
        );
        assert_eq!(
            title_bytes(&result[TITLE_OFFSET..TITLE_OFFSET + TITLE_WRITE_LENGTH]),
            "新标题".as_bytes()
        );
        let split = result.len() - CHECKSUM_LENGTH;
        assert_eq!(
            &result[split..],
            &calculate_checksum(&result[..split]).to_le_bytes()
        );

        std::fs::remove_file(source).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn delete_save_rejects_invalid_slots() {
        assert_eq!(delete_save(&-1), Err(String::from(error::INVALID_SLOT)));
        assert_eq!(delete_save(&8), Err(String::from(error::INVALID_SLOT)));
    }

    #[test]
    fn move_save_rejects_same_slot() {
        assert_eq!(move_save(&0, &0), Err(String::from(error::SAME_SLOT)));
    }

    #[test]
    fn copy_save_rejects_same_slot() {
        assert_eq!(copy_save(&0, &0), Err(String::from(error::SAME_SLOT)));
    }

    #[test]
    fn copy_save_rejects_invalid_slots() {
        assert_eq!(copy_save(&-1, &0), Err(String::from(error::INVALID_SLOT)));
        assert_eq!(copy_save(&0, &8), Err(String::from(error::INVALID_SLOT)));
    }
}
