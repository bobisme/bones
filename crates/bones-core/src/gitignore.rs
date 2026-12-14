//! The managed entries of `.bones/.gitignore`: derived and machine-local
//! files (the projection, its locks, caches) that must never be committed.
//!
//! [`ensure_bones_gitignore`] appends whichever entries are missing. `bn init`
//! calls it, and so does every projection write (see
//! [`crate::db::projection_lock`]), so projects created by an older bones pick
//! up entries for files that newer versions add.

use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;

const MANAGED_HEADER: &str = "# bones: derived/local-only files";
const MANAGED_ENTRIES: &[&str] = &[
    "bones.db",
    "bones.db-shm",
    "bones.db-wal",
    "bones.db.lock",
    "bones.db.lock.gate",
    "bones.db.rebuild",
    "bones.db.rebuild-journal",
    "bones.db.rebuild-shm",
    "bones.db.rebuild-wal",
    "feedback.jsonl",
    "agent_profiles/",
    "cache/",
    "itc/",
    "lock",
    "events/current.events",
];

/// Append any missing managed entries to `<bones_dir>/.gitignore`, creating
/// the file if needed. Lines already present are left alone, so this is
/// idempotent and keeps user additions.
///
/// # Errors
///
/// Returns an error if the file cannot be read or appended to.
pub fn ensure_bones_gitignore(bones_dir: &Path) -> Result<()> {
    let path = bones_dir.join(".gitignore");

    let existing = if path.exists() {
        std::fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?
    } else {
        String::new()
    };

    let missing: Vec<&str> = MANAGED_ENTRIES
        .iter()
        .copied()
        .filter(|entry| !existing.lines().any(|line| line.trim() == *entry))
        .collect();

    if missing.is_empty() {
        return Ok(());
    }

    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("failed to open {} for append", path.display()))?;

    if !existing.is_empty() && !existing.ends_with('\n') {
        writeln!(file)?;
    }
    if !existing.is_empty() {
        writeln!(file)?;
    }
    if !existing.lines().any(|line| line.trim() == MANAGED_HEADER) {
        writeln!(file, "{MANAGED_HEADER}")?;
    }
    for entry in &missing {
        writeln!(file, "{entry}")?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn creates_gitignore_with_managed_entries() {
        let dir = TempDir::new().expect("tmp");
        ensure_bones_gitignore(dir.path()).expect("ensure gitignore");

        let content = std::fs::read_to_string(dir.path().join(".gitignore")).expect("read");
        assert!(content.contains("bones.db"));
        assert!(content.contains("bones.db-wal"));
        assert!(content.contains("cache/"));
        assert!(content.contains("itc/"));
        assert!(content.lines().any(|line| line == "bones.db.lock"));
        assert!(content.lines().any(|line| line == "bones.db.lock.gate"));
        assert!(content.contains("lock"));
    }

    #[test]
    fn ensure_is_idempotent() {
        let dir = TempDir::new().expect("tmp");
        ensure_bones_gitignore(dir.path()).expect("first");
        ensure_bones_gitignore(dir.path()).expect("second");

        let content = std::fs::read_to_string(dir.path().join(".gitignore")).expect("read");
        for entry in MANAGED_ENTRIES {
            let count = content.lines().filter(|line| line.trim() == *entry).count();
            assert_eq!(count, 1, "duplicate entry {entry}:\n{content}");
        }
    }
}
