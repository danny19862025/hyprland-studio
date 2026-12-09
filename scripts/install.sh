#!/usr/bin/env bash
# Hyprland Studio installer — downloads a prebuilt release from GitHub,
# verifies its SHA-256 checksum, and installs it for the current user only
# (no sudo): ~/.local/bin, ~/.local/share/applications, ~/.local/share/icons.
#
# Usage:
#   ./install.sh                 install or update to the latest release
#   ./install.sh --version v0.2.0  install a specific release
#   ./install.sh --uninstall     remove everything this script installed
set -euo pipefail

REPO="danny19862025/hyprland-studio"
# Overridable for testing (points at a local folder of release files).
BASE_URL=${HS_RELEASE_BASE_URL:-"https://github.com/$REPO/releases"}
VERSION=""
UNINSTALL=false

BIN_DIR="$HOME/.local/bin"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
APP_DIR="$DATA_HOME/applications"
ICON_DIR="$DATA_HOME/icons/hicolor/scalable/apps"

die() { echo "error: $*" >&2; exit 1; }
info() { echo "==> $*"; }

while [[ $# -gt 0 ]]; do
    case "$1" in
        --version) [[ $# -ge 2 ]] || die "--version needs a value like v0.2.0"; VERSION=$2; shift 2 ;;
        --uninstall) UNINSTALL=true; shift ;;
        -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
        *) die "unknown option: $1" ;;
    esac
done

[[ $(id -u) -ne 0 ]] || die "run this as your normal user, not root — it installs into your home folder"

refresh_desktop() {
    [[ -n "${HS_NO_DESKTOP_REFRESH:-}" ]] && return 0
    command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true
}

if $UNINSTALL; then
    rm -f "$BIN_DIR/hyprland-studio" "$APP_DIR/hyprland-studio.desktop" "$ICON_DIR/hyprland-studio.svg"
    refresh_desktop
    info "Removed Hyprland Studio. Your backups in ${XDG_DATA_HOME:-$HOME/.local/share}/hyprland-studio were kept."
    exit 0
fi

[[ $(uname -s) == Linux ]] || die "Hyprland Studio only runs on Linux"
[[ $(uname -m) == x86_64 ]] || die "prebuilt releases are x86_64 only — build from source on $(uname -m) (see README)"
for tool in curl tar sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || die "'$tool' is required but not installed"
done

# Runtime libraries the prebuilt binary links against.
# (Read the list once: `ldconfig -p | grep -q` under pipefail reports a miss
# whenever grep exits early and ldconfig dies of SIGPIPE.)
missing_libs=()
lib_cache=$( (ldconfig -p || /sbin/ldconfig -p) 2>/dev/null || true)
if [[ -n "$lib_cache" ]]; then
    for lib in libgtk-4.so.1 libadwaita-1.so.0; do
        [[ "$lib_cache" == *"$lib"* ]] || missing_libs+=("$lib")
    done
fi
if [[ ${#missing_libs[@]} -gt 0 ]]; then
    echo "warning: missing runtime libraries: ${missing_libs[*]}" >&2
    echo "         on Arch: sudo pacman -S --needed gtk4 libadwaita" >&2
fi

if [[ -z "$VERSION" ]]; then
    if [[ -n "${HS_RELEASE_BASE_URL:-}" ]]; then
        VERSION=$(cat "${BASE_URL#file://}/latest" 2>/dev/null) || die "no 'latest' file in $BASE_URL"
    else
        # Follow the /releases/latest redirect to learn the newest tag (no API rate limit).
        VERSION=$(curl -fsSI "$BASE_URL/latest" | tr -d '\r' |
            awk 'tolower($1) == "location:" { sub(".*/tag/", "", $2); print $2 }' | tail -n1)
    fi
    [[ -n "$VERSION" ]] || die "could not find the latest release — is one published at $BASE_URL ?"
fi
[[ "$VERSION" =~ ^v[0-9]+(\.[0-9]+)*([.-][A-Za-z0-9.]+)?$ ]] || die "unexpected version string: $VERSION"

name="hyprland-studio-${VERSION}-x86_64-linux"
url="$BASE_URL/download/$VERSION/$name.tar.gz"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

info "Downloading Hyprland Studio $VERSION"
curl -fL --progress-bar "$url" -o "$tmp/$name.tar.gz" || die "download failed: $url"
curl -fsSL "$url.sha256" -o "$tmp/$name.tar.gz.sha256" || die "checksum download failed: $url.sha256"

info "Verifying SHA-256 checksum"
(cd "$tmp" && sha256sum --check --status "$name.tar.gz.sha256") ||
    die "checksum mismatch — the download is corrupt or was tampered with; nothing was installed"

tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
src="$tmp/$name"
[[ -x "$src/hyprland-studio" ]] || die "release archive is missing the hyprland-studio binary"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
install -m 755 "$src/hyprland-studio" "$BIN_DIR/hyprland-studio"
install -m 644 "$src/hyprland-studio.svg" "$ICON_DIR/hyprland-studio.svg"
sed "s|^Exec=.*|Exec=$BIN_DIR/hyprland-studio|" "$src/hyprland-studio.desktop" > "$APP_DIR/hyprland-studio.desktop"
chmod 644 "$APP_DIR/hyprland-studio.desktop"
refresh_desktop

info "Installed Hyprland Studio $VERSION to $BIN_DIR/hyprland-studio"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "note: $BIN_DIR is not on your PATH — launch it from your app menu or add it to PATH." ;;
esac
