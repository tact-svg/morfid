use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ClickType {
    Single,
    Double,
    Triple,
}

impl ClickType {
    pub fn count(self) -> u32 {
        match self {
            ClickType::Single => 1,
            ClickType::Double => 2,
            ClickType::Triple => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ClickType::Single => "Single",
            ClickType::Double => "Double",
            ClickType::Triple => "Triple",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum RepeatMode {
    UntilStopped,
    Count,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PositionMode {
    /// Click wherever the cursor currently is.
    Current,
    /// Move to fixed screen coordinates before every click.
    Fixed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum HotkeyMode {
    /// Press once to start, press again to stop.
    Toggle,
    /// Clicks only while the hotkey is held down.
    Hold,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    // Click interval
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
    pub millis: u32,
    /// Random +/- variation applied to the interval, in milliseconds.
    pub random_offset_ms: u32,

    // Click options
    pub button: MouseButton,
    pub click_type: ClickType,
    /// Time the button is held down, as a percentage of the interval.
    pub duty_cycle: u32,

    // Repeat
    pub repeat_mode: RepeatMode,
    pub repeat_count: u32,

    // Cursor position
    pub position_mode: PositionMode,
    pub x: i32,
    pub y: i32,
    /// Total desktop size, needed to map pixels to the virtual absolute pointer.
    pub screen_w: u32,
    pub screen_h: u32,
    /// Random +/- pixel jitter applied to the fixed position.
    pub position_jitter_px: u32,

    // Hotkey (Linux evdev key code, default 64 = F6)
    pub hotkey: u16,
    pub hotkey_mode: HotkeyMode,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hours: 0,
            minutes: 0,
            seconds: 0,
            millis: 100,
            random_offset_ms: 0,
            button: MouseButton::Left,
            click_type: ClickType::Single,
            duty_cycle: 45,
            repeat_mode: RepeatMode::UntilStopped,
            repeat_count: 100,
            position_mode: PositionMode::Current,
            x: 0,
            y: 0,
            screen_w: 1920,
            screen_h: 1080,
            position_jitter_px: 0,
            hotkey: evdev::Key::KEY_F6.code(),
            hotkey_mode: HotkeyMode::Toggle,
        }
    }
}

impl Config {
    /// Total base interval in milliseconds (never below 1).
    pub fn interval_ms(&self) -> u64 {
        let total = (self.hours as u64 * 3600 + self.minutes as u64 * 60 + self.seconds as u64)
            * 1000
            + self.millis as u64;
        total.max(1)
    }
}

fn path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("apex-clicker-ultimate").join("config.json"))
}

pub fn load() -> Config {
    path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(cfg: &Config) {
    if let Some(p) = path() {
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(cfg) {
            let _ = fs::write(p, s);
        }
    }
}
