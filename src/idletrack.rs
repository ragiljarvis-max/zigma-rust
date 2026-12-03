//! idletrack.rs — auto-stop setelah idle (port idletrack.go).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use chrono::Utc;
use serde::Serialize;

#[derive(Clone)]
pub struct IdleTracker {
    inner: Arc<Mutex<IdleInner>>,
}

/// IdleGuard: turunkan hitungan inflight saat di-drop (port done() di enter()).
pub struct IdleGuard {
    t: IdleTracker,
}

impl Drop for IdleGuard {
    fn drop(&mut self) {
        let mut g = self.t.inner.lock().unwrap();
        g.inflight = g.inflight.saturating_sub(1);
        g.last = Instant::now();
    }
}

struct IdleInner {
    timeout: Duration,
    last: Instant,
    inflight: usize,
}

impl IdleTracker {
    pub fn new(timeout: Duration) -> Self {
        Self {
            inner: Arc::new(Mutex::new(IdleInner { timeout, last: Instant::now(), inflight: 0 })),
        }
    }

    fn touch(&self) {
        let mut g = self.inner.lock().unwrap();
        g.last = Instant::now();
    }

    /// excluded: path yang tidak memperpanjang idle (dan tidak dihitung inflight).
    pub fn excluded(path: &str) -> bool {
        path == "/healthz" || path == "/api/v1/state"
    }

    /// middleware axum: sentuh tracker untuk semua request kecuali yang dikecualikan.
    pub async fn middleware(State(t): State<IdleTracker>, req: Request<Body>, next: Next) -> Response {
        if Self::excluded(req.uri().path()) {
            return next.run(req).await;
        }
        let _guard = t.middleware_guard().await;
        next.run(req).await
    }

    /// watch: kirim alasan shutdown bila idle melewati timeout.
    pub async fn watch(&self, tx: tokio::sync::mpsc::Sender<String>, mut stop: tokio::sync::watch::Receiver<bool>) {
        let timeout = self.inner.lock().unwrap().timeout;
        if timeout.is_zero() {
            return;
        }
        let mut tick = Duration::from_secs(30);
        if timeout < Duration::from_secs(60) {
            tick = timeout / 2;
        }
        if tick < Duration::from_secs(1) {
            tick = Duration::from_secs(1);
        }
        let mut iv = tokio::time::interval(tick);
        loop {
            tokio::select! {
                _ = stop.changed() => return,
                _ = iv.tick() => {
                    let (idle, inflight) = {
                        let g = self.inner.lock().unwrap();
                        (g.last.elapsed(), g.inflight)
                    };
                    if inflight == 0 && idle >= timeout {
                        let reason = format!("idle {}s (batas {}s)", idle.as_secs(), timeout.as_secs());
                        let _ = tx.send(reason).await;
                        return;
                    }
                }
            }
        }
    }

    /// middleware_guard: masuk hitungan inflight + sentuh aktivitas (untuk uji & middleware).
    pub async fn middleware_guard(&self) -> IdleGuard {
        {
            let mut g = self.inner.lock().unwrap();
            g.inflight += 1;
            g.last = Instant::now();
        }
        IdleGuard { t: self.clone() }
    }

    pub fn info(&self) -> IdleInfo {
        let g = self.inner.lock().unwrap();
        let idle_secs = g.last.elapsed().as_secs() as i64;
        let shutdown_at = if g.timeout > Duration::ZERO {
            chrono::Duration::from_std(g.timeout).ok().map(|d| (Utc::now() + d).to_rfc3339())
        } else {
            None
        };
        IdleInfo {
            idle_timeout: fmt_dur(g.timeout),
            last_activity: Utc::now().to_rfc3339(),
            idle_shutdown_at: shutdown_at,
            inflight: g.inflight as i64,
            idle_seconds: idle_secs,
        }
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct IdleInfo {
    pub idle_timeout: String,
    pub last_activity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_shutdown_at: Option<String>,
    pub inflight: i64,
    pub idle_seconds: i64,
}

fn fmt_dur(d: Duration) -> String {
    let s = d.as_secs();
    if s % 3600 == 0 && s > 0 {
        format!("{}h", s / 3600)
    } else if s % 60 == 0 && s > 0 {
        format!("{}m", s / 60)
    } else {
        format!("{}s", s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excluded_paths() {
        assert!(IdleTracker::excluded("/healthz"));
        assert!(IdleTracker::excluded("/api/v1/state"));
        assert!(!IdleTracker::excluded("/api/v1/archives"));
    }

    #[test]
    fn info_serializes() {
        let t = IdleTracker::new(Duration::from_secs(3 * 3600));
        let info = t.info();
        assert_eq!(info.idle_timeout, "3h");
        assert_eq!(info.inflight, 0);
        let j = serde_json::to_value(&info).unwrap();
        assert_eq!(j["idle_timeout"], "3h");
        assert!(j.get("idle_shutdown_at").is_some());
    }

    #[test]
    fn idle_disabled_when_timeout_zero() {
        let t = IdleTracker::new(Duration::ZERO);
        let info = t.info();
        assert_eq!(info.idle_timeout, "0s");
        let j = serde_json::to_value(&info).unwrap();
        assert!(j.get("idle_shutdown_at").is_none());
    }

    #[tokio::test]
    async fn idle_watch_fires_after_timeout() {
        let t = IdleTracker::new(Duration::from_millis(80));
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let (_stop_tx, stop_rx) = tokio::sync::watch::channel(false);
        t.watch(tx, stop_rx).await;
        let reason = rx.recv().await.expect("alasan idle");
        assert!(reason.contains("idle"));
        assert!(reason.contains("batas"));
    }

    #[tokio::test]
    async fn idle_watch_respects_inflight() {
        let t = IdleTracker::new(Duration::from_millis(60));
        let (tx, mut rx) = tokio::sync::mpsc::channel(1);
        let (_stop_tx, stop_rx) = tokio::sync::watch::channel(false);
        // tahan satu request inflight: watch tidak boleh memicu shutdown.
        {
            let guard = t.middleware_guard().await;
            let (stop_tx, stop_rx2) = tokio::sync::watch::channel(false);
            let tracker = t.clone();
            let task = tokio::spawn(async move { tracker.watch(tx, stop_rx2).await });
            tokio::time::sleep(Duration::from_millis(200)).await;
            stop_tx.send(true).unwrap();
            task.await.unwrap();
            assert!(rx.try_recv().is_err(), "tidak boleh idle saat inflight");
            drop(guard);
        }
        // setelah inflight lepas, watch berikutnya bisa memicu (sanity).
        let t2 = IdleTracker::new(Duration::from_millis(40));
        let (tx2, mut rx2) = tokio::sync::mpsc::channel(1);
        let (_s, sr2) = tokio::sync::watch::channel(false);
        t2.watch(tx2, sr2).await;
        assert!(rx2.recv().await.is_some());
    }
}
