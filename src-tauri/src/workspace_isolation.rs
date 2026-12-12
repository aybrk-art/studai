//! Windows-safe workspace isolation for write-capable specialist agents:
//! - Git repositories: isolated detached Git worktrees with 1-click per-file/full Apply or Discard.
//! - Non-Git creative folders (Blender, Roblox, 3D assets): pre-task snapshots with 1-click Rollback.

use crate::engine::{head_chars, run_command_timeout};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};
use uuid::Uuid;

const MAX_SNAPSHOT_FILES: usize = 500;
const MAX_SNAPSHOT_BYTES: u64 = 120 * 1024 * 1024;
const MAX_DIFF_CHARS: usize = 60_000;

const SKIP_DIRS: [&str; 10] = [
    ".git",
    "node_modules",
    "target",
    "__pycache__",
    ".venv",
    "venv",
    "dist",
    "build",
    ".next",
    ".agents",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,   // forward-slash relative path
    pub status: String, // "added" | "modified" | "deleted"
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingChange {
    pub id: String,
    pub chat_id: String,
    pub agent_id: String,
    pub role: String,
    pub kind: String, // "worktree" | "snapshot"
    pub project_dir: String,
    pub isolation_dir: String,
    pub base_commit: String,
    pub files: Vec<FileChange>,
    pub diff: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct FileMeta {
    size: u64,
    mtime_ms: u128,
}

pub enum IsolationSession {
    Worktree {
        id: String,
        project_dir: PathBuf,
        git_root: PathBuf,
        worktree_dir: PathBuf,
        base_commit: String,
    },
    Snapshot {
        id: String,
        project_dir: PathBuf,
        snapshot_dir: PathBuf,
        before: BTreeMap<String, FileMeta>,
    },
}

impl IsolationSession {
    /// Directory where the specialist worker should actually execute.
    pub fn execution_dir(&self) -> &Path {
        match self {
            Self::Worktree { worktree_dir, .. } => worktree_dir.as_path(),
            Self::Snapshot { project_dir, .. } => project_dir.as_path(),
        }
    }

    pub fn kind_label(&self) -> &'static str {
        match self {
            Self::Worktree { .. } => "worktree",
            Self::Snapshot { .. } => "snapshot",
        }
    }
}

fn git_env() -> HashMap<String, String> {
    let mut env_map: HashMap<String, String> = env::vars().collect();
    env_map.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    env_map
}

fn run_git(dir: &Path, args: &[&str], timeout_secs: u64) -> Result<crate::engine::RunOutput, String> {
    let mut owned = vec!["-C".to_string(), dir.to_string_lossy().into_owned()];
    owned.extend(args.iter().map(|s| (*s).to_string()));
    run_command_timeout(
        "git",
        &owned,
        None,
        Some(&git_env()),
        None,
        Duration::from_secs(timeout_secs),
    )
}

pub fn is_safe_relative_path(rel: &str) -> bool {
    if rel.trim().is_empty() || rel.contains('\0') {
        return false;
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return false;
    }
    for c in p.components() {
        match c {
            Component::Normal(_) => {}
            _ => return false,
        }
    }
    true
}

fn normalize_rel(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

fn detect_git_repo(project_dir: &Path) -> Option<(PathBuf, String)> {
    let top = run_git(project_dir, &["rev-parse", "--show-toplevel"], 10).ok()?;
    if top.status_code != 0 {
        return None;
    }
    let root_str = top.stdout.trim();
    if root_str.is_empty() {
        return None;
    }
    let head = run_git(project_dir, &["rev-parse", "HEAD"], 10).ok()?;
    if head.status_code != 0 {
        return None;
    }
    let commit = head.stdout.trim().to_string();
    if commit.is_empty() {
        return None;
    }
    let root = PathBuf::from(root_str);
    // Only use worktree when project_dir itself is the git root so relative paths align cleanly.
    let canon_proj = fs::canonicalize(project_dir).ok()?;
    let canon_root = fs::canonicalize(&root).ok()?;
    if canon_proj != canon_root {
        return None;
    }
    Some((root, commit))
}

fn scan_directory_tree(
    root: &Path,
    rel_prefix: &Path,
    out: &mut BTreeMap<String, FileMeta>,
    total_bytes: &mut u64,
) {
    if out.len() >= MAX_SNAPSHOT_FILES || *total_bytes >= MAX_SNAPSHOT_BYTES {
        return;
    }
    let current = root.join(rel_prefix);
    let Ok(entries) = fs::read_dir(&current) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= MAX_SNAPSHOT_FILES || *total_bytes >= MAX_SNAPSHOT_BYTES {
            break;
        }
        let Ok(ft) = entry.file_type() else { continue };
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if ft.is_dir() {
            if SKIP_DIRS.iter().any(|d| d.eq_ignore_ascii_case(&name_str)) {
                continue;
            }
            scan_directory_tree(root, &rel_prefix.join(&name), out, total_bytes);
        } else if ft.is_file() {
            let Ok(meta) = entry.metadata() else { continue };
            let size = meta.len();
            if *total_bytes + size > MAX_SNAPSHOT_BYTES {
                continue;
            }
            let mtime_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis())
                .unwrap_or(0);
            *total_bytes += size;
            out.insert(normalize_rel(&rel_prefix.join(&name)), FileMeta { size, mtime_ms });
        }
    }
}

/// Begin an isolated execution session (Git worktree for Git repos, pre-task snapshot otherwise).
pub fn begin_isolation(project_dir: &Path, data_dir: &Path) -> Result<IsolationSession, String> {
    let short_id = Uuid::new_v4().simple().to_string()[..10].to_string();

    if let Some((git_root, base_commit)) = detect_git_repo(project_dir) {
        let wt_parent = data_dir.join("worktrees");
        fs::create_dir_all(&wt_parent).map_err(|e| format!("Worktree klasörü oluşturulamadı: {e}"))?;
        let worktree_dir = wt_parent.join(&short_id);
        let wt_str = worktree_dir.to_string_lossy().into_owned();
        let res = run_git(&git_root, &["worktree", "add", "--detach", &wt_str, "HEAD"], 30)?;
        if res.status_code == 0 && worktree_dir.is_dir() {
            return Ok(IsolationSession::Worktree {
                id: short_id,
                project_dir: project_dir.to_path_buf(),
                git_root,
                worktree_dir,
                base_commit,
            });
        }
        let _ = fs::remove_dir_all(&worktree_dir);
    }

    // Fallback for non-Git folders (e.g., Blender, Roblox, 3D assets) or repos without commits.
    let snap_dir = data_dir.join("snapshots").join(&short_id);
    fs::create_dir_all(&snap_dir).map_err(|e| format!("Snapshot klasörü oluşturulamadı: {e}"))?;
    let mut before = BTreeMap::new();
    let mut total_bytes = 0u64;
    scan_directory_tree(project_dir, Path::new(""), &mut before, &mut total_bytes);
    for rel in before.keys() {
        let src = project_dir.join(rel);
        let dst = snap_dir.join(rel);
        if let Some(parent) = dst.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::copy(&src, &dst);
    }
    Ok(IsolationSession::Snapshot {
        id: short_id,
        project_dir: project_dir.to_path_buf(),
        snapshot_dir: snap_dir,
        before,
    })
}

fn simple_text_diff(rel: &str, old_path: Option<&Path>, new_path: Option<&Path>) -> String {
    let read_utf8 = |p: Option<&Path>| -> Option<String> {
        let path = p?;
        let meta = fs::metadata(path).ok()?;
        if meta.len() > 64 * 1024 {
            return None;
        }
        let raw = fs::read(path).ok()?;
        if raw.contains(&0) {
            return None;
        }
        String::from_utf8(raw).ok()
    };
    let old_txt = read_utf8(old_path);
    let new_txt = read_utf8(new_path);
    match (old_txt, new_txt) {
        (None, Some(new_s)) => {
            let preview: String = new_s
                .lines()
                .take(40)
                .map(|l| format!("+{l}"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("--- /dev/null\n+++ b/{rel}\n{preview}")
        }
        (Some(old_s), None) => {
            let preview: String = old_s
                .lines()
                .take(25)
                .map(|l| format!("-{l}"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("--- a/{rel}\n+++ /dev/null\n{preview}")
        }
        (Some(old_s), Some(new_s)) => {
            let old_lines: Vec<&str> = old_s.lines().collect();
            let new_lines: Vec<&str> = new_s.lines().collect();
            let mut out = vec![format!("--- a/{rel}"), format!("+++ b/{rel}")];
            let max_len = old_lines.len().max(new_lines.len());
            let mut shown = 0usize;
            for i in 0..max_len {
                let a = old_lines.get(i).copied();
                let b = new_lines.get(i).copied();
                if a != b {
                    if let Some(la) = a {
                        out.push(format!("-{la}"));
                    }
                    if let Some(lb) = b {
                        out.push(format!("+{lb}"));
                    }
                    shown += 1;
                    if shown >= 40 {
                        out.push("... (truncated)".to_string());
                        break;
                    }
                }
            }
            out.join("\n")
        }
        (None, None) => {
            let old_sz = old_path.and_then(|p| fs::metadata(p).ok()).map(|m| m.len());
            let new_sz = new_path.and_then(|p| fs::metadata(p).ok()).map(|m| m.len());
            format!("Binary file {rel}: {:?} -> {:?} bytes", old_sz, new_sz)
        }
    }
}

/// Finalize an isolation session after a write-capable agent finishes.
/// Returns `Ok(Some(PendingChange))` if files changed, or `Ok(None)` (cleaning up automatically) if clean.
pub fn finish_isolation(
    session: IsolationSession,
    chat_id: &str,
    agent_id: &str,
    role: &str,
) -> Result<Option<PendingChange>, String> {
    let created_at = Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    match session {
        IsolationSession::Worktree {
            id,
            project_dir,
            git_root,
            worktree_dir,
            base_commit,
        } => {
            let status_out = run_git(&worktree_dir, &["status", "--porcelain", "-uall"], 15)?;
            let mut files = Vec::new();
            let mut untracked_diffs = Vec::new();
            for line in status_out.stdout.lines() {
                if line.len() < 4 {
                    continue;
                }
                let code = &line[..2];
                let raw_path = line[3..].trim().trim_matches('"');
                let rel = raw_path.replace('\\', "/");
                if !is_safe_relative_path(&rel) {
                    continue;
                }
                let status = if code == "??" || code.contains('A') {
                    let wt_file = worktree_dir.join(&rel);
                    untracked_diffs.push(simple_text_diff(&rel, None, Some(&wt_file)));
                    "added"
                } else if code.contains('D') {
                    "deleted"
                } else {
                    "modified"
                };
                files.push(FileChange {
                    path: rel,
                    status: status.to_string(),
                    summary: code.trim().to_string(),
                });
            }

            if files.is_empty() {
                cleanup_worktree(&git_root, &worktree_dir);
                return Ok(None);
            }

            let diff_out = run_git(&worktree_dir, &["diff", "--no-ext-diff", "HEAD"], 20)
                .map(|o| o.stdout)
                .unwrap_or_default();
            let mut combined_diff = diff_out.trim().to_string();
            if !untracked_diffs.is_empty() {
                if !combined_diff.is_empty() {
                    combined_diff.push_str("\n\n");
                }
                combined_diff.push_str(&untracked_diffs.join("\n\n"));
            }

            Ok(Some(PendingChange {
                id,
                chat_id: chat_id.to_string(),
                agent_id: agent_id.to_string(),
                role: role.to_string(),
                kind: "worktree".to_string(),
                project_dir: project_dir.to_string_lossy().into_owned(),
                isolation_dir: worktree_dir.to_string_lossy().into_owned(),
                base_commit,
                files,
                diff: head_chars(&combined_diff, MAX_DIFF_CHARS),
                created_at,
            }))
        }
        IsolationSession::Snapshot {
            id,
            project_dir,
            snapshot_dir,
            before,
        } => {
            let mut after = BTreeMap::new();
            let mut total_bytes = 0u64;
            scan_directory_tree(&project_dir, Path::new(""), &mut after, &mut total_bytes);

            let mut files = Vec::new();
            let mut diffs = Vec::new();
            let mut all_keys: HashSet<&String> = before.keys().collect();
            all_keys.extend(after.keys());
            let mut sorted_keys: Vec<String> = all_keys.into_iter().cloned().collect();
            sorted_keys.sort();

            for rel in sorted_keys {
                if !is_safe_relative_path(&rel) {
                    continue;
                }
                match (before.get(&rel), after.get(&rel)) {
                    (None, Some(new_m)) => {
                        files.push(FileChange {
                            path: rel.clone(),
                            status: "added".to_string(),
                            summary: format!("+{} B", new_m.size),
                        });
                        diffs.push(simple_text_diff(&rel, None, Some(&project_dir.join(&rel))));
                    }
                    (Some(old_m), None) => {
                        files.push(FileChange {
                            path: rel.clone(),
                            status: "deleted".to_string(),
                            summary: format!("-{} B", old_m.size),
                        });
                        diffs.push(simple_text_diff(&rel, Some(&snapshot_dir.join(&rel)), None));
                    }
                    (Some(old_m), Some(new_m)) => {
                        let changed = if old_m.size != new_m.size || old_m.mtime_ms != new_m.mtime_ms {
                            let a = fs::read(snapshot_dir.join(&rel)).ok();
                            let b = fs::read(project_dir.join(&rel)).ok();
                            a != b
                        } else {
                            false
                        };
                        if changed {
                            files.push(FileChange {
                                path: rel.clone(),
                                status: "modified".to_string(),
                                summary: format!("{} -> {} B", old_m.size, new_m.size),
                            });
                            diffs.push(simple_text_diff(
                                &rel,
                                Some(&snapshot_dir.join(&rel)),
                                Some(&project_dir.join(&rel)),
                            ));
                        }
                    }
                    (None, None) => {}
                }
            }

            if files.is_empty() {
                let _ = fs::remove_dir_all(&snapshot_dir);
                return Ok(None);
            }

            Ok(Some(PendingChange {
                id,
                chat_id: chat_id.to_string(),
                agent_id: agent_id.to_string(),
                role: role.to_string(),
                kind: "snapshot".to_string(),
                project_dir: project_dir.to_string_lossy().into_owned(),
                isolation_dir: snapshot_dir.to_string_lossy().into_owned(),
                base_commit: String::new(),
                files,
                diff: head_chars(&diffs.join("\n\n"), MAX_DIFF_CHARS),
                created_at,
            }))
        }
    }
}

pub fn cleanup_worktree(project_dir: &Path, worktree_dir: &Path) {
    let wt_str = worktree_dir.to_string_lossy().into_owned();
    let _ = run_git(project_dir, &["worktree", "remove", "--force", &wt_str], 15);
    let _ = fs::remove_dir_all(worktree_dir);
    let _ = run_git(project_dir, &["worktree", "prune"], 10);
}

/// Apply all or a single selected file from a PendingChange.
/// Returns `true` if the entire PendingChange is now resolved and cleaned up.
pub fn apply_pending_change(change: &mut PendingChange, only_file: Option<&str>) -> Result<bool, String> {
    let project = PathBuf::from(&change.project_dir);
    let iso = PathBuf::from(&change.isolation_dir);

    let targets: Vec<FileChange> = match only_file {
        Some(f) => change.files.iter().filter(|c| c.path == f).cloned().collect(),
        None => change.files.clone(),
    };
    if targets.is_empty() {
        return Err("Uygulanacak dosya bulunamadı.".to_string());
    }

    if change.kind == "worktree" {
        for fc in &targets {
            if !is_safe_relative_path(&fc.path) {
                return Err("Güvenli olmayan dosya yolu reddedildi.".to_string());
            }
            let src = iso.join(&fc.path);
            let dst = project.join(&fc.path);
            if fc.status == "deleted" {
                if dst.exists() {
                    fs::remove_file(&dst).map_err(|e| format!("Dosya silinemedi ({}): {e}", fc.path))?;
                }
            } else {
                if let Some(parent) = dst.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;
                }
                fs::copy(&src, &dst).map_err(|e| format!("Dosya kopyalanamadı ({}): {e}", fc.path))?;
            }
        }
    }
    // For "snapshot", files are already in `project_dir`, so approving simply marks them accepted.

    let applied_paths: HashSet<String> = targets.into_iter().map(|t| t.path).collect();
    change.files.retain(|f| !applied_paths.contains(&f.path));

    if change.files.is_empty() {
        if change.kind == "worktree" {
            cleanup_worktree(&project, &iso);
        } else {
            let _ = fs::remove_dir_all(&iso);
        }
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Rollback/discard all or a single selected file from a PendingChange.
/// Returns `true` if the entire PendingChange is now resolved and cleaned up.
pub fn rollback_pending_change(change: &mut PendingChange, only_file: Option<&str>) -> Result<bool, String> {
    let project = PathBuf::from(&change.project_dir);
    let iso = PathBuf::from(&change.isolation_dir);

    let targets: Vec<FileChange> = match only_file {
        Some(f) => change.files.iter().filter(|c| c.path == f).cloned().collect(),
        None => change.files.clone(),
    };
    if targets.is_empty() {
        return Err("Geri alınacak dosya bulunamadı.".to_string());
    }

    if change.kind == "snapshot" {
        for fc in &targets {
            if !is_safe_relative_path(&fc.path) {
                return Err("Güvenli olmayan dosya yolu reddedildi.".to_string());
            }
            let backup = iso.join(&fc.path);
            let live = project.join(&fc.path);
            if fc.status == "added" {
                if live.exists() {
                    fs::remove_file(&live).map_err(|e| format!("Eklenen dosya silinemedi ({}): {e}", fc.path))?;
                }
            } else {
                if let Some(parent) = live.parent() {
                    fs::create_dir_all(parent).map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;
                }
                fs::copy(&backup, &live).map_err(|e| format!("Yedek geri yüklenemedi ({}): {e}", fc.path))?;
            }
        }
    }
    // For "worktree", the live project was never touched, so discarding simply drops the worktree file(s).

    let dropped_paths: HashSet<String> = targets.into_iter().map(|t| t.path).collect();
    change.files.retain(|f| !dropped_paths.contains(&f.path));

    if change.files.is_empty() {
        if change.kind == "worktree" {
            cleanup_worktree(&project, &iso);
        } else {
            let _ = fs::remove_dir_all(&iso);
        }
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Detect file paths modified by more than one pending change set on the same project.
pub fn detect_overlapping_files(changes: &[PendingChange]) -> HashSet<String> {
    let mut counts: HashMap<(String, String), usize> = HashMap::new();
    for ch in changes {
        for f in &ch.files {
            *counts
                .entry((ch.project_dir.clone(), f.path.clone()))
                .or_insert(0) += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(_, c)| *c > 1)
        .map(|((_, path), _)| path)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_non_git_snapshot_and_rollback() {
        let dir = TempDir::new().unwrap();
        let proj = dir.path().join("blender_project");
        let data = dir.path().join("data");
        fs::create_dir_all(&proj).unwrap();

        fs::write(proj.join("scene.blend"), b"\x00\x01BLEND_ORIG").unwrap();
        fs::write(proj.join("script.lua"), "print('v1')\n").unwrap();
        fs::write(proj.join("keep_me.txt"), "important\n").unwrap();

        let session = begin_isolation(&proj, &data).unwrap();
        assert_eq!(session.kind_label(), "snapshot");

        // Simulate agent edits: modify script.lua, delete keep_me.txt, add extra.lua.
        fs::write(proj.join("script.lua"), "print('v2_broken')\n").unwrap();
        fs::remove_file(proj.join("keep_me.txt")).unwrap();
        fs::write(proj.join("extra.lua"), "-- new\n").unwrap();

        let mut pending = finish_isolation(session, "c1", "roblox", "Roblox")
            .unwrap()
            .expect("expected snapshot pending change");
        assert_eq!(pending.kind, "snapshot");
        assert_eq!(pending.files.len(), 3);
        assert!(pending.diff.contains("print('v2_broken')"));

        // Rollback all changes — project must return to exact pre-task state.
        let done = rollback_pending_change(&mut pending, None).unwrap();
        assert!(done);
        assert_eq!(fs::read_to_string(proj.join("script.lua")).unwrap(), "print('v1')\n");
        assert_eq!(fs::read_to_string(proj.join("keep_me.txt")).unwrap(), "important\n");
        assert!(!proj.join("extra.lua").exists());
        assert!(!Path::new(&pending.isolation_dir).exists());
    }

    #[test]
    fn test_git_worktree_isolation_apply_and_discard() {
        let dir = TempDir::new().unwrap();
        let repo = dir.path().join("git_repo");
        let data = dir.path().join("data");
        fs::create_dir_all(&repo).unwrap();

        if run_git(&repo, &["init"], 10).map(|o| o.status_code).unwrap_or(-1) != 0 {
            // Skip cleanly only if git is unavailable in the test environment.
            return;
        }
        let _ = run_git(&repo, &["config", "user.name", "Studai Test"], 10);
        let _ = run_git(&repo, &["config", "user.email", "test@example.com"], 10);
        fs::write(repo.join("app.txt"), "hello\n").unwrap();
        assert_eq!(run_git(&repo, &["add", "."], 10).unwrap().status_code, 0);
        assert_eq!(run_git(&repo, &["commit", "-m", "init"], 10).unwrap().status_code, 0);

        // 1. Worktree edits do NOT touch live repo until Apply.
        let session = begin_isolation(&repo, &data).unwrap();
        assert_eq!(session.kind_label(), "worktree");
        let wt_dir = session.execution_dir().to_path_buf();
        assert_ne!(wt_dir, repo);

        fs::write(wt_dir.join("app.txt"), "hello world\n").unwrap();
        fs::write(wt_dir.join("added.txt"), "new file\n").unwrap();

        // Live repo must still be untouched!
        assert_eq!(fs::read_to_string(repo.join("app.txt")).unwrap(), "hello\n");
        assert!(!repo.join("added.txt").exists());

        let mut pending = finish_isolation(session, "c1", "code", "Coding")
            .unwrap()
            .expect("expected worktree pending change");
        assert_eq!(pending.kind, "worktree");
        assert_eq!(pending.files.len(), 2);

        // Apply only `added.txt` first (per-file apply!).
        let done_partial = apply_pending_change(&mut pending, Some("added.txt")).unwrap();
        assert!(!done_partial);
        assert_eq!(fs::read_to_string(repo.join("added.txt")).unwrap(), "new file\n");
        assert_eq!(fs::read_to_string(repo.join("app.txt")).unwrap(), "hello\n");

        // Discard remaining `app.txt` — live app.txt stays "hello\n" and worktree is cleaned up!
        let done_rest = rollback_pending_change(&mut pending, None).unwrap();
        assert!(done_rest);
        assert_eq!(fs::read_to_string(repo.join("app.txt")).unwrap(), "hello\n");
        assert!(!wt_dir.exists());
    }
}
