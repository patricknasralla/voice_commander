use std::{thread, time::Duration};

use anyhow::{Result, bail};
use evdev::{AttributeSet, EventType, InputEvent, KeyCode, uinput::VirtualDevice};

/// Virtual US-layout keyboard on /dev/uinput.
pub struct Typer(VirtualDevice);

impl Typer {
    pub fn new() -> Result<Self> {
        let mut keys = AttributeSet::<KeyCode>::new();
        for c in (32u8..127).map(char::from) {
            keys.insert(key_for(c).unwrap().0);
        }
        keys.insert(KeyCode::KEY_LEFTSHIFT);
        let dev = VirtualDevice::builder()?.name("voice_command spike").with_keys(&keys)?.build()?;
        // Compositor needs a moment to pick up the new device before the first key lands.
        thread::sleep(Duration::from_millis(300));
        Ok(Self(dev))
    }

    pub fn type_text(&mut self, text: &str) -> Result<()> {
        for c in text.chars() {
            let Some((key, shift)) = key_for(c) else { bail!("not typeable: {c:?}") };
            if shift {
                self.key(KeyCode::KEY_LEFTSHIFT, 1)?;
            }
            self.key(key, 1)?;
            self.key(key, 0)?;
            if shift {
                self.key(KeyCode::KEY_LEFTSHIFT, 0)?;
            }
        }
        Ok(())
    }

    fn key(&mut self, key: KeyCode, value: i32) -> Result<()> {
        self.0.emit(&[InputEvent::new(EventType::KEY.0, key.0, value)])?;
        thread::sleep(Duration::from_millis(2));
        Ok(())
    }
}

fn key_for(c: char) -> Option<(KeyCode, bool)> {
    use KeyCode as K;
    const LETTERS: [KeyCode; 26] = [
        K::KEY_A, K::KEY_B, K::KEY_C, K::KEY_D, K::KEY_E, K::KEY_F, K::KEY_G, K::KEY_H, K::KEY_I,
        K::KEY_J, K::KEY_K, K::KEY_L, K::KEY_M, K::KEY_N, K::KEY_O, K::KEY_P, K::KEY_Q, K::KEY_R,
        K::KEY_S, K::KEY_T, K::KEY_U, K::KEY_V, K::KEY_W, K::KEY_X, K::KEY_Y, K::KEY_Z,
    ];
    const DIGITS: [KeyCode; 10] = [
        K::KEY_0, K::KEY_1, K::KEY_2, K::KEY_3, K::KEY_4, K::KEY_5, K::KEY_6, K::KEY_7, K::KEY_8, K::KEY_9,
    ];
    Some(match c {
        'a'..='z' => (LETTERS[c as usize - 'a' as usize], false),
        'A'..='Z' => (LETTERS[c as usize - 'A' as usize], true),
        '0'..='9' => (DIGITS[c as usize - '0' as usize], false),
        ' ' => (K::KEY_SPACE, false),
        '!' => (K::KEY_1, true),
        '@' => (K::KEY_2, true),
        '#' => (K::KEY_3, true),
        '$' => (K::KEY_4, true),
        '%' => (K::KEY_5, true),
        '^' => (K::KEY_6, true),
        '&' => (K::KEY_7, true),
        '*' => (K::KEY_8, true),
        '(' => (K::KEY_9, true),
        ')' => (K::KEY_0, true),
        '-' => (K::KEY_MINUS, false),
        '_' => (K::KEY_MINUS, true),
        '=' => (K::KEY_EQUAL, false),
        '+' => (K::KEY_EQUAL, true),
        '[' => (K::KEY_LEFTBRACE, false),
        '{' => (K::KEY_LEFTBRACE, true),
        ']' => (K::KEY_RIGHTBRACE, false),
        '}' => (K::KEY_RIGHTBRACE, true),
        '\\' => (K::KEY_BACKSLASH, false),
        '|' => (K::KEY_BACKSLASH, true),
        ';' => (K::KEY_SEMICOLON, false),
        ':' => (K::KEY_SEMICOLON, true),
        '\'' => (K::KEY_APOSTROPHE, false),
        '"' => (K::KEY_APOSTROPHE, true),
        '`' => (K::KEY_GRAVE, false),
        '~' => (K::KEY_GRAVE, true),
        ',' => (K::KEY_COMMA, false),
        '<' => (K::KEY_COMMA, true),
        '.' => (K::KEY_DOT, false),
        '>' => (K::KEY_DOT, true),
        '/' => (K::KEY_SLASH, false),
        '?' => (K::KEY_SLASH, true),
        _ => return None,
    })
}
