//! Input layer shared by X11 and Wayland.
//!
//! * Clicks are synthesised through a virtual device on `/dev/uinput`.
//! * Global hotkeys are read directly from `/dev/input/event*` keyboards.
//!
//! Both work below the display server, so no X11/Wayland specific API is needed.

use crate::config::{HotkeyMode, MouseButton};
use crate::shared::Shared;
use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{
    AbsInfo, AbsoluteAxisType, AttributeSet, EventType, InputEvent, Key, RelativeAxisType,
    UinputAbsSetup,
};
use std::io;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Range of the virtual absolute pointer axes.
pub const ABS_MAX: i32 = 65535;

pub struct VirtualMouse {
    dev: VirtualDevice,
}

impl VirtualMouse {
    pub fn new() -> io::Result<Self> {
        let mut keys = AttributeSet::<Key>::new();
        keys.insert(Key::BTN_LEFT);
        keys.insert(Key::BTN_RIGHT);
        keys.insert(Key::BTN_MIDDLE);

        let mut rel = AttributeSet::<RelativeAxisType>::new();
        rel.insert(RelativeAxisType::REL_X);
        rel.insert(RelativeAxisType::REL_Y);
        rel.insert(RelativeAxisType::REL_WHEEL);

        let abs_x = UinputAbsSetup::new(AbsoluteAxisType::ABS_X, AbsInfo::new(0, 0, ABS_MAX, 0, 0, 0));
        let abs_y = UinputAbsSetup::new(AbsoluteAxisType::ABS_Y, AbsInfo::new(0, 0, ABS_MAX, 0, 0, 0));

        let dev = VirtualDeviceBuilder::new()?
            .name("Apex Clicker Ultimate Virtual Mouse")
            .with_keys(&keys)?
            .with_relative_axes(&rel)?
            .with_absolute_axis(&abs_x)?
            .with_absolute_axis(&abs_y)?
            .build()?;

        // Give the compositor / X server time to notice the new device.
        thread::sleep(Duration::from_millis(500));
        Ok(Self { dev })
    }

    /// Move the pointer to an absolute position (0..=ABS_MAX on both axes).
    pub fn move_abs(&mut self, x: i32, y: i32) -> io::Result<()> {
        self.dev.emit(&[
            InputEvent::new(EventType::ABSOLUTE, AbsoluteAxisType::ABS_X.0, x),
            InputEvent::new(EventType::ABSOLUTE, AbsoluteAxisType::ABS_Y.0, y),
        ])
    }

    pub fn button(&mut self, button: MouseButton, down: bool) -> io::Result<()> {
        let key = match button {
            MouseButton::Left => Key::BTN_LEFT,
            MouseButton::Right => Key::BTN_RIGHT,
            MouseButton::Middle => Key::BTN_MIDDLE,
        };
        self.dev
            .emit(&[InputEvent::new(EventType::KEY, key.code(), down as i32)])
    }
}

/// Spawn one listener thread per physical keyboard-like device.
pub fn spawn_hotkey_listeners(shared: Arc<Shared>) {
    for (_path, dev) in evdev::enumerate() {
        let is_keyboard = dev
            .supported_keys()
            .map_or(false, |k| k.contains(Key::KEY_A) && k.contains(Key::KEY_ENTER));
        if !is_keyboard {
            continue;
        }

        shared.keyboards.fetch_add(1, Ordering::SeqCst);
        let sh = shared.clone();
        let _ = thread::Builder::new()
            .name("hotkey".into())
            .spawn(move || {
                let mut dev = dev;
                'outer: loop {
                    if sh.quit.load(Ordering::SeqCst) {
                        break;
                    }
                    match dev.fetch_events() {
                        Ok(events) => {
                            for ev in events {
                                if ev.event_type() == EventType::KEY {
                                    handle_key(&sh, ev.code(), ev.value());
                                }
                            }
                        }
                        Err(_) => break 'outer, // device unplugged or error
                    }
                }
                sh.keyboards.fetch_sub(1, Ordering::SeqCst);
            });
    }
}

fn handle_key(shared: &Shared, code: u16, value: i32) {
    // value: 0 = release, 1 = press, 2 = autorepeat
    if value == 2 {
        return;
    }

    // Rebinding mode: the next key press becomes the hotkey.
    if shared.binding.load(Ordering::SeqCst) {
        if value == 1 {
            shared.config.lock().unwrap().hotkey = code;
            shared.binding.store(false, Ordering::SeqCst);
        }
        return;
    }

    let (hotkey, mode) = {
        let c = shared.config.lock().unwrap();
        (c.hotkey, c.hotkey_mode)
    };
    if code != hotkey {
        return;
    }

    match mode {
        HotkeyMode::Toggle => {
            if value == 1 {
                if shared.running.load(Ordering::SeqCst) {
                    shared.stop();
                } else {
                    shared.start();
                }
            }
        }
        HotkeyMode::Hold => {
            if value == 1 {
                shared.start();
            } else {
                shared.stop();
            }
        }
    }
}
