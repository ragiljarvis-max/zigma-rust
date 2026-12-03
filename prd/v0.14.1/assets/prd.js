/* ZIGMA PRD — prd.js
 * TOC scrollspy + filter, menu mobile, theme picker (14 preset + System),
 * copy anchor, pause animasi saat tab tidak aktif. Vanilla, tanpa dependensi. */
(function () {
  "use strict";
  var doc = document;
  var root = doc.documentElement;
  var Z = window.ZIGMA_THEMES || { themes: [], default_light: "cream", default_dark: "onyx" };
  var SYSTEM = "system";

  /* ── TOC scrollspy ── */
  var links = [].slice.call(doc.querySelectorAll(".prd-toc a[href^='#']"));
  var byId = {};
  links.forEach(function (a) {
    var id = decodeURIComponent(a.getAttribute("href").slice(1));
    byId[id] = a;
  });
  var headings = [].slice.call(doc.querySelectorAll(".prd-main h2[id], .prd-main h3[id], .prd-main h4[id]"));

  if ("IntersectionObserver" in window) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) setActive(e.target.id);
      });
    }, { rootMargin: "-72px 0px -70% 0px", threshold: 0 });
    headings.forEach(function (h) { io.observe(h); });
  }
  function setActive(id) {
    links.forEach(function (a) { a.removeAttribute("aria-current"); });
    var a = byId[id];
    if (a) a.setAttribute("aria-current", "true");
  }

  /* TOC filter */
  var filter = doc.querySelector("[data-toc-filter]");
  if (filter) {
    filter.addEventListener("input", function () {
      var q = filter.value.trim().toLowerCase();
      links.forEach(function (a) {
        var t = (a.textContent || "").toLowerCase();
        a.style.display = (!q || t.indexOf(q) !== -1) ? "" : "none";
      });
    });
  }

  /* Menu mobile */
  var menu = doc.querySelector("[data-menu]");
  var sidebar = doc.querySelector("[data-sidebar]");
  if (menu && sidebar) {
    menu.addEventListener("click", function () {
      var open = sidebar.getAttribute("data-open") === "true";
      sidebar.setAttribute("data-open", open ? "false" : "true");
      menu.setAttribute("aria-expanded", open ? "false" : "true");
    });
    links.forEach(function (a) {
      a.addEventListener("click", function () { sidebar.setAttribute("data-open", "false"); });
    });
  }

  /* Ambil warna dari tema (untuk swatch) */
  function themeColors(theme) {
    var probe = doc.createElement("div");
    probe.setAttribute("data-theme", theme);
    probe.style.cssText = "position:absolute;left:-9999px;top:-9999px";
    doc.body.appendChild(probe);
    var cs = getComputedStyle(probe);
    var c = ["--bg", "--surface", "--accent", "--accent-2", "--ink"].map(function (v) {
      return cs.getPropertyValue(v).trim();
    });
    probe.remove();
    return c;
  }

  /* Theme picker */
  var pickerBtn = doc.querySelector("[data-theme-picker]");
  var popover = doc.querySelector("[data-theme-popover]");
  var grid = doc.querySelector("[data-theme-grid]");
  var closeBtn = doc.querySelector("[data-theme-close]");

  function currentTheme() {
    var t = localStorage.getItem("zigma-theme");
    if (!t) return SYSTEM;
    return t;
  }
  function isDark() { return matchMedia("(prefers-color-scheme: dark)").matches; }
  function activeSlug() {
    var t = currentTheme();
    if (t === SYSTEM) return isDark() ? Z.default_dark : Z.default_light;
    return t;
  }
  function applyTheme(slug, persist) {
    var html = slug;
    if (slug === SYSTEM) html = isDark() ? Z.default_dark : Z.default_light;
    var go = function () { root.setAttribute("data-theme", html); };
    if (doc.startViewTransition && !matchMedia("(prefers-reduced-motion: reduce)").matches) {
      doc.startViewTransition(go);
    } else {
      go();
    }
    if (persist) {
      if (slug === SYSTEM) localStorage.removeItem("zigma-theme");
      else localStorage.setItem("zigma-theme", slug);
    }
    syncPressed();
  }
  function syncPressed() {
    if (!grid) return;
    var cur = currentTheme();
    [].slice.call(grid.querySelectorAll(".theme-card")).forEach(function (b) {
      b.setAttribute("aria-pressed", b.getAttribute("data-slug") === cur ? "true" : "false");
    });
  }

  if (grid) {
    var items = [{ slug: SYSTEM, name: "System", mode: "auto" }].concat(Z.themes || []);
    items.forEach(function (t) {
      var b = doc.createElement("button");
      b.type = "button";
      b.className = "theme-card";
      b.setAttribute("data-slug", t.slug);
      b.setAttribute("aria-pressed", "false");
      var name = t.name, mode = t.mode;
      if (t.slug === SYSTEM) name = "System";
      var sw = themeColors(t.slug === SYSTEM ? activeSlug() : t.slug)
        .map(function (c) { return '<i style="background:' + c + '"></i>'; }).join("");
      b.innerHTML = '<span class="theme-swatch" aria-hidden="true">' + sw + "</span>" +
        "<span>" + name + '<br><small style="color:var(--ink-faint)">' + mode + "</small></span>";
      b.addEventListener("click", function () { applyTheme(t.slug, true); });
      grid.appendChild(b);
    });
  }

  function openPicker(open) {
    if (!popover || !pickerBtn) return;
    popover.hidden = !open;
    pickerBtn.setAttribute("aria-expanded", open ? "true" : "false");
    if (open) { syncPressed(); var f = popover.querySelector(".theme-card"); if (f) f.focus(); }
  }
  if (pickerBtn) pickerBtn.addEventListener("click", function () { openPicker(popover.hidden); });
  if (closeBtn) closeBtn.addEventListener("click", function () { openPicker(false); pickerBtn.focus(); });
  doc.addEventListener("click", function (e) {
    if (!popover || popover.hidden) return;
    if (!popover.contains(e.target) && !pickerBtn.contains(e.target)) openPicker(false);
  });
  doc.addEventListener("keydown", function (e) {
    if (e.key === "Escape" && popover && !popover.hidden) { openPicker(false); pickerBtn.focus(); }
  });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", function () {
    if (currentTheme() === SYSTEM) applyTheme(SYSTEM, false);
  });

  /* Gallery "use this theme" */
  [].slice.call(doc.querySelectorAll("[data-use-theme]")).forEach(function (b) {
    b.addEventListener("click", function () {
      applyTheme(b.getAttribute("data-use-theme"), true);
      window.scrollTo({ top: 0, behavior: "smooth" });
    });
  });

  /* Copy anchor saat klik heading */
  headings.forEach(function (h) {
    h.style.cursor = "pointer";
    h.addEventListener("click", function (e) {
      if (e.target.closest("a")) return;
      var url = location.origin + location.pathname + "#" + h.id;
      if (navigator.clipboard) navigator.clipboard.writeText(url).catch(function () {});
      history.replaceState(null, "", "#" + h.id);
    });
  });

  /* Pause animasi saat tab tidak aktif */
  doc.addEventListener("visibilitychange", function () {
    root.classList.toggle("motion-paused", doc.hidden);
  });

  syncPressed();
})();