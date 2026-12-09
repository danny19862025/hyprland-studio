use crate::distro::{self, Distro};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, hash_map::DefaultHasher},
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
    process::Command,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GithubRice {
    pub id: String,
    pub name: String,
    pub author: String,
    pub repo: String,
    pub stars: u64,
    pub shell_engine: String,
    pub category: String,
    pub tagline: String,
    pub description: String,
    pub highlights: Vec<String>,
    pub tags: Vec<String>,
    pub palette: [String; 4],
    pub bar_style: String,
    pub native_distros: Vec<String>,
    pub dependencies: Vec<String>,
    pub default_command: String,
    #[serde(default)]
    pub distro_commands: HashMap<String, String>,
    #[serde(default)]
    pub preview_images: Vec<String>,
    /// Upstream repository is archived (read-only) on GitHub.
    #[serde(default)]
    pub archived: bool,
    /// Reviewed commit for every repository this rice clones (clone URL -> SHA).
    /// `hs_clone` checks out exactly this commit instead of the moving default branch.
    #[serde(default)]
    pub pins: BTreeMap<String, String>,
    /// Date the pins were last reviewed (YYYY-MM-DD).
    #[serde(default)]
    pub pinned_on: String,
}

/// Shell helpers prepended to every generated rice install script.
///
/// * `hs_clone URL DIR [git-clone flags…]` — if `HS_PINS[URL]` holds a reviewed
///   commit, fetches and checks out exactly that commit; otherwise clones the
///   default branch with a warning. Re-running is safe: an existing checkout is
///   moved to the pin (or fast-forwarded) instead of `git clone` failing.
/// * `hs_aur PKG…` — installs from the AUR with paru or yay, or fails with a
///   readable message when neither helper is present.
/// * `hs_run_remote INTERPRETER URL SHA256` — the safe replacement for
///   `curl … | bash`: downloads to a temp file, refuses to run it unless its
///   SHA-256 matches the reviewed version, then runs it.
pub const SCRIPT_HELPERS: &str = r#"hs_clone() {
    local url=$1 dir=$2
    shift 2
    local pin=""
    # Only read HS_PINS when it is declared as an associative array; otherwise
    # bash would evaluate the URL as an arithmetic index and abort.
    if [[ "$(declare -p HS_PINS 2>/dev/null)" == "declare -A"* ]]; then
        pin=${HS_PINS[$url]:-}
    fi
    if [[ -z "$pin" ]]; then
        echo "warning: $url is not pinned to a reviewed commit — using its latest default branch" >&2
    fi
    if [[ -d "$dir/.git" ]]; then
        echo "==> $dir already exists — updating existing checkout"
        if [[ -n "$pin" ]]; then
            # Explicit `|| return 1`: callers use `hs_clone … && ./install.sh`,
            # where bash ignores `set -e`, so a failed fetch must not fall
            # through and run whatever version is already checked out.
            if ! { git -C "$dir" fetch --depth=1 "$url" "$pin" &&
                git -C "$dir" -c advice.detachedHead=false checkout --quiet "$pin"; }; then
                echo "error: could not move $dir to reviewed commit ${pin:0:12} — stopping instead of running another version" >&2
                return 1
            fi
        else
            git -C "$dir" pull --ff-only || echo "warning: could not fast-forward $dir; continuing with the existing checkout"
        fi
    elif [[ -e "$dir" && -n "$(ls -A "$dir" 2>/dev/null)" ]]; then
        echo "error: $dir exists but is not a git checkout — move it aside and retry" >&2
        return 1
    elif [[ -n "$pin" ]]; then
        echo "==> Fetching $url at reviewed commit ${pin:0:12}"
        if ! { git init --quiet "$dir" &&
            git -C "$dir" remote add origin "$url" &&
            git -C "$dir" fetch --depth=1 origin "$pin" &&
            git -C "$dir" -c advice.detachedHead=false checkout --quiet FETCH_HEAD; }; then
            echo "error: could not fetch $url at reviewed commit ${pin:0:12}" >&2
            return 1
        fi
    else
        git clone "$@" "$url" "$dir" || return 1
    fi
    if [[ -f "$dir/.gitmodules" ]]; then
        git -C "$dir" submodule update --init --recursive --depth=1 || true
    fi
}
hs_aur() {
    echo "note: AUR packages are built from the AUR's latest PKGBUILD and cannot be pinned: $*" >&2
    if command -v paru >/dev/null 2>&1; then
        paru -S --needed -- "$@"
    elif command -v yay >/dev/null 2>&1; then
        yay -S --needed -- "$@"
    else
        echo "error: no AUR helper (paru or yay) found — cannot install: $*" >&2
        return 1
    fi
}
hs_run_remote() {
    local interp=$1 url=$2 want=$3 tmp got
    tmp=$(mktemp) || return 1
    if ! curl -fsSL "$url" -o "$tmp"; then
        rm -f "$tmp"
        echo "error: could not download $url" >&2
        return 1
    fi
    got=$(sha256sum "$tmp" | cut -d' ' -f1)
    if [[ "$got" != "$want" ]]; then
        rm -f "$tmp"
        echo "error: $url changed since it was reviewed (expected sha256 $want, got $got)." >&2
        echo "error: refusing to run an unreviewed installer. Update Hyprland Studio or review it manually." >&2
        return 1
    fi
    local status=0
    "$interp" "$tmp" || status=$?
    rm -f "$tmp"
    return "$status"
}"#;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepoEntry {
    pub name: String,
    pub kind: String,
    pub size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepoPreviewData {
    pub repo: String,
    pub stars: u64,
    pub forks: u64,
    pub open_issues: u64,
    pub language: String,
    pub license: String,
    pub default_branch: String,
    pub updated_at: String,
    pub homepage: String,
    pub description: String,
    pub topics: Vec<String>,
    pub files: Vec<RepoEntry>,
    pub readme_text: String,
    pub image_urls: Vec<String>,
}

impl GithubRice {
    pub fn github_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    pub fn formatted_stars(&self) -> String {
        if self.stars >= 1000 {
            format!("{:.1}k", (self.stars as f64) / 1000.0)
        } else {
            self.stars.to_string()
        }
    }

    pub fn preview_candidates(&self) -> Vec<String> {
        let mut urls = self.preview_images.clone();
        let og = format!("https://opengraph.githubassets.com/1/{}", self.repo);
        if !urls.iter().any(|u| u == &og) {
            urls.push(og);
        }
        urls
    }

    pub fn supports_distro_natively(&self, distro: Distro) -> bool {
        self.native_distros.iter().any(|d| d == distro.id())
    }

    pub fn compat_label(&self, distro: Distro) -> String {
        if self.supports_distro_natively(distro) {
            format!("Native for {}", distro.short_name())
        } else {
            format!("Universal Deps + Manual/Script ({})", distro.short_name())
        }
    }

    /// `declare -A HS_PINS=(…)` line consumed by `hs_clone`.
    pub fn pins_declaration(&self) -> String {
        let entries: Vec<String> = self
            .pins
            .iter()
            .map(|(url, sha)| format!("[{}]={}", shell_quote(url), shell_quote(sha)))
            .collect();
        let mut out = format!("declare -A HS_PINS=({})", entries.join(" "));
        if !self.pinned_on.is_empty() {
            out = format!("# Commits reviewed on {}\n{out}", self.pinned_on);
        }
        out
    }

    /// Build the exact transparent shell script to install dependencies (for the
    /// user's distro) and launch this GitHub rice's installer safely.
    pub fn build_install_script(
        &self,
        distro: Distro,
        aur_helper: Option<&str>,
        install_deps: bool,
    ) -> String {
        let mut lines = vec![
            "#!/usr/bin/env bash".to_string(),
            "set -euo pipefail".to_string(),
            format!("# Hyprland Studio — One-Click Rice Plan: {}", self.name),
            format!("# Repository: {}", self.github_url()),
            format!("# Target distro: {}", distro.display_name()),
            "mkdir -p \"$HOME/HyprlandStudio-Rices\"".to_string(),
            String::new(),
            SCRIPT_HELPERS.to_string(),
            String::new(),
            self.pins_declaration(),
            String::new(),
        ];
        if distro.is_experimental() {
            lines.push(format!(
                "echo {}",
                shell_quote(&format!(
                    "warning: {} support is experimental — these commands are not regularly tested.",
                    distro.display_name()
                ))
            ));
        }
        if self.archived {
            lines.push(format!(
                "echo {}",
                shell_quote(&format!(
                    "warning: {} is archived upstream and no longer maintained.",
                    self.repo
                ))
            ));
        }

        if install_deps {
            let plan = distro::build_install_plan(distro, &self.dependencies, aur_helper);
            let combined = plan.combined_shell();
            if !combined.trim().is_empty() {
                lines.push(format!(
                    "echo {}",
                    shell_quote(&format!(
                        "==> [1/2] Installing dependencies for {}…",
                        distro.display_name()
                    ))
                ));
                lines.push(combined);
                lines.push(String::new());
            }
        }

        lines.push(format!(
            "echo {}",
            shell_quote(&format!("==> [2/2] Running {} setup…", self.name))
        ));
        let cmd = self
            .distro_commands
            .get(distro.id())
            .cloned()
            .unwrap_or_else(|| self.default_command.clone());
        lines.push(cmd);
        lines.join("\n")
    }
}

/// Quote a string for safe use as a single POSIX shell word.
pub fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

pub fn load_github_rices() -> Vec<GithubRice> {
    let raw = include_str!("../data/github-rices.json");
    serde_json::from_str(raw).expect("Embedded github-rices.json must be valid JSON")
}

fn cache_dir(sub: &str) -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join(".cache")
        });
    base.join("hyprland-studio").join(sub)
}

fn url_hash(input: &str) -> String {
    let mut h = DefaultHasher::new();
    input.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn looks_like_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() < 12 {
        return None;
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("png");
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("jpg");
    }
    if bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("gif");
    }
    None
}

/// Download and cache a preview image locally. Returns the cached path if valid.
pub fn fetch_cached_image(url: &str) -> Result<PathBuf, String> {
    let dir = cache_dir("previews");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let hash = url_hash(url);

    for ext in ["png", "jpg", "webp", "gif"] {
        let candidate = dir.join(format!("{hash}.{ext}"));
        if candidate.is_file() {
            return Ok(candidate);
        }
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("HyprlandStudio/0.1")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client.get(url).send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let bytes = resp.bytes().map_err(|e| e.to_string())?;
    if bytes.len() > 12 * 1024 * 1024 {
        return Err("Preview image exceeds 12 MiB limit".to_string());
    }
    let ext = looks_like_image(&bytes).ok_or("URL did not return a supported image")?;
    let dest = dir.join(format!("{hash}.{ext}"));
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!("{hash}.{ext}.tmp-{}-{seq}", std::process::id()));
    fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })?;
    Ok(dest)
}

/// Try fetching the first working preview image from a list of candidate URLs.
pub fn fetch_first_preview_image(urls: &[String]) -> Option<(String, PathBuf)> {
    for url in urls {
        if let Ok(path) = fetch_cached_image(url) {
            return Some((url.clone(), path));
        }
    }
    None
}

fn gh_api_text(endpoint: &str, raw_accept: bool) -> Option<String> {
    if !distro::command_exists("gh") {
        return None;
    }
    let mut cmd = Command::new("gh");
    cmd.arg("api").arg(endpoint);
    if raw_accept {
        cmd.arg("-H").arg("Accept: application/vnd.github.raw+json");
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

fn github_get_text(endpoint: &str, raw_accept: bool) -> Result<String, String> {
    if let Some(text) = gh_api_text(endpoint, raw_accept) {
        return Ok(text);
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent("HyprlandStudio/0.1")
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("https://api.github.com/{endpoint}");
    let mut req = client.get(&url);
    if raw_accept {
        req = req.header("Accept", "application/vnd.github.raw+json");
    }
    let resp = req.send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("GitHub API HTTP {}", resp.status()));
    }
    resp.text().map_err(|e| e.to_string())
}

/// Fetch live GitHub repo metadata, top-level file tree, and README preview.
/// Caches on disk so reopening previews is instant and works offline.
pub fn fetch_repo_preview(rice: &GithubRice, force_refresh: bool) -> Result<RepoPreviewData, String> {
    let dir = cache_dir("repo-meta");
    let _ = fs::create_dir_all(&dir);
    let cache_file = dir.join(format!("{}.json", rice.id));

    if !force_refresh
        && let Ok(bytes) = fs::read(&cache_file)
        && let Ok(cached) = serde_json::from_slice::<RepoPreviewData>(&bytes)
    {
        return Ok(cached);
    }

    let info_raw = github_get_text(&format!("repos/{}", rice.repo), false)?;
    let info: serde_json::Value = serde_json::from_str(&info_raw).map_err(|e| e.to_string())?;

    let stars = info["stargazers_count"].as_u64().unwrap_or(rice.stars);
    let forks = info["forks_count"].as_u64().unwrap_or(0);
    let open_issues = info["open_issues_count"].as_u64().unwrap_or(0);
    let language = info["language"]
        .as_str()
        .unwrap_or("Shell / Config")
        .to_string();
    let license = info["license"]["spdx_id"]
        .as_str()
        .or_else(|| info["license"]["name"].as_str())
        .unwrap_or("See repo")
        .to_string();
    let default_branch = info["default_branch"]
        .as_str()
        .unwrap_or("main")
        .to_string();
    let updated_at = info["pushed_at"]
        .as_str()
        .unwrap_or("")
        .split('T')
        .next()
        .unwrap_or("Unknown")
        .to_string();
    let homepage = info["homepage"].as_str().unwrap_or("").to_string();
    let description = info["description"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(&rice.description)
        .to_string();
    let topics: Vec<String> = info["topics"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();

    // Top-level files/folders
    let mut files = Vec::new();
    if let Ok(contents_raw) = github_get_text(&format!("repos/{}/contents", rice.repo), false)
        && let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(&contents_raw)
    {
        for item in arr {
            let name = item["name"].as_str().unwrap_or_default().to_string();
            let kind = item["type"].as_str().unwrap_or("file").to_string();
            let size = item["size"].as_u64().unwrap_or(0);
            if !name.is_empty() {
                files.push(RepoEntry { name, kind, size });
            }
        }
        files.sort_by(|a, b| {
            (a.kind != "dir")
                .cmp(&(b.kind != "dir"))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
    }

    // README (raw markdown)
    let readme_text = match github_get_text(&format!("repos/{}/readme", rice.repo), true) {
        Ok(raw) => {
            if raw.len() > 24_000 {
                let mut end = 24_000;
                while !raw.is_char_boundary(end) && end > 0 {
                    end -= 1;
                }
                format!("{}\n\n… (README truncated — open on GitHub for full file)", &raw[..end])
            } else {
                raw
            }
        }
        Err(_) => "Could not load README from GitHub right now.".to_string(),
    };

    let data = RepoPreviewData {
        repo: rice.repo.clone(),
        stars,
        forks,
        open_issues,
        language,
        license,
        default_branch,
        updated_at,
        homepage,
        description,
        topics,
        files,
        readme_text,
        image_urls: rice.preview_candidates(),
    };

    if let Ok(bytes) = serde_json::to_vec_pretty(&data) {
        let _ = fs::write(&cache_file, bytes);
    }

    Ok(data)
}

/// Optionally refresh live star counts from the public GitHub API.
/// Gracefully returns only the repos that succeeded without failing offline.
pub fn fetch_live_stars(rices: &[GithubRice]) -> HashMap<String, u64> {
    let mut updated = HashMap::new();
    for rice in rices {
        if let Ok(raw) = github_get_text(&format!("repos/{}", rice.repo), false)
            && let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(stars) = json["stargazers_count"].as_u64()
        {
            updated.insert(rice.id.clone(), stars);
        }
    }
    updated
}
