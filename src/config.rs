//! Read-only configuration from the filesystem that loaded this image.
//!
//! `\EFI\YUGEN\config.ini` is UTF-8, with one `key=value` per line and
//! optional `#` comment lines. Invalid files are discarded in their entirety.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use uefi::boot;
use uefi::cstr16;
use uefi::proto::media::file::{File, FileAttribute, FileMode};

const MAX_CONFIG_SIZE: usize = 16 * 1024;
const MAX_TARGETS: usize = 32;
const MAX_TARGET_PATH: usize = 255;
const MAX_TARGET_NAME: usize = 80;
const MAX_ENTRY_ID: usize = MAX_CONFIG_SIZE;

#[derive(Clone, Debug)]
pub struct ConfiguredTarget {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationQuality {
    Low,
    High,
}

pub struct Config {
    pub timeout_seconds: u32,
    pub countdown_enabled: bool,
    pub default_entry: Option<String>,
    pub animations: bool,
    pub animation_quality: AnimationQuality,
    pub fps_limit: u32,
    pub show_firmware_settings: bool,
    pub show_unknown_entries: bool,
    pub targets: Vec<ConfiguredTarget>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout_seconds: 10,
            countdown_enabled: false,
            default_entry: None,
            animations: true,
            animation_quality: AnimationQuality::High,
            fps_limit: 30,
            show_firmware_settings: true,
            show_unknown_entries: false,
            targets: Vec::new(),
        }
    }
}

/// A missing, unreadable, oversized, or malformed file uses safe defaults.
pub fn load() -> Config {
    read_config()
        .and_then(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn read_config() -> Option<Vec<u8>> {
    let mut fs = boot::get_image_file_system(boot::image_handle()).ok()?;
    let mut root = fs.open_volume().ok()?;
    let handle = root
        .open(
            cstr16!("\\EFI\\YUGEN\\config.ini"),
            FileMode::Read,
            FileAttribute::empty(),
        )
        .ok()?;
    let mut file = handle.into_regular_file()?;
    // The extra byte detects oversized input without trusting filesystem metadata.
    let mut bytes = vec![0; MAX_CONFIG_SIZE + 1];
    let mut used = 0;
    loop {
        let count = file.read(&mut bytes[used..]).ok()?;
        if count == 0 {
            break;
        }
        used += count;
        if used > MAX_CONFIG_SIZE {
            return None;
        }
    }
    bytes.truncate(used);
    Some(bytes)
}

fn parse(bytes: &[u8]) -> Option<Config> {
    if bytes.len() > MAX_CONFIG_SIZE {
        return None;
    }
    let text = core::str::from_utf8(bytes).ok()?;
    let mut config = Config::default();
    let mut seen = 0_u16;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=')?;
        let key = key.trim();
        let value = value.trim();
        let bit = match key {
            "timeout_seconds" => 1 << 0,
            "countdown_enabled" => 1 << 1,
            "default_entry" => 1 << 2,
            "animations" => 1 << 3,
            "animation_quality" => 1 << 4,
            "fps_limit" => 1 << 5,
            "show_firmware_settings" => 1 << 6,
            "show_unknown_entries" => 1 << 7,
            "target" => 0,
            _ => return None,
        };
        if bit != 0 && seen & bit != 0 {
            return None;
        }
        seen |= bit;
        match key {
            "timeout_seconds" => config.timeout_seconds = bounded_number(value, 1, 300)?,
            "countdown_enabled" => config.countdown_enabled = boolean(value)?,
            "default_entry" => {
                config.default_entry = if value == "auto" {
                    None
                } else if !value.is_empty()
                    && value.len() <= MAX_ENTRY_ID
                    && value.chars().all(|ch| !ch.is_control())
                {
                    Some(value.to_string())
                } else {
                    return None;
                };
            }
            "animations" => config.animations = boolean(value)?,
            "animation_quality" => {
                config.animation_quality = match value {
                    "low" => AnimationQuality::Low,
                    "high" => AnimationQuality::High,
                    _ => return None,
                };
            }
            "fps_limit" => config.fps_limit = bounded_number(value, 1, 144)?,
            "show_firmware_settings" => config.show_firmware_settings = boolean(value)?,
            "show_unknown_entries" => config.show_unknown_entries = boolean(value)?,
            "target" => {
                if config.targets.len() >= MAX_TARGETS {
                    return None;
                }
                let (name, path) = value.split_once('|')?;
                let name = name.trim();
                let path = path.trim();
                if name.is_empty()
                    || name.len() > MAX_TARGET_NAME
                    || !name
                        .bytes()
                        .all(|b| (b' '..=b'~').contains(&b) && b != b'|')
                    || !valid_target_path(path)
                    || config
                        .targets
                        .iter()
                        .any(|target| target.path.eq_ignore_ascii_case(path))
                {
                    return None;
                }
                config.targets.push(ConfiguredTarget {
                    name: name.to_string(),
                    path: path.to_string(),
                });
            }
            _ => return None,
        }
    }
    Some(config)
}

fn boolean(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn bounded_number(value: &str, min: u32, max: u32) -> Option<u32> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = value.parse::<u32>().ok()?;
    (min..=max).contains(&n).then_some(n)
}

fn valid_target_path(path: &str) -> bool {
    if path.len() > MAX_TARGET_PATH || !path.is_ascii() || !path.starts_with('\\') {
        return false;
    }
    let mut components = path[1..].split('\\');
    if !components
        .next()
        .is_some_and(|part| part.eq_ignore_ascii_case("EFI"))
    {
        return false;
    }
    let mut last = None;
    for part in components {
        // Restrict to unambiguous FAT names: no traversal, separators, short-name
        // aliases, control characters, or trailing dots/spaces.
        if part.is_empty()
            || part.ends_with('.')
            || part.ends_with(' ')
            || !part.bytes().all(|b| {
                (b' '..=b'~').contains(&b)
                    && !matches!(
                        b,
                        b'/' | b':' | b'*' | b'?' | b'"' | b'<' | b'>' | b'|' | b'~'
                    )
            })
        {
            return false;
        }
        last = Some(part);
    }
    let Some(filename) = last else { return false };
    if filename.len() < 5 || !filename[filename.len() - 4..].eq_ignore_ascii_case(".efi") {
        return false;
    }
    !path.eq_ignore_ascii_case("\\EFI\\BOOT\\BOOTX64.EFI")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_all_settings() {
        let defaults = parse(b"").unwrap();
        assert!(!defaults.countdown_enabled);
        assert_eq!(defaults.timeout_seconds, 10);
        assert!(defaults.default_entry.is_none());
        let config = parse(b"# config\r\ntimeout_seconds=300\r\ncountdown_enabled=true\ndefault_entry=abc:123\nanimations=false\nanimation_quality=low\nfps_limit=144\nshow_firmware_settings=false\nshow_unknown_entries=true\ntarget=Linux|\\EFI\\vendor\\shimx64.efi\n").unwrap();
        assert_eq!(config.timeout_seconds, 300);
        assert!(config.countdown_enabled);
        assert_eq!(config.default_entry.as_deref(), Some("abc:123"));
        assert!(!config.animations);
        assert_eq!(config.animation_quality, AnimationQuality::Low);
        assert_eq!(config.fps_limit, 144);
        assert!(!config.show_firmware_settings);
        assert!(config.show_unknown_entries);
        assert_eq!(config.targets[0].name, "Linux");
    }

    #[test]
    fn rejects_malformed_settings() {
        for text in [
            "timeout_seconds=0",
            "timeout_seconds=301",
            "timeout_seconds=+1",
            "fps_limit=0",
            "fps_limit=145",
            "countdown_enabled=yes",
            "animation_quality=medium",
            "unknown=1",
            "animations=true\nanimations=false",
            "default_entry=",
            "target=bad",
        ] {
            assert!(parse(text.as_bytes()).is_none(), "{text}");
        }
        assert!(parse(&[0xff]).is_none());
        assert!(parse(&vec![b' '; MAX_CONFIG_SIZE + 1]).is_none());
        assert!(
            parse(b"default_entry=auto")
                .unwrap()
                .default_entry
                .is_none()
        );
    }

    #[test]
    fn rejects_unsafe_target_paths() {
        for path in [
            "EFI\\vendor\\x.efi",
            "\\EFI\\BOOT\\BOOTX64.EFI",
            "\\efi\\boot\\bootx64.efi",
            "\\EFI\\..\\x.efi",
            "\\EFI\\vendor\\",
            "\\EFI\\vendor\\x.efi.",
            "\\EFI\\vendor\\x.efi ",
            "\\EFI\\ven~1\\x.efi",
            "\\EFI\\vendor/x.efi",
            "\\EFI\\vendor\\x.txt",
            "\\EFI\\\\x.efi",
        ] {
            assert!(!valid_target_path(path), "{path}");
        }
        assert!(valid_target_path("\\EFI\\vendor\\shimx64.efi"));
        assert!(parse(b"target=A|\\EFI\\vendor\\x.efi\ntarget=B|\\efi\\VENDOR\\X.EFI").is_none());
    }

    #[test]
    fn enforces_target_count_and_numeric_boundaries() {
        assert!(parse(b"timeout_seconds=1\nfps_limit=1").is_some());
        assert!(parse(b"timeout_seconds=4294967296").is_none());
        let mut text = String::new();
        for index in 0..MAX_TARGETS {
            text.push_str(&alloc::format!("target=OS|\\EFI\\vendor\\os{index}.efi\n"));
        }
        assert_eq!(parse(text.as_bytes()).unwrap().targets.len(), MAX_TARGETS);
        text.push_str("target=OS|\\EFI\\vendor\\extra.efi\n");
        assert!(parse(text.as_bytes()).is_none());
    }
}
