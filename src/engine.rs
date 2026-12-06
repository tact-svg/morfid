use crate::config::{PositionMode, RepeatMode};
use crate::input::{VirtualMouse, ABS_MAX};
use crate::shared::Shared;
use std::io;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub fn spawn(shared: Arc<Shared>) {
    thread::Builder::new()
        .name("engine".into())
        .spawn(move || run(shared))
        .expect("failed to spawn click engine");
}

fn open_mouse(shared: &Shared) -> Option<VirtualMouse> {
    match VirtualMouse::new() {
        Ok(m) => {
            shared.clear_notice();
            Some(m)
        }
        Err(e) => {
            shared.set_notice(format!(
                "Cannot create virtual mouse via /dev/uinput: {e}. \
                 Install the udev rule and join the 'input' group (see README)."
            ));
            None
        }
    }
}

fn run(shared: Arc<Shared>) {
    let mut mouse = open_mouse(&shared);

    while !shared.quit.load(Ordering::SeqCst) {
        if !shared.running.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(5));
            continue;
        }

        if mouse.is_none() {
            mouse = open_mouse(&shared);
        }
        let Some(m) = mouse.as_mut() else {
            shared.stop();
            continue;
        };

        if let Err(e) = click_cycle(&shared, m) {
            shared.set_notice(format!("Input error: {e}"));
            shared.stop();
            mouse = None; // recreate the device on next start
        }
    }
}

/// Sleep for `d`, returning early if the clicker is stopped.
fn sleep_interruptible(shared: &Shared, d: Duration) {
    let end = Instant::now() + d;
    loop {
        if !shared.running.load(Ordering::SeqCst) {
            return;
        }
        let now = Instant::now();
        if now >= end {
            return;
        }
        thread::sleep((end - now).min(Duration::from_millis(10)));
    }
}

fn scale(pixel: i32, size: u32) -> i32 {
    let max = (size.max(2) - 1) as i64;
    ((pixel as i64 * ABS_MAX as i64) / max).clamp(0, ABS_MAX as i64) as i32
}

fn click_cycle(shared: &Shared, mouse: &mut VirtualMouse) -> io::Result<()> {
    let cfg = shared.config.lock().unwrap().clone();
    let started = Instant::now();

    // Interval with optional random variation.
    let base = cfg.interval_ms() as i64;
    let off = cfg.random_offset_ms as i64;
    let interval_ms: u64 = if off > 0 {
        (base + fastrand::i64(-off..=off)).max(1) as u64
    } else {
        base as u64
    };

    // Optional move to a fixed position (with optional pixel jitter).
    if cfg.position_mode == PositionMode::Fixed {
        let j = cfg.position_jitter_px as i32;
        let (jx, jy) = if j > 0 {
            (fastrand::i32(-j..=j), fastrand::i32(-j..=j))
        } else {
            (0, 0)
        };
        let px = (cfg.x + jx).clamp(0, cfg.screen_w.max(1) as i32 - 1);
        let py = (cfg.y + jy).clamp(0, cfg.screen_h.max(1) as i32 - 1);
        mouse.move_abs(scale(px, cfg.screen_w), scale(py, cfg.screen_h))?;
        thread::sleep(Duration::from_millis(2));
    }

    // Press / release. Duty cycle = how long the button stays down.
    let n = cfg.click_type.count();
    let hold_ms: u64 = if n == 1 {
        (interval_ms * cfg.duty_cycle.clamp(1, 95) as u64 / 100)
            .clamp(1, 5000)
            .min(interval_ms)
    } else {
        10
    };

    for i in 0..n {
        mouse.button(cfg.button, true)?;
        sleep_interruptible(shared, Duration::from_millis(hold_ms));
        mouse.button(cfg.button, false)?; // always release, even if stopped mid-hold

        if i + 1 < n {
            if !shared.running.load(Ordering::SeqCst) {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    let done = shared.clicks.fetch_add(1, Ordering::SeqCst) + 1;
    if cfg.repeat_mode == RepeatMode::Count && done >= cfg.repeat_count as u64 {
        shared.stop();
        return Ok(());
    }

    // Wait out the remainder of the interval.
    let target = Duration::from_millis(interval_ms);
    let elapsed = started.elapsed();
    if target > elapsed {
        sleep_interruptible(shared, target - elapsed);
    }
    Ok(())
}
