#![no_main]
#![no_std]

use core::time::Duration;
use log::info;
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    info!("================================");
    info!("         YUGEN BOOT v0.1");
    info!("================================");

    info!("Initializing UEFI environment...");

    boot::stall(Duration::from_secs(1));

    info!("[OK] UEFI initialized");
    info!("[OK] Rust application running");
    info!("[OK] Firmware communication");

    boot::stall(Duration::from_secs(1));

    info!("--------------------------------");
    info!("PROJECT FOUNDATION: SUCCESS");
    info!("--------------------------------");

    info!("Yugen Boot is ready");
    info!("Returning to firmware in 30 seconds.");

    boot::stall(Duration::from_secs(30));

    Status::SUCCESS
}
