use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write;
use uefi::proto::{
    device_path::DevicePath,
    loaded_image::LoadedImage,
    media::{
        file::{Directory, File, FileAttribute, FileMode, RegularFile},
        fs::SimpleFileSystem,
    },
};
use uefi::{CString16, Handle, Status, boot};

use crate::config::ConfiguredTarget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Windows,
    Linux,
    Generic,
    FirmwareSettings,
    ReturnToFirmware,
}

#[derive(Clone, Debug)]
pub struct BootEntry {
    pub id: String,
    pub name: String,
    pub kind: EntryKind,
    pub device: Option<Handle>,
    pub path: Option<String>,
    pub valid: bool,
}

// Restrict paths to unambiguous FAT names. This also prevents case and traversal
// aliases from bypassing the self and fallback checks.
fn normalize(path: &str) -> Option<String> {
    if !path.is_ascii() || path.len() > 1024 || !path.starts_with('\\') {
        return None;
    }
    let mut result = String::new();
    for part in path.split(['\\', '/']).skip(1) {
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with([' ', '.'])
            || part
                .bytes()
                .any(|c| c < 0x20 || matches!(c, b':' | b'*' | b'?' | b'"' | b'<' | b'>' | b'|'))
        {
            return None;
        }
        result.push('\\');
        result.push_str(&part.to_ascii_uppercase());
    }
    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

fn fallback(path: &str) -> bool {
    path == "\\EFI\\BOOT\\BOOTX64.EFI"
}

// LoadedImage.FilePath may contain several media file-path nodes.
fn image_path(bytes: &[u8]) -> Option<String> {
    let mut pos: usize = 0;
    let mut text = String::new();
    while pos.checked_add(4)? <= bytes.len() {
        let len = usize::from(u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]));
        if len < 4 || pos.checked_add(len)? > bytes.len() {
            return None;
        }
        if bytes[pos] == 0x7f {
            break;
        }
        if bytes[pos] == 4 && bytes[pos + 1] == 4 {
            let data = &bytes[pos + 4..pos + len];
            if !data.len().is_multiple_of(2) {
                return None;
            }
            for pair in data.as_chunks::<2>().0 {
                let c = u16::from_le_bytes([pair[0], pair[1]]);
                if c == 0 {
                    break;
                }
                if !(0x20..=0x7e).contains(&c) {
                    return None;
                }
                text.push(c as u8 as char);
            }
        }
        pos += len;
    }
    normalize(&text)
}

fn open_file(root: &mut Directory, path: &str) -> Option<RegularFile> {
    let path = CString16::try_from(path).ok()?;
    root.open(&path, FileMode::Read, FileAttribute::empty())
        .ok()?
        .into_regular_file()
}

fn read_exact(file: &mut RegularFile, mut out: &mut [u8]) -> bool {
    while !out.is_empty() {
        match file.read(out) {
            Ok(0) | Err(_) => return false,
            Ok(n) if n <= out.len() => {
                out = &mut out[n..];
            }
            _ => return false,
        }
    }
    true
}

// Never trust an offset from a candidate to cause an unbounded read or allocation.
fn valid_pe(file: &mut RegularFile) -> bool {
    let mut dos = [0u8; 64];
    if file.set_position(0).is_err() || !read_exact(file, &mut dos) || &dos[..2] != b"MZ" {
        return false;
    }
    let offset = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]);
    if !(64..=1024 * 1024).contains(&offset) || file.set_position(u64::from(offset)).is_err() {
        return false;
    }
    let mut header = [0u8; 94];
    if !read_exact(file, &mut header) || &header[..4] != b"PE\0\0" {
        return false;
    }
    let machine = u16::from_le_bytes([header[4], header[5]]);
    let optional_size = u16::from_le_bytes([header[20], header[21]]);
    let magic = u16::from_le_bytes([header[24], header[25]]);
    let subsystem = u16::from_le_bytes([header[92], header[93]]);
    machine == 0x8664 && optional_size >= 70 && magic == 0x20b && subsystem == 10
}

// Compare against the on-disk original, not a hash or a loaded image whose bytes
// may have been relocated. Any read failure is a reason not to offer the entry.
fn same_contents(a: &mut RegularFile, b: &mut RegularFile) -> Result<bool, ()> {
    a.set_position(0).map_err(|_| ())?;
    b.set_position(0).map_err(|_| ())?;
    let mut left = [0u8; 4096];
    let mut right = [0u8; 4096];
    loop {
        let n = a.read(&mut left).map_err(|_| ())?;
        if n > left.len() {
            return Err(());
        }
        let mut got = 0;
        while got < n {
            let m = b.read(&mut right[got..n]).map_err(|_| ())?;
            if m == 0 || m > n - got {
                return Ok(false);
            }
            got += m;
        }
        if left[..n] != right[..n] {
            return Ok(false);
        }
        if n == 0 {
            return b.read(&mut right[..1]).map(|m| m == 0).map_err(|_| ());
        }
    }
}

fn readable_to_end(file: &mut RegularFile) -> bool {
    let mut buffer = [0u8; 4096];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => return true,
            Ok(n) if n <= buffer.len() => {}
            _ => return false,
        }
    }
}

fn volume_id(handle: Handle) -> Option<String> {
    let path = handle.device_path().ok()?;
    let mut id = String::new();
    for b in path.as_bytes() {
        write!(&mut id, "{b:02x}").ok()?;
    }
    Some(id)
}

// Compact stable identifier for configuration and display. A collision is
// checked against the complete volume path and filename before use.
fn entry_id(volume: &str, path: &str) -> String {
    let mut hash = 0x6c62272e07bb014262b821756295c58d_u128;
    for byte in volume
        .bytes()
        .chain(core::iter::once(b':'))
        .chain(path.bytes())
    {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000000001000000000000000000013b);
    }
    format!("{hash:032X}")
}

struct Scanner<'a> {
    entries: Vec<BootEntry>,
    self_root: Directory,
    self_path: String,
    self_volume: String,
    targets: &'a [ConfiguredTarget],
    show_unknown: bool,
}

impl Scanner<'_> {
    fn candidate(
        &mut self,
        root: &mut Directory,
        device: Handle,
        volume: &str,
        path: &str,
        name: &str,
        kind: EntryKind,
    ) -> bool {
        let Some(normalized) = normalize(path) else {
            return false;
        };
        if fallback(&normalized) || (volume == self.self_volume && normalized == self.self_path) {
            return false;
        }
        let id = entry_id(volume, &normalized);
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            let same_volume = entry.device.and_then(volume_id).as_deref() == Some(volume);
            let same_path =
                entry.path.as_deref().and_then(normalize).as_deref() == Some(normalized.as_str());
            if !same_volume || !same_path {
                entry.valid = false;
                entry.name = format!("[INVALID] {}", entry.name);
            }
            return entry.valid;
        }
        let Some(mut file) = open_file(root, path) else {
            return false;
        };
        if !matches!(crate::boot::contains_yugen_marker(&mut file), Ok(false)) {
            return false;
        }
        let Some(mut original) = open_file(&mut self.self_root, &self.self_path) else {
            return false;
        };
        match same_contents(&mut file, &mut original) {
            Ok(false) => {}
            _ => return false,
        }
        let valid = valid_pe(&mut file);
        self.entries.push(BootEntry {
            id,
            name: if valid {
                name.to_string()
            } else {
                format!("[INVALID] {name}")
            },
            kind,
            device: Some(device),
            path: Some(path.to_string()),
            valid,
        });
        valid
    }

    fn volume(&mut self, device: Handle, volume: &str, mut root: Directory) {
        self.candidate(
            &mut root,
            device,
            volume,
            "\\EFI\\Microsoft\\Boot\\bootmgfw.efi",
            "Windows Boot Manager",
            EntryKind::Windows,
        );
        // Enumerate vendor directories, rather than assuming a fixed Linux distribution.
        if let Ok(efi_path) = CString16::try_from("\\EFI")
            && let Ok(dir) = root.open(&efi_path, FileMode::Read, FileAttribute::empty())
            && let Some(mut dir) = dir.into_directory()
        {
            let mut storage = [0u64; 1024];
            // SAFETY: the initialized u64 array owns this entire byte range,
            // is suitably aligned for FileInfo, and is exclusively borrowed.
            let buffer = unsafe {
                core::slice::from_raw_parts_mut(
                    storage.as_mut_ptr().cast::<u8>(),
                    core::mem::size_of_val(&storage),
                )
            };
            let mut vendors = Vec::new();
            for _ in 0..1024 {
                let Ok(Some(info)) = dir.read_entry(buffer) else {
                    break;
                };
                if !info.is_directory() {
                    continue;
                }
                let vendor = info.file_name().to_string();
                if vendor.eq_ignore_ascii_case("boot") || vendor.eq_ignore_ascii_case("microsoft") {
                    continue;
                }
                let probe = format!("\\EFI\\{}\\shimx64.efi", vendor);
                if normalize(&probe).is_some() {
                    vendors.push(vendor);
                }
            }
            vendors.sort_unstable_by_key(|s| s.to_ascii_uppercase());
            vendors.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            for vendor in vendors {
                let shim = format!("\\EFI\\{}\\shimx64.efi", vendor);
                let grub = format!("\\EFI\\{}\\grubx64.efi", vendor);
                let name = format!("Linux ({})", vendor);
                if !self.candidate(&mut root, device, volume, &shim, &name, EntryKind::Linux) {
                    self.candidate(&mut root, device, volume, &grub, &name, EntryKind::Linux);
                }
            }
        }
        if self.show_unknown {
            let targets = self.targets.to_vec();
            for target in &targets {
                self.candidate(
                    &mut root,
                    device,
                    volume,
                    &target.path,
                    &target.name,
                    EntryKind::Generic,
                );
            }
        }
    }
}

pub fn discover(targets: &[ConfiguredTarget], show_unknown: bool) -> uefi::Result<Vec<BootEntry>> {
    // Firmware may connect only the boot volume. Ask its drivers to expose
    // additional device paths once, before enumerating filesystem handles.
    if let Ok(controllers) = boot::find_handles::<DevicePath>() {
        for controller in controllers {
            let _ = boot::connect_controller(controller, &[], None, true);
        }
    }
    let loaded = boot::open_protocol_exclusive::<LoadedImage>(boot::image_handle())?;
    let device = loaded.device().ok_or(Status::UNSUPPORTED)?;
    let self_path = loaded
        .file_path()
        .and_then(|path| image_path(path.as_bytes()))
        .ok_or(Status::UNSUPPORTED)?;
    let self_volume = volume_id(device).ok_or(Status::UNSUPPORTED)?;
    drop(loaded);
    let mut self_fs = boot::open_protocol_exclusive::<SimpleFileSystem>(device)?;
    let mut self_root = self_fs.open_volume()?;
    // Establish that the complete original image is readable before offering targets.
    let Some(mut original) = open_file(&mut self_root, &self_path) else {
        return Err(Status::ACCESS_DENIED.into());
    };
    if !readable_to_end(&mut original) {
        return Err(Status::ACCESS_DENIED.into());
    }
    drop(original);
    let mut scanner = Scanner {
        entries: Vec::new(),
        self_root,
        self_path,
        self_volume,
        targets,
        show_unknown,
    };
    let handles = match boot::find_handles::<SimpleFileSystem>() {
        Ok(handles) => handles,
        Err(err) if err.status() == Status::NOT_FOUND => return Ok(scanner.entries),
        Err(err) => return Err(err),
    };
    for handle in handles {
        let Some(volume) = volume_id(handle) else {
            continue;
        };
        if handle == device {
            if let Ok(root) = self_fs.open_volume() {
                scanner.volume(handle, &volume, root);
            }
        } else if let Ok(mut fs) = boot::open_protocol_exclusive::<SimpleFileSystem>(handle)
            && let Ok(root) = fs.open_volume()
        {
            scanner.volume(handle, &volume, root);
        }
    }
    scanner.entries.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    // Distinguish otherwise identical labels without using discovery order as
    // the persistent ID. Prefixes remain visible when long names are clipped.
    for index in 0..scanner.entries.len() {
        let name = scanner.entries[index].name.clone();
        let matches: Vec<usize> = (index..scanner.entries.len())
            .filter(|&other| scanner.entries[other].name.eq_ignore_ascii_case(&name))
            .collect();
        if matches.len() > 1 {
            for (number, entry) in matches.into_iter().enumerate() {
                scanner.entries[entry].name = format!("[{}] {}", number + 1, name);
            }
        }
    }
    Ok(scanner.entries)
}

#[cfg(test)]
mod tests {
    use super::{fallback, image_path, normalize};

    #[test]
    fn paths_are_normalized_and_unsafe_components_rejected() {
        assert_eq!(
            normalize("\\efi\\Vendor/GrubX64.efi").as_deref(),
            Some("\\EFI\\VENDOR\\GRUBX64.EFI")
        );
        for path in [
            "EFI\\x",
            "\\EFI\\..\\x",
            "\\EFI\\\\x",
            "\\EFI\\x.",
            "\\EFI\\x:stream",
            "\\EFI\\é",
        ] {
            assert!(normalize(path).is_none());
        }
        assert!(fallback(&normalize("\\efi\\boot\\bootx64.efi").unwrap()));
    }

    #[test]
    fn loaded_image_file_nodes_are_joined_and_checked() {
        let mut bytes = alloc::vec![4, 4, 0, 0];
        for c in "\\EFI\\YUGEN.EFI".encode_utf16().chain(core::iter::once(0)) {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
        let len = bytes.len() as u16;
        bytes[2..4].copy_from_slice(&len.to_le_bytes());
        bytes.extend_from_slice(&[0x7f, 0xff, 4, 0]);
        assert_eq!(image_path(&bytes).as_deref(), Some("\\EFI\\YUGEN.EFI"));
        bytes[2] = 255;
        assert!(image_path(&bytes).is_none());
    }
}
