use alloc::{string::String, vec::Vec};
use uefi::boot::{self, LoadImageSource};
use uefi::proto::BootPolicy;
use uefi::proto::device_path::{DevicePath, DeviceSubType, DeviceType, build};
use uefi::proto::loaded_image::LoadedImage;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileType, RegularFile};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::{CString16, Handle, Status};

use crate::discovery::{BootEntry, EntryKind};

// Cooperative cross-version recursion guard. A deliberately modified binary
// can remove it; firmware signature enforcement remains authoritative.
#[used]
static YUGEN_IMAGE_MARKER: [u8; b"YUGEN_BOOT_CHAINLOAD_GUARD_V1_92F5A67C".len()] =
    *b"YUGEN_BOOT_CHAINLOAD_GUARD_V1_92F5A67C";

fn safe_path(path: &str) -> bool {
    path.starts_with('\\')
        && !path.contains('/')
        && path
            .split('\\')
            .skip(1)
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && !path.eq_ignore_ascii_case("\\EFI\\BOOT\\BOOTX64.EFI")
}

// The loaded image protocol contains the file portion, possibly split into nodes.
fn own_identity() -> uefi::Result<(Handle, String)> {
    let image = boot::open_protocol_exclusive::<LoadedImage>(boot::image_handle())?;
    let device = image.device().ok_or(Status::NOT_FOUND)?;
    let path = image.file_path().ok_or(Status::NOT_FOUND)?;
    let mut units = Vec::new();
    for node in path.node_iter() {
        if node.device_type() != DeviceType::MEDIA
            || node.sub_type() != DeviceSubType::MEDIA_FILE_PATH
        {
            return Err(Status::UNSUPPORTED.into());
        }
        let bytes = node.data();
        if bytes.len() < 2 || bytes.len() % 2 != 0 {
            return Err(Status::COMPROMISED_DATA.into());
        }
        let mut values = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes);
        while let Some(value) = values.next() {
            if value == 0 {
                if values.next().is_some() {
                    return Err(Status::COMPROMISED_DATA.into());
                }
                break;
            }
            units.push(value);
        }
        if bytes[bytes.len() - 2..] != [0, 0] {
            return Err(Status::COMPROMISED_DATA.into());
        }
    }
    let path = String::from_utf16(&units).map_err(|_| Status::COMPROMISED_DATA)?;
    if !path.starts_with('\\')
        || path.contains('/')
        || path
            .split('\\')
            .skip(1)
            .any(|p| p.is_empty() || p == "." || p == "..")
    {
        return Err(Status::COMPROMISED_DATA.into());
    }
    Ok((device, path))
}

fn open_file(device: Handle, path: &str) -> uefi::Result<RegularFile> {
    let path = CString16::try_from(path).map_err(|_| Status::INVALID_PARAMETER)?;
    let mut fs = boot::open_protocol_exclusive::<SimpleFileSystem>(device)?;
    let mut root = fs.open_volume()?;
    let file = root.open(&path, FileMode::Read, FileAttribute::empty())?;
    match file.into_type()? {
        FileType::Regular(file) => Ok(file),
        FileType::Dir(_) => Err(Status::UNSUPPORTED.into()),
    }
}

fn fill(file: &mut RegularFile, buf: &mut [u8]) -> uefi::Result<usize> {
    let mut len = 0;
    while len < buf.len() {
        let count = file.read(&mut buf[len..])?;
        if count == 0 {
            break;
        }
        len += count;
    }
    Ok(len)
}

/// Reject marked Yugen images, including copies with altered PE overlays.
pub(crate) fn contains_yugen_marker(file: &mut RegularFile) -> uefi::Result<bool> {
    file.set_position(0)?;
    let mut buffer = [0u8; 4096 + YUGEN_IMAGE_MARKER.len() - 1];
    let mut carry = 0;
    loop {
        let count = file.read(&mut buffer[carry..])?;
        let used = carry + count;
        if buffer[..used]
            .windows(YUGEN_IMAGE_MARKER.len())
            .any(|w| w == YUGEN_IMAGE_MARKER)
        {
            return Ok(true);
        }
        if count == 0 {
            return Ok(false);
        }
        carry = used.min(YUGEN_IMAGE_MARKER.len() - 1);
        buffer.copy_within(used - carry..used, 0);
    }
}

// Compare in bounded memory even when handles are aliases or the image was copied.
fn is_self_copy(
    own_device: Handle,
    own_path: &str,
    device: Handle,
    path: &str,
) -> uefi::Result<bool> {
    let mut own = open_file(own_device, own_path)?;
    let mut candidate = open_file(device, path)?;
    let mut a = [0u8; 4096];
    let mut b = [0u8; 4096];
    loop {
        let a_len = fill(&mut own, &mut a)?;
        let b_len = fill(&mut candidate, &mut b)?;
        if a_len != b_len || a[..a_len] != b[..b_len] {
            return Ok(false);
        }
        if a_len == 0 {
            return Ok(true);
        }
    }
}

/// Err means the image was not started; Ok contains the status returned by StartImage.
pub fn launch(entry: &BootEntry) -> uefi::Result<Status> {
    if !entry.valid
        || !matches!(
            entry.kind,
            EntryKind::Windows | EntryKind::Linux | EntryKind::Generic
        )
    {
        return Err(Status::INVALID_PARAMETER.into());
    }
    let device = entry.device.ok_or(Status::INVALID_PARAMETER)?;
    let path = entry.path.as_deref().ok_or(Status::INVALID_PARAMETER)?;
    if !safe_path(path) {
        return Err(Status::ACCESS_DENIED.into());
    }
    let (own_device, own_path) = own_identity()?;
    if (device == own_device && path.eq_ignore_ascii_case(&own_path))
        || is_self_copy(own_device, &own_path, device, path)?
    {
        return Err(Status::ACCESS_DENIED.into());
    }
    if contains_yugen_marker(&mut open_file(device, path)?)? {
        return Err(Status::ACCESS_DENIED.into());
    }
    let filename = CString16::try_from(path).map_err(|_| Status::INVALID_PARAMETER)?;
    let mut storage = Vec::new();
    {
        let volume_path = device.device_path()?;
        // Multiple instances cannot be extended by appending a single file node safely.
        if volume_path.instance_iter().count() != 1 {
            return Err(Status::UNSUPPORTED.into());
        }
        let mut builder = build::DevicePathBuilder::with_vec(&mut storage);
        for node in volume_path.node_iter() {
            builder = builder.push(&node).map_err(|_| Status::OUT_OF_RESOURCES)?;
        }
        builder
            .push(&build::media::FilePath {
                path_name: &filename,
            })
            .map_err(|_| Status::OUT_OF_RESOURCES)?
            .finalize()
            .map_err(|_| Status::OUT_OF_RESOURCES)?;
    }
    let full_path =
        <&DevicePath>::try_from(storage.as_slice()).map_err(|_| Status::COMPROMISED_DATA)?;
    let child = boot::load_image(
        boot::image_handle(),
        LoadImageSource::FromDevicePath {
            device_path: full_path,
            boot_policy: BootPolicy::ExactMatch,
        },
    )?;
    let status = boot::start_image(child).map_or_else(|err| err.status(), |_| Status::SUCCESS);
    // Applications are normally unloaded by firmware on return; a driver may remain.
    let _ = boot::unload_image(child);
    Ok(status)
}
