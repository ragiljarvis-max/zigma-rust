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
        {
            let mut g = t.inner.lock().unwrap();
            g.inflight += 1;
            g.last = Instant::now();
        }
        let resp = next.run(req).await;
        {
            let mut g = t.inner.lock().unwrap();
            g.inflight -= 1;
            g.last = Instant::now();
        }
        resp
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
}
