#!/bin/sh
# Removes what install.sh installed.
#   ./uninstall.sh            -> per-user
#   ./uninstall.sh --system   -> system-wide
set -e

if [ "$1" = "--system" ]; then
    BIN=/usr/local/bin
    SHARE=/usr/local/share
    SUDO=sudo
else
    BIN="$HOME/.local/bin"
    SHARE="${XDG_DATA_HOME:-$HOME/.local/share}"
    SUDO=""
fi

$SUDO rm -f "$BIN/apex-clicker-ultimate"
$SUDO rm -f "$SHARE/applications/apex-clicker-ultimate.desktop"
$SUDO rm -f "$SHARE/icons/hicolor/scalable/apps/apex-clicker-ultimate.svg"
for s in 16 24 32 48 64 128 256 512; do
    $SUDO rm -f "$SHARE/icons/hicolor/${s}x${s}/apps/apex-clicker-ultimate.png"
done

command -v gtk-update-icon-cache >/dev/null 2>&1 && \
    $SUDO gtk-update-icon-cache -f -t "$SHARE/icons/hicolor" >/dev/null 2>&1 || true
command -v update-desktop-database >/dev/null 2>&1 && \
    $SUDO update-desktop-database "$SHARE/applications" >/dev/null 2>&1 || true

echo "Uninstalled. Your settings in ~/.config/apex-clicker-ultimate/ were kept."
