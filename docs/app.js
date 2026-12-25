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
      title: tr("GitHub rices (26)"),
      windowTitle: "Hyprland Studio — GitHub rices (26)",
      src: ASSETS + "assets/screenshots/github-rices.png",
      alt: "Hyprland Studio GitHub rices tab screenshot",
      desc: tr("Filter 26 curated GitHub Hyprland projects by Quickshell, Waybar, AGS, NixOS Flake, or Material You, and inspect READMEs, file trees, and commit-pinned scripts."),
      badges: [tr("26 curated rices"), tr("Commit-pinned clones"), tr("Live repo previews")],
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

  function initDistroExplorer() {
    const sel = document.getElementById("distroSelector");
    if (!sel) return;

    sel.innerHTML = DISTROS.map(
      (d, idx) => `
      <button class="distro-pill ${idx === 0 ? "active" : ""}" type="button" role="tab" aria-selected="${idx === 0}" data-distro-id="${d.id}">
        <span>${escapeHtml(d.short)}</span>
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
