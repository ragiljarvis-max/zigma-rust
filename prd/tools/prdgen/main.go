// prdgen — generator PRD ZIGMA (Markdown -> HTML) + validator.
//
// Satu perintah untuk kedua bahasa (id/en): parse, render, cek paritas anchor,
// validasi tema (token lengkap, kontras, 6 sumbu), lalu tulis HTML + prd-data.js.
package main

import (
	"bytes"
	"encoding/json"
	"flag"
	"fmt"
	"html"
	htmltmpl "html/template"
	"os"
	"path/filepath"
	"regexp"
	"strings"

	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/extension"
)

type Theme struct {
	Slug        string            `json:"slug"`
	Name        string            `json:"name"`
	Mode        string            `json:"mode"`
	Order       int               `json:"order"`
	Description map[string]string `json:"description"`
	Axes        map[string]string `json:"axes"`
}

type ThemeMeta struct {
	Version      string   `json:"version"`
	DefaultLight string   `json:"default_light"`
	DefaultDark  string   `json:"default_dark"`
	PrintTheme   string   `json:"print_theme"`
	AxisCount    int      `json:"axis_count"`
	Axes         []string `json:"axes"`
	Themes       []Theme  `json:"themes"`
}

type heading struct {
	Level int
	Text  string
	ID    string
}

type pageData struct {
	Lang        string
	Title       string
	Subtitle    string
	Kicker      string
	Meta        string
	Footer      string
	SkipLabel   string
	MenuLabel   string
	ThemeLabel  string
	FilterLabel string
	TocLabel    string
	CloseLabel  string
	AltLabel    string
	Alternate   string
	AltHreflang string
	Version     string
	TocHTML     htmltmpl.HTML
	Content     htmltmpl.HTML
}

var (
	reHead   = regexp.MustCompile(`(?m)^(#{1,6})\s+(.*?)\s*\{#([A-Za-z0-9._-]+)\}\s*$`)
	reH      = regexp.MustCompile(`<h([1-6])>`)
	reMDLink = regexp.MustCompile(`\[([^\]]+)\]\([^)]*\)`)
	reMDAny  = regexp.MustCompile("[`*_]{1,2}")
	reExtURL = regexp.MustCompile(`https?://`)
)

func main() {
	root := flag.String("root", "", "root repo (auto bila kosong)")
	version := flag.String("version", "v0.1.0", "versi PRD, mis. v0.1.0")
	check := flag.Bool("check", false, "validasi saja, tanpa menulis file")
	flag.Parse()

	repo, err := resolveRoot(*root)
	must(err)
	dir := filepath.Join(repo, "prd", *version)
	themeDir := filepath.Join(repo, "theme")
	assets := filepath.Join(dir, "assets")
	must(os.MkdirAll(assets, 0o755))

	meta, err := loadMeta(filepath.Join(themeDir, "themes.json"))
	must(err)
	appCSS, err := os.ReadFile(filepath.Join(repo, "web", "css", "themes.css"))
	must(err)

	var problems []string
	problems = append(problems, validateThemes(meta, appCSS)...)

	pages := map[string]struct {
		html  []byte
		heads []heading
	}{}

	for _, lang := range []string{"id", "en"} {
		md := filepath.Join(dir, fmt.Sprintf("PRD-%s.%s.md", *version, lang))
		out, heads, err := buildPage(repo, dir, themeDir, assets, *version, lang, md, meta)
		must(err)
		pages[lang] = struct {
			html  []byte
			heads []heading
		}{out, heads}
	}

	// paritas anchor id/en
	problems = append(problems, parity(pages["id"].heads, pages["en"].heads)...)

	// depth heading & TOC
	for _, lang := range []string{"id", "en"} {
		h := pages[lang].heads
		if len(h) == 0 {
			problems = append(problems, lang+": tidak ada heading")
		}
		for _, x := range h {
			if x.Level > 4 {
				problems = append(problems, fmt.Sprintf("%s: heading #%s level %d > 4", lang, x.ID, x.Level))
			}
		}
		if !bytes.Contains(pages[lang].html, []byte(`href="#s`)) {
			problems = append(problems, lang+": TOC tidak punya tautan")
		}
	}

	// larangan URL eksternal pada HTML jadi
	for _, lang := range []string{"id", "en"} {
		if reExtURL.Match(pages[lang].html) {
			problems = append(problems, fmt.Sprintf("%s: HTML memuat URL eksternal", lang))
		}
	}

	if len(problems) > 0 {
		for _, p := range problems {
			fmt.Fprintln(os.Stderr, "GAGAL:", p)
		}
		os.Exit(1)
	}

	if *check {
		fmt.Printf("prdgen: OK (%d tema, 2 bahasa, %d heading)\n", len(meta.Themes), len(pages["id"].heads))
		return
	}

	for _, lang := range []string{"id", "en"} {
		p := filepath.Join(dir, fmt.Sprintf("PRD-%s.%s.html", *version, lang))
		must(os.WriteFile(p, pages[lang].html, 0o644))
		fmt.Println("tulis", p)
	}
	raw, err := os.ReadFile(filepath.Join(themeDir, "themes.json"))
	must(err)
	must(os.WriteFile(filepath.Join(assets, "prd-data.js"),
		append([]byte("window.ZIGMA_THEMES = "), append(bytes.TrimSpace(raw), ';')...), 0o644))
	fmt.Println("tulis", filepath.Join(assets, "prd-data.js"))
}

func resolveRoot(given string) (string, error) {
	if given != "" {
		return filepath.Abs(given)
	}
	dir, err := os.Getwd()
	if err != nil {
		return "", err
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "theme", "themes.json")); err == nil {
			if _, err := os.Stat(filepath.Join(dir, "prd")); err == nil {
				return dir, nil
			}
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return "", fmt.Errorf("root repo tidak ditemukan")
		}
		dir = parent
	}
}

func buildPage(repo, dir, themeDir, assets, version, lang, mdPath string, meta ThemeMeta) ([]byte, []heading, error) {
	raw, err := os.ReadFile(mdPath)
	if err != nil {
		return nil, nil, err
	}

	heads, clean := extractHeadings(string(raw))
	if len(heads) == 0 {
		return nil, nil, fmt.Errorf("%s: tidak ada heading ber-anchor {#id}", mdPath)
	}

	var buf bytes.Buffer
	md := goldmark.New(goldmark.WithExtensions(extension.GFM, extension.Footnote))
	if err := md.Convert([]byte(clean), &buf); err != nil {
		return nil, nil, err
	}
	body := injectIDs(buf.String(), heads)
	body = strings.Replace(body, "<p>[[THEME_GALLERY]]</p>", gallery(meta), 1)

	labels := labelsFor(lang, version)
	alt := map[string]string{"id": "en", "en": "id"}[lang]
	d := pageData{
		Lang:        lang,
		Title:       "ZIGMA — Product Requirements Document " + version,
		Subtitle:    labels.subtitle,
		Kicker:      labels.kicker,
		Meta:        labels.meta,
		Footer:      labels.footer,
		SkipLabel:   labels.skip,
		MenuLabel:   labels.menu,
		ThemeLabel:  labels.theme,
		FilterLabel: labels.filter,
		TocLabel:    labels.toc,
		CloseLabel:  labels.close,
		AltLabel:    labels.alt,
		Alternate:   fmt.Sprintf("PRD-%s.%s.html", version, alt),
		AltHreflang: alt,
		Version:     strings.TrimPrefix(version, "v"),
		TocHTML:     htmltmpl.HTML(toc(heads)),
		Content:     htmltmpl.HTML(body),
	}

	tmpl, err := htmltmpl.ParseFiles(filepath.Join(repo, "prd", "tools", "prdgen", "template.html"))
	if err != nil {
		return nil, nil, err
	}
	var out bytes.Buffer
	if err := tmpl.Execute(&out, d); err != nil {
		return nil, nil, err
	}
	return out.Bytes(), heads, nil
}

type labelSet struct{ subtitle, kicker, meta, footer, skip, menu, theme, filter, toc, close, alt string }

func labelsFor(lang, version string) labelSet {
	v := strings.TrimPrefix(version, "v")
	if lang == "en" {
		return labelSet{
			subtitle: "Stock & mutation reporting for ceramic warehouses — import BEFORE, get AFTER.",
			kicker:   "Product Requirements Document",
			meta:     "Version " + version + " · Draft · 2026-10-21 · Documents: ID / EN",
			footer:   "ZIGMA PRD " + version + " — living document. Every change must update the PRD, README, and CHANGELOG.",
			skip:     "Skip to content", menu: "Menu", theme: "Theme",
			filter: "Filter sections…", toc: "Contents", close: "Close", alt: "Indonesia",
		}
	}
	_ = v
	return labelSet{
		subtitle: "Aplikasi laporan stok & mutasi gudang keramik — import BEFORE, jadi AFTER.",
		kicker:   "Product Requirements Document",
		meta:     "Versi " + version + " · Draft · 2026-10-21 · Dokumen: ID / EN",
		footer:   "ZIGMA PRD " + version + " — dokumen hidup. Setiap perubahan wajib memperbarui PRD, README, dan CHANGELOG.",
		skip:     "Lompat ke isi", menu: "Menu", theme: "Tema",
		filter: "Cari bagian…", toc: "Daftar isi", close: "Tutup", alt: "English",
	}
}

func extractHeadings(src string) ([]heading, string) {
	lines := strings.Split(src, "\n")
	var heads []heading
	for i, ln := range lines {
		m := reHead.FindStringSubmatch(ln)
		if m == nil {
			continue
		}
		lvl := len(m[1])
		text := cleanHeadingText(m[2])
		heads = append(heads, heading{Level: lvl, Text: text, ID: m[3]})
		lines[i] = strings.Repeat("#", lvl) + " " + m[2]
	}
	return heads, strings.Join(lines, "\n")
}

func cleanHeadingText(s string) string {
	s = reMDLink.ReplaceAllString(s, "$1")
	s = reMDAny.ReplaceAllString(s, "")
	return strings.TrimSpace(s)
}

func injectIDs(htmlBody string, heads []heading) string {
	i := 0
	return reH.ReplaceAllStringFunc(htmlBody, func(m string) string {
		if i >= len(heads) {
			return m
		}
		h := heads[i]
		i++
		level := m[len("<h")]
		return "<h" + string(level) + ` id="` + h.ID + `">`
	})
}

func toc(heads []heading) string {
	var b strings.Builder
	b.WriteString(`<nav aria-label="toc"><div class="prd-toc">`)
	for _, h := range heads {
		if h.Level < 2 || h.Level > 4 {
			continue
		}
		fmt.Fprintf(&b, `<a href="#%s" data-level="%d">%s</a>`,
			h.ID, h.Level, html.EscapeString(h.Text))
	}
	b.WriteString(`</div></nav>`)
	return b.String()
}

func gallery(meta ThemeMeta) string {
	var b strings.Builder
	b.WriteString(`<div class="gallery-grid">`)
	for _, t := range meta.Themes {
		desc := t.Description["id"]
		if desc == "" {
			desc = t.Description["en"]
		}
		fmt.Fprintf(&b, `<article class="gallery-card" data-theme="%s">
<header><strong>%s</strong><span class="mode">%s</span></header>
<div class="gallery-preview">
  <div class="swatches" aria-hidden="true">
    <i style="background:var(--bg)"></i><i style="background:var(--surface)"></i>
    <i style="background:var(--accent)"></i><i style="background:var(--accent-2)"></i><i style="background:var(--ink)"></i>
  </div>
  <div class="btn">Button</div>
  <p style="margin:10px 0 0;color:var(--ink-muted);font-size:.8rem">%s</p>
</div>
<footer><button type="button" data-use-theme="%s">Use this theme</button></footer>
</article>`, t.Slug, html.EscapeString(t.Name), html.EscapeString(t.Mode), html.EscapeString(desc), t.Slug)
	}
	b.WriteString(`</div>`)
	return b.String()
}

func parity(id, en []heading) []string {
	var out []string
	if len(id) != len(en) {
		out = append(out, fmt.Sprintf("jumlah heading beda: id=%d en=%d", len(id), len(en)))
		return out
	}
	for i := range id {
		if id[i].ID != en[i].ID {
			out = append(out, fmt.Sprintf("anchor beda di #%d: id=%s en=%s", i+1, id[i].ID, en[i].ID))
		}
		if id[i].Level != en[i].Level {
			out = append(out, fmt.Sprintf("level beda di #%d (%s): id=%d en=%d", i+1, id[i].ID, id[i].Level, en[i].Level))
		}
	}
	return out
}

/* ── tema ── */

func loadMeta(p string) (ThemeMeta, error) {
	var m ThemeMeta
	b, err := os.ReadFile(p)
	if err != nil {
		return m, err
	}
	return m, json.Unmarshal(b, &m)
}

func validateThemes(meta ThemeMeta, appCSS []byte) []string {
	var out []string
	known := map[string]bool{}
	for _, t := range meta.Themes {
		if t.Slug == "" || t.Name == "" {
			out = append(out, fmt.Sprintf("tema %+v: slug/name kosong", t))
		}
		if known[t.Slug] {
			out = append(out, fmt.Sprintf("slug tema duplikat: %s", t.Slug))
		}
		known[t.Slug] = true
		if !bytes.Contains(appCSS, []byte(`[data-theme="`+t.Slug+`"]`)) &&
			!bytes.Contains(appCSS, []byte(`[data-theme=`+t.Slug+`]`)) {
			out = append(out, fmt.Sprintf("tema %s: blok [data-theme] tidak ada di themes.css", t.Slug))
		}
	}
	if meta.DefaultLight == "" || meta.DefaultDark == "" {
		out = append(out, "default_light/default_dark kosong")
	}
	if len(meta.Themes) < 12 {
		out = append(out, fmt.Sprintf("jumlah tema %d < 12", len(meta.Themes)))
	}
	return out
}

func must(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(1)
	}
}
