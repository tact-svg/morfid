#!/bin/sh
# Installs Apex Clicker Ultimate with its menu entry and icons.
#   ./install.sh            -> per-user install (~/.local), no sudo needed
#   ./install.sh --system   -> system-wide install (/usr/local), uses sudo
set -e
cd "$(dirname "$0")"

if [ "$1" = "--system" ]; then
    BIN=/usr/local/bin
    SHARE=/usr/local/share
    SUDO=sudo
else
    BIN="$HOME/.local/bin"
    SHARE="${XDG_DATA_HOME:-$HOME/.local/share}"
    SUDO=""
fi

echo "==> Building release binary"
cargo build --release

echo "==> Installing binary to $BIN"
$SUDO install -Dm755 target/release/apex-clicker-ultimate "$BIN/apex-clicker-ultimate"

echo "==> Installing icons"
for s in 16 24 32 48 64 128 256 512; do
    $SUDO install -Dm644 "assets/icons/${s}x${s}.png" \
        "$SHARE/icons/hicolor/${s}x${s}/apps/apex-clicker-ultimate.png"
done
$SUDO install -Dm644 assets/apex-clicker-ultimate.svg \
    "$SHARE/icons/hicolor/scalable/apps/apex-clicker-ultimate.svg"

echo "==> Installing menu entry"
TMP="$(mktemp)"
sed "s|@EXEC@|$BIN/apex-clicker-ultimate|" packaging/apex-clicker-ultimate.desktop > "$TMP"
$SUDO install -Dm644 "$TMP" "$SHARE/applications/apex-clicker-ultimate.desktop"
rm -f "$TMP"

echo "==> Refreshing caches"
command -v gtk-update-icon-cache >/dev/null 2>&1 && \
    $SUDO gtk-update-icon-cache -f -t "$SHARE/icons/hicolor" >/dev/null 2>&1 || true
command -v update-desktop-database >/dev/null 2>&1 && \
    $SUDO update-desktop-database "$SHARE/applications" >/dev/null 2>&1 || true
command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 >/dev/null 2>&1 || true
command -v kbuildsycoca5 >/dev/null 2>&1 && kbuildsycoca5 >/dev/null 2>&1 || true

echo "Done. Look for 'Apex Clicker Ultimate' in your app menu."
echo "If it doesn't show up yet, log out and back in."
