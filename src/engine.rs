use crate::builtin_rices::RiceFile;
use crate::distro::{self, Distro};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Component, Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const SETUP_SCRIPT: &str = include_str!("../scripts/universal-setup.sh");

pub const RICE_CONFIG_DIRS: &[&str] = &[
    "hypr",
    "waybar",
    "wofi",
    "rofi",
    "kitty",
    "swaync",
    "fastfetch",
    "quickshell",
    "ags",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupMeta {
    pub id: String,
    pub rice_name: String,
    pub created_unix: u64,
    pub saved_files: Vec<String>,
    pub introduced_files: Vec<String>,
    pub total_bytes: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApplyJob {
    pub rice_name: String,
    pub files: Vec<ApplyJobFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApplyJobFile {
    pub rel_path: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct FileDiffPreview {
    pub rel_path: String,
    pub status: &'static str,
    pub current_text: String,
    pub proposed_text: String,
}

pub fn config_root() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg);
    }
    home_dir().join(".config")
}

pub fn data_root() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("hyprland-studio");
    }
    home_dir().join(".local/share/hyprland-studio")
}

pub fn backup_root() -> PathBuf {
    data_root().join("backups")
}

pub fn runtime_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("hyprland-studio");
    }
    home_dir().join(".cache/hyprland-studio")
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn validate_rel_path(rel: &str) -> Result<(), String> {
    if rel.is_empty() {
        return Err("Empty config path".to_string());
    }
    let path = Path::new(rel);
    if path.is_absolute() {
        return Err(format!("Absolute path rejected: {rel}"));
    }
    for comp in path.components() {
        match comp {
            Component::Normal(seg) if seg != ".git" => {}
            _ => return Err(format!("Unsafe path component in: {rel}")),
        }
    }
    Ok(())
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn slugify(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 32 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "snapshot".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Unique, collision-free suffix for files created within the same second.
fn unique_suffix() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    format!(
        "{}-{nanos:09}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    )
}

/// Atomically claim a fresh snapshot directory. Two snapshots taken within the
/// same second used to share an id, so the second one overwrote the first
/// backup's saved originals and manifest.
fn create_snapshot_dir(backup_dir: &Path, ts: u64, label: &str) -> Result<(String, PathBuf), String> {
    let base = format!("{ts}-{}", slugify(label));
    for n in 0..1000u32 {
        let id = if n == 0 { base.clone() } else { format!("{base}-{n}") };
        let dir = backup_dir.join(&id);
        match fs::create_dir(&dir) {
            Ok(()) => {
                let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
                return Ok((id, dir));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Could not create {}: {e}", dir.display())),
        }
    }
    Err("Could not allocate a unique backup snapshot id".to_string())
}

fn ensure_private_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| format!("Could not create {}: {e}", path.display()))?;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    Ok(())
}

fn atomic_write(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    // Write through symlinks (e.g. GNU Stow / chezmoi managed dotfiles) instead
    // of replacing the link itself with a regular file.
    let resolved;
    let dest = match fs::symlink_metadata(dest) {
        Ok(meta) if meta.file_type().is_symlink() => match fs::canonicalize(dest) {
            Ok(target) => {
                resolved = target;
                resolved.as_path()
            }
            Err(_) => dest, // dangling link: replace it
        },
        _ => dest,
    };
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create parent dir {}: {e}", parent.display()))?;
    }
    let file_name = dest
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let tmp = dest.with_file_name(format!(".{file_name}.hyprland-studio-tmp-{}", unique_suffix()));
    {
        let mut f = fs::File::create(&tmp)
            .map_err(|e| format!("Could not create temp file {}: {e}", tmp.display()))?;
        f.write_all(bytes)
            .map_err(|e| format!("Write failed for {}: {e}", tmp.display()))?;
        f.sync_all().ok();
    }
    fs::rename(&tmp, dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Atomic rename failed for {}: {e}", dest.display())
    })
}

pub fn build_diff_previews(config_dir: &Path, files: &[RiceFile]) -> Vec<FileDiffPreview> {
    files
        .iter()
        .map(|f| {
            let target = config_dir.join(&f.rel_path);
            let proposed_text = String::from_utf8_lossy(&f.content).to_string();
            match fs::read(&target) {
                Ok(existing) => {
                    let current_text = String::from_utf8_lossy(&existing).to_string();
                    let status = if existing == f.content {
                        "Unchanged"
                    } else {
                        "Modified"
                    };
                    FileDiffPreview {
                        rel_path: f.rel_path.clone(),
                        status,
                        current_text,
                        proposed_text,
                    }
                }
                Err(_) => FileDiffPreview {
                    rel_path: f.rel_path.clone(),
                    status: "New",
                    current_text: "(File does not exist yet)".to_string(),
                    proposed_text,
                },
            }
        })
        .collect()
}

/// Apply a set of config files atomically while saving a complete rollback backup.
pub fn apply_files_with_backup(
    config_dir: &Path,
    backup_dir: &Path,
    rice_name: &str,
    files: &[RiceFile],
) -> Result<BackupMeta, String> {
    if files.is_empty() {
        return Err("No config files to apply.".to_string());
    }
    for f in files {
        validate_rel_path(&f.rel_path)?;
    }

    ensure_private_dir(backup_dir)?;
    let ts = now_unix();
    let (id, snap_dir) = create_snapshot_dir(backup_dir, ts, rice_name)?;
    let files_dir = snap_dir.join("files");
    ensure_private_dir(&files_dir)?;

    let mut saved_files = Vec::new();
    let mut introduced_files = Vec::new();
    let mut total_bytes: u64 = 0;

    for f in files {
        let target = config_dir.join(&f.rel_path);
        if target.exists() && target.is_file() {
            let data = fs::read(&target)
                .map_err(|e| format!("Failed reading existing {}: {e}", target.display()))?;
            total_bytes += data.len() as u64;
            let dst = files_dir.join(&f.rel_path);
            atomic_write(&dst, &data)?;
            saved_files.push(f.rel_path.clone());
        } else {
            introduced_files.push(f.rel_path.clone());
        }
    }

    let meta = BackupMeta {
        id,
        rice_name: rice_name.to_string(),
        created_unix: ts,
        saved_files,
        introduced_files,
        total_bytes,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
    atomic_write(&snap_dir.join("manifest.json"), &manifest_bytes)?;

    for f in files {
        let target = config_dir.join(&f.rel_path);
        atomic_write(&target, &f.content)?;
    }

    Ok(meta)
}

/// Snapshot all existing Hyprland & companion config folders before running
/// an external GitHub rice installer or on manual snapshot request.
pub fn snapshot_config_dirs(
    config_dir: &Path,
    backup_dir: &Path,
    label: &str,
) -> Result<BackupMeta, String> {
    ensure_private_dir(backup_dir)?;
    let ts = now_unix();
    let (id, snap_dir) = create_snapshot_dir(backup_dir, ts, label)?;
    let files_dir = snap_dir.join("files");
    ensure_private_dir(&files_dir)?;

    let mut saved_files = Vec::new();
    let mut total_bytes: u64 = 0;

    for dir_name in RICE_CONFIG_DIRS {
        let src_dir = config_dir.join(dir_name);
        if src_dir.is_dir() {
            collect_dir_recursive(
                config_dir,
                &src_dir,
                &files_dir,
                &mut saved_files,
                &mut total_bytes,
                0,
            )?;
        }
    }

    let meta = BackupMeta {
        id,
        rice_name: label.to_string(),
        created_unix: ts,
        saved_files,
        introduced_files: Vec::new(),
        total_bytes,
    };
    let manifest_bytes = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
    atomic_write(&snap_dir.join("manifest.json"), &manifest_bytes)?;
    Ok(meta)
}

fn collect_dir_recursive(
    config_root: &Path,
    current: &Path,
    dest_root: &Path,
    saved_files: &mut Vec<String>,
    total_bytes: &mut u64,
    depth: usize,
) -> Result<(), String> {
    if depth > 6 || saved_files.len() > 2000 || *total_bytes > 32 * 1024 * 1024 {
        return Ok(());
    }
    let Ok(entries) = fs::read_dir(current) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == ".git") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_dir_recursive(
                config_root,
                &path,
                dest_root,
                saved_files,
                total_bytes,
                depth + 1,
            )?;
        } else if meta.is_file() {
            let Ok(rel) = path.strip_prefix(config_root) else {
                continue;
            };
            let rel_str = rel.to_string_lossy().to_string();
            if validate_rel_path(&rel_str).is_err() {
                continue;
            }
            if let Ok(bytes) = fs::read(&path) {
                *total_bytes += bytes.len() as u64;
                atomic_write(&dest_root.join(&rel_str), &bytes)?;
                saved_files.push(rel_str);
            }
        }
    }
    Ok(())
}

pub fn list_backups(backup_dir: &Path) -> Vec<BackupMeta> {
    let Ok(entries) = fs::read_dir(backup_dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let manifest = entry.path().join("manifest.json");
        if let Ok(bytes) = fs::read(&manifest)
            && let Ok(meta) = serde_json::from_slice::<BackupMeta>(&bytes)
        {
            out.push(meta);
        }
    }
    out.sort_by_key(|m| std::cmp::Reverse((m.created_unix, m.id.clone())));
    out
}

pub fn restore_backup(
    config_dir: &Path,
    backup_dir: &Path,
    backup_id: &str,
) -> Result<usize, String> {
    validate_rel_path(backup_id)?;
    let snap_dir = backup_dir.join(backup_id);
    let manifest_path = snap_dir.join("manifest.json");
    let bytes = fs::read(&manifest_path)
        .map_err(|e| format!("Could not read backup manifest: {e}"))?;
    let meta: BackupMeta = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;

    let files_dir = snap_dir.join("files");
    let mut restored = 0;

    for rel in &meta.saved_files {
        validate_rel_path(rel)?;
        let src = files_dir.join(rel);
        if src.is_file() {
            let data = fs::read(&src).map_err(|e| format!("Failed reading backup {rel}: {e}"))?;
            atomic_write(&config_dir.join(rel), &data)?;
            restored += 1;
        }
    }

    for rel in &meta.introduced_files {
        validate_rel_path(rel)?;
        let target = config_dir.join(rel);
        if target.is_file() {
            let _ = fs::remove_file(&target);
            restored += 1;
        }
    }

    try_reload_hyprland();
    Ok(restored)
}

pub fn delete_backup(backup_dir: &Path, backup_id: &str) -> Result<(), String> {
    validate_rel_path(backup_id)?;
    let snap_dir = backup_dir.join(backup_id);
    if !snap_dir.exists() {
        return Ok(());
    }
    fs::remove_dir_all(&snap_dir).map_err(|e| format!("Could not delete backup: {e}"))
}

pub fn try_reload_hyprland() -> bool {
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        return false;
    }
    if !distro::command_exists("hyprctl") {
        return false;
    }
    Command::new("hyprctl")
        .arg("reload")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn write_apply_job(rice_name: &str, files: &[RiceFile]) -> Result<PathBuf, String> {
    let dir = runtime_dir();
    ensure_private_dir(&dir)?;
    let path = dir.join(format!("job-{}-{}.json", now_unix(), unique_suffix()));
    let job = ApplyJob {
        rice_name: rice_name.to_string(),
        files: files
            .iter()
            .map(|f| ApplyJobFile {
                rel_path: f.rel_path.clone(),
                bytes: f.content.clone(),
            })
            .collect(),
    };
    let data = serde_json::to_vec(&job).map_err(|e| e.to_string())?;
    atomic_write(&path, &data)?;
    Ok(path)
}

pub fn run_apply_job(job_path: &Path) -> Result<BackupMeta, String> {
    let bytes =
        fs::read(job_path).map_err(|e| format!("Could not read apply job {}: {e}", job_path.display()))?;
    let job: ApplyJob = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let files: Vec<RiceFile> = job
        .files
        .into_iter()
        .map(|f| RiceFile {
            rel_path: f.rel_path,
            content: f.bytes,
        })
        .collect();
    let meta = apply_files_with_backup(&config_root(), &backup_root(), &job.rice_name, &files)?;
    try_reload_hyprland();
    Ok(meta)
}

pub fn write_temp_script(name: &str, content: &str) -> Result<PathBuf, String> {
    let dir = runtime_dir();
    ensure_private_dir(&dir)?;
    let path = dir.join(format!("{}-{}-{}.sh", slugify(name), now_unix(), unique_suffix()));
    atomic_write(&path, content.as_bytes())?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("chmod failed: {e}"))?;
    Ok(path)
}

fn ensure_runner_script() -> Result<PathBuf, String> {
    let dir = runtime_dir();
    ensure_private_dir(&dir)?;
    let path = dir.join("universal-setup.sh");
    atomic_write(&path, SETUP_SCRIPT.as_bytes())?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("chmod failed: {e}"))?;
    Ok(path)
}

/// Launch a reviewed setup script inside the user's detected terminal emulator.
pub fn launch_script_in_terminal(
    distro: Distro,
    title: &str,
    script_body: &str,
) -> Result<PathBuf, String> {
    let runner = ensure_runner_script()?;
    let payload = write_temp_script(title, script_body)?;

    let args = vec![
        "bash".to_string(),
        runner.to_string_lossy().to_string(),
        "run-script".to_string(),
        distro.id().to_string(),
        "-".to_string(),
        payload.to_string_lossy().to_string(),
    ];
    spawn_any_terminal(&args)?;
    Ok(payload)
}

/// Launch dependency install + atomic rice apply inside the user's terminal.
pub fn launch_apply_with_deps_in_terminal(
    distro: Distro,
    rice_name: &str,
    deps_script: Option<&str>,
    files: &[RiceFile],
) -> Result<PathBuf, String> {
    let runner = ensure_runner_script()?;
    let job_path = write_apply_job(rice_name, files)?;
    let deps_path = if let Some(body) = deps_script {
        write_temp_script("deps", body)?
            .to_string_lossy()
            .to_string()
    } else {
        String::new()
    };
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Could not resolve current binary: {e}"))?;

    let args = vec![
        "bash".to_string(),
        runner.to_string_lossy().to_string(),
        "apply-with-deps".to_string(),
        distro.id().to_string(),
        job_path.to_string_lossy().to_string(),
        current_exe.to_string_lossy().to_string(),
        deps_path,
    ];
    spawn_any_terminal(&args)?;
    Ok(job_path)
}

fn terminal_candidates() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(env_term) = std::env::var("TERMINAL") {
        let trimmed = env_term.trim();
        if !trimmed.is_empty() && distro::command_exists(trimmed) {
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
        if distro::command_exists(t) && !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

fn spawn_any_terminal(cmd_args: &[String]) -> Result<(), String> {
    let candidates = terminal_candidates();
    if candidates.is_empty() {
        return Err(
            "No supported terminal emulator found. Install ghostty, kitty, alacritty, foot, konsole, gnome-terminal, or xterm."
                .to_string(),
        );
    }
    let mut errors = Vec::new();
    for term in candidates {
        let mut cmd = Command::new(&term);
        match Path::new(&term)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&term)
        {
            "ghostty" => {
                cmd.arg("-e");
                cmd.args(cmd_args);
            }
            "kitty" => {
                cmd.arg("--");
                cmd.args(cmd_args);
            }
            "foot" => {
                cmd.arg("--");
                cmd.args(cmd_args);
            }
            "alacritty" => {
                cmd.arg("-e");
                cmd.args(cmd_args);
            }
            "wezterm" => {
                cmd.arg("start").arg("--always-new-process").arg("--");
                cmd.args(cmd_args);
            }
            "konsole" => {
                cmd.arg("--separate").arg("-e");
                cmd.args(cmd_args);
            }
            "gnome-terminal" => {
                cmd.arg("--");
                cmd.args(cmd_args);
            }
            "xfce4-terminal" => {
                cmd.arg("-x");
                cmd.args(cmd_args);
            }
            _ => {
                cmd.arg("-e");
                cmd.args(cmd_args);
            }
        }
        match cmd.spawn() {
            Ok(_) => return Ok(()),
            Err(e) => errors.push(format!("{term}: {e}")),
        }
    }
    Err(format!("Could not launch terminal: {}", errors.join("; ")))
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_relative_age(created_unix: u64) -> String {
    let now = now_unix();
    let diff = now.saturating_sub(created_unix);
    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{} min ago", diff / 60)
    } else if diff < 86400 {
        format!("{} hr ago", diff / 3600)
    } else {
        format!("{} days ago", diff / 86400)
    }
}
