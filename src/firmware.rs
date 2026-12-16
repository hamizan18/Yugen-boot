use uefi::runtime::{self, ResetType, VariableAttributes, VariableVendor};
use uefi::{Status, cstr16};

const BOOT_TO_FW_UI: u64 = 1;

fn read_indications(name: &uefi::CStr16) -> uefi::Result<u64> {
    let mut buffer = [0u8; 8];
    let (value, _) = runtime::get_variable(name, &VariableVendor::GLOBAL_VARIABLE, &mut buffer)
        .map_err(|error| error.to_err_without_payload())?;
    let bytes: [u8; 8] = value.try_into().map_err(|_| Status::COMPROMISED_DATA)?;
    Ok(u64::from_le_bytes(bytes))
}

fn supports_firmware_ui(indications: uefi::Result<u64>) -> bool {
    indications.is_ok_and(|value| value & BOOT_TO_FW_UI != 0)
}

pub fn firmware_supported() -> bool {
    supports_firmware_ui(read_indications(cstr16!("OsIndicationsSupported")))
}

/// Called only for an explicitly selected firmware-settings action.
pub fn request_firmware_ui() -> uefi::Result<()> {
    if !firmware_supported() {
        return Err(Status::UNSUPPORTED.into());
    }
    let name = cstr16!("OsIndications");
    let current = match read_indications(name) {
        Ok(value) => value,
        Err(error) if error.status() == Status::NOT_FOUND => 0,
        Err(error) => return Err(error),
    };
    let attributes = VariableAttributes::NON_VOLATILE
        | VariableAttributes::BOOTSERVICE_ACCESS
        | VariableAttributes::RUNTIME_ACCESS;
    runtime::set_variable(
        name,
        &VariableVendor::GLOBAL_VARIABLE,
        attributes,
        &(current | BOOT_TO_FW_UI).to_le_bytes(),
    )?;
    runtime::reset(ResetType::COLD, Status::SUCCESS, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firmware_ui_requires_the_supported_bit() {
        assert!(supports_firmware_ui(Ok(BOOT_TO_FW_UI)));
        assert!(supports_firmware_ui(Ok(BOOT_TO_FW_UI | 2)));
        assert!(!supports_firmware_ui(Ok(0)));
        assert!(!supports_firmware_ui(Ok(2)));
    }

    #[test]
    fn unreadable_firmware_indications_disable_the_action() {
        assert!(!supports_firmware_ui(Err(Status::NOT_FOUND.into())));
        assert!(!supports_firmware_ui(Err(Status::DEVICE_ERROR.into())));
        assert!(!supports_firmware_ui(Err(Status::COMPROMISED_DATA.into())));
    }
}
