use crate::config::{self, ClickType, Config, HotkeyMode, MouseButton, PositionMode, RepeatMode};
use crate::shared::Shared;
use eframe::egui::{self, Color32, RichText};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub struct ApexApp {
    shared: Arc<Shared>,
    last_seen: Config,
    last_saved: Config,
    changed_at: Instant,
}

impl ApexApp {
    pub fn new(shared: Arc<Shared>) -> Self {
        let cfg = shared.config.lock().unwrap().clone();
        Self {
            shared,
            last_seen: cfg.clone(),
            last_saved: cfg,
            changed_at: Instant::now(),
        }
    }
}

impl eframe::App for ApexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(100));

        let shared = self.shared.clone();
        let mut cfg = shared.config.lock().unwrap().clone();
        let before = cfg.clone();
        let running = shared.running.load(Ordering::SeqCst);
        let binding = shared.binding.load(Ordering::SeqCst);
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into());

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Apex Clicker Ultimate");
                ui.label(
                    RichText::new(format!("Session: {session}  |  backend: uinput + evdev"))
                        .small()
                        .weak(),
                );
                ui.add_space(8.0);

                // ---- Click interval ----
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Click interval").strong());
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut cfg.hours).range(0..=999).suffix(" h"));
                        ui.add(egui::DragValue::new(&mut cfg.minutes).range(0..=999).suffix(" m"));
                        ui.add(egui::DragValue::new(&mut cfg.seconds).range(0..=999).suffix(" s"));
                        ui.add(egui::DragValue::new(&mut cfg.millis).range(0..=999_999).suffix(" ms"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Random offset \u{00b1}");
                        ui.add(
                            egui::DragValue::new(&mut cfg.random_offset_ms)
                                .range(0..=60_000)
                                .suffix(" ms"),
                        );
                    });
                });

                // ---- Click options ----
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Click options").strong());
                    ui.horizontal(|ui| {
                        ui.label("Mouse button:");
                        ui.radio_value(&mut cfg.button, MouseButton::Left, "Left");
                        ui.radio_value(&mut cfg.button, MouseButton::Middle, "Middle");
                        ui.radio_value(&mut cfg.button, MouseButton::Right, "Right");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Click type:");
                        egui::ComboBox::from_id_salt("click_type")
                            .selected_text(cfg.click_type.label())
                            .show_ui(ui, |ui| {
                                for t in [ClickType::Single, ClickType::Double, ClickType::Triple] {
                                    ui.selectable_value(&mut cfg.click_type, t, t.label());
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Duty cycle:");
                        ui.add(egui::Slider::new(&mut cfg.duty_cycle, 1..=95).suffix(" %"));
                    });
                });

                // ---- Repeat ----
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Click repeat").strong());
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut cfg.repeat_mode, RepeatMode::Count, "Repeat");
                        ui.add_enabled(
                            cfg.repeat_mode == RepeatMode::Count,
                            egui::DragValue::new(&mut cfg.repeat_count).range(1..=100_000_000),
                        );
                        ui.label("times");
                    });
                    ui.radio_value(&mut cfg.repeat_mode, RepeatMode::UntilStopped, "Repeat until stopped");
                });

                // ---- Cursor position ----
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Cursor position").strong());
                    ui.radio_value(&mut cfg.position_mode, PositionMode::Current, "Current location");
                    ui.radio_value(&mut cfg.position_mode, PositionMode::Fixed, "Fixed location");
                    ui.add_enabled_ui(cfg.position_mode == PositionMode::Fixed, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("X");
                            ui.add(egui::DragValue::new(&mut cfg.x).range(0..=32767));
                            ui.label("Y");
                            ui.add(egui::DragValue::new(&mut cfg.y).range(0..=32767));
                            ui.label("Jitter \u{00b1}");
                            ui.add(egui::DragValue::new(&mut cfg.position_jitter_px).range(0..=500).suffix(" px"));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Desktop size");
                            ui.add(egui::DragValue::new(&mut cfg.screen_w).range(2..=32768));
                            ui.label("\u{00d7}");
                            ui.add(egui::DragValue::new(&mut cfg.screen_h).range(2..=32768));
                        });
                        if ui.button("Capture cursor in 3 s (X11 only, needs xdotool)").clicked() {
                            let sh = shared.clone();
                            thread::spawn(move || {
                                thread::sleep(Duration::from_secs(3));
                                match x11_cursor() {
                                    Some((x, y, w, h)) => {
                                        let mut c = sh.config.lock().unwrap();
                                        c.x = x;
                                        c.y = y;
                                        c.screen_w = w;
                                        c.screen_h = h;
                                        drop(c);
                                        sh.clear_notice();
                                    }
                                    None => sh.set_notice(
                                        "Cursor capture needs an X11 session with xdotool installed. \
                                         On Wayland, enter X/Y and desktop size manually.",
                                    ),
                                }
                            });
                        }
                    });
                });

                // ---- Hotkey ----
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Hotkey").strong());
                    ui.horizontal(|ui| {
                        let name = format!("{:?}", evdev::Key::new(cfg.hotkey));
                        if binding {
                            ui.label(RichText::new("Press any key...").color(Color32::YELLOW));
                        } else {
                            ui.label(name);
                            if ui.button("Change").clicked() {
                                shared.binding.store(true, Ordering::SeqCst);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut cfg.hotkey_mode, HotkeyMode::Toggle, "Toggle");
                        ui.radio_value(&mut cfg.hotkey_mode, HotkeyMode::Hold, "Hold to click");
                    });
                    if shared.keyboards.load(Ordering::SeqCst) == 0 {
                        ui.colored_label(
                            Color32::from_rgb(255, 170, 60),
                            "No readable keyboard devices: global hotkey disabled. \
                             Add yourself to the 'input' group (see README).",
                        );
                    }
                });

                ui.add_space(8.0);

                // ---- Start / Stop ----
                ui.horizontal(|ui| {
                    let label = if running { "Stop" } else { "Start" };
                    if ui.add_sized([140.0, 36.0], egui::Button::new(label)).clicked() {
                        if running {
                            shared.stop();
                        } else {
                            shared.start();
                        }
                    }
                    let state = if running { "Running" } else { "Idle" };
                    ui.label(format!(
                        "{state}  |  clicks this run: {}",
                        shared.clicks.load(Ordering::SeqCst)
                    ));
                });

                if let Some(n) = shared.notice.lock().unwrap().clone() {
                    ui.add_space(6.0);
                    ui.colored_label(Color32::from_rgb(255, 170, 60), n);
                }
            });
        });

        // Push GUI edits back to the shared config.
        if cfg != before {
            *shared.config.lock().unwrap() = cfg.clone();
        }

        // Debounced save (also catches hotkey / capture changes made by other threads).
        let current = shared.config.lock().unwrap().clone();
        if current != self.last_seen {
            self.last_seen = current;
            self.changed_at = Instant::now();
        }
        if self.last_saved != self.last_seen && self.changed_at.elapsed() > Duration::from_millis(500) {
            config::save(&self.last_seen);
            self.last_saved = self.last_seen.clone();
        }
    }
}

/// Query cursor position and desktop size through xdotool (X11 sessions only).
fn x11_cursor() -> Option<(i32, i32, u32, u32)> {
    if std::env::var("XDG_SESSION_TYPE").ok().as_deref() != Some("x11") {
        return None;
    }

    let out = Command::new("xdotool")
        .args(["getmouselocation", "--shell"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut x: Option<i32> = None;
    let mut y: Option<i32> = None;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("X=") {
            x = v.trim().parse().ok();
        } else if let Some(v) = line.strip_prefix("Y=") {
            y = v.trim().parse().ok();
        }
    }

    let geo = Command::new("xdotool").arg("getdisplaygeometry").output().ok()?;
    let g = String::from_utf8_lossy(&geo.stdout);
    let mut it = g.split_whitespace();
    let w: u32 = it.next()?.parse().ok()?;
    let h: u32 = it.next()?.parse().ok()?;

    Some((x?, y?, w, h))
}
