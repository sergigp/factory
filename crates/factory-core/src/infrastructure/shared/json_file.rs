//! A value kept as one pretty-printed JSON file.

use std::fs;
use std::path::Path;

use anyhow::Context;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// The value in the file at `path`, or None when there is no file.
pub fn read<T: DeserializeOwned>(path: &Path) -> anyhow::Result<Option<T>> {
    if !path.exists() {
        return Ok(None);
    }
    let content =
        fs::read_to_string(path).with_context(|| format!("could not read {}", path.display()))?;
    serde_json::from_str(&content)
        .map(Some)
        .with_context(|| format!("could not parse {}", path.display()))
}

/// Writes `value` to a temporary file next to `path` and renames it, so a
/// reader watching the file never sees it half written. `what` names the
/// value when it cannot be serialised.
pub fn write_atomically<T: Serialize + ?Sized>(
    path: &Path,
    value: &T,
    what: &str,
) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
    }
    let temporary = path.with_extension("json.tmp");
    let content = serde_json::to_string_pretty(value)
        .with_context(|| format!("could not serialise {what}"))?;
    fs::write(&temporary, content)
        .with_context(|| format!("could not write {}", temporary.display()))?;
    fs::rename(&temporary, path).with_context(|| format!("could not replace {}", path.display()))
}
