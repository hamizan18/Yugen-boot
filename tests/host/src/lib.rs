//! Host-only harness for the platform-independent parser and path tests.
extern crate alloc;

#[path = "../../../src/boot.rs"]
pub mod boot;
#[path = "../../../src/config.rs"]
pub mod config;
#[path = "../../../src/discovery.rs"]
pub mod discovery;
#[path = "../../../src/firmware.rs"]
pub mod firmware;
