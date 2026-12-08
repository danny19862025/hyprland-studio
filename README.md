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

### Top 25 Most Starred & Popular GitHub Hyprland Projects
Curated with live Cairo desktop mockups, filter chips (`Quickshell`, `Waybar`, `AGS / Fabric`, `Multi-Distro`, `NixOS Flake`, `Material You`, `Minimal`), distro-aware installers (e.g., JaKooLit automatically picks `Arch-Hyprland`, `Fedora-Hyprland`, `Debian-Hyprland`, `Ubuntu-Hyprland`, `OpenSuse-Hyprland`, or `NixOS-Hyprland`), and a live **Refresh Stars** button. Star counts as of December 2026:

1. **Omarchy** (`omacom/omarchy`) — ~48.3k ★ · Waybar + Curated Stack
2. **Illogical Impulse (end-4)** (`end-4/dots-hyprland`) — ~16.8k ★ · Quickshell (QML)
3. **Caelestia Shell & Dots** (`caelestia-dots/shell`) — ~13.7k ★ · Quickshell (QML)
4. **Noctalia Shell** (`noctalia-dev/noctalia`) — ~12.6k ★ · Quickshell (QML)
5. **The HyDE Project (Hyprdots)** (`HyDE-Project/HyDE`) — ~9.8k ★ · Waybar + Wallbash
6. **Dux Shell (formerly DankMaterialShell)** (`duxlabs-dev/dux-shell`) — ~9.3k ★ · Quickshell + Go
7. **Serpantinum** (`ilyamiro/serpantinum`) — ~8.0k ★ · Quickshell (QML)
8. **ML4W Dotfiles (My Linux For Work)** (`mylinuxforwork/dotfiles`) — ~5.1k ★ · Waybar + GTK4 Apps
9. **JaKooLit Hyprland-Dots** (`JaKooLit/Hyprland-Dots`) — ~3.6k ★ · Waybar + Wallust
10. **Aylur's Dotfiles (AGS Creator)** (`Aylur/dotfiles`) — ~3.1k ★ · AGS / Astal (TS)
11. **HyprPanel** (`Jas-SinghFSU/HyprPanel`) — ~2.2k ★ · AGS / Astal *(archived upstream)*
12. **43PR Hyprland + Quickshell** (`43PR/dotfiles`) — ~2.1k ★ · Quickshell (QML)
13. **Ambxst** (`Axenide/Ambxst`) — ~1.9k ★ · Quickshell (QML)
14. **Linuxmobile Hyprland Dots** (`linuxmobile/hyprland-dots`) — ~1.7k ★ · Waybar + Minimal Stack *(archived upstream)*
15. **HyprYou (Hyprland Material You)** (`koeqaife/hyprland-material-you`) — ~1.6k ★ · Waybar + Material You
16. **Ax-Shell (Dynamic Notch)** (`Axenide/Ax-Shell`) — ~1.6k ★ · Fabric (Python GTK) *(archived upstream)*
17. **Fufexan's NixOS Hyprland Flake** (`fufexan/dotfiles`) — ~1.2k ★ · NixOS Flake + Home Manager
18. **Wayle (HyprPanel successor)** (`wayle-rs/wayle`) — ~1.0k ★ · Rust + GTK4
19. **linkfrg Ignis Dotfiles** (`linkfrg/dotfiles`) — ~1.0k ★ · Ignis (Python GTK4)
20. **Linux Retroism** (`diinki/linux-retroism`) — ~847 ★ · Quickshell (QML)
21. **ArchEclipse** (`AymanLyesri/ArchEclipse`) — ~716 ★ · Quickshell (QML)
22. **Nucleus Shell** (`nucleus-hq/nucleus-shell`) — ~716 ★ · Quickshell + C++
23. **Sly-Harvey NixOS** (`Sly-Harvey/NixOS`) — ~622 ★ · NixOS Flake + Home Manager
24. **SolDoesTech HyprV4** (`SolDoesTech/HyprV4`) — ~543 ★ · Waybar + Wofi
25. **Hyprconf** (`shell-ninja/hyprconf`) — ~283 ★ · Quickshell (QML)

Archived repositories stay in the catalog for existing users but are flagged with an **Archived** badge in the app and a warning in their install script — see **Wayle** (HyprPanel's successor) and **Ambxst** (Ax-Shell's successor).

**Re-run safe installers:** every generated script defines `hs_clone` (clones, or fast-forwards an existing checkout instead of failing) and `hs_aur` (installs via `paru` or `yay`, with a clear error if neither is present).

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
hyprland-studio --list-rices             # List all curated GitHub + built-in rices
hyprland-studio --plan-deps nixos        # Print install plan for any distro (arch, nixos, gentoo, fedora, void, ...)
hyprland-studio --nixos-module --nvidia  # Output declarative hyprland-studio.nix module
```

### Run Tests
```bash
cargo test --release
```
The suite covers distro detection, per-distro install plans, backup/rollback (including symlinked dotfiles and back-to-back snapshots), re-runnable `hs_clone`, and a `bash -n` syntax check of every generated rice script for every distro.
