# Morfid Clicker Ultimate

An OP Auto Clicker-style auto clicker for Linux, written in Rust, with a GUI.
Works on **X11 and Wayland** because it operates below the display server:

- Clicks are sent through a virtual mouse on `/dev/uinput`.
- The global hotkey is read from `/dev/input/event*` keyboards via evdev.

## Features

| OP Auto Clicker feature | Morfid  Clicker Ultimate |
|---|---|
| Click interval (h / m / s / ms) | yes |
| Random interval offset | yes (± ms) |
| Mouse button: left / middle / right | yes |
| Click type: single / double | yes, plus triple |
| Duty cycle (button hold time) | yes (1–95 % of interval) |
| Repeat N times / until stopped | yes |
| Current cursor location / fixed location | yes (+ optional ± pixel jitter) |
| Configurable start/stop hotkey | yes (press-to-bind, toggle or hold mode) |
| Settings remembered | yes (`~/.config/apex-clicker-ultimate/config.json`) |

## Build

Requires a recent stable Rust toolchain (https://rustup.rs).

```sh
cargo build --release
./target/release/apex-clicker-ultimate
```

On some distros eframe needs these system packages: `libxkbcommon-dev`,
`libwayland-dev`, `libx11-dev`, `libxcb1-dev`, `libgl1-mesa-dev` (names vary).

## Install as an app (menu entry + icon)

```sh
./install.sh            # per-user: ~/.local/bin, ~/.local/share (no sudo)
./install.sh --system   # system-wide: /usr/local (uses sudo)
./uninstall.sh          # remove again (add --system if you installed system-wide)
```

This builds the release binary and installs it with the freedesktop `.desktop`
entry and icons (SVG + PNG 16-512), which GNOME, KDE, XFCE, Cinnamon, MATE,
LXQt, Sway/Hyprland launchers (wofi, rofi, fuzzel) and others all read, on both
X11 and Wayland. If the entry doesn't appear immediately, log out and back in.

## One-time permission setup

Both uinput (clicking) and evdev (hotkey) need device access:

```sh
sudo modprobe uinput
echo uinput | sudo tee /etc/modules-load.d/uinput.conf
sudo cp packaging/99-apex-clicker-uinput.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
sudo usermod -aG input "$USER"
```

Then **log out and back in**. Note that membership in the `input` group lets any
program you run read all keyboard input, so only do this on a machine you trust.

## Usage notes and limitations

- **Hotkey** default is F6. Click "Change", then press any key. The key still
  reaches the focused application, so avoid keys that type characters.
- **Fixed location** uses a virtual absolute pointer scaled over the whole
  desktop. Enter the total desktop size (width × height across all monitors).
  Accuracy depends on how the compositor maps absolute devices, especially with
  multiple monitors or fractional scaling.
- **Cursor capture** works only on X11 with `xdotool` installed. Wayland does not
  let applications read the pointer position, so enter coordinates manually.
- "Repeat N times" counts click cycles; a double click counts as one cycle.
- Keyboards plugged in after launch are not picked up until you restart.
- Some games and apps filter virtual input devices.
