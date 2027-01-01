// Auto-generated from data/github-rices.json — Top 26 Curated GitHub Hyprland Rices
window.HYPRLAND_STUDIO_GITHUB_RICES = [
  {
    "id": "omarchy",
    "name": "Omarchy",
    "author": "omacom",
    "repo": "omacom/omarchy",
    "stars": 48320,
    "shell_engine": "Waybar + Curated Stack",
    "category": "Developer Workstation",
    "tagline": "Opinionated, ultra-crisp developer Hyprland desktop by DHH — now shipped as its own Arch-based ISO.",
    "description": "Designed for software engineers who want an extraordinary, keyboard-first Hyprland environment out of the box — pairing clean tiling, minimalist Waybar, curated developer themes (Tokyo Night, Catppuccin, Gruvbox, Nord, Kanazawa), and streamlined shortcuts.",
    "highlights": [
      "Instant developer workstation aesthetic with zero clutter",
      "Built-in theme switcher across curated dark & light palettes",
      "Keyboard-first tiling, fuzzy launcher & Neovim/Ghostty defaults",
      "Active community theme ecosystem"
    ],
    "tags": [
      "Waybar",
      "Minimal",
      "Full DE",
      "Multi-Theme"
    ],
    "palette": [
      "#0d1117",
      "#161b22",
      "#58a6ff",
      "#f78166"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "wofi",
      "ghostty",
      "kitty",
      "swaync",
      "hyprlock",
      "hypridle",
      "wl-clipboard",
      "grim",
      "slurp",
      "starship",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/omacom/omarchy.git \"$HOME/HyprlandStudio-Rices/omarchy\" && echo 'Omarchy now installs from its own ISO: see https://omarchy.org and manual/02-getting-started.md in the clone.'",
    "distro_commands": {
      "arch": "hs_clone https://github.com/omacom/omarchy.git \"$HOME/HyprlandStudio-Rices/omarchy\" && echo 'Omarchy now installs from its own ISO: see https://omarchy.org and manual/02-getting-started.md in the clone.'"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/omacom/omarchy"
    ],
    "archived": false,
    "pins": {
      "https://github.com/omacom/omarchy.git": "e828d50c00739abde15ceeb8d783971447ce324f"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "end-4-illogical-impulse",
    "name": "Illogical Impulse (end-4)",
    "author": "end-4",
    "repo": "end-4/dots-hyprland",
    "stars": 16844,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "The #1 most starred Hyprland rice on GitHub — fluid Material 3 shell, AI sidebar & workspace overview.",
    "description": "An iconic, usability-first Hyprland desktop suite featuring GPU-accelerated Quickshell widgets, dynamic wallpaper color extraction, smooth spring animations, an integrated AI & media sidebar, and an interactive cheatsheet.",
    "highlights": [
      "Quickshell (Qt6/QML) dynamic widgets & workspace overview",
      "Automatic Material Design 3 wallpaper theming",
      "Built-in AI assistant sidebar, media controls & cheatsheet",
      "Automated interactive installer (`./setup install`)"
    ],
    "tags": [
      "Quickshell",
      "Material You",
      "Most Starred",
      "Full DE",
      "Animations"
    ],
    "palette": [
      "#11131a",
      "#1d212e",
      "#8ab4f8",
      "#f28b82"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "fedora",
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "kitty",
      "fish",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/end-4/dots-hyprland.git \"$HOME/HyprlandStudio-Rices/dots-hyprland\" --recursive && cd \"$HOME/HyprlandStudio-Rices/dots-hyprland\" && ./setup install",
    "distro_commands": {
      "arch": "hs_clone https://github.com/end-4/dots-hyprland.git \"$HOME/HyprlandStudio-Rices/dots-hyprland\" --recursive && cd \"$HOME/HyprlandStudio-Rices/dots-hyprland\" && ./setup install"
    },
    "preview_images": [
      "https://github.com/user-attachments/assets/9d7af13f-89ef-470d-ba78-d2288b79cf60",
      "https://github.com/user-attachments/assets/02983b9b-79ba-4c25-8717-90bef2357ae5",
      "https://opengraph.githubassets.com/1/end-4/dots-hyprland"
    ],
    "archived": false,
    "pins": {
      "https://github.com/end-4/dots-hyprland.git": "cbd6bd02f80547431d0e68b095f1d3ae4aeab201"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "caelestia-shell",
    "name": "Caelestia Shell & Dots",
    "author": "caelestia-dots",
    "repo": "caelestia-dots/shell",
    "stars": 13682,
    "shell_engine": "Quickshell (QML)",
    "category": "Morphing Shell",
    "tagline": "Fluid morphing Qt6/QML desktop shell with dynamic island bar, control dashboard & Material You.",
    "description": "One of the fastest-growing Hyprland shells on GitHub. Caelestia delivers ultra-smooth morphing UI surfaces, a sleek launcher & media hub, dynamic wallpaper-synced color schemes, and a dedicated CLI.",
    "highlights": [
      "Morphing Quickshell interface with silky 60+ fps transitions",
      "Unified launcher, OSD, notifications, dashboard & lockscreen",
      "Dynamic palette engine synced to wallpaper",
      "Dedicated `caelestia-cli` & Nix flake support"
    ],
    "tags": [
      "Quickshell",
      "Material You",
      "Most Starred",
      "NixOS Flake",
      "Modern"
    ],
    "palette": [
      "#10111a",
      "#1b1d2b",
      "#c084fc",
      "#38bdf8"
    ],
    "bar_style": "sidebar",
    "native_distros": [
      "arch",
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "kitty",
      "fish",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/caelestia-dots/caelestia.git \"$HOME/HyprlandStudio-Rices/caelestia\" && echo 'Install the packages in manifest.toml, then link the configs (see README).'",
    "distro_commands": {
      "arch": "hs_aur caelestia-cli && caelestia install",
      "nixos": "nix flake show github:caelestia-dots/shell/466aaaf5bc9ce2adf73e590ca0f8f45f69d7f2a3 && echo 'Add github:caelestia-dots/shell/466aaaf5bc9ce2adf73e590ca0f8f45f69d7f2a3 to your flake.nix inputs and enable programs.caelestia!'"
    },
    "preview_images": [
      "https://github.com/user-attachments/assets/0840f496-575c-4ca6-83a8-87bb01a85c5f",
      "https://opengraph.githubassets.com/1/caelestia-dots/shell"
    ],
    "archived": false,
    "pins": {
      "https://github.com/caelestia-dots/caelestia.git": "66125ba4c71072fe1a290f40c9656b7917b7a8c9",
      "https://github.com/caelestia-dots/shell.git": "466aaaf5bc9ce2adf73e590ca0f8f45f69d7f2a3"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "noctalia-shell",
    "name": "Noctalia Shell",
    "author": "noctalia-dev",
    "repo": "noctalia-dev/noctalia",
    "stars": 12567,
    "shell_engine": "Quickshell (QML)",
    "category": "Modular Shell",
    "tagline": "Sleek, plugin-extensible Quickshell desktop environment for Hyprland, Niri & Sway.",
    "description": "A refined dark-glass Quickshell desktop shell combining status bar, app launcher, control center, lockscreen, wallpaper switcher, and a growing plugin ecosystem — clean, lightweight, and distro-agnostic.",
    "highlights": [
      "Unified bar, control center, launcher & lockscreen in Quickshell",
      "Plugin system for calendars, media, monitors & custom widgets",
      "Cross-compositor support (Hyprland, Niri, Sway)",
      "Clean Arch AUR & NixOS flake support"
    ],
    "tags": [
      "Quickshell",
      "Multi-Distro",
      "NixOS Flake",
      "Minimal"
    ],
    "palette": [
      "#0c0e14",
      "#171b26",
      "#7aa2f7",
      "#bb9af7"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "nixos",
      "fedora"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git"
    ],
    "default_command": "hs_clone https://github.com/noctalia-dev/noctalia.git \"$HOME/.config/quickshell/noctalia-shell\" --depth=1 && echo 'Cloned Noctalia Shell! Launch with: qs -c noctalia-shell'",
    "distro_commands": {
      "arch": "hs_aur noctalia-shell || hs_clone https://github.com/noctalia-dev/noctalia.git \"$HOME/.config/quickshell/noctalia-shell\" --depth=1",
      "nixos": "nix flake show github:noctalia-dev/noctalia/6465dad5b0eaf93e0c3f7150446a0994469ecdb8 && echo 'Add github:noctalia-dev/noctalia/6465dad5b0eaf93e0c3f7150446a0994469ecdb8 to your NixOS flake inputs!'"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/noctalia-dev/noctalia"
    ],
    "archived": false,
    "pins": {
      "https://github.com/noctalia-dev/noctalia.git": "6465dad5b0eaf93e0c3f7150446a0994469ecdb8"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "hyde-project",
    "name": "The HyDE Project (Hyprdots)",
    "author": "HyDE-Project",
    "repo": "HyDE-Project/HyDE",
    "stars": 9774,
    "shell_engine": "Waybar + Wallbash",
    "category": "Modular Framework",
    "tagline": "Aesthetic, modular XDG-compliant Hyprland framework with Wallbash theming & rich theme gallery.",
    "description": "The successor to prasanthrangan/hyprdots. HyDE separates core scripts from user settings, ships dozens of curated themes (Catppuccin, Tokyo Night, Decay, Rose Pine, Gruvbox, Synth Wave), and auto-colors GTK, Qt, Kitty, Rofi & Waybar.",
    "highlights": [
      "Wallbash dynamic theme engine across GTK, Qt, Waybar & Rofi",
      "Curated gallery of 15+ one-click community theme packs",
      "Modular XDG structure — updates never clobber user tweaks",
      "Waybar layout switcher & wallpaper carousel built in"
    ],
    "tags": [
      "Waybar",
      "Most Starred",
      "Full DE",
      "Multi-Theme"
    ],
    "palette": [
      "#11111b",
      "#1e1e2e",
      "#cba6f7",
      "#f5c2e7"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "rofi",
      "kitty",
      "swww",
      "swaync",
      "hyprlock",
      "hypridle",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "git"
    ],
    "default_command": "hs_clone https://github.com/HyDE-Project/HyDE.git \"$HOME/HyDE\" --depth 1 && cd \"$HOME/HyDE/Scripts\" && ./install.sh",
    "distro_commands": {},
    "preview_images": [
      "https://raw.githubusercontent.com/HyDE-Project/HyDE/master/Source/assets/hyde_banner.png",
      "https://opengraph.githubassets.com/1/HyDE-Project/HyDE"
    ],
    "archived": false,
    "pins": {
      "https://github.com/HyDE-Project/HyDE.git": "cc824554ac63417d58253ea6764dc0045d963dce"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "dank-material-shell",
    "name": "Dux Shell (formerly DankMaterialShell)",
    "author": "duxlabs-dev",
    "repo": "duxlabs-dev/dux-shell",
    "stars": 9329,
    "shell_engine": "Quickshell + Go",
    "category": "Material 3 Shell",
    "tagline": "Blazing-fast Material Design 3 desktop shell for Hyprland, Niri & Sway powered by Quickshell + Go.",
    "description": "A clean, ultra-responsive Material 3 Wayland shell with a native Go backend for system telemetry, Bluetooth/Wi-Fi/audio control, dynamic wallpaper theming, lockscreen, and multi-distro packaging.",
    "highlights": [
      "Quickshell QML frontend + native Go system daemon",
      "Full Material 3 palette syncing across shell & apps",
      "Works across Arch, Fedora, NixOS, openSUSE & Gentoo",
      "Built-in control center, clipboard, dock, notifications & OSD"
    ],
    "tags": [
      "Quickshell",
      "Material You",
      "Multi-Distro",
      "NixOS Flake",
      "Modern"
    ],
    "palette": [
      "#121318",
      "#1f222c",
      "#a8c7fa",
      "#7fcfff"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "fedora",
      "nixos",
      "opensuse",
      "gentoo"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_run_remote sh https://install.duxlabs.dev 64dc0fe0ac3dea6f9716df119d0d1c135847ba901fdfee154a40d207d079b63e",
    "distro_commands": {
      "nixos": "nix flake show github:duxlabs-dev/dux-shell/d9edcf2b0a1b6c33e5a8e6a068422b8f1fb7b48d && echo 'Add github:duxlabs-dev/dux-shell/d9edcf2b0a1b6c33e5a8e6a068422b8f1fb7b48d to your NixOS flake inputs!'"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/duxlabs-dev/dux-shell"
    ],
    "archived": false,
    "pins": {
      "https://github.com/duxlabs-dev/dux-shell.git": "d9edcf2b0a1b6c33e5a8e6a068422b8f1fb7b48d"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "serpantinum",
    "name": "Serpantinum",
    "author": "ilyamiro",
    "repo": "ilyamiro/serpantinum",
    "stars": 7962,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "Compositor-agnostic Quickshell desktop shell for Hyprland, Niri and Sway with a one-line installer.",
    "description": "A polished Wayland shell built on Quickshell that runs on Hyprland, Niri and Sway, with a dedicated website, docs, NixOS and Home Manager modules, and an automated installer.",
    "highlights": [
      "Runs on Hyprland, Niri and Sway",
      "NixOS + Home Manager modules via flake",
      "Guided installer with docs at serpantinum.dev",
      "Very active development"
    ],
    "tags": [
      "Quickshell",
      "Full DE",
      "NixOS Flake",
      "Animations"
    ],
    "palette": [
      "#0f1115",
      "#1a1d24",
      "#7aa2f7",
      "#bb9af7"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch",
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl",
      "hyprlock",
      "hypridle"
    ],
    "default_command": "hs_clone https://github.com/ilyamiro/serpantinum.git \"$HOME/HyprlandStudio-Rices/serpantinum\" && cd \"$HOME/HyprlandStudio-Rices/serpantinum\" && echo 'Review install/install.sh, then run: bash install/install.sh'",
    "distro_commands": {
      "nixos": "nix flake show github:ilyamiro/serpantinum/6686fad2bdb6405e82211bcf6ddb43c9564c6376 && echo 'See https://serpantinum.dev/installation/nixos for the flake module.'"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/ilyamiro/serpantinum"
    ],
    "archived": false,
    "pins": {
      "https://github.com/ilyamiro/serpantinum.git": "6686fad2bdb6405e82211bcf6ddb43c9564c6376"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "ml4w-dotfiles",
    "name": "ML4W Dotfiles (My Linux For Work)",
    "author": "mylinuxforwork",
    "repo": "mylinuxforwork/dotfiles",
    "stars": 5145,
    "shell_engine": "Waybar + GTK4 Apps",
    "category": "Multi-Distro DE",
    "tagline": "Production-grade Hyprland desktop by Stephan Raabe with native Arch, Fedora & openSUSE support.",
    "description": "Built for daily professional work rather than just screenshots. ML4W ships custom GTK4 settings & wallpaper apps, glass Waybar themes, Matugen dynamic colors, and an official multi-distro setup manager.",
    "highlights": [
      "First-class native support for Arch, Fedora & openSUSE",
      "Bundled GTK4 GUI settings, wallpaper & sidebar apps",
      "Matugen Material You color generation & Waybar switcher",
      "Clean, stable keybindings designed for real productivity"
    ],
    "tags": [
      "Waybar",
      "Multi-Distro",
      "Most Starred",
      "Full DE",
      "Material You"
    ],
    "palette": [
      "#0f172a",
      "#1e293b",
      "#38bdf8",
      "#818cf8"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "fedora",
      "opensuse"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "rofi",
      "kitty",
      "swaync",
      "hyprlock",
      "hypridle",
      "hyprpaper",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "thunar",
      "fastfetch",
      "git",
      "curl"
    ],
    "default_command": "hs_run_remote bash https://ml4w.com/os/stable b9aeb0b95385a1b35d90b11580bc37f03e1f2915a1e9d1cad79ddd3abdc317e4",
    "distro_commands": {
      "arch": "hs_run_remote bash https://ml4w.com/os/stable b9aeb0b95385a1b35d90b11580bc37f03e1f2915a1e9d1cad79ddd3abdc317e4",
      "fedora": "hs_run_remote bash https://ml4w.com/os/stable b9aeb0b95385a1b35d90b11580bc37f03e1f2915a1e9d1cad79ddd3abdc317e4",
      "opensuse": "hs_run_remote bash https://ml4w.com/os/stable b9aeb0b95385a1b35d90b11580bc37f03e1f2915a1e9d1cad79ddd3abdc317e4"
    },
    "preview_images": [
      "https://ml4w.com/os/screen-2171.jpg",
      "https://ml4w.com/os/screen-217-2.jpg",
      "https://opengraph.githubassets.com/1/mylinuxforwork/dotfiles"
    ],
    "archived": false,
    "pins": {
      "https://github.com/mylinuxforwork/dotfiles.git": "543bafd3971c34bbca5d90df9de2237ffe843c7a"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "jakoolit-hyprland",
    "name": "JaKooLit Hyprland-Dots",
    "author": "JaKooLit",
    "repo": "JaKooLit/Hyprland-Dots",
    "stars": 3610,
    "shell_engine": "Waybar + Wallust",
    "category": "Multi-Distro Champion",
    "tagline": "Dedicated automated installers for Arch, Fedora, Debian, Ubuntu, openSUSE & NixOS Flakes.",
    "description": "The Swiss Army knife of multi-distro Hyprland setups. JaKooLit maintains dedicated installer repositories for six major Linux distributions all synced to the centralized Hyprland-Dots with Wallust theming, Rofi menus, and dozens of Waybar layouts.",
    "highlights": [
      "Dedicated installers for Arch, Fedora, Debian, Ubuntu, openSUSE & NixOS",
      "Wallust dynamic colors, animated swww wallpapers & Rofi beats/menus",
      "20+ pre-styled Waybar top/bottom/side layouts switchable live",
      "Built-in NVIDIA, SDDM, Bluetooth, Asus ROG & laptop toggles"
    ],
    "tags": [
      "Waybar",
      "Multi-Distro",
      "NixOS Flake",
      "Most Starred",
      "Full DE"
    ],
    "palette": [
      "#14121f",
      "#221e33",
      "#ff79c6",
      "#50fa7b"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch",
      "fedora",
      "debian",
      "ubuntu",
      "opensuse",
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "rofi",
      "kitty",
      "swww",
      "swaync",
      "hyprlock",
      "hypridle",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "thunar",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/JaKooLit/Hyprland-Dots.git \"$HOME/Hyprland-Dots\" --depth=1 && cd \"$HOME/Hyprland-Dots\" && chmod +x copy.sh && ./copy.sh",
    "distro_commands": {
      "arch": "hs_clone https://github.com/JaKooLit/Arch-Hyprland.git \"$HOME/Arch-Hyprland\" --depth=1 && cd \"$HOME/Arch-Hyprland\" && chmod +x install.sh && ./install.sh",
      "fedora": "hs_clone https://github.com/JaKooLit/Fedora-Hyprland.git \"$HOME/Fedora-Hyprland\" --depth=1 && cd \"$HOME/Fedora-Hyprland\" && chmod +x install.sh && ./install.sh",
      "debian": "hs_clone https://github.com/JaKooLit/Debian-Hyprland.git \"$HOME/Debian-Hyprland\" --depth=1 && cd \"$HOME/Debian-Hyprland\" && chmod +x install.sh && ./install.sh",
      "ubuntu": "hs_clone https://github.com/JaKooLit/Ubuntu-Hyprland.git \"$HOME/Ubuntu-Hyprland\" --depth=1 && cd \"$HOME/Ubuntu-Hyprland\" && chmod +x install.sh && ./install.sh",
      "opensuse": "hs_clone https://github.com/JaKooLit/OpenSuse-Hyprland.git \"$HOME/OpenSuse-Hyprland\" --depth=1 && cd \"$HOME/OpenSuse-Hyprland\" && chmod +x install.sh && ./install.sh",
      "nixos": "hs_clone https://github.com/JaKooLit/NixOS-Hyprland.git \"$HOME/NixOS-Hyprland\" --depth=1 && cd \"$HOME/NixOS-Hyprland\" && chmod +x auto-install.sh && ./auto-install.sh"
    },
    "preview_images": [
      "https://github.com/user-attachments/assets/7ed32f8f-c499-46f0-a53c-3f6fbd343699",
      "https://raw.githubusercontent.com/JaKooLit/Hyprland-Dots/main/assets/latte.png",
      "https://opengraph.githubassets.com/1/JaKooLit/Hyprland-Dots"
    ],
    "archived": false,
    "pins": {
      "https://github.com/JaKooLit/Arch-Hyprland.git": "7a3d6609b6419527c9ae79399a183b2ec6c1075d",
      "https://github.com/JaKooLit/Debian-Hyprland.git": "5f24f6c0e411e5a5d7da7959b4869eea500bfb9c",
      "https://github.com/JaKooLit/Fedora-Hyprland.git": "ba98ee3d8941b256bba8a36a0bffdfc91c3ea20d",
      "https://github.com/JaKooLit/Hyprland-Dots.git": "c093e836764d62346390ba307c9163ca11d0229b",
      "https://github.com/JaKooLit/NixOS-Hyprland.git": "6cb73d7d92e9dac4623db4adf54a322bc6b835f1",
      "https://github.com/JaKooLit/OpenSuse-Hyprland.git": "0eb685ecbb4015462cbc91da782b9ab3567e2704",
      "https://github.com/JaKooLit/Ubuntu-Hyprland.git": "9a81d8ff62843e8caf4c4b2453fa83472bde7675"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "aylur-dotfiles",
    "name": "Aylur's Dotfiles (AGS Creator)",
    "author": "Aylur",
    "repo": "Aylur/dotfiles",
    "stars": 3099,
    "shell_engine": "AGS / Astal (TS)",
    "category": "NixOS & AGS Reference",
    "tagline": "The legendary TypeScript/GTK desktop shell dotfiles by the creator of AGS & Astal.",
    "description": "Reference-grade declarative NixOS + Home Manager + Hyprland + AGS desktop environment showcasing custom GTK widgets, power menu, quick settings, media player, overview, and smooth theming.",
    "highlights": [
      "Authored by the creator of AGS and Astal",
      "Complete declarative NixOS + Home Manager flake architecture",
      "Custom desktop overview, quick settings & notification center",
      "Clean TypeScript/SCSS widget architecture"
    ],
    "tags": [
      "AGS / Fabric",
      "NixOS Flake",
      "Modern"
    ],
    "palette": [
      "#131317",
      "#1e1e26",
      "#51a4e7",
      "#9077e7"
    ],
    "bar_style": "top",
    "native_distros": [
      "nixos",
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "git",
      "curl",
      "wl-clipboard",
      "grim",
      "slurp"
    ],
    "default_command": "hs_clone https://github.com/Aylur/dotfiles.git \"$HOME/HyprlandStudio-Rices/aylur-dotfiles\" --depth=1 && ls -la \"$HOME/HyprlandStudio-Rices/aylur-dotfiles\"",
    "distro_commands": {
      "nixos": "hs_clone https://github.com/Aylur/dotfiles.git \"$HOME/HyprlandStudio-Rices/aylur-dotfiles\" --depth=1 && cd \"$HOME/HyprlandStudio-Rices/aylur-dotfiles\" && echo 'Inspect flake.nix and hosts/ before running nixos-rebuild switch --flake .#<host>'"
    },
    "preview_images": [
      "https://marble-shell.pages.dev/full.png",
      "https://opengraph.githubassets.com/1/Aylur/dotfiles"
    ],
    "archived": false,
    "pins": {
      "https://github.com/Aylur/dotfiles.git": "b3a43b1229d747ec089b62b06303eb09cb01d389"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "hyprpanel",
    "name": "HyprPanel",
    "author": "Jas-SinghFSU",
    "repo": "Jas-SinghFSU/HyprPanel",
    "stars": 2176,
    "shell_engine": "AGS / Astal",
    "category": "Smart Panel & Dashboard",
    "tagline": "Feature-packed AGS bar & dashboard for Hyprland with live GUI theme editor and 20+ built-in themes.",
    "description": "Turns any Hyprland config into a full desktop shell in minutes. Includes interactive Bluetooth, Wi-Fi, PipeWire mixer, weather, calendar, media player, notifications, and live theme presets (Catppuccin, Tokyo Night, Rose Pine, Gruvbox, Nord).",
    "highlights": [
      "GUI settings dialog — customize layouts & colors without editing CSS",
      "20+ bundled color schemes (Catppuccin, Dracula, Nord, Gruvbox, Split)",
      "Interactive Wi-Fi, Bluetooth, audio mixer, battery & media menus",
      "Drop-in companion for any existing Hyprland config"
    ],
    "tags": [
      "AGS / Fabric",
      "Multi-Distro",
      "NixOS Flake",
      "Multi-Theme"
    ],
    "palette": [
      "#181825",
      "#24273a",
      "#89b4fa",
      "#a6e3a1"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch",
      "nixos",
      "fedora"
    ],
    "dependencies": [
      "hyprland",
      "wireplumber",
      "brightnessctl",
      "wl-clipboard",
      "grim",
      "slurp",
      "git"
    ],
    "default_command": "hs_clone https://github.com/Jas-SinghFSU/HyprPanel.git \"$HOME/HyprlandStudio-Rices/HyprPanel\" --depth=1 && cd \"$HOME/HyprlandStudio-Rices/HyprPanel\" && echo 'Cloned HyprPanel! Run meson setup build && meson compile -C build && meson install -C build'",
    "distro_commands": {
      "arch": "hs_aur ags-hyprpanel-git",
      "nixos": "nix flake show github:Jas-SinghFSU/HyprPanel/1961ba86ad5ab880beb639e5454054b2b5037e0d && echo 'Add HyprPanel overlay to your NixOS/Home Manager flake!'"
    },
    "preview_images": [
      "https://raw.githubusercontent.com/Jas-SinghFSU/HyprPanel/master/assets/hp1.png",
      "https://raw.githubusercontent.com/Jas-SinghFSU/HyprPanel/master/assets/hp2.png",
      "https://opengraph.githubassets.com/1/Jas-SinghFSU/HyprPanel"
    ],
    "archived": true,
    "pins": {
      "https://github.com/Jas-SinghFSU/HyprPanel.git": "1961ba86ad5ab880beb639e5454054b2b5037e0d"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "43pr-dotfiles",
    "name": "43PR Hyprland + Quickshell",
    "author": "43PR",
    "repo": "43PR/dotfiles",
    "stars": 2097,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "Simple, fast Hyprland + Quickshell setup for Arch you can make your own without editing config files.",
    "description": "A practical Arch Hyprland + Quickshell rice focused on speed and in-app customization, installed with a symlink-based script.",
    "highlights": [
      "In-app customization — minimal config editing",
      "Symlinked from the clone for easy updates",
      "Bundled package list (packages.txt)",
      "Update scripts included"
    ],
    "tags": [
      "Quickshell",
      "Minimal"
    ],
    "palette": [
      "#121212",
      "#1e1e1e",
      "#a6e3a1",
      "#f38ba8"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/43PR/dotfiles.git \"$HOME/HyprlandStudio-Rices/43pr-dotfiles\" && cd \"$HOME/HyprlandStudio-Rices/43pr-dotfiles\" && echo 'Review install.sh, then run ./install.sh (keep this folder — configs are symlinked).'",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/43PR/dotfiles"
    ],
    "archived": false,
    "pins": {
      "https://github.com/43PR/dotfiles.git": "3855e505d9ae5baf78e2e7bbfe257b80abc25b7f"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "ambxst",
    "name": "Ambxst",
    "author": "Axenide",
    "repo": "Axenide/Ambxst",
    "stars": 1919,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "The Quickshell successor to Ax-Shell — an extremely customizable Hyprland shell.",
    "description": "Axenide's rewrite of Ax-Shell on Quickshell: a modular, heavily themeable desktop shell with a backend daemon, translations and a Nix flake.",
    "highlights": [
      "Successor to the archived Ax-Shell",
      "Modular QML widgets & backend",
      "Nix flake included",
      "Multi-language UI"
    ],
    "tags": [
      "Quickshell",
      "Full DE",
      "NixOS Flake"
    ],
    "palette": [
      "#101014",
      "#1b1b22",
      "#9ccfd8",
      "#eb6f92"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/Axenide/Ambxst.git \"$HOME/HyprlandStudio-Rices/Ambxst\" && cd \"$HOME/HyprlandStudio-Rices/Ambxst\" && echo 'Review install.sh, then run ./install.sh'",
    "distro_commands": {
      "nixos": "nix flake show github:Axenide/Ambxst/bbef2ed289b60f5730f3c3e04d6c72a610efae69 && echo 'Add github:Axenide/Ambxst/bbef2ed289b60f5730f3c3e04d6c72a610efae69 to your flake inputs!'"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/Axenide/Ambxst"
    ],
    "archived": false,
    "pins": {
      "https://github.com/Axenide/Ambxst.git": "bbef2ed289b60f5730f3c3e04d6c72a610efae69"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "linuxmobile-hyprland",
    "name": "Linuxmobile Hyprland Dots",
    "author": "linuxmobile",
    "repo": "linuxmobile/hyprland-dots",
    "stars": 1697,
    "shell_engine": "Waybar + Minimal Stack",
    "category": "Soft Minimalist",
    "tagline": "Harmonizing Hyprland's tiling logic with a calm, soft-spoken minimalist aesthetic.",
    "description": "Celebrated for refined typography, gentle pastel contrast, clean window proportions, and uncluttered Waybar & terminal configs that feel cohesive and serene.",
    "highlights": [
      "Calm pastel & soft dark aesthetics with balanced whitespace",
      "Clean, readable Hyprland, Waybar, Kitty & Neovim configs",
      "Lightweight with minimal background RAM overhead",
      "Great starting template for custom rices on any distro"
    ],
    "tags": [
      "Waybar",
      "Minimal",
      "Multi-Distro"
    ],
    "palette": [
      "#16161e",
      "#1f2335",
      "#e0af68",
      "#7dcfff"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "nixos",
      "fedora",
      "gentoo",
      "opensuse",
      "debian",
      "void"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "wofi",
      "kitty",
      "swaync",
      "wl-clipboard",
      "grim",
      "slurp",
      "git"
    ],
    "default_command": "hs_clone https://github.com/linuxmobile/hyprland-dots.git \"$HOME/HyprlandStudio-Rices/linuxmobile-hyprland-dots\" --depth=1 && ls -la \"$HOME/HyprlandStudio-Rices/linuxmobile-hyprland-dots\"",
    "distro_commands": {},
    "preview_images": [
      "https://raw.githubusercontent.com/linuxmobile/hyprland-dots/Sakura/assets/r-unixporn.webp",
      "https://opengraph.githubassets.com/1/linuxmobile/hyprland-dots"
    ],
    "archived": true,
    "pins": {
      "https://github.com/linuxmobile/hyprland-dots.git": "ccf0161276fac2e87301d399609dcad377038c4e"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "hyprland-material-you",
    "name": "HyprYou (Hyprland Material You)",
    "author": "koeqaife",
    "repo": "koeqaife/hyprland-material-you",
    "stars": 1567,
    "shell_engine": "Waybar + Material You",
    "category": "Dynamic Color Rice",
    "tagline": "Android Material You dynamic color generation extracted live from your wallpaper.",
    "description": "Automatically extracts harmonious Material You palettes from any wallpaper and applies them seamlessly across Hyprland borders, Waybar, GTK apps, Rofi, and terminal themes.",
    "highlights": [
      "True Material You dynamic color generation from wallpapers",
      "Cohesive GTK, Waybar, Hyprland & Rofi palette updates",
      "Smooth animations & rounded card geometry",
      "Built-in installer script"
    ],
    "tags": [
      "Waybar",
      "Material You",
      "Animations"
    ],
    "palette": [
      "#141218",
      "#211f26",
      "#d0bcff",
      "#ccc2dc"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "fedora"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "rofi",
      "kitty",
      "swww",
      "swaync",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "git"
    ],
    "default_command": "hs_clone https://github.com/koeqaife/hyprland-material-you.git \"$HOME/HyprlandStudio-Rices/hyprland-material-you\" && echo 'Build with makepkg -si (see README); dependencies are listed in depends.txt.'",
    "distro_commands": {
      "arch": "hs_aur hypryou"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/koeqaife/hyprland-material-you"
    ],
    "archived": false,
    "pins": {
      "https://github.com/koeqaife/hyprland-material-you.git": "651c69f9188be975fe3f50310b5afe2b3e754930"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "axenide-ax-shell",
    "name": "Ax-Shell (Dynamic Notch)",
    "author": "Axenide",
    "repo": "Axenide/Ax-Shell",
    "stars": 1559,
    "shell_engine": "Fabric (Python GTK)",
    "category": "Dynamic Island Shell",
    "tagline": "Hackable Python/Fabric Hyprland shell with macOS-inspired interactive notch & pill widgets.",
    "description": "A playful yet fast desktop shell powered by Fabric (Python + GTK) featuring an expandable top notch for media, calendar, dashboard, clipboard, and app launcher with smooth animations.",
    "highlights": [
      "Interactive expanding top notch & dynamic pill widgets",
      "Written in clean hackable Python + Fabric framework",
      "Built-in Kanban, wallpaper picker, power menu & OSD",
      "One-line installer script"
    ],
    "tags": [
      "AGS / Fabric",
      "Modern",
      "Animations"
    ],
    "palette": [
      "#0f0f15",
      "#1c1c28",
      "#ff6e9c",
      "#64d2ff"
    ],
    "bar_style": "island",
    "native_distros": [
      "arch",
      "fedora"
    ],
    "dependencies": [
      "hyprland",
      "kitty",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_run_remote bash https://raw.githubusercontent.com/Axenide/Ax-Shell/1a3551fb6d1d5354c99f31880a39f7c7149da78e/install.sh 61f0e36a1f31124f7d2bf4e44caaea895355b0e55999fc56a110ca2f03cf91f6",
    "distro_commands": {},
    "preview_images": [
      "https://raw.githubusercontent.com/Axenide/Ax-Shell/main/assets/cover.png",
      "https://opengraph.githubassets.com/1/Axenide/Ax-Shell"
    ],
    "archived": true,
    "pins": {
      "https://github.com/Axenide/Ax-Shell.git": "1a3551fb6d1d5354c99f31880a39f7c7149da78e"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "fufexan-nixos-dots",
    "name": "Fufexan's NixOS Hyprland Flake",
    "author": "fufexan",
    "repo": "fufexan/dotfiles",
    "stars": 1163,
    "shell_engine": "NixOS Flake + Home Manager",
    "category": "NixOS Gold Standard",
    "tagline": "Modular declarative NixOS & Home Manager Hyprland configuration by a Hyprland/Nix maintainer.",
    "description": "Widely regarded as the cleanest reference architecture for declarative Hyprland on NixOS — featuring Home Manager modules, Wayland portals, GPU tuning, PipeWire, and reproducible theming.",
    "highlights": [
      "Maintained by a core Hyprland Nix packaging contributor",
      "100% declarative NixOS + Home Manager Flake design",
      "Cleanly split system, home, compositor & theme modules",
      "Ideal blueprint for reproducible multi-machine NixOS setups"
    ],
    "tags": [
      "NixOS Flake",
      "Minimal",
      "Waybar"
    ],
    "palette": [
      "#11151c",
      "#1b2230",
      "#7aa2f7",
      "#73daca"
    ],
    "bar_style": "top",
    "native_distros": [
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "kitty",
      "wl-clipboard",
      "grim",
      "slurp",
      "git"
    ],
    "default_command": "hs_clone https://github.com/fufexan/dotfiles.git \"$HOME/HyprlandStudio-Rices/fufexan-dotfiles\" --depth=1 && cd \"$HOME/HyprlandStudio-Rices/fufexan-dotfiles\" && ls -la",
    "distro_commands": {
      "nixos": "hs_clone https://github.com/fufexan/dotfiles.git \"$HOME/HyprlandStudio-Rices/fufexan-dotfiles\" --depth=1 && cd \"$HOME/HyprlandStudio-Rices/fufexan-dotfiles\" && nix flake metadata"
    },
    "preview_images": [
      "https://github.com/user-attachments/assets/97f033ba-408e-4463-bf86-1d9729b3689c",
      "https://opengraph.githubassets.com/1/fufexan/dotfiles"
    ],
    "archived": false,
    "pins": {
      "https://github.com/fufexan/dotfiles.git": "ded2b5edd9a7a61b30dc0a9558fe520d4915c64f"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "wayle",
    "name": "Wayle (HyprPanel successor)",
    "author": "wayle-rs",
    "repo": "wayle-rs/wayle",
    "stars": 1041,
    "shell_engine": "Rust + GTK4",
    "category": "Panel / Bar",
    "tagline": "Compositor-agnostic Rust shell from the HyprPanel author — where HyprPanel development moved.",
    "description": "Wayle (Wayland Elements) is a GTK4 + Rust desktop shell with extensive customization, built by the HyprPanel developer as its maintained successor.",
    "highlights": [
      "Native Rust/GTK4 — no JS runtime",
      "Works beyond Hyprland",
      "Extensive theming & custom icons",
      "AUR binary package"
    ],
    "tags": [
      "Minimal",
      "Multi-Distro"
    ],
    "palette": [
      "#0e1016",
      "#191c25",
      "#89b4fa",
      "#f9e2af"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/wayle-rs/wayle.git \"$HOME/HyprlandStudio-Rices/wayle\" && echo 'Build with cargo — see https://wayle.app/guide/getting-started'",
    "distro_commands": {
      "arch": "hs_aur wayle-bin"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/wayle-rs/wayle"
    ],
    "archived": false,
    "pins": {
      "https://github.com/wayle-rs/wayle.git": "e4a1e0d62cc16984439e4cb5b4634589a4619222"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "linkfrg-dotfiles",
    "name": "linkfrg Ignis Dotfiles",
    "author": "linkfrg",
    "repo": "linkfrg/dotfiles",
    "stars": 1005,
    "shell_engine": "Ignis (Python GTK4)",
    "category": "Full Desktop Suite",
    "tagline": "Material-styled Hyprland desktop built on Ignis, the Python GTK4 widget framework by the same author.",
    "description": "A clean Material-inspired Hyprland setup whose bar, launcher and control center are written with Ignis (Python + GTK4), managed as a Nix flake.",
    "highlights": [
      "Widgets written in Python with Ignis",
      "Material design aesthetic",
      "Nix flake + modules",
      "From the Ignis framework author"
    ],
    "tags": [
      "AGS / Fabric",
      "Material You",
      "NixOS Flake"
    ],
    "palette": [
      "#141218",
      "#211f26",
      "#d0bcff",
      "#efb8c8"
    ],
    "bar_style": "top",
    "native_distros": [
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "wl-clipboard",
      "grim",
      "slurp",
      "git"
    ],
    "default_command": "hs_clone https://github.com/linkfrg/dotfiles.git \"$HOME/HyprlandStudio-Rices/linkfrg-dotfiles\" && echo 'Inspect flake.nix and modules/ before applying.'",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/linkfrg/dotfiles"
    ],
    "archived": false,
    "pins": {
      "https://github.com/linkfrg/dotfiles.git": "9d1e780d5c5fd6067bd3ce6d7cbdccd196afbd72"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "linux-retroism",
    "name": "Linux Retroism",
    "author": "diinki",
    "repo": "diinki/linux-retroism",
    "stars": 847,
    "shell_engine": "Quickshell (QML)",
    "category": "Themed Rice",
    "tagline": "A 1990s retro desktop for Hyprland or Sway — beveled windows, GTK theme and icons included.",
    "description": "A nostalgic 90s-style rice built on Quickshell with a matching GTK theme, icon theme and wallpapers, plus a backup-aware installer.",
    "highlights": [
      "Full retro look: GTK + icon themes",
      "Works on Hyprland or Sway",
      "Installer with automatic backup",
      "Bundled wallpapers"
    ],
    "tags": [
      "Quickshell",
      "Minimal"
    ],
    "palette": [
      "#008080",
      "#c0c0c0",
      "#000080",
      "#ffffff"
    ],
    "bar_style": "bottom",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl",
      "kitty"
    ],
    "default_command": "hs_clone https://github.com/diinki/linux-retroism.git \"$HOME/HyprlandStudio-Rices/linux-retroism\" && cd \"$HOME/HyprlandStudio-Rices/linux-retroism\" && echo 'Review install.sh, then run ./install.sh'",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/diinki/linux-retroism"
    ],
    "archived": false,
    "pins": {
      "https://github.com/diinki/linux-retroism.git": "255eb6a7b5a0d26413eea8dc5f47e8d67bb4b1ff"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "archeclipse",
    "name": "ArchEclipse",
    "author": "AymanLyesri",
    "repo": "AymanLyesri/ArchEclipse",
    "stars": 716,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "Highly polished, performance-focused Arch + Hyprland + Quickshell dotfiles with dynamic theming.",
    "description": "Performance-tuned Arch Linux dotfiles combining Hyprland, Quickshell and Python tooling, with a maintained installer and wiki.",
    "highlights": [
      "Performance-focused defaults",
      "Dynamic wallpaper theming",
      "Python installer & maintenance tools",
      "Detailed wiki"
    ],
    "tags": [
      "Quickshell",
      "Material You",
      "Animations"
    ],
    "palette": [
      "#0b0b10",
      "#17171f",
      "#c4a7e7",
      "#f6c177"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl",
      "hyprpaper"
    ],
    "default_command": "hs_run_remote python3 https://raw.githubusercontent.com/AymanLyesri/ArchEclipse/8293d0f4867c4b3dd5de9b9d45db31c04f44a3fb/.config/hypr/maintenance/install.py adb079a19949b85946bd6fbccbd994dbc3c7ffb94a7f105f559ffa80d07c9936",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/AymanLyesri/ArchEclipse"
    ],
    "archived": false,
    "pins": {
      "https://github.com/AymanLyesri/ArchEclipse.git": "8293d0f4867c4b3dd5de9b9d45db31c04f44a3fb"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "nucleus-shell",
    "name": "Nucleus Shell",
    "author": "nucleus-hq",
    "repo": "nucleus-hq/nucleus-shell",
    "stars": 716,
    "shell_engine": "Quickshell + C++",
    "category": "Full Desktop Suite",
    "tagline": "Flexible, extensible Hyprland desktop shell built with QML, C++ and JavaScript.",
    "description": "An extensible Quickshell-based desktop shell with a conservative unified installer that prompts before destructive changes.",
    "highlights": [
      "Extensible QML / C++ architecture",
      "Installer prompts before destructive changes",
      "AUR package available",
      "Active community"
    ],
    "tags": [
      "Quickshell",
      "Full DE"
    ],
    "palette": [
      "#0d0f14",
      "#181b22",
      "#5ec4ff",
      "#ff9e64"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/nucleus-hq/nucleus-shell.git \"$HOME/HyprlandStudio-Rices/nucleus-shell\" && cd \"$HOME/HyprlandStudio-Rices/nucleus-shell/install\" && echo 'Review unified.sh, then run ./unified.sh'",
    "distro_commands": {
      "arch": "hs_aur nucleus-shell"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/nucleus-hq/nucleus-shell"
    ],
    "archived": false,
    "pins": {
      "https://github.com/nucleus-hq/nucleus-shell.git": "969f2f303f74eb7d3bf196f70055e55364e341df"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "sly-harvey-nixos",
    "name": "Sly-Harvey NixOS",
    "author": "Sly-Harvey",
    "repo": "Sly-Harvey/NixOS",
    "stars": 622,
    "shell_engine": "NixOS Flake + Home Manager",
    "category": "NixOS Configuration",
    "tagline": "NixOS + Hyprland rice with flakes, Home Manager and dev-shells — auto-generates hardware config.",
    "description": "A complete flake-based NixOS Hyprland system with Home Manager, dev shells and an installer that handles hosts, username and hardware-configuration.nix.",
    "highlights": [
      "Flakes + Home Manager",
      "Installer auto-generates hardware-configuration.nix",
      "Per-host modules & dev-shells",
      "Live-ISO install script"
    ],
    "tags": [
      "NixOS Flake",
      "Full DE"
    ],
    "palette": [
      "#0f111a",
      "#1a1c25",
      "#7dcfff",
      "#ff757f"
    ],
    "bar_style": "top",
    "native_distros": [
      "nixos"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "kitty",
      "git"
    ],
    "default_command": "hs_clone https://github.com/Sly-Harvey/NixOS.git \"$HOME/HyprlandStudio-Rices/Sly-Harvey-NixOS\" && echo 'Inspect flake.nix and hosts/ before running install.sh'",
    "distro_commands": {
      "nixos": "hs_clone https://github.com/Sly-Harvey/NixOS.git \"$HOME/NixOS\" && cd \"$HOME/NixOS\" && echo 'Review install.sh, then run ./install.sh'"
    },
    "preview_images": [
      "https://opengraph.githubassets.com/1/Sly-Harvey/NixOS"
    ],
    "archived": false,
    "pins": {
      "https://github.com/Sly-Harvey/NixOS.git": "20cbc6b92cf4b4ac4c5bddf890372ff70e7e59af"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "soldoestech-hyprv4",
    "name": "SolDoesTech HyprV4",
    "author": "SolDoesTech",
    "repo": "SolDoesTech/HyprV4",
    "stars": 543,
    "shell_engine": "Waybar + Wofi",
    "category": "Beginner Friendly",
    "tagline": "Classic beginner-friendly Hyprland rice with clean dark glass Waybar, Wofi & light/dark toggle.",
    "description": "A clean, approachable Hyprland setup with clear documentation, simple shell scripts, glassmorphic Waybar, Wofi launcher, Kitty config, and an instant light/dark mode switch.",
    "highlights": [
      "Beginner-friendly readable config files & simple scripts",
      "One-click light/dark theme toggle",
      "Lightweight Waybar + Wofi + Kitty + SwayNC stack",
      "Easy to customize on Arch, Fedora, Gentoo or Void"
    ],
    "tags": [
      "Waybar",
      "Minimal",
      "Multi-Distro"
    ],
    "palette": [
      "#111318",
      "#1e222a",
      "#61afef",
      "#c678dd"
    ],
    "bar_style": "floating",
    "native_distros": [
      "arch",
      "fedora",
      "opensuse",
      "gentoo"
    ],
    "dependencies": [
      "hyprland",
      "waybar",
      "wofi",
      "kitty",
      "swww",
      "swaync",
      "wl-clipboard",
      "grim",
      "slurp",
      "thunar",
      "git"
    ],
    "default_command": "hs_clone https://github.com/SolDoesTech/HyprV4.git \"$HOME/HyprlandStudio-Rices/HyprV4\" --depth=1 && cd \"$HOME/HyprlandStudio-Rices/HyprV4\" && chmod +x set-hypr && ./set-hypr",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/SolDoesTech/HyprV4"
    ],
    "archived": false,
    "pins": {
      "https://github.com/SolDoesTech/HyprV4.git": "c81cf650443d680bf7a589de6128d01020dd1bc6"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "minflair",
    "name": "Minflair",
    "author": "t4lentles5",
    "repo": "t4lentles5/minflair",
    "stars": 320,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "Modular Arch Quickshell desktop for Hyprland & Niri with three live bar styles and adaptive wallpaper theming.",
    "description": "Minimal-by-design Arch Linux desktop for Hyprland and Niri built on Quickshell. Switch live between Convex, Island and Edge top bars, extract dynamic wallpaper accents across terminals, Neovim, GTK, Qt and SDDM, and pick only the components you want with its interactive Rust CLI installer.",
    "highlights": [
      "Hyprland & Niri support with live Convex, Island and Edge bar styles",
      "Real-time adaptive wallpaper colors across bar, Kitty, Neovim, GTK, Qt & SDDM",
      "Unified OSD, media visualizer, smart launcher, Pomodoro, package store & lock screen",
      "Modular Rust CLI installer & gaming mode with per-component selection"
    ],
    "tags": [
      "Quickshell",
      "Full DE",
      "Minimal",
      "Animations"
    ],
    "palette": [
      "#0c0b08",
      "#18160f",
      "#ccb565",
      "#95cc64"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "hypridle",
      "kitty",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "starship",
      "fastfetch",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/t4lentles5/minflair.git \"$HOME/HyprlandStudio-Rices/minflair\" && cd \"$HOME/HyprlandStudio-Rices/minflair\" && echo 'Arch-based distros only: the installer needs pacman. Review install.sh (or build the Rust CLI with cargo install --path cli --locked), then run: ./install.sh --dry-run or ./install.sh'",
    "distro_commands": {},
    "preview_images": [
      "https://raw.githubusercontent.com/t4lentles5/minflair-assets/main/previews/convex.png",
      "https://raw.githubusercontent.com/t4lentles5/minflair-assets/main/previews/edge.png",
      "https://opengraph.githubassets.com/1/t4lentles5/minflair"
    ],
    "archived": false,
    "pins": {
      "https://github.com/t4lentles5/minflair.git": "3307dceb2c4bd182d21dbf04a0a79f7ef7df0328"
    },
    "pinned_on": "2027-01-01"
  },
  {
    "id": "hyprconf",
    "name": "Hyprconf",
    "author": "shell-ninja",
    "repo": "shell-ninja/hyprconf",
    "stars": 283,
    "shell_engine": "Quickshell (QML)",
    "category": "Minimal Rice",
    "tagline": "Minimal yet gorgeous Quickshell-based Hyprland dotfiles for Arch, Fedora and Debian.",
    "description": "A lightweight Hyprland rice built on Quickshell with a setup script that targets Arch, Fedora and Debian-based systems.",
    "highlights": [
      "Arch, Fedora & Debian setup script",
      "Minimal Quickshell bar & widgets",
      "Regular releases with notes",
      "Update script included"
    ],
    "tags": [
      "Quickshell",
      "Minimal",
      "Multi-Distro"
    ],
    "palette": [
      "#111318",
      "#1c1f26",
      "#8fbcbb",
      "#d08770"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch",
      "fedora",
      "debian"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/shell-ninja/hyprconf.git \"$HOME/HyprlandStudio-Rices/hyprconf\" && cd \"$HOME/HyprlandStudio-Rices/hyprconf\" && echo 'Review setup.sh, then run ./setup.sh'",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/shell-ninja/hyprconf"
    ],
    "archived": false,
    "pins": {
      "https://github.com/shell-ninja/hyprconf.git": "ef4f3027d73a5a2764e5ae41e9ad0846b9a9fbf9"
    },
    "pinned_on": "2026-12-09"
  },
  {
    "id": "lickintosh",
    "name": "Lickintosh",
    "author": "kelian-4",
    "repo": "kelian-4/lickintosh",
    "stars": 80,
    "shell_engine": "Quickshell (QML)",
    "category": "Full Desktop Suite",
    "tagline": "A macOS Tahoe-inspired Quickshell desktop: global menu, notch, dock, Control Center, Spotlight and liquid glass.",
    "description": "A complete macOS-style shell for Hyprland 0.57+ built on Quickshell — Apple menu and per-app global menu, an expanding notch, a magnifying dock, desktop icons and widgets, Control Center, Spotlight search, a PAM lock screen and a bundled Hyprland plugin for real liquid-glass blur. Ships a graphical installer with doctor, update and uninstall modes.",
    "highlights": [
      "macOS Tahoe look: top bar, global menu, notch & dock",
      "Control Center, Spotlight and a built-in Settings app",
      "Liquid-glass Hyprland plugin installed automatically",
      "Graphical installer with --doctor and --uninstall"
    ],
    "tags": [
      "Quickshell",
      "Full DE",
      "macOS",
      "Animations"
    ],
    "palette": [
      "#1c1c1e",
      "#2c2c2e",
      "#0a84ff",
      "#bf5af2"
    ],
    "bar_style": "top",
    "native_distros": [
      "arch",
      "fedora",
      "debian"
    ],
    "dependencies": [
      "hyprland",
      "quickshell",
      "hypridle",
      "hyprpolkitagent",
      "wl-clipboard",
      "cliphist",
      "grim",
      "slurp",
      "wireplumber",
      "brightnessctl",
      "fish",
      "git",
      "curl"
    ],
    "default_command": "hs_clone https://github.com/kelian-4/lickintosh.git \"$HOME/HyprlandStudio-Rices/lickintosh\" && cd \"$HOME/HyprlandStudio-Rices/lickintosh\" && echo 'Review setup.fish (it installs packages, builds a Hyprland glass plugin and asks before replacing your Hyprland config), then run: ./setup.sh'",
    "distro_commands": {},
    "preview_images": [
      "https://opengraph.githubassets.com/1/kelian-4/lickintosh"
    ],
    "archived": false,
    "pins": {
      "https://github.com/kelian-4/lickintosh.git": "ad51f1d51ddba37d635033ba93960b678dd514d4"
    },
    "pinned_on": "2026-12-15"
  }
];
