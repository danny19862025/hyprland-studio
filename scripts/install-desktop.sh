#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
BIN_DIR="$HOME/.local/bin"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_HOME/applications"
ICON_DIR="$DATA_HOME/icons/hicolor/scalable/apps"

echo "Building Hyprland Studio (release)…"
cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
install -m 755 "$ROOT_DIR/target/release/hyprland-studio" "$BIN_DIR/hyprland-studio"
install -m 644 "$ROOT_DIR/assets/hyprland-studio.svg" "$ICON_DIR/hyprland-studio.svg"
sed "s|^Exec=.*|Exec=$BIN_DIR/hyprland-studio|" "$ROOT_DIR/assets/hyprland-studio.desktop" > "$APP_DIR/hyprland-studio.desktop"
chmod 644 "$APP_DIR/hyprland-studio.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "Installed Hyprland Studio to $BIN_DIR/hyprland-studio and updated desktop launcher!"

