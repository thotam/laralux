//! Size control for `~/laralux/log`.
//!
//! Every writer (nginx, php-fpm, redis, mariadb, postgres, mongod
//! `--logappend`, and the `>>` redirect of Procfile processes) opens its log
//! with O_APPEND, so a file can be cut in place while the writer runs: its next
//! write lands at the new end. No rename + reopen signal is needed.

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// How much of a file's end survives an automatic trim, so recent errors stay readable.
pub const KEEP_TAIL_BYTES: u64 = 1024 * 1024;
pub const MIN_MAX_SIZE_MB: u64 = 10;
pub const MAX_MAX_SIZE_MB: u64 = 10 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum LogError {
    #[error("log io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a log file: {0}")]
    InvalidName(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogsConfig {
    #[serde(default = "default_auto_trim")]
    pub auto_trim: bool,
    #[serde(default = "default_max_size_mb")]
    pub max_size_mb: u64,
}

fn default_auto_trim() -> bool {
    true
}
fn default_max_size_mb() -> u64 {
    100
}

impl Default for LogsConfig {
    fn default() -> Self {
        Self { auto_trim: default_auto_trim(), max_size_mb: default_max_size_mb() }
    }
}

impl LogsConfig {
    pub fn max_bytes(&self) -> u64 {
        self.max_size_mb.clamp(MIN_MAX_SIZE_MB, MAX_MAX_SIZE_MB) * 1024 * 1024
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LogFile {
    pub name: String,
    pub size: u64,
    /// Unix seconds; 0 when the filesystem does not report it.
    pub modified: u64,
}

/// Regular files directly in `dir`, largest first. A missing dir is an empty list.
pub fn list_logs(dir: &Path) -> Result<Vec<LogFile>, LogError> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.path().symlink_metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        out.push(LogFile { name: entry.file_name().to_string_lossy().into_owned(), size: meta.len(), modified });
    }
    out.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    Ok(out)
}

/// Resolve `name` to a regular file directly inside `dir`, rejecting paths and symlinks.
fn resolve(dir: &Path, name: &str) -> Result<PathBuf, LogError> {
    if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\0') {
        return Err(LogError::InvalidName(name.to_string()));
    }
    let path = dir.join(name);
    match path.symlink_metadata() {
        Ok(m) if m.is_file() => Ok(path),
        _ => Err(LogError::InvalidName(name.to_string())),
    }
}

/// Cut `path` down to its last `keep` bytes, starting at a line boundary.
/// Returns the bytes freed (0 when the file was already small enough).
pub fn trim_file(path: &Path, keep: u64) -> Result<u64, LogError> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let len = file.metadata()?.len();
    if len <= keep {
        return Ok(0);
    }
    let mut tail = Vec::with_capacity(keep as usize);
    if keep > 0 {
        file.seek(SeekFrom::Start(len - keep))?;
        (&mut file).take(keep).read_to_end(&mut tail)?;
        // Drop the partial first line; keep everything if there is no newline at all.
        if let Some(i) = tail.iter().position(|&b| b == b'\n') {
            tail.drain(..=i);
        }
    }
    file.set_len(0)?;
    drop(file);
    if !tail.is_empty() {
        let mut f = OpenOptions::new().append(true).open(path)?;
        f.write_all(&tail)?;
    }
    let now = File::open(path)?.metadata()?.len();
    Ok(len.saturating_sub(now))
}

/// Empty one log in `dir` by name. Returns the bytes freed.
pub fn clear_log(dir: &Path, name: &str) -> Result<u64, LogError> {
    trim_file(&resolve(dir, name)?, 0)
}

/// Empty every log in `dir`. Returns the total bytes freed; one unwritable file
/// does not stop the rest.
pub fn clear_all_logs(dir: &Path) -> Result<u64, LogError> {
    let mut freed = 0;
    for f in list_logs(dir)? {
        if f.size == 0 {
            continue;
        }
        if let Ok(n) = trim_file(&dir.join(&f.name), 0) {
            freed += n;
        }
    }
    Ok(freed)
}

/// Trim every log in `dir` larger than `max_bytes` down to its last
/// [`KEEP_TAIL_BYTES`]. Returns `(name, bytes freed)` for each file trimmed.
pub fn trim_oversized(dir: &Path, max_bytes: u64) -> Result<Vec<(String, u64)>, LogError> {
    let keep = KEEP_TAIL_BYTES.min(max_bytes / 2);
    let mut out = Vec::new();
    for f in list_logs(dir)? {
        if f.size <= max_bytes {
            break;
        }
        if let Ok(n) = trim_file(&dir.join(&f.name), keep) {
            if n > 0 {
                out.push((f.name, n));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lara-logs-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn lines(n: usize) -> String {
        (0..n).map(|i| format!("line {i:05}\n")).collect()
    }

    #[test]
    fn config_defaults_on_and_100mb_when_missing() {
        let c: LogsConfig = toml::from_str("").unwrap();
        assert!(c.auto_trim);
        assert_eq!(c.max_size_mb, 100);
        assert_eq!(c.max_bytes(), 100 * 1024 * 1024);
    }

    #[test]
    fn max_bytes_is_clamped() {
        assert_eq!(LogsConfig { auto_trim: true, max_size_mb: 0 }.max_bytes(), MIN_MAX_SIZE_MB * 1024 * 1024);
        assert_eq!(LogsConfig { auto_trim: true, max_size_mb: u64::MAX }.max_bytes(), MAX_MAX_SIZE_MB * 1024 * 1024);
    }

    #[test]
    fn list_logs_sorts_largest_first_and_skips_dirs_and_symlinks() {
        let d = tmpdir("list");
        std::fs::write(d.join("small.log"), "a").unwrap();
        std::fs::write(d.join("big.log"), "abcdef").unwrap();
        std::fs::create_dir(d.join("sub")).unwrap();
        std::os::unix::fs::symlink(d.join("big.log"), d.join("link.log")).unwrap();
        let names: Vec<_> = list_logs(&d).unwrap().into_iter().map(|f| f.name).collect();
        assert_eq!(names, vec!["big.log", "small.log"]);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn list_logs_missing_dir_is_empty() {
        assert!(list_logs(Path::new("/no/such/laralux/log")).unwrap().is_empty());
    }

    #[test]
    fn trim_file_keeps_whole_lines_from_the_end() {
        let d = tmpdir("trim");
        let p = d.join("x.log");
        let body = lines(100); // 11 bytes per line
        std::fs::write(&p, &body).unwrap();
        let freed = trim_file(&p, 50).unwrap();
        let after = std::fs::read_to_string(&p).unwrap();
        assert!(after.starts_with("line "), "starts mid-line: {after:?}");
        assert!(body.ends_with(&after));
        assert!(after.len() <= 50);
        assert_eq!(freed as usize, body.len() - after.len());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn trim_file_leaves_small_files_alone() {
        let d = tmpdir("small");
        let p = d.join("x.log");
        std::fs::write(&p, "short\n").unwrap();
        assert_eq!(trim_file(&p, 1024).unwrap(), 0);
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "short\n");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn appending_writer_continues_at_new_end_after_trim() {
        let d = tmpdir("append");
        let p = d.join("x.log");
        let mut writer = OpenOptions::new().create(true).append(true).open(&p).unwrap();
        writer.write_all(lines(1000).as_bytes()).unwrap();
        clear_log(&d, "x.log").unwrap();
        writer.write_all(b"after\n").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "after\n");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn clear_log_rejects_paths_and_unknown_names() {
        let d = tmpdir("reject");
        std::fs::write(d.join("ok.log"), "x").unwrap();
        for bad in ["", ".", "..", "../ok.log", "sub/ok.log", "missing.log"] {
            assert!(matches!(clear_log(&d, bad), Err(LogError::InvalidName(_))), "accepted {bad:?}");
        }
        std::os::unix::fs::symlink(d.join("ok.log"), d.join("link.log")).unwrap();
        assert!(clear_log(&d, "link.log").is_err());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn clear_all_logs_empties_everything() {
        let d = tmpdir("all");
        std::fs::write(d.join("a.log"), "aaaa").unwrap();
        std::fs::write(d.join("b.log"), "bb").unwrap();
        assert_eq!(clear_all_logs(&d).unwrap(), 6);
        assert!(list_logs(&d).unwrap().iter().all(|f| f.size == 0));
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn trim_oversized_only_touches_files_over_the_limit() {
        let d = tmpdir("over");
        std::fs::write(d.join("big.log"), lines(1000)).unwrap();
        std::fs::write(d.join("small.log"), lines(5)).unwrap();
        let trimmed = trim_oversized(&d, 200).unwrap();
        assert_eq!(trimmed.len(), 1);
        assert_eq!(trimmed[0].0, "big.log");
        assert!(std::fs::metadata(d.join("big.log")).unwrap().len() <= 100);
        assert_eq!(std::fs::read_to_string(d.join("small.log")).unwrap(), lines(5));
        std::fs::remove_dir_all(&d).ok();
    }
}
