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

/// Full desktop rices replace these too, so they are backed up. They also hold
/// the user's own files, so a restore never deletes anything added to them.
pub const EXTRA_BACKUP_DIRS: &[&str] = &["fish", "nvim", "gtk-3.0", "gtk-4.0", "qt5ct", "qt6ct", "Kvantum"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupMeta {
    pub id: String,
    pub rice_name: String,
    pub created_unix: u64,
    pub saved_files: Vec<String>,
    pub introduced_files: Vec<String>,
    pub total_bytes: u64,
    /// Set when a snapshot hit a size/depth limit or skipped symlinked folders,
    /// so it does not contain every file. Restoring it is partial.
    #[serde(default)]
    pub incomplete: bool,
    /// Human-readable reasons a snapshot is incomplete.
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Config folders a full snapshot covers (relative to the config dir).
    /// Restoring a complete snapshot also removes files added to these folders
    /// afterwards, e.g. by a rice installer. Empty for apply backups.
    #[serde(default)]
    pub snapshot_dirs: Vec<String>,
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

pub fn slugify(text: &str) -> String {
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
    atomic_write_mode(dest, bytes, None)
}

fn file_mode(path: &Path) -> Option<u32> {
    fs::metadata(path).ok().map(|m| m.permissions().mode() & 0o7777)
}

/// Like `atomic_write`, but the new file gets `mode` when given, otherwise the
/// permissions of the file it replaces. Without this every rewrite came out as
/// a plain 0644 file, so executable rice scripts (waybar modules, keybind
/// helpers) stopped working after an apply or a restore.
fn atomic_write_mode(dest: &Path, bytes: &[u8], mode: Option<u32>) -> Result<(), String> {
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
        let written = f.write_all(bytes).and_then(|()| match mode.or_else(|| file_mode(dest)) {
            Some(m) => f.set_permissions(fs::Permissions::from_mode(m)),
            None => Ok(()),
        });
        if let Err(e) = written {
            let _ = fs::remove_file(&tmp);
            return Err(format!("Write failed for {}: {e}", tmp.display()));
        }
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

    let rel_paths: Vec<String> = files.iter().map(|f| f.rel_path.clone()).collect();
    let meta = backup_paths(config_dir, backup_dir, rice_name, &rel_paths)?;
    let snap_dir = backup_dir.join(&meta.id);

    for (written, f) in files.iter().enumerate() {
        let target = config_dir.join(&f.rel_path);
        if let Err(e) = atomic_write(&target, &f.content) {
            // Half-finished apply: put back everything we already changed so the
            // user is never left with a mix of old and new config files.
            let rollback = restore_from_snapshot(config_dir, &snap_dir, &meta);
            return Err(match rollback {
                Ok(_) => format!(
                    "{e}. Stopped after {written} of {} files and rolled every change back (backup kept as {}).",
                    files.len(),
                    meta.id
                ),
                Err(re) => format!(
                    "{e}. Automatic rollback ALSO failed ({re}) — restore backup {} from the Backups tab.",
                    meta.id
                ),
            });
        }
    }

    Ok(meta)
}

/// Back up the current version of each `rel_paths` file (recording missing ones
/// as "introduced" so a restore deletes them) without changing anything.
fn backup_paths(
    config_dir: &Path,
    backup_dir: &Path,
    label: &str,
    rel_paths: &[String],
) -> Result<BackupMeta, String> {
    for rel in rel_paths {
        validate_rel_path(rel)?;
    }
    ensure_private_dir(backup_dir)?;
    let ts = now_unix();
    let (id, snap_dir) = create_snapshot_dir(backup_dir, ts, label)?;
    let result = (|| {
        let files_dir = snap_dir.join("files");
        ensure_private_dir(&files_dir)?;
        let mut saved_files = Vec::new();
        let mut introduced_files = Vec::new();
        let mut total_bytes: u64 = 0;
        for rel in rel_paths {
            let target = config_dir.join(rel);
            if target.is_file() {
                let data = fs::read(&target)
                    .map_err(|e| format!("Failed reading existing {}: {e}", target.display()))?;
                total_bytes += data.len() as u64;
                atomic_write_mode(&files_dir.join(rel), &data, file_mode(&target))?;
                saved_files.push(rel.clone());
            } else {
                introduced_files.push(rel.clone());
            }
        }
        let meta = BackupMeta {
            id: id.clone(),
            rice_name: label.to_string(),
            created_unix: ts,
            saved_files,
            introduced_files,
            total_bytes,
            incomplete: false,
            warnings: Vec::new(),
            snapshot_dirs: Vec::new(),
        };
        let manifest_bytes = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
        atomic_write(&snap_dir.join("manifest.json"), &manifest_bytes)?;
        Ok(meta)
    })();
    if result.is_err() {
        // A half-written backup is useless and would show up in the list.
        let _ = fs::remove_dir_all(&snap_dir);
    }
    result
}

/// Snapshot all existing Hyprland & companion config folders before running
/// an external GitHub rice installer or on manual snapshot request.
pub fn snapshot_config_dirs(
    config_dir: &Path,
    backup_dir: &Path,
    label: &str,
) -> Result<BackupMeta, String> {
    snapshot_config_dirs_with_limits(config_dir, backup_dir, label, SnapshotLimits::DEFAULT)
}

#[derive(Clone, Copy)]
pub struct SnapshotLimits {
    pub max_depth: usize,
    pub max_files: usize,
    pub max_bytes: u64,
}

impl SnapshotLimits {
    pub const DEFAULT: Self = Self {
        max_depth: 12,
        max_files: 20_000,
        max_bytes: 256 * 1024 * 1024,
    };
}

struct Collector<'a> {
    config_root: &'a Path,
    dest_root: &'a Path,
    limits: SnapshotLimits,
    saved_files: Vec<String>,
    total_bytes: u64,
    warnings: Vec<String>,
}

pub fn snapshot_config_dirs_with_limits(
    config_dir: &Path,
    backup_dir: &Path,
    label: &str,
    limits: SnapshotLimits,
) -> Result<BackupMeta, String> {
    ensure_private_dir(backup_dir)?;
    let ts = now_unix();
    let (id, snap_dir) = create_snapshot_dir(backup_dir, ts, label)?;
    let result = (|| {
        let files_dir = snap_dir.join("files");
        ensure_private_dir(&files_dir)?;
        let mut c = Collector {
            config_root: config_dir,
            dest_root: &files_dir,
            limits,
            saved_files: Vec::new(),
            total_bytes: 0,
            warnings: Vec::new(),
        };
        for dir_name in RICE_CONFIG_DIRS.iter().chain(EXTRA_BACKUP_DIRS) {
            let src_dir = config_dir.join(dir_name);
            if src_dir.is_dir() {
                collect_dir_recursive(&mut c, &src_dir, 0)?;
            }
        }
        let meta = BackupMeta {
            id: id.clone(),
            rice_name: label.to_string(),
            created_unix: ts,
            incomplete: !c.warnings.is_empty(),
            saved_files: c.saved_files,
            introduced_files: Vec::new(),
            total_bytes: c.total_bytes,
            warnings: c.warnings,
            snapshot_dirs: RICE_CONFIG_DIRS.iter().map(|d| d.to_string()).collect(),
        };
        let manifest_bytes = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
        atomic_write(&snap_dir.join("manifest.json"), &manifest_bytes)?;
        Ok(meta)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&snap_dir);
    }
    result
}

fn collect_dir_recursive(c: &mut Collector, current: &Path, depth: usize) -> Result<(), String> {
    let rel_dir = || {
        current
            .strip_prefix(c.config_root)
            .unwrap_or(current)
            .display()
            .to_string()
    };
    if depth > c.limits.max_depth {
        c.warnings.push(format!("{} is nested too deeply and was not backed up", rel_dir()));
        return Ok(());
    }
    let entries = match fs::read_dir(current) {
        Ok(e) => e,
        Err(e) => {
            c.warnings.push(format!("could not read {}: {e}", rel_dir()));
            return Ok(());
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == ".git") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let rel_str = match path.strip_prefix(c.config_root) {
            Ok(rel) => rel.to_string_lossy().to_string(),
            Err(_) => continue,
        };
        if meta.file_type().is_symlink() {
            // Symlinked *files* (GNU Stow, chezmoi) are backed up by content so
            // a restore writes through the link. Symlinked *folders* are not
            // followed (they can loop or point anywhere) — record that.
            match fs::metadata(&path) {
                Ok(t) if t.is_file() => {}
                Ok(t) if t.is_dir() => {
                    c.warnings
                        .push(format!("{rel_str} is a symlinked folder and was not backed up"));
                    continue;
                }
                _ => continue, // dangling link: nothing to save
            }
        } else if meta.is_dir() {
            collect_dir_recursive(c, &path, depth + 1)?;
            continue;
        } else if !meta.is_file() {
            continue;
        }
        if validate_rel_path(&rel_str).is_err() {
            continue;
        }
        if c.saved_files.len() >= c.limits.max_files || c.total_bytes >= c.limits.max_bytes {
            if !c.warnings.iter().any(|w| w.starts_with("size limit")) {
                c.warnings.push(format!(
                    "size limit reached ({} files / {}) — remaining files were not backed up",
                    c.limits.max_files,
                    format_bytes(c.limits.max_bytes)
                ));
            }
            return Ok(());
        }
        match fs::read(&path) {
            Ok(bytes) => {
                c.total_bytes += bytes.len() as u64;
                atomic_write_mode(&c.dest_root.join(&rel_str), &bytes, file_mode(&path))?;
                c.saved_files.push(rel_str);
            }
            // Never skip silently: the snapshot would claim to be complete.
            Err(e) => c.warnings.push(format!("could not read {rel_str}: {e}")),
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

/// Restore a backup. Before touching anything, the current version of every
/// affected file is saved as a new "Before restoring …" backup, so a restore
/// can itself be undone.
pub fn restore_backup(
    config_dir: &Path,
    backup_dir: &Path,
    backup_id: &str,
) -> Result<usize, String> {
    validate_rel_path(backup_id)?;
    let snap_dir = backup_dir.join(backup_id);
    let meta = read_manifest(&snap_dir)?;

    let added = files_added_since(config_dir, &meta);
    let affected: Vec<String> = meta
        .saved_files
        .iter()
        .chain(meta.introduced_files.iter())
        .chain(added.iter())
        .cloned()
        .collect();
    if !affected.is_empty() {
        backup_paths(
            config_dir,
            backup_dir,
            &format!("Before restoring {}", meta.rice_name),
            &affected,
        )
        .map_err(|e| format!("Could not save current state before restoring: {e}"))?;
    }

    let mut restored = restore_from_snapshot(config_dir, &snap_dir, &meta)?;
    restored += remove_added_files(config_dir, &added);
    try_reload_hyprland();
    Ok(restored)
}

fn read_manifest(snap_dir: &Path) -> Result<BackupMeta, String> {
    let bytes = fs::read(snap_dir.join("manifest.json"))
        .map_err(|e| format!("Could not read backup manifest: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

fn restore_from_snapshot(
    config_dir: &Path,
    snap_dir: &Path,
    meta: &BackupMeta,
) -> Result<usize, String> {
    let files_dir = snap_dir.join("files");
    let mut restored = 0;

    for rel in &meta.saved_files {
        validate_rel_path(rel)?;
        let src = files_dir.join(rel);
        if src.is_file() {
            let data = fs::read(&src).map_err(|e| format!("Failed reading backup {rel}: {e}"))?;
            atomic_write_mode(&config_dir.join(rel), &data, file_mode(&src))?;
            restored += 1;
        }
    }

    for rel in &meta.introduced_files {
        validate_rel_path(rel)?;
        let target = config_dir.join(rel);
        if target.is_file() {
            let _ = fs::remove_file(&target);
            restored += 1;
            remove_empty_parents(config_dir, &target);
        }
    }
    Ok(restored)
}

/// Files that now exist in a complete snapshot's folders but were not in the
/// snapshot — what a rice installer added after it was taken. Follows the same
/// rules as the snapshot walk (no `.git`, no symlinked folders) and never looks
/// inside git checkouts, so cloned repositories are left alone. Incomplete
/// snapshots return nothing: a file missing from them may simply have been
/// skipped, and deleting it would lose data.
fn files_added_since(config_dir: &Path, meta: &BackupMeta) -> Vec<String> {
    if meta.incomplete {
        return Vec::new();
    }
    let saved: std::collections::HashSet<&str> =
        meta.saved_files.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    for dir in &meta.snapshot_dirs {
        if validate_rel_path(dir).is_ok() {
            walk_added(config_dir, &config_dir.join(dir), &saved, 0, &mut out);
        }
    }
    out.sort();
    out
}

fn walk_added(
    config_dir: &Path,
    dir: &Path,
    saved: &std::collections::HashSet<&str>,
    depth: usize,
    out: &mut Vec<String>,
) {
    let is_real_dir = fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir());
    if depth > 64 || !is_real_dir || dir.join(".git").exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            walk_added(config_dir, &path, saved, depth + 1, out);
            continue;
        }
        // A symlink to a folder was never backed up; leave it alone.
        if meta.file_type().is_symlink() && fs::metadata(&path).is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let Ok(rel) = path.strip_prefix(config_dir) else {
            continue;
        };
        let Some(rel) = rel.to_str() else {
            continue;
        };
        if validate_rel_path(rel).is_ok() && !saved.contains(rel) {
            out.push(rel.to_string());
        }
    }
}

fn remove_added_files(config_dir: &Path, added: &[String]) -> usize {
    let mut removed = 0;
    for rel in added {
        let target = config_dir.join(rel);
        if fs::symlink_metadata(&target).is_ok_and(|m| !m.is_dir()) && fs::remove_file(&target).is_ok() {
            removed += 1;
            remove_empty_parents(config_dir, &target);
        }
    }
    removed
}

/// After deleting a file the rice introduced, also remove folders it created
/// that are now empty (never `config_dir` itself; non-empty folders are kept).
fn remove_empty_parents(config_dir: &Path, file: &Path) {
    let mut dir = file.parent();
    while let Some(d) = dir {
        if d == config_dir || !d.starts_with(config_dir) || fs::remove_dir(d).is_err() {
            break;
        }
        dir = d.parent();
    }
}

pub fn delete_backup(backup_dir: &Path, backup_id: &str) -> Result<(), String> {
    validate_rel_path(backup_id)?;
    let snap_dir = backup_dir.join(backup_id);
    if !snap_dir.exists() {
        return Ok(());
    }
    fs::remove_dir_all(&snap_dir).map_err(|e| format!("Could not delete backup: {e}"))
}

/// Shown after an apply that could not reload a running Hyprland.
pub const NOT_IN_HYPRLAND_HINT: &str = " · Log out and choose Hyprland to see it";

pub fn try_reload_hyprland() -> bool {
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        return false;
    }
    if !distro::command_exists("hyprctl") {
        return false;
    }
    let reloaded = Command::new("hyprctl")
        .arg("reload")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    // Hyprland's reload does not touch these; without this the old bar colors stay.
    let _ = Command::new("pkill").args(["-USR2", "-x", "waybar"]).status();
    if distro::command_exists("swaync-client") {
        let _ = Command::new("swaync-client").args(["-R", "-rs", "-sw"]).status();
    }
    reloaded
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
    // The job file holds a full copy of the new configs; it is no longer needed.
    let _ = fs::remove_file(job_path);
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
    let current_exe = resolve_current_exe()?;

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

/// Path of the running binary that the terminal can call back into.
///
/// If Hyprland Studio was reinstalled while running, Linux reports the old
/// binary as `/path/hyprland-studio (deleted)`. Calling that path would fail, so
/// fall back to the new file at the same location (or on `$PATH`).
fn resolve_current_exe() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Could not resolve current binary: {e}"))?;
    if exe.is_file() {
        return Ok(exe);
    }
    let raw = exe.to_string_lossy();
    if let Some(stripped) = raw.strip_suffix(" (deleted)")
        && Path::new(stripped).is_file()
    {
        return Ok(PathBuf::from(stripped));
    }
    if distro::command_exists("hyprland-studio") {
        return Ok(PathBuf::from("hyprland-studio"));
    }
    Err(format!(
        "The running Hyprland Studio binary was removed ({raw}). Restart the app and try again."
    ))
}

fn spawn_any_terminal(cmd_args: &[String]) -> Result<(), String> {
    let candidates = distro::terminal_candidates();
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
