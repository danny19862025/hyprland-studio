<p align="center">
  <img src="assets/hyprland-studio.svg" alt="Hyprland Studio logo" width="96" height="96" />
</p>

<h1 align="center">Hyprland Studio</h1>

<p align="center">
  <strong>Universal One-Click Hyprland Ricing & Multi-Distro Setup Studio</strong><br />
  Built in Rust + GTK4 + Libadwaita — inspired by ArchEasy, engineered for every Linux distro that supports Hyprland.
</p>

---

## Supported Linux Distributions (11 First-Class Targets)

Hyprland Studio automatically detects your distribution from `/etc/os-release` and maps every Hyprland dependency to its exact native package manager — or lets you switch targets in the header to preview and export plans for any distro:

| Distro | Package Manager | Support Tier | Special Integration |
| :--- | :--- | :--- | :--- |
| **Arch Linux** (CachyOS, EndeavourOS, Manjaro, Garuda) | `pacman` + `paru`/`yay` | Officially Supported | Auto-detects AUR helper for Quickshell / AGS / Caelestia |
| **NixOS** | `nix` / `nixos-rebuild` | Officially Supported | Built-in declarative `hyprland-studio.nix` module generator + NVIDIA block |
| **Fedora Linux** (Nobara, Ultramarine) | `dnf` + COPR | Community Supported | Auto-configures `solopasha/hyprland` COPR for companion tools |
| **Gentoo Linux** | `emerge` (Portage) | Community Supported | Full category/atom mapping (`gui-wm/hyprland`) + USE flags & GURU guide |
| **openSUSE Tumbleweed / Slowroll** | `zypper` | Well Supported (Rolling) | Native Tumbleweed package mapping |
| **Debian (Testing / Trixie / Sid)** | `apt` | Community Supported | Native Trixie/Sid package mapping + Stable warning |
| **Ubuntu (24.10+)** | `apt` (`universe`) | Community Supported | Enables `universe` + integrates JaKooLit Ubuntu-Hyprland |
| **Void Linux** | `xbps-install` | Community Repo | Auto-adds `Makrennel/hyprland-void` binary repo config |
| **Alpine Linux (Edge)** | `apk` | Community Supported | Community/testing package mapping |
| **Solus** | `eopkg` | Community Supported | Native `eopkg` mapping |
| **Any Distro (Nix Fallback)** | `nix profile` | Universal Fallback | Officially recommended by Hyprland Wiki for older libraries |

---

## Included Hyprland Rices

### Top 15 Most Starred & Popular GitHub Hyprland Projects
Curated with live Cairo desktop mockups, filter chips (`Quickshell`, `Waybar`, `AGS / Fabric`, `Multi-Distro`, `NixOS Flake`, `Material You`, `Minimal`), distro-aware installers (e.g., JaKooLit automatically picks `Arch-Hyprland`, `Fedora-Hyprland`, `Debian-Hyprland`, `Ubuntu-Hyprland`, `OpenSuse-Hyprland`, or `NixOS-Hyprland`), and a live **Refresh Stars** button:

1. **Illogical Impulse** (`end-4/dots-hyprland`) — ~16.8k ★
2. **Caelestia Shell & Dots** (`caelestia-dots/shell`) — ~14.0k ★
3. **The HyDE Project** (`HyDE-Project/HyDE`) — ~9.7k ★
4. **ML4W Dotfiles** (`mylinuxforwork/dotfiles`) — ~5.1k ★
5. **JaKooLit Hyprland-Dots** (`JaKooLit/Hyprland-Dots`) — ~4.6k ★
6. **DankMaterialShell (DMS)** (`AvengeMedia/DankMaterialShell`) — ~4.3k ★
7. **HyprPanel** (`Jas-SinghFSU/HyprPanel`) — ~4.0k ★
8. **Aylur's Dotfiles** (`Aylur/dotfiles`) — ~3.1k ★
9. **Omarchy** (`omacom/omarchy`) — ~3.0k ★
10. **Noctalia Shell** (`noctalia-dev/noctalia`) — ~2.5k ★
11. **Linuxmobile Hyprland Dots** (`linuxmobile/hyprland-dots`) — ~1.7k ★
12. **Hyprland Material You** (`koeqaife/hyprland-material-you`) — ~1.6k ★
13. **Fufexan's NixOS Flake** (`fufexan/dotfiles`) — ~1.2k ★
14. **Ax-Shell** (`Axenide/Ax-Shell`) — ~1.1k ★
15. **SolDoesTech HyprV4** (`SolDoesTech/HyprV4`) — ~600 ★

### 6 Instant Offline Universal Rices
Complete multi-app stacks (`hyprland.conf` / `hyprland.lua`, `waybar`, `wofi`, `kitty`, `swaync`, `fastfetch`) with two-column diff preview, atomic writes, automatic rollback backups, NVIDIA Wayland auto-config, and live `hyprctl reload`:

- **Danny's Orbital Hyprland** *(ported from ArchEasy, supports both universal `.conf` and Hyprland 0.55+ `.lua`)*
- **Catppuccin Mocha**
- **Tokyo Night Storm**
- **Gruvbox Material**
- **Nordic Frost**
- **HyprMinimal Zen**

---

## Build & Run

### Build Dependencies
- **Arch**: `sudo pacman -S --needed rust gtk4 libadwaita pkgconf`
- **Fedora**: `sudo dnf install rust cargo gtk4-devel libadwaita-devel pkgconf`
- **Gentoo**: `sudo emerge --ask dev-lang/rust gui-libs/gtk gui-libs/libadwaita`
- **openSUSE**: `sudo zypper in rust cargo gtk4-devel libadwaita-devel pkg-config`
- **Debian / Ubuntu**: `sudo apt install cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config`
- **NixOS**: `nix-shell -p cargo rustc pkg-config gtk4 libadwaita`

### Compile & Launch
```bash
cargo build --release
./target/release/hyprland-studio
```

### Install Desktop Entry
```bash
./scripts/install-desktop.sh
```

### CLI Utilities
```bash
hyprland-studio --detect                 # Show detected distro, GPU & Hyprland readiness
hyprland-studio --list-rices             # List all 15 GitHub + 6 built-in rices
hyprland-studio --plan-deps nixos        # Print install plan for any distro (arch, nixos, gentoo, fedora, void, ...)
hyprland-studio --nixos-module --nvidia  # Output declarative hyprland-studio.nix module
```
