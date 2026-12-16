#![no_std]
#![no_main]

use core::arch::asm;
use core::ffi::c_void;
use core::panic::PanicInfo;
use core::ptr;

type Handle = *mut c_void;
type Status = usize;
const ERROR: Status = 1usize << (usize::BITS - 1);
#[cfg(fixture_b)]
const LOAD_ERROR: Status = ERROR | 1;
const NOT_FOUND: Status = ERROR | 14;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}
const LOADED_IMAGE: Guid = Guid {
    data1: 0x5b1b31a1,
    data2: 0x9562,
    data3: 0x11d2,
    data4: [0x8e, 0x3f, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};
const SIMPLE_FS: Guid = Guid {
    data1: 0x964e5b22,
    data2: 0x6459,
    data3: 0x11d2,
    data4: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

#[repr(C)]
struct SystemTable {
    header: [u8; 24],
    firmware_vendor: *const u16,
    firmware_revision: u32,
    console_in_handle: Handle,
    con_in: *mut c_void,
    console_out_handle: Handle,
    con_out: *mut TextOutput,
    standard_error_handle: Handle,
    std_err: *mut TextOutput,
    runtime_services: *mut c_void,
    boot_services: *mut BootServices,
}
#[repr(C)]
struct TextOutput {
    reset: usize,
    output_string: unsafe extern "efiapi" fn(*mut TextOutput, *const u16) -> Status,
}
#[repr(C)]
struct BootServices {
    header: [u8; 24],
    before_handle_protocol: [usize; 16],
    handle_protocol: unsafe extern "efiapi" fn(Handle, *const Guid, *mut *mut c_void) -> Status,
}
#[repr(C)]
struct LoadedImage {
    revision: u32,
    parent_handle: Handle,
    system_table: *mut SystemTable,
    device_handle: Handle,
}
#[repr(C)]
struct SimpleFs {
    revision: u64,
    open_volume: unsafe extern "efiapi" fn(*mut SimpleFs, *mut *mut File) -> Status,
}
#[repr(C)]
struct File {
    revision: u64,
    open: unsafe extern "efiapi" fn(*mut File, *mut *mut File, *const u16, u64, u64) -> Status,
    close: unsafe extern "efiapi" fn(*mut File) -> Status,
}

// The debug port is attached to a QEMU log by test-boot.ps1. Console output
// also makes a manually launched fixture identifiable without that log.
unsafe fn report(table: *mut SystemTable, message: &[u8]) {
    // SAFETY: the caller supplies the live UEFI system table; port 0xe9 is
    // the QEMU-only debug console used by this isolated test fixture.
    unsafe {
        let mut wide = [0u16; 128];
        for (i, &byte) in message.iter().take(wide.len() - 1).enumerate() {
            wide[i] = byte as u16;
            asm!("out dx, al", in("dx") 0xe9u16, in("al") byte, options(nomem, nostack, preserves_flags));
        }
        if !table.is_null() && !(*table).con_out.is_null() {
            let console = (*table).con_out;
            ((*console).output_string)(console, wide.as_ptr());
        }
    }
}

unsafe fn has_expected_volume(image: Handle, table: *mut SystemTable) -> bool {
    // SAFETY: the caller supplies firmware-owned handles and table for the
    // duration of this entry point; returned protocol pointers are checked.
    unsafe {
        if table.is_null() || (*table).boot_services.is_null() {
            return false;
        }
        let bs = &*(*table).boot_services;
        let mut loaded = ptr::null_mut();
        if (bs.handle_protocol)(image, &LOADED_IMAGE, &mut loaded) != 0 || loaded.is_null() {
            return false;
        }
        let device = (*(loaded as *const LoadedImage)).device_handle;
        if device.is_null() {
            return false;
        }
        let mut fs = ptr::null_mut();
        if (bs.handle_protocol)(device, &SIMPLE_FS, &mut fs) != 0 || fs.is_null() {
            return false;
        }
        let fs = fs as *mut SimpleFs;
        let mut root = ptr::null_mut();
        if ((*fs).open_volume)(fs, &mut root) != 0 || root.is_null() {
            return false;
        }
        #[cfg(not(fixture_b))]
        let marker = [
            b'\\' as u16,
            b'Y' as u16,
            b'U' as u16,
            b'G' as u16,
            b'E' as u16,
            b'N' as u16,
            b'-' as u16,
            b'A' as u16,
            b'.' as u16,
            b'T' as u16,
            b'X' as u16,
            b'T' as u16,
            0,
        ];
        #[cfg(fixture_b)]
        let marker = [
            b'\\' as u16,
            b'Y' as u16,
            b'U' as u16,
            b'G' as u16,
            b'E' as u16,
            b'N' as u16,
            b'-' as u16,
            b'B' as u16,
            b'.' as u16,
            b'T' as u16,
            b'X' as u16,
            b'T' as u16,
            0,
        ];
        let mut file = ptr::null_mut();
        let status = ((*root).open)(root, &mut file, marker.as_ptr(), 1, 0);
        if !file.is_null() {
            ((*file).close)(file);
        }
        ((*root).close)(root);
        status == 0 && !file.is_null()
    }
}

#[unsafe(no_mangle)]
unsafe extern "efiapi" fn efi_main(image: Handle, table: *mut SystemTable) -> Status {
    // SAFETY: UEFI invokes this entry point with its live system table and
    // image handle. All opened file handles are closed before returning.
    unsafe {
        #[cfg(not(fixture_b))]
        report(table, b"YUGEN FIXTURE A START\r\n");
        #[cfg(fixture_b)]
        report(table, b"YUGEN FIXTURE B START\r\n");
        if !has_expected_volume(image, table) {
            report(table, b"YUGEN FIXTURE DEVICE MISMATCH\r\n");
            return NOT_FOUND;
        }
        #[cfg(not(fixture_b))]
        {
            report(table, b"YUGEN FIXTURE A DEVICE OK RETURN SUCCESS\r\n");
            0
        }
        #[cfg(fixture_b)]
        {
            report(table, b"YUGEN FIXTURE B DEVICE OK RETURN LOAD_ERROR\r\n");
            LOAD_ERROR
        }
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
