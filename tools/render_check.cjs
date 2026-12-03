#!/usr/bin/env node
/* tools/render_check.cjs — harness regresi render semua view SPA ZIGMA.
 *
 * Menangkap kelas bug "deklarasi var setelah return" (COLS, TAB_LABEL) dan
 * error runtime lain yang membuat halaman kosong, tanpa butuh browser asli.
 *
 * Pemakaian: node tools/render_check.cjs [--verbose]
 */
'use strict';
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..', 'web');
const VERBOSE = process.argv.includes('--verbose');

function stub(name) {
  const el = {
    _name: name,
    style: { setProperty() {}, getPropertyValue() { return ''; }, cssText: '' },
    dataset: {},
    classList: { add() {}, remove() {}, toggle() {}, contains() { return false; } },
    children: [],
    appendChild(c) { this.children.push(c); return c; },
    insertAdjacentHTML() {},
    remove() {}, setAttribute() {}, getAttribute() { return null; }, removeAttribute() {},
    addEventListener() {}, removeEventListener() {}, dispatchEvent() {},
    querySelector() { return stub(name + '>'); },
    querySelectorAll() { return []; },
    closest() { return null; },
    focus() {}, blur() {}, click() {},
    setPointerCapture() {}, contains() { return false; },
    getBoundingClientRect() { return { left: 0, top: 0, right: 0, bottom: 0, width: 100, height: 20 }; },
    offsetWidth: 100, offsetHeight: 20, offsetParent: {},
    innerHTML: '', outerHTML: '', textContent: '', value: '',
    checked: false, files: [], hidden: false, disabled: false,
    tagName: String(name || 'div').toUpperCase(),
  };
  return el;
}

function makeContext() {
  const document = {
    documentElement: stub('html'),
    body: stub('body'),
    head: stub('head'),
    readyState: 'complete',
    querySelector: (s) => stub(s),
    querySelectorAll: () => [],
    getElementById: (id) => stub('#' + id),
    getElementsByTagName: () => [stub('x')],
    createElement: (t) => stub(t),
    createTextNode: () => stub('text'),
    addEventListener() {}, removeEventListener() {}, execCommand: () => true,
  };

  const storage = {
    _d: {},
    getItem(k) { return k in this._d ? this._d[k] : null; },
    setItem(k, v) { this._d[k] = String(v); },
    removeItem(k) { delete this._d[k]; },
  };

  const win = {
    document,
    localStorage: storage,
    sessionStorage: storage,
    location: { hash: '#/dashboard', reload() {}, origin: 'http://localhost', pathname: '/' },
    navigator: { clipboard: null, userAgent: 'harness' },
    performance: { now: () => 0 },
    console,
    setTimeout, clearTimeout, setInterval, clearInterval,
    requestAnimationFrame: () => 0,
    cancelAnimationFrame() {},
    addEventListener() {}, removeEventListener() {}, dispatchEvent() {},
    matchMedia: () => ({ matches: false, addEventListener() {}, addListener() {}, removeEventListener() {} }),
    getComputedStyle: () => ({ getPropertyValue: () => '' }),
    CustomEvent: function (t, o) { this.type = t; this.detail = o && o.detail; },
    Event: function () {},
    MutationObserver: function () { this.observe = () => {}; this.disconnect = () => {}; this.takeRecords = () => []; },
    IntersectionObserver: function () { this.observe = () => {}; this.disconnect = () => {}; },
    ResizeObserver: function () { this.observe = () => {}; this.disconnect = () => {}; },
    FormData: class { append() {} },
    Blob: class {},
    URL: { createObjectURL: () => 'blob:x', revokeObjectURL() {} },
    indexedDB: undefined,
    innerWidth: 1280,
    innerHeight: 900,
    scrollY: 0,
  };
  win.window = win;
  win.self = win;
  win.globalThis = win;

  win.fetch = (url) => {
    const u = String(url || '');
    let body = {
      archives: [{ id: 1, kind: 'archive', name: 'Arsip Uji', period_start: '2026-10-12', period_end: '2026-10-20', row_count: 3 }],
      rows: [{ source_row: 1, cell: 'PKF-FG21', item_name: 'A', brand: 'B', lot: 'L', saldo_awal: 10, hasil_produksi: 5, spb: 2, tac_in: 1, tac_out: 0, saldo_akhir: 14, total_pallet: 2, mismatch: false }],
      total: 1, shown: 1, selection: [], cells: ['PKF-FG21'],
      summary: { CapacityPallet: 4341.08, Filled: 17064, Available: 1234.5, AvgHP: 54.258898, AvgPickup: 41, Net: 13.258898, Days: 38.004458, TotalRows: 164, Occupancy: 39.3, Mismatch: 1, Rows: 1643, DusTotal: 2159154, Sizes: [{ Size: '40X40', Pallets: 15, Dus: 1440, Rows: 3, SharePallet: 100, ShareDus: 100, CapacityPallet: 2460, CapacityDus: 236160, RowAlloc: 15 }] },
      row_count: 1643,
      profiles: [{ id: 1, name: 'Default', is_default: true, created_at: '2026-10-23T00:00:00Z', updated_at: '2026-10-23T00:00:00Z', params: { DusPerPallet: { '40X40': 96 }, PalletsPerRow: { '40X40': 15 }, RowAllocPct: { '40X40': 15 }, GridTotalRows: 164, Days: 17 } }],
      params: { DusPerPallet: { '40X40': 96 }, PalletsPerRow: { '40X40': 15 }, RowAllocPct: { '40X40': 15 }, GridTotalRows: 164, Days: 17 },
      profile_name: '', profile_missing: false,
      audit: [], backups: [], has_data: true,
      about: { title: 'Created by', lines: ['Ragil - WHSP PK', 'Obi - WHFG PK'], hash: 'x', version: '0.8.0' },
      layout: { version: 'v1', columns: [] },
      series: { labels: [], values: [] },
      rows_map: {}, sheet: 'AFTER', total_fx: 0,
    };
    if (u.includes('/formulas')) body = { sheet: 'AFTER', total: 0, rows: {} };
    if (u.includes('/before')) body = { total: 1, shown: 1, rows: body.rows, columns: 32 };
    if (u.includes('/summary')) body = { archive: body.archives[0], summary: body.summary, row_count: 1643, whatif: false };
    if (u.includes('/about')) body = body.about;
    if (u.includes('/layout')) body = body.layout;
    if (u.includes('/series')) body = { labels: ['A'], values: [1], groups: [] };
    return Promise.resolve({
      ok: true, status: 200,
      headers: { get: () => 'application/json' },
      json: () => Promise.resolve(body),
      blob: () => Promise.resolve({}),
      text: () => Promise.resolve(''),
    });
  };

  return { win, ctx: vm.createContext(win) };
}

const FILES = [
  'js/kv.js', 'js/themes.js', 'js/icons.js', 'js/ui.js', 'js/api.js',
  'js/sidebar.js', 'js/router.js', 'js/about.js', 'js/chart-types.js',
  'js/chart.js', 'js/debug.js', 'js/arsip-params.js',
  'js/views/dashboard.js', 'js/views/archives.js', 'js/views/import.js',
  'js/views/data.js', 'js/views/trash.js', 'js/views/summary.js',
  'js/views/charts.js', 'js/views/workspace.js', 'js/views/params.js',
  'js/views/report.js', 'js/views/explorer.js',
  'js/views/audit.js', 'js/views/backup.js', 'js/views/database.js',
  'js/app.js',
];

let failures = 0;
function fail(msg) { failures++; console.error('  ✗ ' + msg); }

(function main() {
  const { win, ctx } = makeContext();

  for (const f of FILES) {
    const p = path.join(ROOT, f);
    if (!fs.existsSync(p)) { if (VERBOSE) console.log('  · lewati (belum ada): ' + f); continue; }
    try {
      vm.runInContext(fs.readFileSync(p, 'utf8'), ctx, { filename: f });
    } catch (e) {
      fail('LOAD ' + f + ': ' + e.message);
    }
  }

  const views = Object.keys(win.Views || {});
  console.log('Views terdaftar: ' + views.length + ' → ' + views.join(', '));
  if (win.ICONS) console.log('IKON: ' + Object.keys(win.ICONS).length);
  if (win.ZTHEMES) console.log('TEMA: ' + win.ZTHEMES.list.length);

  win.App.archives = [{ id: 1, kind: 'archive', name: 'Arsip Uji', period_start: '2026-10-12', period_end: '2026-10-20', row_count: 3 }];
  win.App.current = 1;

  (async () => {
    for (const name of views) {
      const main = stub('main');
      try {
        await Promise.resolve(win.Views[name].render(main, { id: name, parts: [name] }));
        if (!main.innerHTML || String(main.innerHTML).length < 20) {
          fail(name + ': innerHTML kosong setelah render');
        } else if (VERBOSE) {
          console.log('  ✓ ' + name + ' (' + main.innerHTML.length + ' char)');
        }
      } catch (e) {
        fail(name + ': ' + e.message + ' @ ' + String(e.stack || '').split('\n')[1]);
      }
    }

    // Tentang membuka popup (tanpa melempar)
    try {
      if (win.About && win.About.lines) await win.About.lines();
      if (win.About && win.About.open) win.About.open();
    } catch (e) { fail('About.open: ' + e.message); }

    // Regresi UI: params CRUD-only dengan editor terpadu satu section,
    // editor parameter arsip di halaman Arsip, KPI eye icon-only, kontrol
    // OR explorer, dropdown cpi baru.
    try {
      var pvMain = stub('main');
      await Promise.resolve(win.Views.params.render(pvMain, { id: 'params', parts: ['params'] }));
      var htmlP = String(pvMain.innerHTML);
      if (htmlP.indexOf('data-tab=') >= 0) fail('params: seharusnya CRUD-only tanpa tab');
      if (htmlP.indexOf('Template Parameter') < 0) fail('params: section Template Parameter hilang');
      if (htmlP.indexOf('pr-clone') < 0 || htmlP.indexOf('pr-rename') < 0)
        fail('params: tombol CRUD profil hilang');
      // satu section terpadu: host editor terpadu ada, section matriks lama tidak ada.
      if (htmlP.indexOf('id="p-cellparams"') < 0) fail('params: host editor terpadu hilang');
      if (htmlP.indexOf('id="p-cellrows"') >= 0) fail('params: section matriks lama masih ada (harus tergabung)');

      var arMain = stub('main');
      await Promise.resolve(win.Views.archives.render(arMain, { id: 'archives', parts: ['archives'] }));
      if (String(arMain.innerHTML).indexOf('data-params=') < 0) fail('archives: tombol Parameter per arsip hilang');
      if (!win.ArsipParams || typeof win.ArsipParams.open !== 'function') fail('ArsipParams.open tidak tersedia');

      var imMain = stub('main');
      await Promise.resolve(win.Views['import'].render(imMain, { id: 'import', parts: ['import'] }));
      var htmlI = String(imMain.innerHTML);
      if (htmlI.indexOf('id="imp-cellparams"') < 0) fail('import: host editor terpadu hilang');
      if (htmlI.indexOf('id="imp-cellrows"') >= 0 || htmlI.indexOf('imp-cellprof-sec') >= 0)
        fail('import: section parameter masih terpecah dua');
      if (htmlI.indexOf('id="imp-save-prof"') < 0) fail('import: opsi simpan sebagai profil baru hilang');

      var exMain = stub('main');
      await Promise.resolve(win.Views.explorer.render(exMain, { id: 'explorer', parts: ['explorer'] }));
      if (String(exMain.innerHTML).indexOf('id="x-logic"') < 0) fail('explorer: kontrol logika OR tidak dirender');
      if (String(exMain.innerHTML).indexOf('id="x-add-contains"') < 0) fail('explorer: tombol tambah contains tidak dirender');

      if (!win.Views.report.cpiNote(18) || !win.Views.report.cpiNote(24)) fail('report.cpiNote: cpi 18/24 kosong');
    } catch (e) { fail('regresi UI: ' + e.message); }

    // pemilih tema (swatch probe)
    try { if (win.zigmaThemePicker) win.zigmaThemePicker(); } catch (e) { fail('themePicker: ' + e.message); }

    // helper murni view baru (laporan & eksplorasi)
    try {
      var rep = win.Views.report;
      if (!rep.cpiNote(10) || !rep.cpiNote(20)) fail('report.cpiNote: keterangan cpi kosong');
      var hint = rep.fileHint('pdf', false);
      if (!/^Mutasi_(semua-cell|[^_]+)_\d{2}-\d{2}-\d{2}\.pdf$/.test(hint)) fail('report.fileHint pola salah: ' + hint);
      if (rep.fileHint('xlsx', true).indexOf('_plain.xlsx') < 0) fail('report.fileHint plain salah');

      var fxc = win.Views.explorer.filterForCell;
      var a = fxc('item_name', 'MARMO'), b = fxc('saldo_awal', '10'), c = fxc('lot', '');
      if (a.col !== 'item_name' || a.mode !== 'contains' || a.val !== 'MARMO') fail('filterForCell teks: ' + JSON.stringify(a));
      if (b.mode !== 'eq' || b.val !== '10') fail('filterForCell angka: ' + JSON.stringify(b));
      if (c.mode !== 'empty' || c.val !== '') fail('filterForCell kosong: ' + JSON.stringify(c));
    } catch (e) { fail('helper view baru: ' + e.message); }

    if (failures) {
      console.error('\nGAGAL: ' + failures + ' masalah');
      process.exit(1);
    }
    console.log('\nOK: semua view ter-render tanpa error');
  })();
})();
