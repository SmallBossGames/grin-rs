//! Shared helpers for unit tests (temp file creation).

use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Creates a uniquely named temp file with the given content and returns its
/// path. The file is removed by the caller (the C# test suites delete their
/// temp files in `Dispose`).
pub(crate) fn temp_file(extension: &str, content: impl AsRef<[u8]>) -> String {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "grin-domain-test-{}-{}-{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0),
        id,
        extension
    ));
    std::fs::write(&path, content).expect("failed to write temp test file");
    path.to_string_lossy().into_owned()
}
