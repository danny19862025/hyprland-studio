use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Distro {
    Arch,
    NixOS,
    Fedora,
    Gentoo,
    OpenSuse,
    Debian,
    Ubuntu,
    Void,
    Alpine,
    Solus,
    NixUniversal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportTier {
    /// Arch Linux (and derivatives): the platform Hyprland Studio is developed
    /// and tested on.
    Primary,
    /// Package names and commands are best-effort and not regularly tested.
    Experimental,
}

impl SupportTier {
    pub fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary · Tested",
            Self::Experimental => "Experimental",
        }
    }
}

impl Distro {
    pub const ALL: &'static [Distro] = &[
        Distro::Arch,
        Distro::NixOS,
        Distro::Fedora,
        Distro::Gentoo,
        Distro::OpenSuse,
        Distro::Debian,
        Distro::Ubuntu,
        Distro::Void,
        Distro::Alpine,
        Distro::Solus,
        Distro::NixUniversal,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Arch => "arch",
            Self::NixOS => "nixos",
            Self::Fedora => "fedora",
            Self::Gentoo => "gentoo",
            Self::OpenSuse => "opensuse",
            Self::Debian => "debian",
            Self::Ubuntu => "ubuntu",
            Self::Void => "void",
            Self::Alpine => "alpine",
            Self::Solus => "solus",
            Self::NixUniversal => "nix",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "arch" | "archlinux" | "cachyos" | "endeavouros" | "manjaro" | "garuda" | "artix" => {
                Some(Self::Arch)
            }
            "nixos" => Some(Self::NixOS),
            "fedora" | "nobara" | "ultramarine" => Some(Self::Fedora),
            "gentoo" | "funtoo" => Some(Self::Gentoo),
            "opensuse" | "opensuse-tumbleweed" | "opensuse-slowroll" | "suse" => {
                Some(Self::OpenSuse)
            }
            "debian" => Some(Self::Debian),
            "ubuntu" | "pop" | "linuxmint" => Some(Self::Ubuntu),
            "void" | "voidlinux" => Some(Self::Void),
            "alpine" => Some(Self::Alpine),
            "solus" => Some(Self::Solus),
            "nix" | "nix-universal" | "universal" => Some(Self::NixUniversal),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Arch => "Arch Linux (& derivatives)",
            Self::NixOS => "NixOS",
            Self::Fedora => "Fedora Linux",
            Self::Gentoo => "Gentoo Linux",
            Self::OpenSuse => "openSUSE Tumbleweed",
            Self::Debian => "Debian (Testing / Sid)",
            Self::Ubuntu => "Ubuntu (24.10+)",
            Self::Void => "Void Linux",
            Self::Alpine => "Alpine Linux (Edge)",
            Self::Solus => "Solus",
            Self::NixUniversal => "Any Distro (Nix Package Manager)",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::Arch => "Arch",
            Self::NixOS => "NixOS",
            Self::Fedora => "Fedora",
            Self::Gentoo => "Gentoo",
            Self::OpenSuse => "openSUSE",
            Self::Debian => "Debian",
            Self::Ubuntu => "Ubuntu",
            Self::Void => "Void",
            Self::Alpine => "Alpine",
            Self::Solus => "Solus",
            Self::NixUniversal => "Nix",
        }
    }

    pub fn package_manager(self) -> &'static str {
        match self {
            Self::Arch => "pacman / AUR",
            Self::NixOS => "nix / nixos-rebuild",
            Self::Fedora => "dnf / COPR",
            Self::Gentoo => "emerge (Portage)",
            Self::OpenSuse => "zypper",
            Self::Debian => "apt",
            Self::Ubuntu => "apt (universe)",
            Self::Void => "xbps-install",
            Self::Alpine => "apk",
            Self::Solus => "eopkg",
            Self::NixUniversal => "nix profile",
        }
    }

    pub fn support_tier(self) -> SupportTier {
        match self {
            Self::Arch => SupportTier::Primary,
            _ => SupportTier::Experimental,
        }
    }

    pub fn is_experimental(self) -> bool {
        self.support_tier() == SupportTier::Experimental
    }

    pub fn wiki_note(self) -> &'static str {
        match self {
            Self::Arch => "Officially tested by Hyprland. Core packages come from extra; Quickshell/AGS/Caelestia/Wallust use paru or yay.",
            Self::NixOS => "Supported by Hyprland upstream (experimental in Hyprland Studio). Enable programs.hyprland in configuration.nix or Flakes; Hyprland Studio generates your ready-to-import .nix module.",
            Self::Fedora => "Fedora 40+ ships Hyprland in official repos. Extra companion tools (hyprlock, hypridle, hyprpaper, swww) come from the maintained sdegler/hyprland COPR.",
            Self::Gentoo => "Hyprland lives in Gentoo's main tree (gui-wm/hyprland). Add the GURU overlay (eselect repository enable guru) for extras like cliphist & swww.",
            Self::OpenSuse => "Well supported on Tumbleweed & Slowroll via zypper. Not supported on openSUSE Leap due to older Wayland/compiler libraries.",
            Self::Debian => "Requires Debian Trixie (testing) or Sid (unstable). Bookworm/stable lacks modern Wayland and compiler dependencies.",
            Self::Ubuntu => "Available in Ubuntu 24.10+ universe repos. On Ubuntu 24.04 LTS, use JaKooLit's Ubuntu-Hyprland installer or the Nix package manager.",
            Self::Void => "Not in official Void repos. Hyprland Studio configures the community Makrennel/hyprland-void binary repository for xbps-install.",
            Self::Alpine => "Requires Alpine Edge with community/testing repositories enabled plus seatd/elogind for Wayland session access.",
            Self::Solus => "Supported via eopkg on Solus rolling release. Some bleeding-edge shells (Quickshell/AGS) may require building from source or Nix.",
            Self::NixUniversal => "Recommended by the Hyprland Wiki for distros with older libraries: installs isolated Hyprland packages via Nix without breaking host libs.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SystemProfile {
    pub distro: Distro,
    pub pretty_name: String,
    pub os_id: String,
    pub version_id: String,
    pub aur_helper: Option<String>,
    pub has_nix: bool,
    pub has_nvidia: bool,
    pub in_hyprland_session: bool,
    pub hyprland_version: Option<String>,
    pub terminal_cmd: Option<String>,
}

/// Parse `/etc/os-release` contents into `(Distro, pretty_name, id, version_id)`.
pub fn parse_os_release(content: &str) -> (Distro, String, String, String) {
    let mut id = String::new();
    let mut id_like = String::new();
    let mut pretty = String::new();
    let mut version_id = String::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
        match k {
            "ID" => id = val.to_ascii_lowercase(),
            "ID_LIKE" => id_like = val.to_ascii_lowercase(),
            "PRETTY_NAME" => pretty = val,
            "VERSION_ID" => version_id = val,
            _ => {}
        }
    }

    let distro = classify_os_ids(&id, &id_like);
    if pretty.is_empty() {
        pretty = distro.display_name().to_string();
    }
    (distro, pretty, id, version_id)
}

pub fn classify_os_ids(id: &str, id_like: &str) -> Distro {
    let exact = match id {
        "arch" | "archarm" | "cachyos" | "endeavouros" | "manjaro" | "garuda" | "artix"
        | "arcolinux" | "steamos" | "archcraft" => Some(Distro::Arch),
        "nixos" => Some(Distro::NixOS),
        "fedora" | "nobara" | "ultramarine" | "bazzite" => Some(Distro::Fedora),
        "gentoo" | "funtoo" | "calculate" => Some(Distro::Gentoo),
        "opensuse-tumbleweed" | "opensuse-slowroll" | "opensuse" | "opensuse-leap" => {
            Some(Distro::OpenSuse)
        }
        "debian" => Some(Distro::Debian),
        "ubuntu" | "pop" | "linuxmint" | "elementary" | "zorin" => Some(Distro::Ubuntu),
        "void" => Some(Distro::Void),
        "alpine" | "postmarketos" => Some(Distro::Alpine),
        "solus" => Some(Distro::Solus),
        _ => None,
    };
    if let Some(d) = exact {
        return d;
    }
    for token in id_like.split_whitespace() {
        match token {
            "arch" | "archlinux" => return Distro::Arch,
            "fedora" => return Distro::Fedora,
            "gentoo" => return Distro::Gentoo,
            "suse" | "opensuse" => return Distro::OpenSuse,
            "ubuntu" => return Distro::Ubuntu,
            "debian" => return Distro::Debian,
            "alpine" => return Distro::Alpine,
            _ => {}
        }
    }
    Distro::NixUniversal
}

pub fn command_exists(cmd: &str) -> bool {
    if cmd.contains('/') {
        return Path::new(cmd).is_file();
    }
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(cmd);
        if candidate.is_file() {
            return true;
        }
    }
    false
}

pub fn detect_system() -> SystemProfile {
    let os_release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let (mut distro, pretty_name, os_id, version_id) = parse_os_release(&os_release);
    if distro == Distro::NixUniversal && Path::new("/etc/nixos/configuration.nix").exists() {
        distro = Distro::NixOS;
    }

    let aur_helper = ["paru", "yay"]
        .into_iter()
        .find(|c| command_exists(c))
        .map(String::from);

    let has_nix = command_exists("nix");
    let has_nvidia = detect_nvidia();
    let in_hyprland_session = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some();
    let hyprland_version = detect_hyprland_version();
    let terminal_cmd = detect_terminal();

    SystemProfile {
        distro,
        pretty_name,
        os_id,
        version_id,
        aur_helper,
        has_nix,
        has_nvidia,
        in_hyprland_session,
        hyprland_version,
        terminal_cmd,
    }
}

fn detect_nvidia() -> bool {
    if Path::new("/proc/driver/nvidia/version").exists() {
        return true;
    }
    if let Ok(entries) = fs::read_dir("/sys/bus/pci/devices") {
        for entry in entries.flatten() {
            let vendor = fs::read_to_string(entry.path().join("vendor")).unwrap_or_default();
            let class = fs::read_to_string(entry.path().join("class")).unwrap_or_default();
            if vendor.trim().eq_ignore_ascii_case("0x10de")
                && (class.trim().starts_with("0x0300") || class.trim().starts_with("0x0302"))
            {
                return true;
            }
        }
    }
    false
}

fn detect_hyprland_version() -> Option<String> {
    if !command_exists("Hyprland") && !command_exists("hyprland") {
        return None;
    }
    let bin = if command_exists("Hyprland") {
        "Hyprland"
    } else {
        "hyprland"
    };
    let out = Command::new(bin).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .next()
        .map(|l| l.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Terminals Hyprland Studio can open, in the order it tries them: `$TERMINAL`
/// first, then a fixed preference list. `--detect` and the launcher share this
/// list so the reported terminal is the one that actually opens.
pub fn terminal_candidates() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(env_term) = std::env::var("TERMINAL") {
        let trimmed = env_term.trim();
        if !trimmed.is_empty() && command_exists(trimmed) {
            out.push(trimmed.to_string());
        }
    }
    for t in [
        "ghostty",
        "kitty",
        "alacritty",
        "foot",
        "wezterm",
        "konsole",
        "gnome-terminal",
        "xfce4-terminal",
        "xterm",
    ] {
        if command_exists(t) && !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

pub fn detect_terminal() -> Option<String> {
    terminal_candidates().into_iter().next()
}

#[derive(Clone, Copy, Debug)]
pub struct DepSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub binary_check: &'static str,
    pub core: bool,
}

pub const DEPENDENCIES: &[DepSpec] = &[
    DepSpec {
        id: "hyprland",
        label: "Hyprland",
        category: "Core",
        description: "Dynamic tiling Wayland compositor",
        binary_check: "Hyprland",
        core: true,
    },
    DepSpec {
        id: "xdg-desktop-portal-hyprland",
        label: "XDG Portal (Hyprland)",
        category: "Core",
        description: "Screen sharing, file dialogs, and desktop portal integration",
        binary_check: "xdg-desktop-portal-hyprland",
        core: true,
    },
    DepSpec {
        id: "hyprpolkitagent",
        label: "HyprPolkitAgent",
        category: "Core",
        description: "Authentication dialog daemon for sudo/admin GUI prompts",
        binary_check: "hyprpolkitagent",
        core: true,
    },
    DepSpec {
        id: "waybar",
        label: "Waybar",
        category: "Shell & Bar",
        description: "Highly customizable Wayland status bar",
        binary_check: "waybar",
        core: true,
    },
    DepSpec {
        id: "wofi",
        label: "Wofi",
        category: "Launcher",
        description: "Lightweight Wayland app & dmenu launcher",
        binary_check: "wofi",
        core: true,
    },
    DepSpec {
        id: "rofi",
        label: "Rofi (Wayland)",
        category: "Launcher",
        description: "Themeable Wayland launcher used by HyDE, ML4W & JaKooLit",
        binary_check: "rofi",
        core: false,
    },
    DepSpec {
        id: "kitty",
        label: "Kitty",
        category: "Terminal",
        description: "GPU-accelerated terminal emulator with image protocol",
        binary_check: "kitty",
        core: true,
    },
    DepSpec {
        id: "ghostty",
        label: "Ghostty",
        category: "Terminal",
        description: "Fast native GPU terminal emulator",
        binary_check: "ghostty",
        core: false,
    },
    DepSpec {
        id: "swaync",
        label: "SwayNC",
        category: "Notifications",
        description: "Notification center and control panel daemon",
        binary_check: "swaync",
        core: true,
    },
    DepSpec {
        id: "wl-clipboard",
        label: "wl-clipboard",
        category: "Utilities",
        description: "Wayland clipboard CLI (wl-copy / wl-paste)",
        binary_check: "wl-copy",
        core: true,
    },
    DepSpec {
        id: "cliphist",
        label: "Cliphist",
        category: "Utilities",
        description: "Wayland clipboard history manager",
        binary_check: "cliphist",
        core: true,
    },
    DepSpec {
        id: "grim",
        label: "Grim",
        category: "Screenshots",
        description: "Wayland screenshot grabber",
        binary_check: "grim",
        core: true,
    },
    DepSpec {
        id: "slurp",
        label: "Slurp",
        category: "Screenshots",
        description: "Interactive screen region selector for screenshots",
        binary_check: "slurp",
        core: true,
    },
    DepSpec {
        id: "wireplumber",
        label: "WirePlumber (wpctl)",
        category: "Audio & Display",
        description: "PipeWire audio volume and session controls",
        binary_check: "wpctl",
        core: true,
    },
    DepSpec {
        id: "brightnessctl",
        label: "Brightnessctl",
        category: "Audio & Display",
        description: "Backlight and display brightness control",
        binary_check: "brightnessctl",
        core: true,
    },
    DepSpec {
        id: "thunar",
        label: "Thunar",
        category: "Apps",
        description: "Fast GTK file manager",
        binary_check: "thunar",
        core: false,
    },
    DepSpec {
        id: "hyprlock",
        label: "Hyprlock",
        category: "Hypr Ecosystem",
        description: "GPU-accelerated screen locker for Hyprland",
        binary_check: "hyprlock",
        core: false,
    },
    DepSpec {
        id: "hypridle",
        label: "Hypridle",
        category: "Hypr Ecosystem",
        description: "Idle management daemon for auto-lock & suspend",
        binary_check: "hypridle",
        core: false,
    },
    DepSpec {
        id: "hyprpaper",
        label: "Hyprpaper",
        category: "Wallpaper",
        description: "Blazing-fast IPC wallpaper daemon for Hyprland",
        binary_check: "hyprpaper",
        core: false,
    },
    DepSpec {
        id: "swww",
        label: "swww",
        category: "Wallpaper",
        description: "Animated wallpaper daemon with smooth transitions",
        binary_check: "swww",
        core: false,
    },
    DepSpec {
        id: "quickshell",
        label: "Quickshell",
        category: "Shell & Bar",
        description: "Qt6/QML desktop shell engine (end-4, Caelestia, Noctalia, DMS)",
        binary_check: "quickshell",
        core: false,
    },
    DepSpec {
        id: "fastfetch",
        label: "Fastfetch",
        category: "Terminal",
        description: "System information dashboard",
        binary_check: "fastfetch",
        core: false,
    },
    DepSpec {
        id: "starship",
        label: "Starship",
        category: "Shell & Prompt",
        description: "Cross-shell minimal prompt",
        binary_check: "starship",
        core: false,
    },
    DepSpec {
        id: "fish",
        label: "Fish Shell",
        category: "Shell & Prompt",
        description: "Friendly interactive shell",
        binary_check: "fish",
        core: false,
    },
    DepSpec {
        id: "git",
        label: "Git",
        category: "Core",
        description: "Required to clone GitHub Hyprland rices",
        binary_check: "git",
        core: true,
    },
    DepSpec {
        id: "curl",
        label: "curl",
        category: "Core",
        description: "Downloads themes, scripts, and GitHub metadata",
        binary_check: "curl",
        core: true,
    },
];

pub fn core_dep_ids() -> Vec<&'static str> {
    DEPENDENCIES
        .iter()
        .filter(|d| d.core)
        .map(|d| d.id)
        .collect()
}

pub fn dep_spec(id: &str) -> Option<&'static DepSpec> {
    DEPENDENCIES.iter().find(|d| d.id == id)
}

pub fn is_dep_installed(id: &str) -> bool {
    let Some(spec) = dep_spec(id) else {
        return command_exists(id);
    };
    if command_exists(spec.binary_check) {
        return true;
    }
    if id == "swww" && command_exists("awww") {
        return true;
    }
    if id == "hyprland" && command_exists("hyprland") {
        return true;
    }
    if id == "xdg-desktop-portal-hyprland" {
        return [
            "/usr/lib/xdg-desktop-portal-hyprland",
            "/usr/libexec/xdg-desktop-portal-hyprland",
            "/run/current-system/sw/libexec/xdg-desktop-portal-hyprland",
        ]
        .iter()
        .any(|p| Path::new(p).exists());
    }
    if id == "hyprpolkitagent" {
        return [
            "/usr/lib/hyprpolkitagent",
            "/usr/libexec/hyprpolkitagent",
            "/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1",
            "/run/current-system/sw/libexec/hyprpolkitagent",
        ]
        .iter()
        .any(|p| Path::new(p).exists());
    }
    false
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageMapping {
    pub package: String,
    pub repo: &'static str,
    pub extra_repo: bool,
}

impl PackageMapping {
    fn official(pkg: &str) -> Self {
        Self {
            package: pkg.to_string(),
            repo: "Official",
            extra_repo: false,
        }
    }
    fn extra(pkg: &str, repo: &'static str) -> Self {
        Self {
            package: pkg.to_string(),
            repo,
            extra_repo: true,
        }
    }
}

/// Resolve a canonical dependency ID to its exact package name on a target distro.
pub fn resolve_package(distro: Distro, dep_id: &str) -> PackageMapping {
    match distro {
        Distro::Arch => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::official("hyprpolkitagent"),
            // rofi 2.x ships native Wayland support; rofi-wayland was dropped.
            "rofi" => PackageMapping::official("rofi"),
            "quickshell" => PackageMapping::official("quickshell"),
            // swww was renamed upstream to awww; Arch only packages awww now.
            "swww" => PackageMapping::official("awww"),
            "ags" => PackageMapping::extra("aylurs-gtk-shell", "AUR"),
            "matugen" => PackageMapping::official("matugen"),
            "wallust" => PackageMapping::extra("wallust", "AUR"),
            "nerd-fonts" => PackageMapping::official("ttf-jetbrains-mono-nerd"),
            other => PackageMapping::official(other),
        },
        Distro::NixOS | Distro::NixUniversal => match dep_id {
            // nixpkgs merged rofi-wayland into rofi (25.11).
            "rofi" => PackageMapping::official("rofi"),
            "nerd-fonts" => PackageMapping::official("nerd-fonts.jetbrains-mono"),
            // nixpkgs attribute is the full name, not the "swaync" binary/config id.
            "swaync" => PackageMapping::official("swaynotificationcenter"),
            other => PackageMapping::official(other),
        },
        Distro::Fedora => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::extra("hyprpolkitagent", "COPR"),
            "hyprlock" => PackageMapping::extra("hyprlock", "COPR"),
            "hypridle" => PackageMapping::extra("hypridle", "COPR"),
            "hyprpaper" => PackageMapping::extra("hyprpaper", "COPR"),
            "swww" => PackageMapping::extra("swww", "COPR"),
            // In Fedora's own repos since Fedora 42+.
            "swaync" => PackageMapping::official("SwayNotificationCenter"),
            "cliphist" => PackageMapping::official("cliphist"),
            "quickshell" => PackageMapping::official("quickshell"),
            // Not in Fedora or the COPR: listing them would fail the whole
            // `dnf install` transaction, so report them as manual instead.
            "ghostty" => PackageMapping::extra("ghostty", "Manual/Nix"),
            "starship" => PackageMapping::extra("starship", "Manual/Nix"),
            "rofi" => PackageMapping::official("rofi"),
            "nerd-fonts" => PackageMapping::official("jetbrains-mono-fonts-all"),
            other => PackageMapping::official(other),
        },
        Distro::Gentoo => match dep_id {
            "hyprland" => PackageMapping::official("gui-wm/hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("gui-libs/xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::extra("gui-apps/hyprpolkitagent", "GURU"),
            "hyprlock" => PackageMapping::official("gui-apps/hyprlock"),
            "hypridle" => PackageMapping::official("gui-apps/hypridle"),
            "hyprpaper" => PackageMapping::official("gui-apps/hyprpaper"),
            "waybar" => PackageMapping::official("gui-apps/waybar"),
            "wofi" => PackageMapping::official("gui-apps/wofi"),
            "rofi" => PackageMapping::official("x11-misc/rofi"),
            "kitty" => PackageMapping::official("x11-terms/kitty"),
            "ghostty" => PackageMapping::extra("x11-terms/ghostty", "GURU"),
            "swaync" => PackageMapping::extra("gui-apps/swaync", "GURU"),
            "wl-clipboard" => PackageMapping::official("gui-apps/wl-clipboard"),
            "cliphist" => PackageMapping::extra("app-misc/cliphist", "GURU"),
            "grim" => PackageMapping::official("gui-apps/grim"),
            "slurp" => PackageMapping::official("gui-apps/slurp"),
            "wireplumber" => PackageMapping::official("media-video/wireplumber"),
            "brightnessctl" => PackageMapping::official("app-misc/brightnessctl"),
            "thunar" => PackageMapping::official("xfce-base/thunar"),
            "swww" => PackageMapping::extra("gui-apps/swww", "GURU"),
            "quickshell" => PackageMapping::extra("gui-apps/quickshell", "GURU"),
            "fastfetch" => PackageMapping::official("app-misc/fastfetch"),
            "starship" => PackageMapping::official("app-shells/starship"),
            "fish" => PackageMapping::official("app-shells/fish"),
            "git" => PackageMapping::official("dev-vcs/git"),
            "curl" => PackageMapping::official("net-misc/curl"),
            "nerd-fonts" => PackageMapping::official("media-fonts/jetbrains-mono"),
            other => PackageMapping::official(other),
        },
        Distro::OpenSuse => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::official("hyprpolkitagent"),
            "rofi" => PackageMapping::official("rofi-wayland"),
            "swaync" => PackageMapping::official("SwayNotificationCenter"),
            "thunar" => PackageMapping::official("thunar"),
            "nerd-fonts" => PackageMapping::official("jetbrains-mono-fonts"),
            other => PackageMapping::official(other),
        },
        Distro::Debian => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::official("policykit-1-gnome"),
            "swaync" => PackageMapping::official("sway-notification-center"),
            "quickshell" => PackageMapping::extra("quickshell", "Manual/Nix"),
            "ghostty" => PackageMapping::extra("ghostty", "Manual/Nix"),
            "swww" => PackageMapping::extra("swww", "Manual/Nix"),
            "nerd-fonts" => PackageMapping::official("fonts-jetbrains-mono"),
            other => PackageMapping::official(other),
        },
        Distro::Ubuntu => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::official("policykit-1-gnome"),
            "swaync" => PackageMapping::official("sway-notification-center"),
            "quickshell" => PackageMapping::extra("quickshell", "Manual/Nix"),
            "ghostty" => PackageMapping::extra("ghostty", "Manual/Nix"),
            "swww" => PackageMapping::extra("swww", "Manual/Nix"),
            "nerd-fonts" => PackageMapping::official("fonts-jetbrains-mono"),
            other => PackageMapping::official(other),
        },
        Distro::Void => match dep_id {
            "hyprland" => PackageMapping::extra("hyprland", "hyprland-void"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::extra("xdg-desktop-portal-hyprland", "hyprland-void")
            }
            "hyprpolkitagent" => PackageMapping::extra("hyprpolkitagent", "hyprland-void"),
            "hyprlock" => PackageMapping::extra("hyprlock", "hyprland-void"),
            "hypridle" => PackageMapping::extra("hypridle", "hyprland-void"),
            "hyprpaper" => PackageMapping::extra("hyprpaper", "hyprland-void"),
            "waybar" => PackageMapping::official("Waybar"),
            "swaync" => PackageMapping::official("SwayNotificationCenter"),
            "thunar" => PackageMapping::official("Thunar"),
            "quickshell" => PackageMapping::extra("quickshell", "Manual/Nix"),
            "nerd-fonts" => PackageMapping::official("nerd-fonts-ttf"),
            other => PackageMapping::official(other),
        },
        Distro::Alpine => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::official("polkit-gnome"),
            "rofi" => PackageMapping::official("rofi-wayland"),
            "swaync" => PackageMapping::extra("swaync", "Testing"),
            "quickshell" => PackageMapping::extra("quickshell", "Testing"),
            "nerd-fonts" => PackageMapping::official("font-jetbrains-mono-nerd"),
            other => PackageMapping::official(other),
        },
        Distro::Solus => match dep_id {
            "hyprland" => PackageMapping::official("hyprland"),
            "xdg-desktop-portal-hyprland" => {
                PackageMapping::official("xdg-desktop-portal-hyprland")
            }
            "hyprpolkitagent" => PackageMapping::official("polkit-gnome"),
            "swaync" => PackageMapping::official("swaync"),
            "quickshell" => PackageMapping::extra("quickshell", "Manual/Nix"),
            "nerd-fonts" => PackageMapping::official("font-jetbrainsmono-ttf"),
            other => PackageMapping::official(other),
        },
    }
}

#[derive(Clone, Debug)]
pub struct InstallPlan {
    pub pre_commands: Vec<String>,
    pub install_command: String,
    pub extra_command: Option<String>,
    pub notes: Vec<String>,
}

impl InstallPlan {
    pub fn combined_shell(&self) -> String {
        let mut lines = Vec::new();
        for pre in &self.pre_commands {
            lines.push(pre.clone());
        }
        if !self.install_command.is_empty() {
            lines.push(self.install_command.clone());
        }
        if let Some(extra) = &self.extra_command {
            lines.push(extra.clone());
        }
        lines.join("\n")
    }
}

pub fn build_install_plan(
    distro: Distro,
    dep_ids: &[String],
    aur_helper: Option<&str>,
) -> InstallPlan {
    let mut official_pkgs = BTreeSet::new();
    let mut extra_pkgs = BTreeSet::new();
    let mut manual_pkgs = BTreeSet::new();

    for dep in dep_ids {
        let map = resolve_package(distro, dep);
        if map.repo == "Manual/Nix" {
            manual_pkgs.insert(map.package);
        } else if map.extra_repo {
            extra_pkgs.insert(map.package);
        } else {
            official_pkgs.insert(map.package);
        }
    }

    let official: Vec<String> = official_pkgs.into_iter().collect();
    let extra: Vec<String> = extra_pkgs.into_iter().collect();
    let manual: Vec<String> = manual_pkgs.into_iter().collect();

    let mut pre_commands = Vec::new();
    let mut notes = Vec::new();
    let mut extra_command = None;

    let install_command = match distro {
        Distro::Arch => {
            if !extra.is_empty() {
                let pkgs = extra.join(" ");
                extra_command = Some(match aur_helper {
                    Some(helper) => format!("{helper} -S --needed -- {pkgs}"),
                    // Without a known helper, try paru/yay at run time instead of
                    // aborting the whole `set -e` script on a missing `yay`.
                    None => format!(
                        "if command -v paru >/dev/null 2>&1; then paru -S --needed -- {pkgs}; \
elif command -v yay >/dev/null 2>&1; then yay -S --needed -- {pkgs}; \
else echo 'warning: no AUR helper found; skipping AUR packages: {pkgs}' >&2; fi"
                    ),
                });
                if aur_helper.is_none() {
                    notes.push(
                        "AUR packages selected — install yay or paru if not yet installed."
                            .to_string(),
                    );
                }
            }
            if official.is_empty() {
                String::new()
            } else {
                format!("sudo pacman -Syu --needed -- {}", official.join(" "))
            }
        }
        Distro::NixOS => {
            let mut all: Vec<String> = official.iter().chain(extra.iter()).cloned().collect();
            all.sort();
            all.dedup();
            notes.push("NixOS is declarative: import the generated ~/.config/hyprland-studio/hyprland-studio.nix module in /etc/nixos/configuration.nix and run `sudo nixos-rebuild switch`.".to_string());
            let nix_refs: Vec<String> = all.iter().map(|p| format!("nixpkgs#{p}")).collect();
            if nix_refs.is_empty() {
                "sudo nixos-rebuild switch".to_string()
            } else {
                format!(
                    "# Quick imperatively-tested packages via nix profile (or use the declarative module):\nnix profile install {}",
                    nix_refs.join(" ")
                )
            }
        }
        Distro::NixUniversal => {
            let mut all: Vec<String> = official
                .iter()
                .chain(extra.iter())
                .chain(manual.iter())
                .cloned()
                .collect();
            all.sort();
            all.dedup();
            let nix_refs: Vec<String> = all.iter().map(|p| format!("nixpkgs#{p}")).collect();
            notes.push("Requires the Nix package manager (https://nixos.org/download).".to_string());
            format!("nix profile install {}", nix_refs.join(" "))
        }
        Distro::Fedora => {
            if !extra.is_empty() {
                // solopasha/hyprland stopped publishing for current Fedora releases
                // (Rawhide only since 2025); sdegler/hyprland is its maintained fork.
                pre_commands.push("sudo dnf copr enable -y sdegler/hyprland".to_string());
                notes.push(
                    "COPR sdegler/hyprland (maintained fork of solopasha/hyprland) provides extra Hyprland companion packages on Fedora."
                        .to_string(),
                );
            }
            let mut all = official;
            all.extend(extra);
            if all.is_empty() {
                String::new()
            } else {
                format!("sudo dnf install -y {}", all.join(" "))
            }
        }
        Distro::Gentoo => {
            if !extra.is_empty() {
                pre_commands.push("sudo eselect repository enable guru && sudo emaint sync -r guru".to_string());
                notes.push("GURU overlay enabled for companion Wayland packages.".to_string());
            }
            let mut all = official;
            all.extend(extra);
            if all.is_empty() {
                String::new()
            } else {
                format!("sudo emerge --ask --noreplace {}", all.join(" "))
            }
        }
        Distro::OpenSuse => {
            let mut all = official;
            all.extend(extra);
            if all.is_empty() {
                String::new()
            } else {
                format!("sudo zypper --non-interactive install {}", all.join(" "))
            }
        }
        Distro::Debian => {
            pre_commands.push("sudo apt update".to_string());
            notes.push(
                "Debian Trixie (testing) or Sid is required for native Hyprland packages."
                    .to_string(),
            );
            if official.is_empty() {
                String::new()
            } else {
                format!("sudo apt install -y {}", official.join(" "))
            }
        }
        Distro::Ubuntu => {
            pre_commands.push("sudo add-apt-repository -y universe && sudo apt update".to_string());
            notes.push(
                "Native apt Hyprland requires Ubuntu 24.10+. On 24.04 LTS use JaKooLit's Ubuntu-Hyprland script or Nix."
                    .to_string(),
            );
            if official.is_empty() {
                String::new()
            } else {
                format!("sudo apt install -y {}", official.join(" "))
            }
        }
        Distro::Void => {
            if !extra.is_empty() {
                pre_commands.push(
                    "echo 'notice: adding the third-party Makrennel/hyprland-void package repository to /etc/xbps.d (it stays enabled after this script).'\n\
echo 'repository=https://raw.githubusercontent.com/Makrennel/hyprland-void/repository-x86_64-glibc' | sudo tee /etc/xbps.d/hyprland-void.conf"
                        .to_string(),
                );
                notes.push(
                    "Uses Makrennel/hyprland-void community binary repository for Void glibc."
                        .to_string(),
                );
            }
            let mut all = official;
            all.extend(extra);
            if all.is_empty() {
                String::new()
            } else {
                format!("sudo xbps-install -Sy {}", all.join(" "))
            }
        }
        Distro::Alpine => {
            if !extra.is_empty() {
                notes.push(
                    "Ensure Alpine Edge community & testing repositories are enabled in /etc/apk/repositories."
                        .to_string(),
                );
            }
            let mut all = official;
            all.extend(extra);
            if all.is_empty() {
                String::new()
            } else {
                format!("sudo apk add {}", all.join(" "))
            }
        }
        Distro::Solus => {
            if official.is_empty() {
                String::new()
            } else {
                format!("sudo eopkg install -y {}", official.join(" "))
            }
        }
    };

    if !manual.is_empty() && distro != Distro::NixUniversal {
        notes.push(format!(
            "Not packaged natively on {} ({}) — install via Nix (`nix profile install {}`) or build from source.",
            distro.short_name(),
            manual.join(", "),
            manual
                .iter()
                .map(|p| format!("nixpkgs#{p}"))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }

    InstallPlan {
        pre_commands,
        install_command,
        extra_command,
        notes,
    }
}

/// Generate a complete, ready-to-import NixOS module for Hyprland + selected deps.
pub fn generate_nixos_module(dep_ids: &[String], enable_nvidia: bool) -> String {
    let mut pkgs: Vec<String> = dep_ids
        .iter()
        .filter(|id| id.as_str() != "hyprland" && id.as_str() != "xdg-desktop-portal-hyprland")
        .map(|id| resolve_package(Distro::NixOS, id).package)
        .collect();
    pkgs.sort();
    pkgs.dedup();

    let pkg_lines = if pkgs.is_empty() {
        "    waybar\n    wofi\n    kitty".to_string()
    } else {
        pkgs.iter()
            .map(|p| format!("    {p}"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let nvidia_block = if enable_nvidia {
        r#"
  # NVIDIA Wayland / Hyprland support
  hardware.graphics.enable = true;
  services.xserver.videoDrivers = [ "nvidia" ];
  hardware.nvidia = {
    modesetting.enable = true;
    open = false; # Set true for Turing+ (RTX 20xx and newer) if preferred
  };
  environment.sessionVariables = {
    NIXOS_OZONE_WL = "1";
    LIBVA_DRIVER_NAME = "nvidia";
    __GLX_VENDOR_LIBRARY_NAME = "nvidia";
  };
"#
    } else {
        r#"
  environment.sessionVariables.NIXOS_OZONE_WL = "1";
"#
    };

    format!(
        r#"# Generated by Hyprland Studio — Universal Hyprland Studio
# Import this file in /etc/nixos/configuration.nix:
#   imports = [ ./hyprland-studio.nix ];
# Then run: sudo nixos-rebuild switch
{{ config, pkgs, ... }}:

{{
  programs.hyprland = {{
    enable = true;
    xwayland.enable = true;
  }};

  xdg.portal = {{
    enable = true;
    extraPortals = [ pkgs.xdg-desktop-portal-gtk ];
  }};

  security.polkit.enable = true;
  services.pipewire = {{
    enable = true;
    alsa.enable = true;
    pulse.enable = true;
  }};
{nvidia_block}
  environment.systemPackages = with pkgs; [
{pkg_lines}
  ];

  fonts.packages = with pkgs; [
    nerd-fonts.jetbrains-mono
  ];
}}
"#
    )
}

/// Generate Gentoo Portage USE-flag and overlay recommendations.
pub fn generate_gentoo_guide(dep_ids: &[String]) -> String {
    let plan = build_install_plan(Distro::Gentoo, dep_ids, None);
    format!(
        r#"# Hyprland Studio — Gentoo Portage Setup Guide
# 1. Recommended USE flags in /etc/portage/package.use/hyprland:
gui-wm/hyprland X qtutils
gui-apps/waybar tray network pipewire
media-video/pipewire sound-server

# 2. Sync GURU overlay (for cliphist, swaync, swww, quickshell, etc.):
sudo emerge --ask app-eselect/eselect-repository
sudo eselect repository enable guru
sudo emaint sync -r guru

# 3. Install Hyprland & selected ricing dependencies:
{}
"#,
        plan.install_command
    )
}

pub const NVIDIA_HYPR_LUA_SNIPPET: &str = r#"
-- Hyprland Studio NVIDIA Wayland compatibility
hl.env("LIBVA_DRIVER_NAME", "nvidia")
hl.env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
hl.env("NVD_BACKEND", "direct")
hl.config({ cursor = { no_hardware_cursors = 1 } })
"#;

pub const NVIDIA_HYPR_CONF_SNIPPET: &str = r#"
# --- Hyprland Studio NVIDIA Wayland Environment Variables ---
env = LIBVA_DRIVER_NAME,nvidia
env = __GLX_VENDOR_LIBRARY_NAME,nvidia
env = NVD_BACKEND,direct
env = XDG_SESSION_TYPE,wayland
cursor {
    no_hardware_cursors = true
}
"#;
