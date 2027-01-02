<p align="center">
  <img src="assets/hyprland-studio.svg" alt="Hyprland Studio logo" width="96" height="96" />
</p>

<h1 align="center">Hyprland Studio</h1>

<p align="center">
  <strong>Universal One-Click Hyprland Ricing & Multi-Distro Setup Studio</strong><br />
  Built in Rust + GTK4 + Libadwaita — inspired by ArchEasy, engineered for every Linux distro that supports Hyprland.
</p>

<p align="center">
  <a href="https://danny19862025.github.io/hyprland-studio/"><strong>🌐 Official Website</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="docs/BEGINNER-GUIDE.md"><strong>📖 Beginner's Step-by-Step Guide</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="#screenshots"><strong>🖼️ Screenshots</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="#install"><strong>⚡ Quick Install</strong></a>
</p>

---

## Screenshots

### Overview & 1-Click Setup
Auto-detects your Linux distro, tracks core Hyprland dependencies, switches between 11 distributions, and spotlights top GitHub rices:

![Hyprland Studio Overview & 1-Click](assets/screenshots/overview.png)

### GitHub Top Rices (27) & Live Repo Previews
Filter by shell engine (`Quickshell`, `Waybar`, `AGS`, `NixOS Flake`, `Material You`), preview screenshots/README/files right inside the app, and install pinned commits with automatic safety backups:

![Hyprland Studio GitHub Top Rices](assets/screenshots/github-rices.png)

### Instant Offline Rices (7) & Universal Deps
Switch complete multi-app Hyprland stacks in under 1 second with side-by-side diff previews, or install mapped packages across all 11 distros:

![Hyprland Studio Instant Rices](assets/screenshots/instant-rices.png)

<details>
<summary>More screenshots — Instructions & Guide, Universal Deps, Backups & Rollback, About</summary>

![Instructions & Guide](assets/screenshots/instructions.png)
![Universal Deps](assets/screenshots/universal-deps.png)
![Backups & Rollback](assets/screenshots/backups.png)
![About](assets/screenshots/about.png)

</details>

> **New to Hyprland?** Follow the **[Complete Beginner's Step-by-Step Guide (with Pictures)](docs/BEGINNER-GUIDE.md)** for a full visual walkthrough from installation to logging into your new desktop.

---

## Install

**Arch Linux (and derivatives) is the primary, tested platform.** Download the installer, read it, then run it. It installs into your home folder only (no sudo) and refuses to install if the download's SHA-256 checksum doesn't match:

```bash
curl -fsSLO https://raw.githubusercontent.com/danny19862025/hyprland-studio/main/scripts/install.sh
less install.sh          # read it first
bash install.sh          # or: bash install.sh --version v0.1.0 / --uninstall
```

Runtime libraries on Arch: `sudo pacman -S --needed gtk4 libadwaita`. Prefer building from source? See [Build & Run](#build--run).

**NixOS / any Linux with Nix:** no need to clone or build anything — a flake is provided:

```bash
nix run github:danny19862025/hyprland-studio          # try it without installing
nix profile install github:danny19862025/hyprland-studio  # install it to your user profile
```

See [Nix flake](#nix-flake-nixos--any-linux-with-nix) below for using it as a NixOS module input.

### Update

The app's **About** page shows the right steps for the way you installed it.

| Installed with | How to update |
| :--- | :--- |
| `install.sh` | **About** → **Check for updates** → **Update now**, then reopen the app. Or run `bash install.sh` again. |
| Nix | `nix profile upgrade hyprland-studio` |
| Source | `git pull && cargo build --release` in the source folder |

## Supported Linux Distributions

Hyprland Studio detects your distribution from `/etc/os-release`. **Arch is the primary target and the only one tested regularly.** Every other distro is **experimental**: commands are mapped carefully but best-effort, and the app shows a warning before you run them. You can switch the Distro selector to *preview* any distro's commands, but the app only runs commands for the distro this machine actually runs.

| Distro | Package Manager | Status | Notes |
| :--- | :--- | :--- | :--- |
| <img src="https://cdn.simpleicons.org/archlinux/1793D1" width="16" height="16" alt="" valign="middle" /> **Arch Linux** (CachyOS, EndeavourOS, Manjaro, Garuda) | `pacman` + `paru`/`yay` | ✅ Primary · Tested | Auto-detects AUR helper for Quickshell / AGS / Caelestia |
| <img src="https://cdn.simpleicons.org/nixos/7EBAE4" width="16" height="16" alt="" valign="middle" /> **NixOS** | `nix` / `nixos-rebuild` | 🧪 Experimental | Declarative `hyprland-studio.nix` module generator + NVIDIA block |
| <img src="https://cdn.simpleicons.org/fedora/51A2DA" width="16" height="16" alt="" valign="middle" /> **Fedora Linux** (Nobara, Ultramarine) | `dnf` + COPR | 🧪 Experimental | Uses the maintained `sdegler/hyprland` COPR for companion tools |
| <img src="https://cdn.simpleicons.org/gentoo/9F92E8" width="16" height="16" alt="" valign="middle" /> **Gentoo Linux** | `emerge` (Portage) | 🧪 Experimental | Category/atom mapping (`gui-wm/hyprland`) + USE flags & GURU guide |
| <img src="https://cdn.simpleicons.org/opensuse/73BA25" width="16" height="16" alt="" valign="middle" /> **openSUSE Tumbleweed / Slowroll** | `zypper` | 🧪 Experimental | Tumbleweed package mapping |
| <img src="https://cdn.simpleicons.org/debian/D70A53" width="16" height="16" alt="" valign="middle" /> **Debian (Testing / Trixie / Sid)** | `apt` | 🧪 Experimental | Trixie/Sid package mapping + Stable warning |
| <img src="https://cdn.simpleicons.org/ubuntu/E95420" width="16" height="16" alt="" valign="middle" /> **Ubuntu (24.10+)** | `apt` (`universe`) | 🧪 Experimental | Enables `universe` + JaKooLit Ubuntu-Hyprland |
| <img src="https://cdn.simpleicons.org/voidlinux/5CB88A" width="16" height="16" alt="" valign="middle" /> **Void Linux** | `xbps-install` | 🧪 Experimental | Adds the third-party `Makrennel/hyprland-void` repo (announced before it is added) |
| <img src="https://cdn.simpleicons.org/alpinelinux/3B9EFF" width="16" height="16" alt="" valign="middle" /> **Alpine Linux (Edge)** | `apk` | 🧪 Experimental | Community/testing package mapping |
| <img src="https://cdn.simpleicons.org/solus/5294E2" width="16" height="16" alt="" valign="middle" /> **Solus** | `eopkg` | 🧪 Experimental | `eopkg` mapping |
| <img src="https://cdn.simpleicons.org/nixos/7EBAE4" width="16" height="16" alt="" valign="middle" /> **Any Distro (Nix Fallback)** | `nix profile` | 🧪 Experimental | Recommended by the Hyprland Wiki for older libraries |

---

## Included Hyprland Rices

### Top 27 Most Starred & Popular GitHub Hyprland Projects
Curated with live Cairo desktop mockups, filter chips (`Quickshell`, `Waybar`, `AGS / Fabric`, `Multi-Distro`, `NixOS Flake`, `Material You`, `Minimal`), distro-aware installers (e.g., JaKooLit automatically picks `Arch-Hyprland`, `Fedora-Hyprland`, `Debian-Hyprland`, `Ubuntu-Hyprland`, `OpenSuse-Hyprland`, or `NixOS-Hyprland`), and a live **Refresh Stars** button. Listed roughly by popularity (GitHub stars); press **Refresh Live Stars** in the app for current numbers:

1. **Omarchy** (`omacom/omarchy`) · Waybar + Curated Stack
2. **Illogical Impulse (end-4)** (`end-4/dots-hyprland`) · Quickshell (QML)
3. **Caelestia Shell & Dots** (`caelestia-dots/shell`) · Quickshell (QML)
4. **Noctalia Shell** (`noctalia-dev/noctalia`) · Quickshell (QML)
5. **The HyDE Project (Hyprdots)** (`HyDE-Project/HyDE`) · Waybar + Wallbash
6. **Dux Shell (formerly DankMaterialShell)** (`duxlabs-dev/dux-shell`) · Quickshell + Go
7. **Serpantinum** (`ilyamiro/serpantinum`) · Quickshell (QML)
8. **ML4W Dotfiles (My Linux For Work)** (`mylinuxforwork/dotfiles`) · Waybar + GTK4 Apps
9. **JaKooLit Hyprland-Dots** (`JaKooLit/Hyprland-Dots`) · Waybar + Wallust
10. **Aylur's Dotfiles (AGS Creator)** (`Aylur/dotfiles`) · AGS / Astal (TS)
11. **HyprPanel** (`Jas-SinghFSU/HyprPanel`) · AGS / Astal *(archived upstream)*
12. **43PR Hyprland + Quickshell** (`43PR/dotfiles`) · Quickshell (QML)
13. **Ambxst** (`Axenide/Ambxst`) · Quickshell (QML)
14. **Linuxmobile Hyprland Dots** (`linuxmobile/hyprland-dots`) · Waybar + Minimal Stack *(archived upstream)*
15. **HyprYou (Hyprland Material You)** (`koeqaife/hyprland-material-you`) · Waybar + Material You
16. **Ax-Shell (Dynamic Notch)** (`Axenide/Ax-Shell`) · Fabric (Python GTK) *(archived upstream)*
17. **Fufexan's NixOS Hyprland Flake** (`fufexan/dotfiles`) · NixOS Flake + Home Manager
18. **Wayle (HyprPanel successor)** (`wayle-rs/wayle`) · Rust + GTK4
19. **linkfrg Ignis Dotfiles** (`linkfrg/dotfiles`) · Ignis (Python GTK4)
20. **Linux Retroism** (`diinki/linux-retroism`) · Quickshell (QML)
21. **ArchEclipse** (`AymanLyesri/ArchEclipse`) · Quickshell (QML)
22. **Nucleus Shell** (`nucleus-hq/nucleus-shell`) · Quickshell + C++
23. **Sly-Harvey NixOS** (`Sly-Harvey/NixOS`) · NixOS Flake + Home Manager
24. **SolDoesTech HyprV4** (`SolDoesTech/HyprV4`) · Waybar + Wofi
25. **Minflair** (`t4lentles5/minflair`) · Quickshell (QML)
26. **Hyprconf** (`shell-ninja/hyprconf`) · Quickshell (QML)
27. **Lickintosh** (`kelian-4/lickintosh`) · Quickshell (QML)

Archived repositories stay in the catalog for existing users but are flagged with an **Archived** badge in the app and a warning in their install script — see **Wayle** (HyprPanel's successor) and **Ambxst** (Ax-Shell's successor).

### How third-party rices are kept safe
- **Pinned commits.** Every repository a rice clones is pinned to the commit that was reviewed (see `pins` and `pinned_on` in `data/github-rices.json`). `hs_clone` checks out exactly that commit, so the same button installs the same code every time. Re-running is safe: an existing checkout is moved to the pin instead of failing.
- **No blind `curl | bash`.** Rices whose official installer is a downloaded script use `hs_run_remote`, which downloads it to a file and **refuses to run it unless its SHA-256 matches the reviewed version**.
- **Not pinnable:** AUR packages (built from the AUR's latest PKGBUILD) and anything an installer downloads by itself. The script says so when it runs.
- **Safety snapshot first.** Before any third-party installer runs, `~/.config/{hypr,waybar,wofi,rofi,kitty,swaync,fastfetch,quickshell,ags,fish,nvim,gtk-3.0,gtk-4.0,qt5ct,qt6ct,Kvantum}` are snapshotted. If the snapshot fails, the installer is **not** started. Files outside those folders (shell rc files, themes, login manager) are not covered.
- To review and bump pins: `python3 scripts/refresh-catalog.py --pins` (see the script header).

### 7 Instant Offline Universal Rices
Complete multi-app stacks (`hyprland.conf` / `hyprland.lua`, `waybar`, `wofi`, `kitty`, `swaync`, `fastfetch`) with two-column diff preview, atomic writes, automatic rollback backups, NVIDIA Wayland auto-config, and live `hyprctl reload`:

- **Danny's Orbital Hyprland** *(ported from ArchEasy, every built-in rice writes both `hyprland.lua` and `hyprland.conf`, so it works before and after Hyprland 0.57)*
- **Catppuccin Mocha**
- **Tokyo Night Storm**
- **Gruvbox Material**
- **Nordic Frost**
- **HyprMinimal Zen**
- **Tahoe Glass** *(macOS Tahoe look, inspired by Lickintosh)*

---

## Build & Run

### Build Dependencies
- <img src="https://cdn.simpleicons.org/archlinux/1793D1" width="16" height="16" alt="" valign="middle" /> **Arch**: `sudo pacman -S --needed rust gtk4 libadwaita pkgconf`
- <img src="https://cdn.simpleicons.org/fedora/51A2DA" width="16" height="16" alt="" valign="middle" /> **Fedora**: `sudo dnf install rust cargo gtk4-devel libadwaita-devel pkgconf`
- <img src="https://cdn.simpleicons.org/gentoo/9F92E8" width="16" height="16" alt="" valign="middle" /> **Gentoo**: `sudo emerge --ask dev-lang/rust gui-libs/gtk gui-libs/libadwaita`
- <img src="https://cdn.simpleicons.org/opensuse/73BA25" width="16" height="16" alt="" valign="middle" /> **openSUSE**: `sudo zypper in rust cargo gtk4-devel libadwaita-devel pkg-config`
- <img src="https://cdn.simpleicons.org/debian/D70A53" width="16" height="16" alt="" valign="middle" /> **Debian / Ubuntu**: `sudo apt install cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config`
- <img src="https://cdn.simpleicons.org/nixos/7EBAE4" width="16" height="16" alt="" valign="middle" /> **NixOS**: `nix-shell -p cargo rustc pkg-config gtk4 libadwaita`

### Nix flake (NixOS or any Linux with Nix)
No cloning, no build dependencies to install by hand — `flake.nix` packages the whole app:

```bash
nix run github:danny19862025/hyprland-studio -- --detect   # run once, nothing installed
nix build github:danny19862025/hyprland-studio             # build it into ./result/bin/hyprland-studio
nix profile install github:danny19862025/hyprland-studio   # install to your user profile (needs
                                                             # nix.settings.experimental-features =
                                                             # [ "nix-command" "flakes" ]; once, see below)
```

Or add it as a flake input to pull `hyprland-studio` itself into `environment.systemPackages` declaratively:

```nix
# flake.nix
{
  inputs.hyprland-studio.url = "github:danny19862025/hyprland-studio";

  outputs = { self, nixpkgs, hyprland-studio, ... }: {
    nixosConfigurations.yourhost = nixpkgs.lib.nixosSystem {
      modules = [
        ./configuration.nix
        hyprland-studio.nixosModules.default
      ];
    };
  };
}
```

On a channel-based (non-flake) NixOS install, `nix profile`/`nix run` need this once in `configuration.nix`, followed by `sudo nixos-rebuild switch`:

```nix
nix.settings.experimental-features = [ "nix-command" "flakes" ];
```

### Build from source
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
hyprland-studio --apply-builtin catppuccin-mocha --dry-run
                                         # Show packages to install, files to create/overwrite
                                         # and the backup folder — changes nothing
hyprland-studio --plan-rice hyde-project # Dry run for a GitHub rice: packages, pinned clones,
                                         # backup folders and the full script (never runs it)
hyprland-studio --plan-deps nixos        # Print install plan for any distro (arch, nixos, gentoo, fedora, void, ...)
hyprland-studio --nixos-module --nvidia  # Output declarative hyprland-studio.nix module
```

### Run Tests
```bash
cargo test --release
```
The suite covers distro detection, per-distro install plans, backup/rollback (symlinked dotfiles, back-to-back snapshots, automatic rollback of a half-finished apply, undoing a restore), dry-run reports (and that they change nothing), commit pinning and checksum-pinned installers, the release installer (against a fake local release), and a `bash -n` syntax check of every generated rice script for every distro.

### Adding a rice
1. Read the rice's installer first. Note which distros it supports, what it changes outside `~/.config`, and its default bar style.
2. Add the entry to `data/github-rices.json`, in star order, and copy the same entry to `docs/rices-data.js`. Pin the reviewed commit in `pins` and set `pinned_on`.
3. If the installer only works on some distros, start the message in `default_command` with that limit (for example, `Arch-based distros only`). The app installs dependencies on any distro, and `native_distros` does not block the others.
4. Set `bar_style` to `top`, `floating` or `island`, matching the rice's default look rather than an optional one.
5. Update the rice count and list in this README, `docs/BEGINNER-GUIDE.md`, `docs/index.html`, `docs/app.js`, `src/ui.rs` and `translations/*.txt`. Do not change the separate count of 26 mapped packages.
6. Add the tagline to every file in `translations/`, then run `python3 tools/build_translations.py`.
7. Retake the screenshots with `cargo test --release capture_docs_screenshots -- --ignored` (it shows your own distro and backups, so check each image), then copy them from `assets/screenshots/` to `docs/assets/screenshots/`.
8. Run `cargo test --release`, then check `--plan-rice <id>` for a supported and an unsupported distro.

### Publishing a release
Bump the version in `Cargo.toml`, `Cargo.lock`, `flake.nix` and `docs/index.html` (then run `python3 tools/build_translations.py`), commit, then `git tag v0.2.0 && git push origin v0.2.0`. The **Release** workflow tests, builds the x86_64 binary, and attaches `hyprland-studio-<tag>-x86_64-linux.tar.gz` plus its `.sha256` to a GitHub Release, which `scripts/install.sh` installs from.
