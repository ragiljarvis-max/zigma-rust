package main

import (
	"net/http"
	"strings"
	"sync"
	"time"
)

// idleTracker mematikan server otomatis setelah tidak ada aktivitas selama
// timeout. Request ke /healthz dan /api/v1/state tidak dihitung sebagai
// aktivitas (agar `zigma status` tidak memperpanjang umur server).
type idleTracker struct {
	mu       sync.Mutex
	timeout  time.Duration
	last     time.Time
	inflight int
}

func newIdleTracker(timeout time.Duration) *idleTracker {
	return &idleTracker{timeout: timeout, last: time.Now()}
}

func (t *idleTracker) touch() {
	t.mu.Lock()
	t.last = time.Now()
	t.mu.Unlock()
}

func (t *idleTracker) enter() func() {
	t.mu.Lock()
	t.inflight++
	t.last = time.Now()
	t.mu.Unlock()
	return func() {
		t.mu.Lock()
		t.inflight--
		t.last = time.Now()
		t.mu.Unlock()
	}
}

// excluded: path yang tidak memperpanjang idle (dan tidak dihitung inflight).
func idleExcluded(path string) bool {
	return path == "/healthz" || path == "/api/v1/state"
}

func (t *idleTracker) wrap(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if idleExcluded(r.URL.Path) {
			next.ServeHTTP(w, r)
			return
		}
		done := t.enter()
		defer done()
		next.ServeHTTP(w, r)
	})
}

// watch mengirim alasan shutdown ke ch bila idle melewati timeout.
func (t *idleTracker) watch(ch chan<- string, stop <-chan struct{}) {
	if t.timeout <= 0 {
		return
	}
	tick := 30 * time.Second
	if t.timeout < time.Minute {
		tick = t.timeout / 2
	}
	if tick < time.Second {
		tick = time.Second
	}
	tk := time.NewTicker(tick)
	defer tk.Stop()
	for {
		select {
		case <-stop:
			return
		case <-tk.C:
			t.mu.Lock()
			idle := time.Since(t.last)
			inflight := t.inflight
			timeout := t.timeout
			t.mu.Unlock()
			if inflight == 0 && idle >= timeout {
				ch <- "idle " + idle.Truncate(time.Second).String() + " (batas " + timeout.String() + ")"
				return
			}
		}
	}
}

type idleInfo struct {
	Timeout     string `json:"idle_timeout"`
	Last        string `json:"last_activity"`
	ShutdownAt  string `json:"idle_shutdown_at"`
	Inflight    int    `json:"inflight"`
	IdleSeconds int    `json:"idle_seconds"`
}

func (t *idleTracker) info() idleInfo {
	if t == nil {
		return idleInfo{Timeout: "0s"}
	}
	t.mu.Lock()
	defer t.mu.Unlock()
	info := idleInfo{
		Timeout:     t.timeout.String(),
		Last:        t.last.UTC().Format(time.RFC3339),
		Inflight:    t.inflight,
		IdleSeconds: int(time.Since(t.last).Seconds()),
	}
	if t.timeout > 0 {
		info.ShutdownAt = t.last.Add(t.timeout).UTC().Format(time.RFC3339)
	}
	return info
}

// splitHosts memecah daftar host "a,b,c" (dedupe, trim).
func splitHosts(s string) []string {
	seen := map[string]bool{}
	var out []string
	for _, h := range strings.Split(s, ",") {
		h = strings.TrimSpace(h)
		if h == "" || seen[h] {
			continue
		}
		seen[h] = true
		out = append(out, h)
	}
	if len(out) == 0 {
		out = []string{"127.0.0.1"}
	}
	return out
}
