/* ==========================================================================
   Hyprland Studio — Interactive Website Controller
   ========================================================================== */
(function () {
  "use strict";

  // --------------------------------------------------------------------------
  // 1. Data Definitions (Synced with Hyprland Studio Rust source)
  // --------------------------------------------------------------------------
  // Pages in language folders share these files, so paths start from this script.
  const ASSETS = new URL(".", document.currentScript.src).href;

  const SCREENS = {
    overview: {
      title: tr("Overview"),
      windowTitle: "Hyprland Studio — Overview",
      src: ASSETS + "assets/screenshots/overview.png",
      alt: "Hyprland Studio Overview tab screenshot",
      desc: tr("Auto-detects your Linux distribution, GPU (including NVIDIA Wayland tuning), and installed Hyprland stack with a readiness bar and 11-distro target switcher."),
      badges: [tr("System detection"), tr("Readiness tracker"), tr("11-distro switcher")],
    },
    instructions: {
      title: tr("Instructions & guide"),
      windowTitle: "Hyprland Studio — Instructions & guide",
      src: ASSETS + "assets/screenshots/instructions.png",
      alt: "Hyprland Studio Instructions & guide tab screenshot",
      desc: tr("Step-by-step walkthrough with copyable Hyprland installation commands for all 11 distros, safety rules, and the built-in CLI reference."),
      badges: [tr("Step-by-step guide"), tr("Per-distro commands"), tr("CLI cheatsheet")],
    },
    "github-rices": {
      title: tr("GitHub rices (27)"),
      windowTitle: "Hyprland Studio — GitHub rices (27)",
      src: ASSETS + "assets/screenshots/github-rices.png",
      alt: "Hyprland Studio GitHub rices tab screenshot",
      desc: tr("Filter 27 curated GitHub Hyprland projects by Quickshell, Waybar, AGS, NixOS Flake, or Material You, and inspect READMEs, file trees, and commit-pinned scripts."),
      badges: [tr("27 curated rices"), tr("Commit-pinned clones"), tr("Live repo previews")],
    },
    "instant-rices": {
      title: tr("Instant rices (7)"),
      windowTitle: "Hyprland Studio — Instant rices (7)",
      src: ASSETS + "assets/screenshots/instant-rices.png",
      alt: "Hyprland Studio Instant rices tab screenshot",
      desc: tr("Switch complete local Hyprland stacks (hyprland.conf or Lua 0.55+, Waybar, Wofi, Kitty, SwayNC, Fastfetch) in under a second with two-column diff previews."),
      badges: [tr("Under 1s switch"), tr("Two-column diffs"), tr("NVIDIA toggle")],
    },
    "universal-deps": {
      title: tr("Universal deps"),
      windowTitle: "Hyprland Studio — Universal deps",
      src: ASSETS + "assets/screenshots/universal-deps.png",
      alt: "Hyprland Studio Universal deps package matrix screenshot",
      desc: tr("Select from 26 Hyprland ecosystem tools mapped to pacman/AUR, nix, dnf/COPR, emerge, zypper, apt, xbps-install, apk, eopkg, or nix profile, plus NixOS module export."),
      badges: [tr("26 mapped tools"), tr("NixOS .nix export"), tr("Gentoo USE notes")],
    },
    backups: {
      title: tr("Backups & rollback"),
      windowTitle: "Hyprland Studio — Backups & rollback",
      src: ASSETS + "assets/screenshots/backups.png",
      alt: "Hyprland Studio Backups & rollback tab screenshot",
      desc: tr("Every rice installation captures a timestamped snapshot in ~/.local/share/hyprland-studio/backups/ before modifying a file, preserving symlinks for one-click restore."),
      badges: [tr("Auto snapshot"), tr("Symlink-safe restore"), tr("Manual checkpoints")],
    },
    about: {
      title: tr("About & updates"),
      windowTitle: "Hyprland Studio — About",
      src: ASSETS + "assets/screenshots/about.png",
      alt: "Hyprland Studio About tab screenshot",
      desc: tr("GitHub release update checker, detected system paths, MIT license details, and links to the repository and ArchEasy sister project."),
      badges: [tr("Release checker"), tr("MIT license"), tr("ArchEasy sister project")],
    },
  };

  const SCREEN_ORDER = Object.keys(SCREENS);

  const BUILTIN_RICES = [
    {
      id: "danny-orbital",
      name: "Danny's Orbital Hyprland",
      badge: tr("ArchEasy signature"),
      tagline: "Ported from ArchEasy — 15px rounded windows, 5/15 gaps, cyan-to-pink active border & glass Waybar.",
      description:
        tr("Danny's personal Hyprland desktop adapted for every Linux distro. Includes 15px rounding, Waybar, Wofi, Kitty, SwayNC, and Fastfetch — supports both universal hyprland.conf and Hyprland 0.55+ Lua."),
      barStyle: "floating",
      palette: ["#060a14", "#0b1222", "#33ccff", "#ff99c8"],
      gapsIn: 5,
      gapsOut: 15,
      rounding: 15,
      borderSize: 2,
      supportsLua: true,
    },
    {
      id: "catppuccin-mocha",
      name: "Catppuccin Mocha",
      badge: tr("Pastel dark"),
      tagline: "Soothing pastel mauve and lavender on rich mocha surfaces with pill-shaped Waybar and Wofi.",
      description:
        tr("Cohesive Catppuccin Mocha styling across Hyprland borders, Waybar, Wofi launcher, Kitty terminal, SwayNC notifications, and Fastfetch."),
      barStyle: "floating",
      palette: ["#11111b", "#1e1e2e", "#cba6f7", "#89b4fa"],
      gapsIn: 6,
      gapsOut: 14,
      rounding: 14,
      borderSize: 2,
      supportsLua: false,
    },
    {
      id: "tokyo-night-storm",
      name: "Tokyo Night Storm",
      badge: tr("Midnight indigo"),
      tagline: "Deep midnight indigo with electric blue and violet borders, translucent Kitty, and crisp Waybar.",
      description:
        tr("High-contrast developer legibility with deep indigo panels, electric blue active borders, and snappy bezier animations."),
      barStyle: "top",
      palette: ["#16161e", "#1f2335", "#7aa2f7", "#bb9af7"],
      gapsIn: 5,
      gapsOut: 12,
      rounding: 12,
      borderSize: 2,
      supportsLua: false,
    },
    {
      id: "gruvbox-material",
      name: "Gruvbox Material",
      badge: tr("Warm retro"),
      tagline: "Warm espresso and terracotta amber tones with crisp 8px corners and calm terminal contrast.",
      description:
        tr("Built for long coding sessions. Combines warm charcoal surfaces with amber and terracotta accents across Hyprland, Waybar, Wofi, Kitty, and SwayNC."),
      barStyle: "top",
      palette: ["#1d2021", "#282828", "#fabd2f", "#fe8019"],
      gapsIn: 5,
      gapsOut: 10,
      rounding: 8,
      borderSize: 2,
      supportsLua: false,
    },
    {
      id: "nordic-frost",
      name: "Nordic Frost",
      badge: tr("Polar night"),
      tagline: "Polar Night slate blues and Frost cyan with restrained animations and clean borders.",
      description:
        tr("Scandinavian palette built on Nord's Polar Night and Frost tones across Waybar, Wofi, Kitty, and SwayNC."),
      barStyle: "floating",
      palette: ["#242933", "#2e3440", "#88c0d0", "#81a1c1"],
      gapsIn: 6,
      gapsOut: 14,
      rounding: 12,
      borderSize: 2,
      supportsLua: false,
    },
    {
      id: "hyprminimal-zen",
      name: "HyprMinimal Zen",
      badge: tr("Monochrome minimal"),
      tagline: "Monochrome obsidian and sky accent with tight 4px gaps and fast tiling.",
      description:
        tr("Minimal 4px gaps, 1px hairline borders, compact island bar, and light animations suited for laptops and older GPUs."),
      barStyle: "island",
      palette: ["#09090b", "#18181b", "#e4e4e7", "#38bdf8"],
      gapsIn: 4,
      gapsOut: 8,
      rounding: 6,
      borderSize: 1,
      supportsLua: false,
    },
    {
      id: "tahoe-glass",
      name: "Tahoe Glass",
      badge: tr("macOS inspired"),
      tagline: "Graphite glass with a full-width menu bar, soft 14px corners and system blue & purple accents.",
      description:
        tr("An offline macOS Tahoe look inspired by the Lickintosh shell: translucent graphite panels, heavy blur, hairline borders and Apple-style accents. No Quickshell needed."),
      barStyle: "top",
      palette: ["#1c1c1e", "#2c2c2e", "#0a84ff", "#bf5af2"],
      gapsIn: 6,
      gapsOut: 14,
      rounding: 14,
      borderSize: 1,
      supportsLua: false,
    },
  ];

  const NIXOS_MODULE_SAMPLE = `# Generated by Hyprland Studio
# Import this file in /etc/nixos/configuration.nix:
#   imports = [ ./hyprland-studio.nix ];
# Then run: sudo nixos-rebuild switch
{ config, pkgs, ... }:

{
  programs.hyprland = {
    enable = true;
    xwayland.enable = true;
  };

  xdg.portal = {
    enable = true;
    extraPortals = [ pkgs.xdg-desktop-portal-gtk ];
  };

  security.polkit.enable = true;
  services.pipewire = {
    enable = true;
    alsa.enable = true;
    pulse.enable = true;
  };

  # Optional NVIDIA Wayland / Hyprland support (--nvidia)
  hardware.graphics.enable = true;
  services.xserver.videoDrivers = [ "nvidia" ];
  hardware.nvidia.modesetting.enable = true;

  environment.systemPackages = with pkgs; [
    brightnessctl cliphist curl git grim hyprpolkitagent
    kitty slurp swaynotificationcenter waybar wireplumber wl-clipboard wofi
  ];
}`;

  const DISTROS = [
    {
      id: "arch",
      short: "Arch",
      name: "Arch Linux (& derivatives)",
      pm: "pacman / AUR",
      primary: true,
      note: tr("Primary tested target (Arch, CachyOS, EndeavourOS, Manjaro, Garuda). Core packages come from extra; Quickshell, AGS, Caelestia, and Wallust use paru or yay."),
      coreCmd: `# Hyprland Studio core dependency plan for Arch Linux (& derivatives)
sudo pacman -Syu --needed -- brightnessctl cliphist curl git grim hyprland hyprpolkitagent kitty slurp swaync waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on Arch Linux
sudo pacman -S --needed git rust gtk4 libadwaita pkgconf
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "nixos",
      short: "NixOS",
      name: "NixOS",
      pm: "nix / nixos-rebuild",
      primary: false,
      note: tr("Experimental in Hyprland Studio. New to Nix? Follow the 3 numbered steps below in order — each one builds on the last."),
      coreCmd: `# NixOS — 3 steps, in order:

# STEP 1 — make the folder, then generate your config file into it
mkdir -p ~/.config/hyprland-studio
hyprland-studio --nixos-module --nvidia > ~/.config/hyprland-studio/hyprland-studio.nix

# STEP 2 — open /etc/nixos/configuration.nix (needs sudo to edit) and add
# this ONE line inside the existing "imports = [ ... ];" list near the top:
#
#     ./.config/hyprland-studio/hyprland-studio.nix
#   ^ or, if that's confusing, just paste the whole file's contents
#     straight into configuration.nix instead of importing it.

# STEP 3 — apply it
sudo nixos-rebuild switch


# ----------------------------------------------------------------------
# Optional: want to just try the apps first, without editing any files?
# This installs them to your user account only — nothing system-wide.
# One-time setup first: add this line inside configuration.nix, then
# run STEP 3 above once:
#     nix.settings.experimental-features = [ "nix-command" "flakes" ];
# Then:
nix profile install nixpkgs#brightnessctl nixpkgs#cliphist nixpkgs#curl nixpkgs#git nixpkgs#grim nixpkgs#hyprland nixpkgs#hyprpolkitagent nixpkgs#kitty nixpkgs#slurp nixpkgs#swaynotificationcenter nixpkgs#waybar nixpkgs#wireplumber nixpkgs#wl-clipboard nixpkgs#wofi nixpkgs#xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on NixOS — 2 steps:

# STEP 1 — borrow the build tools just for this (doesn't install anything
# permanently) and build + install to ~/.local/bin
nix-shell -p git cargo rustc pkg-config gtk4 libadwaita
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh

# STEP 2 — if typing "hyprland-studio" says command not found afterward,
# either run it with the full path:
~/.local/bin/hyprland-studio
# ...or add this line to configuration.nix, rebuild, then log out & back in:
#     environment.localBinInPath = true;`,
      nixosModule: NIXOS_MODULE_SAMPLE,
    },
    {
      id: "fedora",
      short: "Fedora",
      name: "Fedora Linux (Nobara, Ultramarine)",
      pm: "dnf / COPR",
      primary: false,
      note: tr("Fedora 40+ ships Hyprland in official repos. Companion Wayland tools (hyprlock, hypridle, hyprpaper, swww) use the maintained sdegler/hyprland COPR."),
      coreCmd: `# Hyprland Studio core dependency plan for Fedora Linux
sudo dnf copr enable -y sdegler/hyprland
sudo dnf install -y SwayNotificationCenter brightnessctl cliphist curl git grim hyprland kitty slurp waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland hyprpolkitagent`,
      buildCmd: `# Build Hyprland Studio from source on Fedora
sudo dnf install -y git rust cargo gtk4-devel libadwaita-devel pkgconf
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "gentoo",
      short: "Gentoo",
      name: "Gentoo Linux",
      pm: "emerge",
      primary: false,
      note: tr("Hyprland is in Gentoo's main tree (gui-wm/hyprland). Enables the GURU overlay for companion Wayland packages like cliphist, hyprpolkitagent, and swaync."),
      coreCmd: `# Hyprland Studio core dependency plan for Gentoo Linux
sudo eselect repository enable guru && sudo emaint sync -r guru
sudo emerge --ask --noreplace app-misc/brightnessctl dev-vcs/git gui-apps/grim gui-apps/slurp gui-apps/waybar gui-apps/wl-clipboard gui-apps/wofi gui-libs/xdg-desktop-portal-hyprland gui-wm/hyprland media-video/wireplumber net-misc/curl x11-terms/kitty app-misc/cliphist gui-apps/hyprpolkitagent gui-apps/swaync`,
      buildCmd: `# Build Hyprland Studio from source on Gentoo
sudo emerge --ask dev-vcs/git dev-lang/rust gui-libs/gtk gui-libs/libadwaita
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "opensuse",
      short: "openSUSE",
      name: "openSUSE Tumbleweed / Slowroll",
      pm: "zypper",
      primary: false,
      note: tr("Supported on Tumbleweed and Slowroll via zypper. Not supported on openSUSE Leap due to older Wayland and compiler libraries."),
      coreCmd: `# Hyprland Studio core dependency plan for openSUSE Tumbleweed
sudo zypper --non-interactive install SwayNotificationCenter brightnessctl cliphist curl git grim hyprland hyprpolkitagent kitty slurp waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on openSUSE Tumbleweed
sudo zypper in git rust cargo gtk4-devel libadwaita-devel pkg-config
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "debian",
      short: "Debian",
      name: "Debian (Testing / Trixie / Sid)",
      pm: "apt",
      primary: false,
      note: tr("Requires Debian Trixie (testing) or Sid (unstable). Bookworm lacks the modern Wayland and compiler libraries required by Hyprland."),
      coreCmd: `# Hyprland Studio core dependency plan for Debian Testing / Sid
sudo apt update
sudo apt install -y brightnessctl cliphist curl git grim hyprland kitty policykit-1-gnome slurp sway-notification-center waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on Debian
sudo apt install -y git cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "ubuntu",
      short: "Ubuntu",
      name: "Ubuntu (24.10+)",
      pm: "apt",
      primary: false,
      note: tr("Available in Ubuntu 24.10+ universe repos. On Ubuntu 24.04 LTS, use JaKooLit's Ubuntu-Hyprland installer inside Hyprland Studio or the Nix fallback."),
      coreCmd: `# Hyprland Studio core dependency plan for Ubuntu 24.10+
sudo add-apt-repository -y universe && sudo apt update
sudo apt install -y brightnessctl cliphist curl git grim hyprland kitty policykit-1-gnome slurp sway-notification-center waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on Ubuntu
sudo apt install -y git cargo rustc libgtk-4-dev libadwaita-1-dev pkg-config
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "void",
      short: "Void",
      name: "Void Linux",
      pm: "xbps",
      primary: false,
      note: tr("Configures the community Makrennel/hyprland-void binary repository for xbps-install on Void glibc (announced explicitly before adding)."),
      coreCmd: `# Hyprland Studio core dependency plan for Void Linux
echo 'repository=https://raw.githubusercontent.com/Makrennel/hyprland-void/repository-x86_64-glibc' | sudo tee /etc/xbps.d/hyprland-void.conf
sudo xbps-install -Sy SwayNotificationCenter Waybar brightnessctl cliphist curl git grim kitty slurp wireplumber wl-clipboard wofi hyprland hyprpolkitagent xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on Void Linux
sudo xbps-install -Sy git rust cargo gtk4-devel libadwaita-devel pkg-config
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "alpine",
      short: "Alpine",
      name: "Alpine Linux (Edge)",
      pm: "apk",
      primary: false,
      note: tr("Requires Alpine Edge with community and testing repositories enabled, plus seatd or elogind for Wayland session permissions."),
      coreCmd: `# Hyprland Studio core dependency plan for Alpine Linux (Edge)
sudo apk add brightnessctl cliphist curl git grim hyprland kitty polkit-gnome slurp waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland swaync`,
      buildCmd: `# Build Hyprland Studio from source on Alpine Edge
sudo apk add git rust cargo gtk4.0-dev libadwaita-dev pkgconf
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "solus",
      short: "Solus",
      name: "Solus",
      pm: "eopkg",
      primary: false,
      note: tr("Supported via eopkg on Solus rolling release. Newer shells such as Quickshell or AGS may require building from source or Nix."),
      coreCmd: `# Hyprland Studio core dependency plan for Solus
sudo eopkg install -y brightnessctl cliphist curl git grim hyprland kitty polkit-gnome slurp swaync waybar wireplumber wl-clipboard wofi xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio from source on Solus
sudo eopkg install -y git rust libgtk-4-devel libadwaita-devel pkg-config
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
    {
      id: "nix",
      short: "Nix fallback",
      name: "Any distro (Nix package manager)",
      pm: "nix profile",
      primary: false,
      note: tr("Recommended by the Hyprland Wiki for distros with older system libraries: installs isolated Hyprland packages via Nix without disturbing host libraries."),
      coreCmd: `# Universal Nix profile plan (works on most Linux distros)
nix profile install nixpkgs#brightnessctl nixpkgs#cliphist nixpkgs#curl nixpkgs#git nixpkgs#grim nixpkgs#hyprland nixpkgs#hyprpolkitagent nixpkgs#kitty nixpkgs#slurp nixpkgs#swaync nixpkgs#waybar nixpkgs#wireplumber nixpkgs#wl-clipboard nixpkgs#wofi nixpkgs#xdg-desktop-portal-hyprland`,
      buildCmd: `# Build Hyprland Studio inside a Nix shell on any distro
nix-shell -p git cargo rustc pkg-config gtk4 libadwaita
git clone https://github.com/danny19862025/hyprland-studio.git
cd hyprland-studio && ./scripts/install-desktop.sh`,
    },
  ];

  // --------------------------------------------------------------------------
  // 2. Subtle Tactile Click Sound (Matches Desktop App)
  // --------------------------------------------------------------------------
  let soundEnabled = localStorage.getItem("hs_sound") !== "off";
  let audioCtx = null;

  function playClickSound() {
    if (!soundEnabled) return;
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtx) return;
      if (!audioCtx) audioCtx = new AudioCtx();
      if (audioCtx.state === "suspended") audioCtx.resume();

      const now = audioCtx.currentTime;
      const osc = audioCtx.createOscillator();
      const gain = audioCtx.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(640, now);
      osc.frequency.exponentialRampToValueAtTime(220, now + 0.036);

      gain.gain.setValueAtTime(0.05, now);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.04);

      osc.connect(gain);
      gain.connect(audioCtx.destination);
      osc.start(now);
      osc.stop(now + 0.042);
    } catch (_) {
      // Ignore audio errors when autoplay is restricted
    }
  }

  // --------------------------------------------------------------------------
  // 3. Toast & Clipboard Utilities
  // --------------------------------------------------------------------------
  let toastTimer = null;
  function showToast(msg) {
    const el = document.getElementById("toast");
    if (!el) return;
    el.textContent = msg;
    el.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      el.hidden = true;
    }, 2400);
  }

  async function copyText(text, btn) {
    playClickSound();
    try {
      await navigator.clipboard.writeText(text);
    } catch (_) {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      document.body.removeChild(ta);
    }
    if (btn) {
      const span = btn.querySelector("span") || btn;
      const orig = span.textContent;
      btn.classList.add("copied");
      span.textContent = tr("Copied");
      setTimeout(() => {
        btn.classList.remove("copied");
        span.textContent = orig;
      }, 1500);
    }
    showToast("Copied command to clipboard");
  }

  function formatStars(n) {
    if (n >= 1000) return (n / 1000).toFixed(1) + "k";
    return String(n);
  }

  function escapeHtml(str) {
    return String(str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  // --------------------------------------------------------------------------
  // 4. Theme, Sound, Mobile Drawer & Active Nav Tracking
  // --------------------------------------------------------------------------
  function initChrome() {
    const savedTheme = localStorage.getItem("hs_theme") || "dark";
    document.documentElement.setAttribute("data-theme", savedTheme);

    const themeBtn = document.getElementById("themeToggleBtn");
    themeBtn?.addEventListener("click", () => {
      playClickSound();
      const current = document.documentElement.getAttribute("data-theme");
      const next = current === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      localStorage.setItem("hs_theme", next);
      showToast(next === "dark" ? "Switched to dark theme" : "Switched to light theme");
    });

    const soundBtn = document.getElementById("soundToggleBtn");
    if (soundBtn) {
      soundBtn.setAttribute("aria-pressed", String(soundEnabled));
      soundBtn.addEventListener("click", () => {
        soundEnabled = !soundEnabled;
        localStorage.setItem("hs_sound", soundEnabled ? "on" : "off");
        soundBtn.setAttribute("aria-pressed", String(soundEnabled));
        if (soundEnabled) playClickSound();
        showToast(soundEnabled ? "Click sound enabled" : "Click sound muted");
      });
    }

    const mobileBtn = document.getElementById("mobileMenuBtn");
    const drawer = document.getElementById("mobileDrawer");
    mobileBtn?.addEventListener("click", () => {
      playClickSound();
      const open = drawer.hidden;
      drawer.hidden = !open;
      mobileBtn.setAttribute("aria-expanded", String(open));
    });
    drawer?.querySelectorAll("a").forEach((a) => {
      a.addEventListener("click", () => {
        drawer.hidden = true;
        mobileBtn?.setAttribute("aria-expanded", "false");
      });
    });

    document.addEventListener("click", (e) => {
      const btn = e.target.closest("[data-copy-target]");
      if (!btn) return;
      const targetEl = document.getElementById(btn.getAttribute("data-copy-target"));
      if (targetEl) copyText(targetEl.textContent.trim(), btn);
    });

    const sections = Array.from(document.querySelectorAll("main section[id]"));
    const navLinks = Array.from(document.querySelectorAll(".nav-links a"));

    const onScroll = () => {
      let currentId = "";
      const y = window.scrollY + 140;
      for (const sec of sections) {
        if (sec.offsetTop <= y) currentId = sec.id;
      }
      navLinks.forEach((a) => {
        a.classList.toggle("active", a.getAttribute("href") === "#" + currentId);
      });
    };

    window.addEventListener("scroll", onScroll, { passive: true });
    onScroll();
  }

  // --------------------------------------------------------------------------
  // 5. Interactive 7-Tab App Showcase + Fullscreen Lightbox
  // --------------------------------------------------------------------------
  let activeScreenKey = "overview";

  function selectScreen(key) {
    const info = SCREENS[key];
    if (!info) return;
    activeScreenKey = key;

    document.querySelectorAll("#showcaseTabs .showcase-tab").forEach((btn) => {
      const on = btn.dataset.screen === key;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", String(on));
    });

    const img = document.getElementById("showcaseImg");
    const winTitle = document.getElementById("showcaseWindowTitle");
    const capTitle = document.getElementById("showcaseCaptionTitle");
    const capDesc = document.getElementById("showcaseCaptionDesc");
    const badges = document.getElementById("showcaseBadges");

    if (img) {
      img.style.opacity = "0.4";
      img.src = info.src;
      img.alt = info.alt;
      img.onload = () => {
        img.style.opacity = "1";
      };
      requestAnimationFrame(() => {
        img.style.opacity = "1";
      });
    }
    if (winTitle) winTitle.textContent = info.windowTitle;
    if (capTitle) capTitle.textContent = info.title;
    if (capDesc) capDesc.textContent = info.desc;
    if (badges) {
      badges.innerHTML = info.badges
        .map((label) => `<span class="tag">${escapeHtml(label)}</span>`)
        .join("");
    }
  }

  function initShowcase() {
    document.querySelectorAll("#showcaseTabs .showcase-tab").forEach((btn) => {
      btn.addEventListener("click", () => {
        playClickSound();
        selectScreen(btn.dataset.screen);
      });
    });

    const backdrop = document.getElementById("lightboxBackdrop");
    const lbImg = document.getElementById("lightboxImg");
    const lbCap = document.getElementById("lightboxCaption");

    function renderLightbox() {
      const info = SCREENS[activeScreenKey];
      if (!info) return;
      lbImg.src = info.src;
      lbImg.alt = info.alt;
      lbCap.textContent = `${info.windowTitle} (${SCREEN_ORDER.indexOf(activeScreenKey) + 1} / ${SCREEN_ORDER.length})`;
    }

    function openLightbox(forceKey) {
      playClickSound();
      if (forceKey && SCREENS[forceKey]) selectScreen(forceKey);
      renderLightbox();
      backdrop.hidden = false;
      document.body.style.overflow = "hidden";
    }

    function closeLightbox() {
      backdrop.hidden = true;
      document.body.style.overflow = "";
    }

    function stepLightbox(delta) {
      playClickSound();
      const idx = (SCREEN_ORDER.indexOf(activeScreenKey) + delta + SCREEN_ORDER.length) % SCREEN_ORDER.length;
      selectScreen(SCREEN_ORDER[idx]);
      renderLightbox();
    }

    document.getElementById("heroShotBtn")?.addEventListener("click", () => openLightbox("overview"));
    document.getElementById("showcaseImageBtn")?.addEventListener("click", () => openLightbox());
    document.getElementById("openLightboxBtn")?.addEventListener("click", () => openLightbox());
    document.getElementById("lightboxCloseBtn")?.addEventListener("click", closeLightbox);
    document.getElementById("lightboxPrevBtn")?.addEventListener("click", () => stepLightbox(-1));
    document.getElementById("lightboxNextBtn")?.addEventListener("click", () => stepLightbox(1));
    backdrop?.addEventListener("click", (e) => {
      if (e.target === backdrop) closeLightbox();
    });

    document.addEventListener("keydown", (e) => {
      if (!backdrop.hidden) {
        if (e.key === "Escape") closeLightbox();
        else if (e.key === "ArrowLeft") stepLightbox(-1);
        else if (e.key === "ArrowRight") stepLightbox(1);
      }
    });
  }

  // --------------------------------------------------------------------------
  // 6. Top 25 GitHub Hyprland Rices Explorer + Detail Modal
  // --------------------------------------------------------------------------
  const githubRices = Array.isArray(window.HYPRLAND_STUDIO_GITHUB_RICES)
    ? window.HYPRLAND_STUDIO_GITHUB_RICES.map((r) => ({ ...r }))
    : [];

  let riceFilter = "All";
  let riceQuery = "";
  let riceSort = "stars";
  let showAllRices = false;

  function buildDesktopMockupHtml(palette, barStyle) {
    const [bg, surface, a1, a2] = palette && palette.length >= 4
      ? palette
      : ["#141415", "#19191b", "#38bdf8", "#a1a1a6"];
    const styleCls = `bar-${barStyle || "floating"}`;

    return `
      <div class="rice-mockup ${styleCls}" style="background: ${bg};">
        <div class="mock-bar" style="background: ${surface}; border: 1px solid ${a1}44;">
          <div class="mock-dots">
            <span class="mock-dot" style="background:${a1};"></span>
            <span class="mock-dot" style="background:${a2};"></span>
            <span class="mock-dot" style="background:${a1}55;"></span>
          </div>
          <div class="mock-dots">
            <span class="mock-dot" style="background:rgba(255,255,255,0.28);"></span>
          </div>
        </div>
        <div class="mock-windows">
          <div class="mock-win" style="background:${surface}; border: 1.5px solid ${a1};">
            <span class="mock-line" style="width:52%; background:${a1};"></span>
            <span class="mock-line" style="width:82%; background:rgba(255,255,255,0.24);"></span>
            <span class="mock-line" style="width:66%; background:rgba(255,255,255,0.16);"></span>
            <span class="mock-line" style="width:45%; background:${a2}99;"></span>
          </div>
          <div class="mock-win" style="background:${surface}; border: 1px solid rgba(255,255,255,0.12);">
            <span class="mock-line" style="width:64%; background:${a2};"></span>
            <span class="mock-line" style="width:76%; background:rgba(255,255,255,0.18);"></span>
            <span class="mock-line" style="width:55%; background:rgba(255,255,255,0.12);"></span>
          </div>
        </div>
      </div>
    `;
  }

  function renderRiceGrid() {
    const grid = document.getElementById("riceGrid");
    const countEl = document.getElementById("riceResultCount");
    const moreWrap = document.getElementById("catalogMoreWrap");
    const moreBtn = document.getElementById("toggleAllRicesBtn");
    if (!grid) return;

    const q = riceQuery.trim().toLowerCase();
    let list = githubRices.filter((r) => {
      if (riceFilter !== "All" && !(r.tags || []).includes(riceFilter)) return false;
      if (!q) return true;
      const hay = [
        r.name,
        r.author,
        r.repo,
        r.shell_engine,
        r.category,
        r.tagline,
        ...(r.tags || []),
        ...(r.native_distros || []),
      ]
        .join(" ")
        .toLowerCase();
      return hay.includes(q);
    });

    if (riceSort === "stars") {
      list.sort((a, b) => b.stars - a.stars);
    } else if (riceSort === "distros") {
      list.sort((a, b) => (b.native_distros?.length || 0) - (a.native_distros?.length || 0) || b.stars - a.stars);
    } else if (riceSort === "name") {
      list.sort((a, b) => a.name.localeCompare(b.name));
    }

    const isFiltered = riceFilter !== "All" || q.length > 0;
    const limit = showAllRices || isFiltered ? list.length : Math.min(9, list.length);
    const visible = list.slice(0, limit);

    if (countEl) {
      countEl.textContent = tr("Showing {a} of {b} matching rices ({c} total)").replace("{a}", visible.length).replace("{b}", list.length).replace("{c}", githubRices.length);
    }

    if (moreWrap && moreBtn) {
      if (isFiltered || list.length <= 9) {
        moreWrap.hidden = true;
      } else {
        moreWrap.hidden = false;
        moreBtn.textContent = showAllRices ? tr("Show fewer rices") : tr("Show all {n} rices").replace("{n}", list.length);
      }
    }

    if (visible.length === 0) {
      grid.innerHTML = `<div class="empty-state">${tr("No Hyprland rices matched. Clear the filter or search for Quickshell, Waybar, or NixOS.")}</div>`;
      return;
    }

    grid.innerHTML = visible
      .map((r) => {
        const swatches = (r.palette || [])
          .map((c) => `<span class="swatch" style="background:${escapeHtml(c)};" title="${escapeHtml(c)}"></span>`)
          .join("");
        const distros = (r.native_distros || [])
          .slice(0, 3)
          .map((d) => `<span class="mini-pill">${escapeHtml(d)}</span>`)
          .join("");
        const extraDistros =
          (r.native_distros || []).length > 3
            ? `<span class="mini-pill">+${r.native_distros.length - 3}</span>`
            : "";
        const engineTag = `<span class="mini-pill">${escapeHtml(r.shell_engine)}</span>`;
        const pinBadge = Object.keys(r.pins || {}).length
          ? `<span class="mini-pill pin-ok">${tr("Pinned")}</span>`
          : "";
        const archBadge = r.archived
          ? `<span class="mini-pill archived-tag">${tr("Archived")}</span>`
          : "";

        return `
          <article class="rice-card">
            <div class="rice-thumb" data-open-rice="${escapeHtml(r.id)}" role="button" tabindex="0" aria-label="Preview ${escapeHtml(r.name)}">
              ${buildDesktopMockupHtml(r.palette, r.bar_style)}
              <div class="rice-palette-bar" aria-label="Color palette">${swatches}</div>
            </div>

            <div class="rice-body">
              <div class="rice-head">
                <h3>${escapeHtml(r.name)}</h3>
                <span class="rice-stars">${tr("{n} stars").replace("{n}", formatStars(r.stars))}</span>
              </div>
              <span class="rice-repo">${escapeHtml(r.repo)}</span>

              <p class="rice-tagline">${escapeHtml(tr(r.tagline))}</p>

              <div class="rice-meta-pills">
                ${engineTag}${distros}${extraDistros}${pinBadge}${archBadge}
              </div>

              <div class="rice-actions">
                <button class="btn btn-secondary btn-sm" type="button" data-open-rice="${escapeHtml(r.id)}">
                  ${tr("Preview & script")}
                </button>
                <a
                  href="https://github.com/${encodeURI(r.repo)}"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="text-link"
                  title="Open ${escapeHtml(r.repo)} on GitHub"
                >
                  GitHub
                </a>
              </div>
            </div>
          </article>
        `;
      })
      .join("");
  }

  function openRiceModal(riceId) {
    const rice = githubRices.find((r) => r.id === riceId);
    if (!rice) return;
    playClickSound();

    const backdrop = document.getElementById("riceModalBackdrop");
    document.getElementById("riceModalTitle").textContent = rice.name;
    document.getElementById("riceModalStars").textContent = tr("{n} stars").replace("{n}", formatStars(rice.stars));
    document.getElementById("riceModalArchived").hidden = !rice.archived;
    document.getElementById("riceModalRepoLine").textContent = `${rice.repo} · ${rice.shell_engine} · ${rice.category}`;
    document.getElementById("riceModalDescription").textContent = rice.description;
    document.getElementById("riceModalGhLink").href = `https://github.com/${rice.repo}`;
    document.getElementById("riceModalDryRun").textContent = `hyprland-studio --plan-rice ${rice.id}`;

    const hero = document.getElementById("riceModalPreviewHero");
    const realShot = (rice.preview_images || []).find(
      (u) => u && !u.includes("opengraph.githubassets.com")
    );
    hero.innerHTML = buildDesktopMockupHtml(rice.palette, rice.bar_style);
    if (realShot) {
      const img = document.createElement("img");
      img.src = realShot;
      img.alt = `${rice.name} preview`;
      img.onerror = () => img.remove();
      hero.appendChild(img);
    }

    document.getElementById("riceModalHighlights").innerHTML = (rice.highlights || [])
      .map((h) => `<li>${escapeHtml(h)}</li>`)
      .join("");

    document.getElementById("riceModalDistros").innerHTML = (rice.native_distros || [])
      .map((d) => `<span class="tag">${escapeHtml(d)}</span>`)
      .join("");
    document.getElementById("riceModalDeps").innerHTML = (rice.dependencies || [])
      .map((d) => `<span class="mini-pill">${escapeHtml(d)}</span>`)
      .join("");

    const pinEntries = Object.entries(rice.pins || {});
    const pinMetaEl = document.getElementById("riceModalPinMeta");
    if (pinEntries.length > 0) {
      const shortSha = pinEntries[0][1].slice(0, 10);
      pinMetaEl.textContent = ` · commit ${shortSha}${rice.pinned_on ? ` (reviewed ${rice.pinned_on})` : ""}`;
    } else {
      pinMetaEl.textContent = "";
    }

    const distroCmds = rice.distro_commands || {};
    const cmdEntries = [["default", rice.default_command], ...Object.entries(distroCmds)];
    const uniqueCmds = [];
    const seenKeys = new Set();
    for (const [k, v] of cmdEntries) {
      if (!v || seenKeys.has(k)) continue;
      seenKeys.add(k);
      uniqueCmds.push([k, v]);
    }

    const switchEl = document.getElementById("riceModalDistroSwitch");
    const cmdCodeEl = document.getElementById("riceModalCommand");
    switchEl.innerHTML = uniqueCmds
      .map(
        ([k], idx) =>
          `<button type="button" class="modal-distro-btn ${idx === 0 ? "active" : ""}" data-cmd-idx="${idx}">${escapeHtml(k === "default" ? "Default" : k)}</button>`
      )
      .join("");
    cmdCodeEl.textContent = uniqueCmds[0] ? uniqueCmds[0][1] : "";

    switchEl.querySelectorAll(".modal-distro-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        playClickSound();
        const idx = Number(btn.dataset.cmdIdx);
        switchEl.querySelectorAll(".modal-distro-btn").forEach((b) => b.classList.toggle("active", b === btn));
        cmdCodeEl.textContent = uniqueCmds[idx][1];
      });
    });

    backdrop.hidden = false;
    document.body.style.overflow = "hidden";
  }

  function closeRiceModal() {
    const backdrop = document.getElementById("riceModalBackdrop");
    if (!backdrop || backdrop.hidden) return;
    backdrop.hidden = true;
    document.body.style.overflow = "";
  }

  async function refreshLiveStars() {
    const btn = document.getElementById("refreshStarsBtn");
    if (!btn) return;
    playClickSound();
    btn.disabled = true;
    const span = btn.querySelector("span");
    span.textContent = tr("Refreshing…");

    let updated = 0;
    const topSlice = githubRices.slice(0, 8);
    await Promise.all(
      topSlice.map(async (rice) => {
        try {
          const res = await fetch(`https://api.github.com/repos/${rice.repo}`, {
            headers: { Accept: "application/vnd.github+json" },
          });
          if (!res.ok) return;
          const data = await res.json();
          if (typeof data.stargazers_count === "number") {
            rice.stars = data.stargazers_count;
            updated++;
          }
        } catch (_) {
          // Graceful fallback when offline or rate limited
        }
      })
    );

    btn.disabled = false;
    span.textContent = tr("Refresh stars");
    if (updated > 0) {
      renderRiceGrid();
      showToast(tr("Refreshed live GitHub stars for {n} repos").replace("{n}", updated));
    } else {
      showToast(tr("Using bundled star counts (GitHub API unavailable or rate-limited)"));
    }
  }

  function initRiceCatalog() {
    renderRiceGrid();

    const searchInput = document.getElementById("riceSearchInput");
    searchInput?.addEventListener("input", (e) => {
      riceQuery = e.target.value;
      renderRiceGrid();
    });

    document.getElementById("riceSortSelect")?.addEventListener("change", (e) => {
      playClickSound();
      riceSort = e.target.value;
      renderRiceGrid();
    });

    document.querySelectorAll("#riceFilterChips .chip").forEach((chip) => {
      chip.addEventListener("click", () => {
        playClickSound();
        riceFilter = chip.dataset.filter;
        document.querySelectorAll("#riceFilterChips .chip").forEach((c) => c.classList.toggle("active", c === chip));
        renderRiceGrid();
      });
    });

    document.getElementById("toggleAllRicesBtn")?.addEventListener("click", () => {
      playClickSound();
      showAllRices = !showAllRices;
      renderRiceGrid();
    });

    document.getElementById("refreshStarsBtn")?.addEventListener("click", refreshLiveStars);

    const grid = document.getElementById("riceGrid");
    grid?.addEventListener("click", (e) => {
      const trigger = e.target.closest("[data-open-rice]");
      if (trigger) openRiceModal(trigger.getAttribute("data-open-rice"));
    });
    grid?.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        const trigger = e.target.closest("[data-open-rice]");
        if (trigger) {
          e.preventDefault();
          openRiceModal(trigger.getAttribute("data-open-rice"));
        }
      }
    });

    const backdrop = document.getElementById("riceModalBackdrop");
    document.getElementById("closeRiceModalBtn")?.addEventListener("click", closeRiceModal);
    document.getElementById("closeRiceModalFootBtn")?.addEventListener("click", closeRiceModal);
    backdrop?.addEventListener("click", (e) => {
      if (e.target === backdrop) closeRiceModal();
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") closeRiceModal();
    });
  }

  // --------------------------------------------------------------------------
  // 7. Interactive 6 Instant Offline Rices Live Simulator
  // --------------------------------------------------------------------------
  let activeBuiltinId = BUILTIN_RICES[0].id;

  function renderInstantPreview(rice) {
    activeBuiltinId = rice.id;

    document.querySelectorAll("#instantRiceList .instant-item").forEach((btn) => {
      const active = btn.dataset.builtinId === rice.id;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-selected", String(active));
    });

    const sim = document.getElementById("simDesktop");
    if (sim) {
      sim.style.setProperty("--sim-bg", rice.palette[0]);
      sim.style.setProperty("--sim-surface", rice.palette[1]);
      sim.style.setProperty("--sim-a1", rice.palette[2]);
      sim.style.setProperty("--sim-a2", rice.palette[3]);
      sim.style.setProperty("--sim-radius", rice.rounding + "px");
      sim.style.setProperty("--sim-gap", Math.max(8, rice.gapsOut) + "px");
      sim.style.setProperty("--sim-border", rice.borderSize + "px");
      sim.className = `sim-desktop style-${rice.barStyle}`;
    }

    document.getElementById("simBarTitle").textContent = `Hyprland · ${rice.name}`;
    document.getElementById("simFetchTheme").textContent = rice.name;
    document.getElementById("simFormatBadge").textContent = rice.supportsLua
      ? "Universal .conf + Lua 0.55+"
      : "Universal hyprland.conf";

    document.getElementById("simSwatches").innerHTML = rice.palette
      .map((c) => `<span style="background:${c};" title="${c}"></span>`)
      .join("");

    document.getElementById("simConfigSnippet").textContent =
      `general {\n` +
      `  gaps_in = ${rice.gapsIn}\n` +
      `  gaps_out = ${rice.gapsOut}\n` +
      `  border_size = ${rice.borderSize}\n` +
      `  col.active_border = rgb(${rice.palette[2].slice(1)}) rgb(${rice.palette[3].slice(1)}) 45deg\n` +
      `}\ndecoration { rounding = ${rice.rounding} }`;

    document.getElementById("instantDetailName").textContent = rice.name;
    document.getElementById("instantDetailBadge").textContent = rice.badge;
    document.getElementById("instantDetailDesc").textContent = rice.description;

    const chips = [
      `Waybar: ${rice.barStyle}`,
      `${tr("Rounding")}: ${rice.rounding}px`,
      `${tr("Gaps")}: ${rice.gapsIn}/${rice.gapsOut}px`,
      `${tr("Border")}: ${rice.borderSize}px`,
      ...(rice.supportsLua ? ["Hyprland 0.55+ Lua"] : []),
    ];
    document.getElementById("instantSpecChips").innerHTML = chips
      .map((lbl) => `<span class="tag">${escapeHtml(lbl)}</span>`)
      .join("");

    updateInstantCli();
  }

  function updateInstantCli() {
    const dryRun = document.getElementById("instantDryRunToggle")?.checked;
    const cmd = `hyprland-studio --apply-builtin ${activeBuiltinId}${dryRun ? " --dry-run" : ""}`;
    const el = document.getElementById("instantCliCmd");
    if (el) el.textContent = cmd;
  }

  function initInstantStudio() {
    const listEl = document.getElementById("instantRiceList");
    if (!listEl) return;

    listEl.innerHTML = BUILTIN_RICES.map((r, i) => {
      const sw = r.palette
        .map((c) => `<span class="swatch" style="background:${c};"></span>`)
        .join("");
      return `
        <button class="instant-item ${i === 0 ? "active" : ""}" type="button" role="option" aria-selected="${i === 0}" data-builtin-id="${r.id}">
          <div class="instant-item-top">
            <span class="instant-item-name">${escapeHtml(r.name)}</span>
            <span class="instant-swatches">${sw}</span>
          </div>
          <span class="instant-item-badge">${escapeHtml(r.badge)} · ${r.rounding}px · ${r.barStyle} bar</span>
        </button>
      `;
    }).join("");

    listEl.querySelectorAll(".instant-item").forEach((btn) => {
      btn.addEventListener("click", () => {
        playClickSound();
        const found = BUILTIN_RICES.find((r) => r.id === btn.dataset.builtinId);
        if (found) renderInstantPreview(found);
      });
    });

    document.getElementById("instantDryRunToggle")?.addEventListener("change", () => {
      playClickSound();
      updateInstantCli();
    });

    renderInstantPreview(BUILTIN_RICES[0]);
  }

  // --------------------------------------------------------------------------
  // 8. Interactive 11-Distro Command Matrix
  // --------------------------------------------------------------------------
  let activeDistroId = "arch";
  let activeDistroCmdMode = "core";

  function renderDistroPanel() {
    const d = DISTROS.find((x) => x.id === activeDistroId) || DISTROS[0];

    document.querySelectorAll("#distroSelector .distro-pill").forEach((btn) => {
      const on = btn.dataset.distroId === d.id;
      btn.classList.toggle("active", on);
      btn.setAttribute("aria-selected", String(on));
    });

    document.getElementById("distroName").textContent = d.name;
    const tierEl = document.getElementById("distroTierBadge");
    if (d.primary) {
      tierEl.textContent = tr("Primary · Tested");
      tierEl.className = "tag tag-ok";
    } else {
      tierEl.textContent = tr("Experimental");
      tierEl.className = "tag tag-warn";
    }
    document.getElementById("distroPmBadge").textContent = d.pm;
    document.getElementById("distroWikiNote").textContent = d.note;

    const nixTab = document.getElementById("nixosModuleTabBtn");
    if (nixTab) {
      nixTab.hidden = !d.nixosModule;
      if (!d.nixosModule && activeDistroCmdMode === "nixos") {
        activeDistroCmdMode = "core";
      }
    }

    document.querySelectorAll(".distro-cmd-tabs .cmd-tab").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.cmdMode === activeDistroCmdMode);
    });

    let cmdText = d.coreCmd;
    if (activeDistroCmdMode === "build") cmdText = d.buildCmd;
    else if (activeDistroCmdMode === "nixos" && d.nixosModule) cmdText = d.nixosModule;

    document.getElementById("distroCmdCode").textContent = cmdText;
    document.getElementById("distroFootHint").innerHTML =
      tr("Run {command} in your terminal to inspect this plan.").replace("{command}", `<code>hyprland-studio --plan-deps ${escapeHtml(d.id)}</code>`);
  }

  const DISTRO_ICONS = {
    arch: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M11.39.605C10.376 3.092 9.764 4.72 8.635 7.132c.693.734 1.543 1.589 2.923 2.554-1.484-.61-2.496-1.224-3.252-1.86C6.86 10.842 4.596 15.138 0 23.395c3.612-2.085 6.412-3.37 9.021-3.862a6.61 6.61 0 01-.171-1.547l.003-.115c.058-2.315 1.261-4.095 2.687-3.973 1.426.12 2.534 2.096 2.478 4.409a6.52 6.52 0 01-.146 1.243c2.58.505 5.352 1.787 8.914 3.844-.702-1.293-1.33-2.459-1.929-3.57-.943-.73-1.926-1.682-3.933-2.713 1.38.359 2.367.772 3.137 1.234-6.09-11.334-6.582-12.84-8.67-17.74z"/></svg>',
    nixos: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M7.352 1.592l-1.364.002L5.32 2.75l1.557 2.713-3.137-.008-1.32 2.34H14.11l-1.353-2.332-3.192-.006-2.214-3.865zm6.175 0l-2.687.025 5.846 10.127 1.341-2.34-1.59-2.765 2.24-3.85-.683-1.182h-1.336l-1.57 2.705-1.56-2.72zm6.887 4.195l-5.846 10.125 2.696-.008 1.601-2.76 4.453.016.682-1.183-.666-1.157-3.13-.008L21.778 8.1l-1.365-2.313zM9.432 8.086l-2.696.008-1.601 2.76-4.453-.016L0 12.02l.666 1.157 3.13.008-1.575 2.71 1.365 2.315L9.432 8.086zM7.33 12.25l-.006.01-.002-.004-1.342 2.34 1.59 2.765-2.24 3.85.684 1.182H7.35l.004-.006h.001l1.567-2.698 1.558 2.72 2.688-.026-.004-.006h.01L7.33 12.25zm2.55 3.93l1.354 2.332 3.192.006 2.215 3.865 1.363-.002.668-1.156-1.557-2.713 3.137.008 1.32-2.34H9.881Z"/></svg>',
    fedora: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M12.001 0C5.376 0 .008 5.369.004 11.992H.002v9.287h.002A2.726 2.726 0 0 0 2.73 24h9.275c6.626-.004 11.993-5.372 11.993-11.997C23.998 5.375 18.628 0 12 0zm2.431 4.94c2.015 0 3.917 1.543 3.917 3.671 0 .197.001.395-.03.619a1.002 1.002 0 0 1-1.137.893 1.002 1.002 0 0 1-.842-1.175 2.61 2.61 0 0 0 .013-.337c0-1.207-.987-1.672-1.92-1.672-.934 0-1.775.784-1.777 1.672.016 1.027 0 2.046 0 3.07l1.732-.012c1.352-.028 1.368 2.009.016 1.998l-1.748.013c-.004.826.006.677.002 1.093 0 0 .015 1.01-.016 1.776-.209 2.25-2.124 4.046-4.424 4.046-2.438 0-4.448-1.993-4.448-4.437.073-2.515 2.078-4.492 4.603-4.469l1.409-.01v1.996l-1.409.013h-.007c-1.388.04-2.577.984-2.6 2.47a2.438 2.438 0 0 0 2.452 2.439c1.356 0 2.441-.987 2.441-2.437l-.001-7.557c0-.14.005-.252.02-.407.23-1.848 1.883-3.256 3.754-3.256z"/></svg>',
    gentoo: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M9.94 0a7.31 7.31 0 00-1.26.116c-4.344.795-7.4 4.555-7.661 7.031-.126 1.215.53 2.125.89 2.526.977 1.085 2.924 1.914 4.175 2.601-1.81 1.543-2.64 2.296-3.457 3.154C1.403 16.712.543 18.125.54 19.138c0 .325-.053 1.365.371 2.187.16.309.613 1.338 1.98 2.109.874.494 2.119.675 3.337.501 3.772-.538 8.823-3.737 12.427-6.716 2.297-1.9 3.977-3.739 4.462-4.644.39-.731.434-2.043.207-2.866-.645-2.337-5.887-7.125-10.172-9.051A7.824 7.824 0 009.94 0zm-.008.068a7.4 7.4 0 013.344.755c3.46 1.7 9.308 6.482 9.739 8.886.534 2.972-9.931 11.017-16.297 12.272-2.47.485-4.576.618-5.537-1.99-.832-2.262.783-3.916 3.16-6.09a92.546 92.546 0 012.96-2.576c.065-.069-5.706-2.059-5.89-4.343C1.221 4.634 4.938.3 9.697.076c.08-.004.157-.007.235-.008zm-.112.52a5.647 5.647 0 00-.506.032c-2.337.245-2.785.547-4.903 2.149-.71.537-2.016 1.844-2.35 3.393-.128.59.024 1.1.448 1.458 1.36 1.144 3.639 2.072 5.509 2.97.547.263.185.74-.698 1.505-2.227 1.928-5.24 4.276-5.45 6.066-.099.842.19 1.988 1.213 2.574 1.195.685 3.676.238 5.333-.379 2.422-.902 5.602-2.892 8.127-4.848 2.625-2.034 5.067-4.617 5.188-5.038.148-.517.133-.996-.154-1.546-.448-.862-1.049-1.503-1.694-2.22-1.732-1.825-3.563-3.43-5.754-4.658C12.694 1.242 11.417.564 9.82.588zm1.075 3.623c.546 0 1.176.173 1.853.5 1.688.817 3.422 2.961-.015 4.195-.935.336-3.9-.824-3.81-2.407.09-1.57.854-2.289 1.972-2.288zm.285 1.367c-.317-.002-.575.079-.694.263-.557.861-.303 1.472.212 1.862.192-.457 2.156.043 2.148.472a.32.32 0 00.055-.032c1.704-1.282-.472-2.557-1.72-2.565z"/></svg>',
    opensuse: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M10.724 0a12 12 0 0 0-9.448 4.623c1.464.391 2.5.727 2.81.832.005-.19.037-1.893.037-1.893s.004-.04.025-.06c.026-.026.065-.018.065-.018.385.056 8.602 1.274 12.066 3.292.427.25.638.517.902.786.958.99 2.223 5.108 2.359 5.957.005.033-.036.07-.054.083a5.177 5.177 0 0 1-.313.228c-.82.55-2.708 1.872-5.13 1.656-2.176-.193-5.018-1.44-8.445-3.699.336.79.668 1.58 1 2.371.497.258 5.287 2.7 7.651 2.651 1.904-.04 3.941-.968 4.756-1.458 0 0 .179-.108.257-.048.085.066.061.167.041.27-.05.234-.164.66-.242.863l-.065.165c-.093.25-.183.482-.356.625-.48.436-1.246.784-2.446 1.305-1.855.812-4.865 1.328-7.66 1.31-1.001-.022-1.968-.133-2.817-.232-1.743-.197-3.161-.357-4.026.269A12 12 0 0 0 10.724 24a12 12 0 0 0 12-12 12 12 0 0 0-12-12zM13.4 6.963a3.503 3.503 0 0 0-2.521.942 3.498 3.498 0 0 0-1.114 2.449 3.528 3.528 0 0 0 3.39 3.64 3.48 3.48 0 0 0 2.524-.946 3.504 3.504 0 0 0 1.114-2.446 3.527 3.527 0 0 0-3.393-3.64zm-.03 1.035a2.458 2.458 0 0 1 2.368 2.539 2.43 2.43 0 0 1-.774 1.706 2.456 2.456 0 0 1-1.762.659 2.461 2.461 0 0 1-2.364-2.542c.02-.655.3-1.26.777-1.707a2.419 2.419 0 0 1 1.756-.655zm.402 1.23c-.602 0-1.087.325-1.087.727 0 .4.485.725 1.087.725.6 0 1.088-.326 1.088-.725 0-.402-.487-.726-1.088-.726Z"/></svg>',
    debian: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M13.88 12.685c-.4 0 .08.2.601.28.14-.1.27-.22.39-.33a3.001 3.001 0 01-.99.05m2.14-.53c.23-.33.4-.69.47-1.06-.06.27-.2.5-.33.73-.75.47-.07-.27 0-.56-.8 1.01-.11.6-.14.89m.781-2.05c.05-.721-.14-.501-.2-.221.07.04.13.5.2.22M12.38.31c.2.04.45.07.42.12.23-.05.28-.1-.43-.12m.43.12l-.15.03.14-.01V.43m6.633 9.944c.02.64-.2.95-.38 1.5l-.35.181c-.28.54.03.35-.17.78-.44.39-1.34 1.22-1.62 1.301-.201 0 .14-.25.19-.34-.591.4-.481.6-1.371.85l-.03-.06c-2.221 1.04-5.303-1.02-5.253-3.842-.03.17-.07.13-.12.2a3.551 3.552 0 012.001-3.501 3.361 3.362 0 013.732.48 3.341 3.342 0 00-2.721-1.3c-1.18.01-2.281.76-2.651 1.57-.6.38-.67 1.47-.93 1.661-.361 2.601.66 3.722 2.38 5.042.27.19.08.21.12.35a4.702 4.702 0 01-1.53-1.16c.23.33.47.66.8.91-.55-.18-1.27-1.3-1.48-1.35.93 1.66 3.78 2.921 5.261 2.3a6.203 6.203 0 01-2.33-.28c-.33-.16-.77-.51-.7-.57a5.802 5.803 0 005.902-.84c.44-.35.93-.94 1.07-.95-.2.32.04.16-.12.44.44-.72-.2-.3.46-1.24l.24.33c-.09-.6.74-1.321.66-2.262.19-.3.2.3 0 .97.29-.74.08-.85.15-1.46.08.2.18.42.23.63-.18-.7.2-1.2.28-1.6-.09-.05-.28.3-.32-.53 0-.37.1-.2.14-.28-.08-.05-.26-.32-.38-.861.08-.13.22.33.34.34-.08-.42-.2-.75-.2-1.08-.34-.68-.12.1-.4-.3-.34-1.091.3-.25.34-.74.54.77.84 1.96.981 2.46-.1-.6-.28-1.2-.49-1.76.16.07-.26-1.241.21-.37A7.823 7.824 0 0017.702 1.6c.18.17.42.39.33.42-.75-.45-.62-.48-.73-.67-.61-.25-.65.02-1.06 0C15.082.73 14.862.8 13.8.4l.05.23c-.77-.25-.9.1-1.73 0-.05-.04.27-.14.53-.18-.741.1-.701-.14-1.431.03.17-.13.36-.21.55-.32-.6.04-1.44.35-1.18.07C9.6.68 7.847 1.3 6.867 2.22L6.838 2c-.45.54-1.96 1.611-2.08 2.311l-.131.03c-.23.4-.38.85-.57 1.261-.3.52-.45.2-.4.28-.6 1.22-.9 2.251-1.16 3.102.18.27 0 1.65.07 2.76-.3 5.463 3.84 10.776 8.363 12.006.67.23 1.65.23 2.49.25-.99-.28-1.12-.15-2.08-.49-.7-.32-.85-.7-1.34-1.13l.2.35c-.971-.34-.57-.42-1.361-.67l.21-.27c-.31-.03-.83-.53-.97-.81l-.34.01c-.41-.501-.63-.871-.61-1.161l-.111.2c-.13-.21-1.52-1.901-.8-1.511-.13-.12-.31-.2-.5-.55l.14-.17c-.35-.44-.64-1.02-.62-1.2.2.24.32.3.45.33-.88-2.172-.93-.12-1.601-2.202l.15-.02c-.1-.16-.18-.34-.26-.51l.06-.6c-.63-.74-.18-3.102-.09-4.402.07-.54.53-1.1.88-1.981l-.21-.04c.4-.71 2.341-2.872 3.241-2.761.43-.55-.09 0-.18-.14.96-.991 1.26-.7 1.901-.88.7-.401-.6.16-.27-.151 1.2-.3.85-.7 2.421-.85.16.1-.39.14-.52.26 1-.49 3.151-.37 4.562.27 1.63.77 3.461 3.011 3.531 5.132l.08.02c-.04.85.13 1.821-.17 2.711l.2-.42M9.54 13.236l-.05.28c.26.35.47.73.8 1.01-.24-.47-.42-.66-.75-1.3m.62-.02c-.14-.15-.22-.34-.31-.52.08.32.26.6.43.88l-.12-.36m10.945-2.382l-.07.15c-.1.76-.34 1.511-.69 2.212.4-.73.65-1.541.75-2.362M12.45.12c.27-.1.66-.05.95-.12-.37.03-.74.05-1.1.1l.15.02M3.006 5.142c.07.57-.43.8.11.42.3-.66-.11-.18-.1-.42m-.64 2.661c.12-.39.15-.62.2-.84-.35.44-.17.53-.2.83"/></svg>',
    ubuntu: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M17.61.455a3.41 3.41 0 0 0-3.41 3.41 3.41 3.41 0 0 0 3.41 3.41 3.41 3.41 0 0 0 3.41-3.41 3.41 3.41 0 0 0-3.41-3.41zM12.92.8C8.923.777 5.137 2.941 3.148 6.451a4.5 4.5 0 0 1 .26-.007 4.92 4.92 0 0 1 2.585.737A8.316 8.316 0 0 1 12.688 3.6 4.944 4.944 0 0 1 13.723.834 11.008 11.008 0 0 0 12.92.8zm9.226 4.994a4.915 4.915 0 0 1-1.918 2.246 8.36 8.36 0 0 1-.273 8.303 4.89 4.89 0 0 1 1.632 2.54 11.156 11.156 0 0 0 .559-13.089zM3.41 7.932A3.41 3.41 0 0 0 0 11.342a3.41 3.41 0 0 0 3.41 3.409 3.41 3.41 0 0 0 3.41-3.41 3.41 3.41 0 0 0-3.41-3.41zm2.027 7.866a4.908 4.908 0 0 1-2.915.358 11.1 11.1 0 0 0 7.991 6.698 11.234 11.234 0 0 0 2.422.249 4.879 4.879 0 0 1-.999-2.85 8.484 8.484 0 0 1-.836-.136 8.304 8.304 0 0 1-5.663-4.32zm11.405.928a3.41 3.41 0 0 0-3.41 3.41 3.41 3.41 0 0 0 3.41 3.41 3.41 3.41 0 0 0 3.41-3.41 3.41 3.41 0 0 0-3.41-3.41z"/></svg>',
    void: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M15.818 12a3.82 3.82 0 0 1-3.82 3.82A3.82 3.82 0 0 1 8.178 12a3.82 3.82 0 0 1 3.82-3.82 3.82 3.82 0 0 1 3.82 3.82Zm3.179 9.73-2.726-2.725A8.212 8.212 0 0 1 12 20.212 8.212 8.212 0 0 1 3.788 12a8.212 8.212 0 0 1 1.209-4.269l-2.73-2.73A12 12 0 0 0 0 12c0 6.627 5.373 12 12 12a12 12 0 0 0 6.997-2.27zM12 0a12 12 0 0 0-6.997 2.27L7.73 4.994A8.212 8.212 0 0 1 12 3.788 8.212 8.212 0 0 1 20.212 12a8.212 8.212 0 0 1-1.209 4.269l2.73 2.73A12 12 0 0 0 24 12c0-6.627-5.373-12-12-12Z"/></svg>',
    alpine: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M5.998 1.607L0 12l5.998 10.393h12.004L24 12 18.002 1.607H5.998zM9.965 7.12L12.66 9.9l1.598 1.595.002-.002 2.41 2.363c-.2.14-.386.252-.563.344a3.756 3.756 0 01-.496.217 2.702 2.702 0 01-.425.111c-.131.023-.25.034-.358.034-.13 0-.242-.014-.338-.034a1.317 1.317 0 01-.24-.072.95.95 0 01-.2-.113l-1.062-1.092-3.039-3.041-1.1 1.053-3.07 3.072a.974.974 0 01-.2.111 1.274 1.274 0 01-.237.073c-.096.02-.209.033-.338.033-.108 0-.227-.009-.358-.031a2.7 2.7 0 01-.425-.114 3.748 3.748 0 01-.496-.217 5.228 5.228 0 01-.563-.343l6.803-6.727zm4.72.785l4.579 4.598 1.382 1.353a5.24 5.24 0 01-.564.344 3.73 3.73 0 01-.494.217 2.697 2.697 0 01-.426.111c-.13.023-.251.034-.36.034-.129 0-.241-.014-.337-.034a1.285 1.285 0 01-.385-.146c-.033-.02-.05-.036-.053-.04l-1.232-1.218-2.111-2.111-.334.334L12.79 9.8l1.896-1.897zm-5.966 4.12v2.529a2.128 2.128 0 01-.356-.035 2.765 2.765 0 01-.422-.116 3.708 3.708 0 01-.488-.214 5.217 5.217 0 01-.555-.34l1.82-1.825Z"/></svg>',
    solus: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M7.453 0c-.18.587-.369 1.167-.565 1.75A11.638 11.638 0 0 0 0 12.364a11.638 11.638 0 0 0 .516 3.403l-.339.598L0 16.73l.279.143a3.448 3.448 0 0 0 .741.222A11.638 11.638 0 0 0 2 18.868c4.034.343 8.55.512 12.446-.056 3.192-.463 5.94-1.423 7.735-3.117.252-.233.474-.474.674-.722.019-.038.037-.053.06-.076.011 0 .026-.037.038-.052.015 0 .03-.038.041-.057.008 0 .015-.038.023-.038.33-.444.587-.892.801-1.31l.181-.365-.365-.365a5.936 5.936 0 0 0-.361-.35A11.638 11.638 0 0 0 11.635.722a11.638 11.638 0 0 0-3.211.463C7.96.508 7.596.041 7.453 0zm.365 1.637C9.06 3.82 10.13 5.06 11.454 7.457c.132 1.524.67 9.45.727 10.181-.392-.037-2.485-.24-5.104-.515-1.43-.147-2.899-.316-4.092-.49l-1.9-.447c2.149-3.787 5.551-9.727 6.737-14.548zm4.543 6.18s4.991 3.927 7.092 8.73c-2.56 1.26-4.916 1.098-6.361 1.09 1.023-2.634 1.023-6.21-.73-9.82zm3.456 2.184a45.14 45.14 0 0 1 2.91.907c1.768.629 3.417 1.49 4.365 2.364a6.956 6.956 0 0 1-2.91 2.91c.151-1.495-.39-2.933-1.456-4.002-.787-.787-1.822-1.453-2.91-2.183zm6.707 6.478c-2.352 1.667-5.126 2.68-7.965 3.112a41.026 41.026 0 0 1-3.715.34h-.323a53.48 53.48 0 0 1-3.727 0 85.763 85.763 0 0 1-4.178-.23h-.003c2.555 3.255 6.993 4.893 11.092 4.102a11.367 11.367 0 0 0 4.498-1.852 11.638 11.638 0 0 0 .007 0c.312-.214.614-.444.903-.685a11.638 11.638 0 0 0 .038-.037 11.555 11.555 0 0 0 3.376-4.762zM2.511 19.584a11.638 11.638 0 0 0 .023.038c-.008 0-.015-.038-.023-.038z"/></svg>',
    nix: '<svg class="distro-icon" viewBox="0 0 24 24" width="15" height="15" aria-hidden="true"><path d="M7.352 1.592l-1.364.002L5.32 2.75l1.557 2.713-3.137-.008-1.32 2.34H14.11l-1.353-2.332-3.192-.006-2.214-3.865zm6.175 0l-2.687.025 5.846 10.127 1.341-2.34-1.59-2.765 2.24-3.85-.683-1.182h-1.336l-1.57 2.705-1.56-2.72zm6.887 4.195l-5.846 10.125 2.696-.008 1.601-2.76 4.453.016.682-1.183-.666-1.157-3.13-.008L21.778 8.1l-1.365-2.313zM9.432 8.086l-2.696.008-1.601 2.76-4.453-.016L0 12.02l.666 1.157 3.13.008-1.575 2.71 1.365 2.315L9.432 8.086zM7.33 12.25l-.006.01-.002-.004-1.342 2.34 1.59 2.765-2.24 3.85.684 1.182H7.35l.004-.006h.001l1.567-2.698 1.558 2.72 2.688-.026-.004-.006h.01L7.33 12.25zm2.55 3.93l1.354 2.332 3.192.006 2.215 3.865 1.363-.002.668-1.156-1.557-2.713 3.137.008 1.32-2.34H9.881Z"/></svg>',
  };

  function initDistroExplorer() {
    const sel = document.getElementById("distroSelector");
    if (!sel) return;

    sel.innerHTML = DISTROS.map(
      (d, idx) => `
      <button class="distro-pill ${idx === 0 ? "active" : ""}" type="button" role="tab" aria-selected="${idx === 0}" data-distro-id="${d.id}">
        <span class="distro-pill-label">${DISTRO_ICONS[d.id] || ""}<span>${escapeHtml(d.short)}</span></span>
        <span class="distro-pm-mini">${escapeHtml(d.pm.split(" ")[0])}</span>
      </button>
    `
    ).join("");

    sel.querySelectorAll(".distro-pill").forEach((btn) => {
      btn.addEventListener("click", () => {
        playClickSound();
        activeDistroId = btn.dataset.distroId;
        renderDistroPanel();
      });
    });

    document.querySelectorAll(".distro-cmd-tabs .cmd-tab").forEach((btn) => {
      btn.addEventListener("click", () => {
        playClickSound();
        activeDistroCmdMode = btn.dataset.cmdMode;
        renderDistroPanel();
      });
    });

    document.getElementById("copyDistroCmdBtn")?.addEventListener("click", (e) => {
      const code = document.getElementById("distroCmdCode")?.textContent || "";
      copyText(code.trim(), e.currentTarget);
    });

    renderDistroPanel();
  }

  // --------------------------------------------------------------------------
  // 9. Install Tabs & Live Repo Metadata
  // --------------------------------------------------------------------------
  function initInstallTabs() {
    document.querySelectorAll(".install-tab").forEach((btn) => {
      btn.addEventListener("click", () => {
        playClickSound();
        const key = btn.dataset.installTab;
        document.querySelectorAll(".install-tab").forEach((b) => b.classList.toggle("active", b === btn));
        document.querySelectorAll(".install-pane").forEach((pane) => {
          const on = pane.dataset.installPane === key;
          pane.hidden = !on;
          pane.classList.toggle("active", on);
        });
      });
    });
  }

  async function fetchRepoMetadata() {
    try {
      const res = await fetch("https://api.github.com/repos/danny19862025/hyprland-studio", {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!res.ok) return;
      const data = await res.json();
      if (typeof data.stargazers_count === "number" && data.stargazers_count > 0) {
        const badge = document.getElementById("repoStarBadge");
        if (badge) {
          badge.textContent = formatStars(data.stargazers_count);
          badge.hidden = false;
        }
      }
    } catch (_) {
      // Offline or rate-limited — fail silently
    }
  }

  document.addEventListener("DOMContentLoaded", () => {
    initChrome();
    initShowcase();
    initRiceCatalog();
    initInstantStudio();
    initDistroExplorer();
    initInstallTabs();
    fetchRepoMetadata();
  });
})();
