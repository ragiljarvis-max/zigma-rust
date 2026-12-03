package main

import (
	"bytes"
	"encoding/json"
	"io/fs"
	"net/http"
	"path"
	"strings"
	"time"

	"github.com/ragiljarvis-max/zigma-go/store"
)

func newRouter(token string, port int, st *store.Store, idle *idleTracker) http.Handler {
	mux := http.NewServeMux()
	a := &app{st: st, token: token, port: port}
	a.register(mux)

	mux.HandleFunc("GET /healthz", func(w http.ResponseWriter, r *http.Request) {
		writeJSON(w, http.StatusOK, healthInfo{
			App:     AppName,
			Version: AppVersion,
			PID:     pid(),
			Token:   token,
		})
	})

	mux.HandleFunc("GET /api/v1/state", func(w http.ResponseWriter, r *http.Request) {
		count, _ := a.st.StoredRNGCount()
		writeJSON(w, http.StatusOK, map[string]any{
			"app":       AppName,
			"version":   AppVersion,
			"build":     BuildStamp,
			"port":      port,
			"data_dir":  dataDir,
			"has_data":  st.HasData(),
			"rng_count": count,
			"server_ms": time.Now().UTC().Format(time.RFC3339),
			"idle":      idle.info(),
		})
	})

	mux.Handle("/", spaHandler())

	return mux
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func noCache(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Cache-Control", "no-store")
		next.ServeHTTP(w, r)
	})
}

// spaHandler menyajikan aset ter-embed dan fallback index.html (SPA hash router).
func spaHandler() http.Handler {
	fsys := webSub()
	fileServer := http.FileServer(http.FS(fsys))
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet && r.Method != http.MethodHead {
			http.NotFound(w, r)
			return
		}
		p := strings.TrimPrefix(path.Clean(r.URL.Path), "/")
		if p != "" {
			if f, err := fsys.Open(p); err == nil {
				f.Close()
				w.Header().Set("Cache-Control", "no-store")
				fileServer.ServeHTTP(w, r)
				return
			}
		}
		serveIndex(w, fsys)
	})
}

func serveIndex(w http.ResponseWriter, fsys fs.FS) {
	b, err := fs.ReadFile(fsys, "index.html")
	if err != nil {
		http.Error(w, "index.html tidak ditemukan", http.StatusInternalServerError)
		return
	}
	out := bytes.ReplaceAll(b, []byte("__VERSION__"), []byte(AppVersion))
	w.Header().Set("Content-Type", "text/html; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	_, _ = w.Write(out)
}
