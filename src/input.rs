use uefi::proto::console::text::{Key, ScanCode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Confirm,
    Exit,
}

pub fn poll() -> uefi::Result<Option<Action>> {
    let key = uefi::system::with_stdin(|stdin| stdin.read_key())?;

    let action = match key {
        Some(Key::Special(ScanCode::UP)) => Some(Action::Up),

        Some(Key::Special(ScanCode::DOWN)) => Some(Action::Down),

        Some(Key::Special(ScanCode::ESCAPE)) => Some(Action::Exit),

        Some(Key::Printable(character)) if character == uefi::char16!('\r') => {
            Some(Action::Confirm)
        }

        _ => None,
    };

    Ok(action)
}
