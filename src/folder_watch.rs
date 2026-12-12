// SPDX-License-Identifier: GPL-3.0-only
//! Watches the library folders, so that a file added, changed or removed in them
//! shows in the library without a restart.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use cosmic::iced::stream;
use cosmic::iced::Subscription;
use futures::channel::mpsc;
use futures::{SinkExt, StreamExt};
use notify::{EventKind, RecursiveMode, Watcher};

/// Quiet time after the last change before the library is read again.
const QUIET: Duration = Duration::from_secs(2);
/// The longest the library waits, however long the changes keep coming, so a
/// long copy shows up as it goes.
const LONGEST: Duration = Duration::from_secs(10);

/// One unit each time the library folders have settled after a change. The
/// subscription starts again when the folders change.
pub fn subscription(roots: Vec<PathBuf>) -> Subscription<()> {
    Subscription::run_with(roots, |roots| {
        let roots = roots.clone();
        stream::channel(4, move |out: mpsc::Sender<()>| async move {
            watch(roots, out).await;
            std::future::pending::<()>().await;
        })
    })
}

/// Downloads in progress and folder bookkeeping, which the library never shows.
fn ignored(path: &std::path::Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_ascii_lowercase();
    [".tmp", ".part", ".crdownload"].iter().any(|ext| name.ends_with(ext)) || name == "desktop.ini" || name == "thumbs.db"
}

async fn watch(roots: Vec<PathBuf>, mut out: mpsc::Sender<()>) {
    let (tx, mut changes) = mpsc::unbounded::<()>();
    let mut watcher = match notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Ok(event) = event {
            let relevant = event.paths.is_empty() || event.paths.iter().any(|p| !ignored(p));
            if relevant && matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)) {
                let _ = tx.unbounded_send(());
            }
        }
    }) {
        Ok(watcher) => watcher,
        Err(e) => {
            tracing::warn!("the library folders are not watched: {e}");
            return;
        }
    };
    for root in &roots {
        if let Err(e) = watcher.watch(root, RecursiveMode::Recursive) {
            tracing::warn!("{} is not watched: {e}", root.display());
        }
    }
    loop {
        // the first change of a burst starts the wait
        if changes.next().await.is_none() {
            return;
        }
        let started = Instant::now();
        loop {
            let left = LONGEST.saturating_sub(started.elapsed());
            match tokio::time::timeout(QUIET.min(left), changes.next()).await {
                Ok(Some(())) => {}
                Ok(None) => return,
                // quiet for a while, or the longest wait is up
                Err(_) => break,
            }
        }
        if out.send(()).await.is_err() {
            return;
        }
    }
}
