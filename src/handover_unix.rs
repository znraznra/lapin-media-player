// SPDX-License-Identifier: GPL-3.0-only
//! Linux: only one copy of the player runs, so a second launch passes its files
//! to the first over a Unix socket and ends. Without this, opening a file while
//! the player is running would do nothing. The socket lives in the user's own
//! runtime folder (`XDG_RUNTIME_DIR`, readable by that user alone) and takes no
//! network clients. Holding the socket is also what makes a copy the first one.

use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cosmic::iced::Subscription;
use cosmic::iced::stream;
use futures::SinkExt;
use futures::channel::mpsc;
use tokio::io::AsyncReadExt;

/// The longest list of files one launch may pass over.
const MOST: u64 = 256 * 1024;
/// Files picked together are opened by one launch each; those that arrive this
/// close to one another are passed on as one list.
const QUIET: Duration = Duration::from_millis(300);
/// How long a launch waits for the running copy, which may still be starting.
const PATIENCE: Duration = Duration::from_secs(10);

/// The socket this copy listens on, once `claim` has made it.
static CLAIMED: Mutex<Option<UnixListener>> = Mutex::new(None);

fn socket_path() -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|d| d.is_absolute())?;
    Some(dir.join("dev.lapinux.Leapy.sock"))
}

/// Takes the socket. False when another copy of the player already holds it.
/// Without a runtime folder there is no way to tell, so the copy runs on its own.
pub fn claim() -> bool {
    let Some(path) = socket_path() else {
        tracing::warn!("no runtime folder: a second launch cannot pass its files to this window");
        return true;
    };
    claim_at(&path)
}

fn claim_at(path: &std::path::Path) -> bool {
    for _ in 0..2 {
        match UnixListener::bind(path) {
            Ok(listener) => {
                let _ = listener.set_nonblocking(true);
                *CLAIMED.lock().unwrap_or_else(|e| e.into_inner()) = Some(listener);
                return true;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                // a running copy answers; a socket left by a copy that crashed does not
                if UnixStream::connect(path).is_ok() {
                    return false;
                }
                let _ = std::fs::remove_file(path);
            }
            Err(e) => {
                tracing::warn!("files opened from outside will not reach this window: {e}");
                return true;
            }
        }
    }
    true
}

/// Passes this launch's files to the running copy. An empty list only asks it to
/// come to the front.
pub fn send(files: &[String]) -> bool {
    match socket_path() {
        Some(path) => send_to(&path, files),
        None => false,
    }
}

fn send_to(path: &std::path::Path, files: &[String]) -> bool {
    let Ok(message) = serde_json::to_vec(files) else { return false };
    let until = Instant::now() + PATIENCE;
    loop {
        match UnixStream::connect(path) {
            Ok(mut socket) => {
                // closing the write side tells the running copy that this is all of it
                return socket.write_all(&message).and_then(|()| socket.shutdown(std::net::Shutdown::Write)).is_ok();
            }
            Err(_) if Instant::now() < until => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
}

/// The files later launches pass over.
pub fn subscription() -> Subscription<Vec<String>> {
    Subscription::run(|| {
        stream::channel(4, move |out: mpsc::Sender<Vec<String>>| async move {
            let listener = CLAIMED.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(listener) = listener.and_then(|l| tokio::net::UnixListener::from_std(l).ok()) {
                listen(listener, out).await;
            }
            std::future::pending::<()>().await;
        })
    })
}

async fn listen(listener: tokio::net::UnixListener, mut out: mpsc::Sender<Vec<String>>) {
    let (tx, mut messages) = tokio::sync::mpsc::unbounded_channel::<Vec<String>>();
    let accept = async move {
        loop {
            let Ok((client, _)) = listener.accept().await else {
                tracing::warn!("no longer listening for opened files");
                return;
            };
            let tx = tx.clone();
            tokio::spawn(async move {
                let mut message = Vec::new();
                // the sender closing its end can read as an error, with all of it here
                let _ = tokio::time::timeout(PATIENCE, client.take(MOST).read_to_end(&mut message)).await;
                if let Ok(files) = serde_json::from_slice(&message) {
                    let _ = tx.send(files);
                }
            });
        }
    };
    let deliver = async move {
        while let Some(mut files) = messages.recv().await {
            while let Ok(Some(more)) = tokio::time::timeout(QUIET, messages.recv()).await {
                files.extend(more);
            }
            if out.send(files).await.is_err() {
                return;
            }
        }
    };
    tokio::join!(accept, deliver);
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;

    fn test_socket(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("leapy-{tag}-{}.sock", std::process::id()))
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn files_from_several_launches_arrive_as_one_list() {
        let path = test_socket("together");
        let _ = std::fs::remove_file(&path);
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let (out, mut lists) = mpsc::channel(4);
        let server = tokio::spawn(listen(listener, out));
        let launches: Vec<_> = ["/music/a song.mp3", "/music/bé.mp3", "/music/c.mp3"]
            .into_iter()
            .map(|file| {
                let path = path.clone();
                tokio::task::spawn_blocking(move || send_to(&path, &[file.to_string()]))
            })
            .collect();
        for launch in launches {
            assert!(launch.await.unwrap());
        }
        let mut files = tokio::time::timeout(PATIENCE, lists.next()).await.unwrap().unwrap();
        files.sort();
        assert_eq!(files, ["/music/a song.mp3", "/music/bé.mp3", "/music/c.mp3"]);
        server.abort();
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_second_copy_does_not_take_the_socket_and_a_stale_one_is_replaced() {
        let path = test_socket("claim");
        let _ = std::fs::remove_file(&path);
        assert!(claim_at(&path));
        // the first copy is listening: a second one is told so
        assert!(!claim_at(&path));
        // a copy that crashed leaves the file behind with nobody listening
        drop(CLAIMED.lock().unwrap().take());
        assert!(claim_at(&path));
        drop(CLAIMED.lock().unwrap().take());
        let _ = std::fs::remove_file(&path);
    }
}
