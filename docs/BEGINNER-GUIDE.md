# Hyprland Studio — Complete Beginner's Step-by-Step Guide

> **New to Linux ricing or Hyprland?** This guide walks you from a fresh Linux desktop to a fully themed, working Hyprland setup — with screenshots of every screen and zero guesswork.

---

## Before You Start

You only need:
1. A Linux desktop (Arch Linux & derivatives like CachyOS / EndeavourOS / Manjaro are the primary tested targets; NixOS, Fedora, Gentoo, openSUSE, Debian, Ubuntu, Void, Alpine, Solus & Nix are also supported).
2. `sudo` access (for installing Hyprland & companion packages through your distro's package manager).
3. A terminal emulator (`ghostty`, `kitty`, `alacritty`, `foot`, `konsole`, `gnome-terminal`, `xfce4-terminal`, or `xterm`).

---

## Step 1 — Install Hyprland Studio

Choose **Option A** (fastest, no compiling) or **Option B** (build the latest source directly).

### Option A — Quick Prebuilt Install (Recommended for Beginners)

Open your terminal and run these three lines:

```bash
curl -fsSLO https://raw.githubusercontent.com/danny19862025/hyprland-studio/main/scripts/install.sh
less install.sh          # press 'q' when done reviewing
bash install.sh
```

Make sure GTK4 and Libadwaita runtime libraries are installed on your system:
- **Arch / CachyOS / EndeavourOS:** `sudo pacman -S --needed gtk4 libadwaita`
- **Fedora:** `sudo dnf install gtk4 libadwaita`
- **openSUSE Tumbleweed:** `sudo zypper in libgtk-4-1 libadwaita-1-0`
- **Debian / Ubuntu:** `sudo apt install libgtk-4-1 libadwaita-1-0`

### Option B — Build from Source (Always Gets the Latest Features)

1. Install the build tools for your distro:
   - **Arch:** `sudo pacman -S --needed git rust gtk4 libadwaita pkgconf`
   - **Fedora:** `sudo dnf install git rust cargo gtk4-devel libadwaita-devel pkgconf`
   - **Gentoo:** `sudo emerge --ask dev-vcs/git dev-lang/rust gui-libs/gtk gui-libs/libadwaita`
   - **openSUSE:** `sudo zypper in git rust cargo gtk4-devel libadwaita-devel pkg-config`
   - **Debian / Ubuntu:** `sudo apt install git cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config`
   - **NixOS:** `nix-shell -p git cargo rustc pkg-config gtk4 libadwaita`

2. Clone the repository and run the desktop installer script:
   ```bash
   git clone https://github.com/danny19862025/hyprland-studio.git
   cd hyprland-studio
   ./scripts/install-desktop.sh
   ```

This compiles the optimized binary, installs it to `~/.local/bin/hyprland-studio`, and adds **Hyprland Studio** to your desktop application menu.

---

## Step 2 — Launch Hyprland Studio

Open **Hyprland Studio** from your Application Launcher (or run `hyprland-studio` in a terminal).

A brief frameless animated logo plays over your desktop (click anywhere or press `Esc` to skip), and the app opens on **Instructions & Guide**:

![Hyprland Studio Instructions & Guide tab](../assets/screenshots/instructions.png)

### Top Bar Controls Explained
- **Settings Gear (`⚙`)**: Toggle button click sounds on/off, adjust click volume (`0–100%`), and control live window opacity (`55%–100%`).
- **Daylight / Cosmic Toggle**: Switch between the dark Cosmic Glass look and light Daylight mode.
- **Distro Selector (`Distro: ...`)**: Automatically detects your Linux distribution. You can switch it anytime to preview commands for Arch, NixOS, Fedora, Gentoo, openSUSE, Debian, Ubuntu, Void, Alpine, Solus, or Universal Nix.

---

## Step 3 — Install Hyprland & Core Dependencies

Click **Overview & 1-Click** in the sidebar:

![Hyprland Studio Overview & 1-Click tab](../assets/screenshots/overview.png)

1. Check the readiness progress bar (for example, `14/15 core Hyprland tools ready`).
2. Click the orange **⚡ 1-Click Install Missing Core Packages** button.
3. A **Review Dialog** opens showing the exact package manager commands before anything runs.
4. Click **⚡ Launch in Terminal**, enter your `sudo` password if prompted, and wait for packages to finish installing (~1–3 minutes on Arch/Fedora/openSUSE/Debian; ~15–45 minutes on Gentoo because Portage builds from source).

Want to pick individual packages or generate a **NixOS `hyprland-studio.nix`** module or **Gentoo Portage USE-flags** guide? Open **Universal Deps** in the sidebar:

![Hyprland Studio Universal Deps package matrix](../assets/screenshots/universal-deps.png)

- Tick or untick any of the 26 Hyprland ecosystem tools (`hyprland`, `waybar`, `wofi`, `rofi`, `kitty`, `ghostty`, `swaync`, `hyprlock`, `hypridle`, `hyprpaper`, `quickshell`, `cliphist`, `grim`, `slurp`, etc.).
- Copy the generated command or click **⚡ Install Selected Packages** to run it in your terminal.

---

## Step 4 — Choose and Apply Your Hyprland Rice

You have **two ways** to rice Hyprland — pick whichever suits you best!

### Option A — Instant Built-in Rices (Fastest · Under 1 Second · 100% Offline)

Open **Instant Rices (7)** in the sidebar:

![Hyprland Studio Instant Rices tab](../assets/screenshots/instant-rices.png)

Includes 7 cohesive, multi-app themes (**Danny's Orbital Hyprland**, **Catppuccin Mocha**, **Tokyo Night Storm**, **Gruvbox Material**, **Nordic Frost**, **HyprMinimal Zen**, and **Tahoe Glass**) that style Hyprland, Waybar, Wofi, Kitty, SwayNC, and Fastfetch together:

1. Check the options at the top if needed:
   - **Install missing programs first** (recommended on a fresh setup)
   - **I have an NVIDIA graphics card** (automatically checked if an NVIDIA GPU is detected)

   Every theme writes both `hyprland.lua` (Hyprland 0.55+, the only format 0.57+ reads) and `hyprland.conf` (older versions), so there is nothing to choose.
2. Click **Install** on your favorite theme. The app shows the steps first; click **Install now** to start.
3. When it says the theme is installed, log out and choose **Hyprland** on the login screen. Press **Super+R** to search for apps.
   - Already have the packages? Click **Change look only** to switch themes in under a second.

### Option B — Top 27 Most Starred GitHub Hyprland Rices

Open **GitHub Top Rices (27)** in the sidebar:

![Hyprland Studio GitHub Top Rices tab](../assets/screenshots/github-rices.png)

1. Use the **search bar**, **filter chips** (`Most Starred`, `Quickshell`, `Waybar`, `AGS / Fabric`, `Multi-Distro`, `NixOS Flake`, `Material You`, `Minimal`), and **Sort** dropdown to browse community setups like **Omarchy**, **Illogical Impulse (end-4)**, **Caelestia**, **Noctalia**, **HyDE**, **ML4W**, and **JaKooLit**.
2. Click any card thumbnail or **Preview Repo** to inspect high-res screenshots, live stars/forks, the repository's `README.md`, top-level files, and your exact distro install script.
3. Click **⚡ 1-Click Rice**, review the pinned commit & exact commands in the dialog, and click **⚡ Launch in Terminal**.
   - *Timing note:* Lightweight Waybar rices take **2–5 minutes**; full Quickshell/AGS desktop suites like `end-4` or `Caelestia` can take **10–20 minutes** on the first Arch install while `yay`/`paru` builds AUR fonts and Qt6/QML components.

---

## Step 5 — Log Into Your New Hyprland Desktop

- **If you are already inside Hyprland:** Instant Rices automatically run `hyprctl reload`, so your new theme appears immediately!
- **If you are on KDE Plasma, GNOME, or another desktop:**
  1. Save your open work.
  2. **Log out** of your current session (Hyprland Studio never logs you out automatically).
  3. On your login screen (SDDM / GDM / greetd / Ly), click the **Session** menu and select **Hyprland**.
  4. Sign in and enjoy your new desktop!

### Essential Keyboard Shortcuts (Instant Built-in Rices)

| Shortcut | Action |
| :--- | :--- |
| `Super + Q` | Open terminal (`kitty` / `ghostty`) |
| `Super + R` or `Super + Space` | Open app launcher (`wofi`) |
| `Super + E` | Open file manager (`thunar`) |
| `Super + C` | Close active window |
| `Super + V` | Toggle floating window |
| `Super + Shift + V` | Clipboard history (`cliphist` + `wofi`) |
| `Super + F` | Fullscreen |
| `Super + Arrow Keys` | Focus window Left / Right / Up / Down |
| `Super + Shift + Arrow Keys` | Move window Left / Right / Up / Down |
| `Super + 1` … `Super + 0` | Switch to Workspace 1–10 |
| `Super + Shift + 1` … `0` | Move active window to Workspace 1–10 |
| `Super + Left / Right Drag` | Move or resize window with mouse |
| `Print` | Capture region screenshot to clipboard (`grim` + `slurp`) |
| `Super + M` | Exit Hyprland cleanly |

---

## Step 6 — Undo Any Change Anytime (Backups & Rollback)

Don't like a rice or want your previous setup back? Open **Backups & Rollback**:

![Hyprland Studio Backups & Rollback tab](../assets/screenshots/backups.png)

- Every **1-Click Rice** automatically saves a timestamped snapshot of your previous configs in `~/.local/share/hyprland-studio/backups/` **before** touching any files.
- Click **↺ Restore Backup** to atomically restore your previous configs (symlinked dotfiles like GNU Stow/chezmoi are preserved) and cleanly remove newly added files.
- Click **Create Snapshot Now** anytime to take a manual checkpoint.

---

### Switch Between Rices Safely

The same steps, with copy buttons, are in the app under **Instructions & guide**.

1. Log out of Hyprland and log in to another desktop, such as KDE or GNOME. Do not log back in to Hyprland before step 4, because it would create a plain default setup.
2. Move your current rice aside, so two rices don't mix:

   ```bash
   mv -nT ~/.config/hypr ~/.config/hypr.old
   mv -nT ~/.config/quickshell ~/.config/quickshell.old
   command ls -l ~/.config | grep -E 'hypr|quickshell'
   ```

   You should see `hypr.old` and `quickshell.old`, but no plain `hypr` or `quickshell`. If a plain one is still there, you already have an older copy: use another name than `.old`. "No such file" for quickshell is fine.
3. Install the new rice in the app and wait until it has finished.
4. Check it, then log out and choose **Hyprland**:

   ```bash
   command ls ~/.config/hypr
   Hyprland --verify-config 2>&1 | tail -n 3
   ```

   You should see `hyprland.lua` and the rice's other files, and then `config ok`.

> **Did the new rice also change your fish, Neovim, GTK or Qt settings?** To undo that, click **Restore** in **Backups & rollback** *before* you put your old rice back below. Never do it afterwards: that backup was made while your old rice was moved aside, so restoring it would delete the old rice's files.

**To get your old rice back,** log in to your other desktop and run:

```bash
mv -nT ~/.config/hypr ~/.config/hypr.new
mv -nT ~/.config/quickshell ~/.config/quickshell.new
mv -nT ~/.config/hypr.old ~/.config/hypr
mv -nT ~/.config/quickshell.old ~/.config/quickshell
```

---

## Step 7 — Check for Updates & Project Info

To update the app:

1. Open **About** in the sidebar.
2. Click **Check for updates**.
3. If there is a new version, click **Update now**, then close the app and open it again.

No **Update now** button? You installed the app with Nix or built it from source. Follow **How to update** on the same page.

**About** also has links to the website, the source code, and ways to support development:

![Hyprland Studio About tab](../assets/screenshots/about.png)

---

## Quick Troubleshooting

- **Icons look like missing boxes in Waybar:** Open **Universal Deps** and install **Nerd Fonts** (`ttf-jetbrains-mono-nerd` on Arch, `jetbrains-mono-fonts-all` on Fedora, `fonts-jetbrains-mono` on Debian/Ubuntu).
- **Black screen or invisible cursor on NVIDIA:** Enable **I have an NVIDIA graphics card** in **Instant Rices** before applying, and make sure `nvidia_drm.modeset=1` is enabled in your kernel parameters.
- **Want to test a dry run in the terminal first?**
  ```bash
  hyprland-studio --detect
  hyprland-studio --apply-builtin danny-orbital --dry-run
  hyprland-studio --plan-rice hyde-project
  ```
