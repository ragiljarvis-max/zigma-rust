/* view: params — profil parameter (CRUD saja).
 * Halaman ini mengelola TEMPLATE profil: simpan sebagai profil, update, muat,
 * clone, rename, hapus, daftar profil, dan editor terpadu (U.cellParamsEditor):
 * satu tabel per cell memuat Total baris per ukuran + dus/pallet +
 * pallet/baris, disimpan sebagai satu profil parameter.
 * Mengedit parameter ARSIP yang sudah diimport dilakukan di halaman Arsip
 * (tombol "Parameter" per baris → modul web/js/arsip-params.js); snapshot
 * parameter "nancap" di arsip.
 */
(function () {
  'use strict';
  window.Views = window.Views || {};
  var S = { profiles:[], current:null, archive:null, cells:[], sizes:[],
    prefs:null, cellLock:{}, ed:null };

  window.Views.params = { render: function(main){
    return Promise.all([API.get('/param-profiles'), Z.requireArchive()]).then(function(res){
      S.profiles = res[0].profiles || [];
      S.archive = App.archiveFor('arsip') || res[1];
      S.current = S.profiles.filter(function(p){ return p.is_default; })[0] || S.profiles[0] || null;
      S.prefs = U.prefsFor(S.archive.id, 'params:'+S.archive.id);
      return S.prefs.ready().then(function(){
        S.cellLock = S.prefs.get('cellLock', {});
        paint(main);
      });
    });
  }};

  function cloneJSON(v){ return JSON.parse(JSON.stringify(v || {})); }

  function paint(main){
    main.innerHTML = templateHTML();
    Z.wireSections(main);
    renderProfiles();
    paintEditor();
    wire();
    loadLayout();
    loadArchiveMeta();
  }

  function templateHTML(){
    return Z.section('prof','Template Parameter','adjustments',
        '<p class="muted">Template dipakai saat import arsip: matriks total baris &amp; parameter per cell ikut tersimpan sebagai snapshot arsip. '+
          'Profil dapat disimpan, dimuat, diubah, dikloning, dan diganti nama. '+
          'Mengedit parameter arsip yang sudah ada: halaman <b>Arsip</b> → tombol Parameter.</p>'+
        '<div class="row" style="margin-bottom:10px">'+
          '<button class="btn primary" id="pr-new">'+icon('plus')+' Simpan sebagai profil</button>'+
          '<button class="btn" id="pr-update">'+icon('device-floppy')+' Update profil</button>'+
          '<button class="btn" id="pr-load">'+icon('download')+' Muat</button>'+
          '<button class="btn" id="pr-clone">'+icon('copy')+' Clone</button>'+
          '<button class="btn" id="pr-rename">'+icon('pencil')+' Rename</button>'+
          '<button class="btn" id="pr-del">'+icon('trash')+' Hapus</button>'+
        '</div>'+
        '<div class="grid c2" style="margin-bottom:10px">'+
          '<label class="fld">Nama profil<input class="input" id="p-name" placeholder="nama profil"></label>'+
          '<div class="fld"><span>Hari periode</span><div class="muted" style="padding:6px 0">Turunan rentang periode arsip saat import — tidak diketik manual.</div></div>'+
        '</div>'+
        '<div id="pr-list"></div>') +
      Z.section('cellparams','Parameter per cell (template)','stack-2',
        '<p class="muted">Satu tabel per cell: Total baris per ukuran + dus/pallet + '+
          'pallet/baris dalam satu tempat. Σ baris per cell dipakai sebagai '+
          '<b>Total Baris</b> kapasitas. Cell bisa di-lock agar tidak salah ketik.</p>'+
        '<div class="row" style="margin-bottom:8px">'+
          '<button class="btn sm primary" id="p-apply-one" title="Terapkan parameter profil ke cell terpilih">'+icon('download')+' Terapkan profil ke cell</button>'+
          '<button class="btn sm" id="p-apply-all" title="Terapkan parameter profil ke semua cell">'+icon('download')+' Ke semua cell</button>'+
          '<button class="btn sm ghost" id="p-clear" title="Hapus parameter cell terpilih">'+icon('eraser')+' Hapus parameter cell</button>'+
          '<span class="right"></span>'+
          '<button class="btn sm" id="p-cells-toprof">'+icon('device-floppy')+' Simpan ke template</button>'+
        '</div>'+
        '<div id="p-cellparams"></div>') +
      Z.section('struktur','Struktur file yang valid (32 kolom)','list',
        '<div class="row" style="margin-bottom:8px">'+
          '<span class="muted">Urutan kolom harus sama dengan tabel ini. Sheet Excel: <b>BEFORE</b>; CSV: header harus cocok.</span>'+
          '<span class="right"></span>'+
          '<button class="btn sm" id="p-copy-cols">'+icon('copy')+' Salin header</button>'+
        '</div>'+
        '<div class="tblwrap" style="max-height:340px"><table class="dt compact sticky-first" id="p-cols">'+
          '<thead><tr><th class="num" style="width:44px">#</th><th>Nama kolom</th></tr></thead>'+
          '<tbody><tr><td colspan="2" class="tbl-empty">memuat…</td></tr></tbody></table></div>'+
        '<p class="muted" id="p-cols-note" style="margin-top:8px"></p>', true);
  }

  function currentProfileParams(){
    if (S.current) return S.current.params;
    return { DusPerPallet:{}, PalletsPerRow:{}, RowAllocPct:{}, CellRows:{}, CellSizeRows:{}, Days:0 };
  }

  function renderProfiles(){
    var box = U.$('#pr-list'); if(!box) return;
    box.innerHTML = S.profiles.map(function(p){
      var on = S.current && p.id === S.current.id;
      return '<div class="profile-item'+(on?' on':'')+'" data-prof="'+p.id+'">'+
        '<div><div class="pi-name">'+U.esc(p.name)+(p.is_default?' <span class="badge">default</span>':'')+'</div>'+
        '<div class="pi-meta">dibuat '+U.esc(p.created_at||'-')+' · diubah '+U.esc(p.updated_at||'-')+'</div></div>'+
        '<div class="right"></div></div>';
    }).join('') || '<div class="muted">Belum ada profil.</div>';
    U.$$('[data-prof]', box).forEach(function(el){
      el.onclick = function(){
        var id = Number(el.getAttribute('data-prof'));
        S.current = S.profiles.filter(function(p){ return p.id===id; })[0] || S.current;
        renderProfiles();
        loadProfileIntoEditor();
        var nm = U.$('#p-name');
        if (nm) nm.value = S.current ? S.current.name : '';
      };
    });
    var nameEl = U.$('#p-name');
    if (nameEl && !nameEl.value) nameEl.value = S.current ? S.current.name : '';
  }

  function readProfileParams(p){
    p = p || currentProfileParams();
    var ed = S.ed;
    return {
      DusPerPallet: cloneJSON(p.DusPerPallet),
      PalletsPerRow: cloneJSON(p.PalletsPerRow),
      RowAllocPct: cloneJSON(p.RowAllocPct),
      GridTotalRows: p.GridTotalRows||0,
      Days: U.periodDays(S.archive.period_start, S.archive.period_end) || 0,
      CellSizeRows: ed ? ed.value() : cloneJSON(p.CellSizeRows),
      CellTotalRows: ed ? ed.totals() : cloneJSON(p.CellTotalRows),
      CellProfiles: ed ? ed.cellProfiles() : {},
      RNGFields: (ed && ed.rngFields) ? ed.rngFields() : (p.RNGFields||[]).slice()
    };
  }

  function reload(){
    return API.get('/param-profiles').then(function(res){
      S.profiles = res.profiles||[];
      renderProfiles();
    });
  }

  // ── editor terpadu (satu section) ──
  function paintEditor(){
    var host = U.$('#p-cellparams'); if (!host) return;
    var p = currentProfileParams();
    S.ed = U.cellParamsEditor(host, {
      value: cloneJSON(p.CellSizeRows || {}),
      totals: cloneJSON(p.CellTotalRows || {}),
      cellProfiles: cloneJSON(p.CellProfiles || {}),
      sizes: S.sizes,
      cells: S.cells,
      locked: S.cellLock,
      onChange: function(value, totals, profs, locked){
        S.cellLock = locked; S.prefs.set('cellLock', locked);
      }
    });
    wireApply();
  }

  // Parameter profil untuk satu cell: dari profil.CellProfiles[cell] —
  // nilai global profil sudah tidak ada sejak v0.16.5.
  function paramsFromProfile(cell){
    if (!S.current || !cell) return null;
    var cp = ((S.current.params || {}).CellProfiles || {})[cell] || {};
    var dus = cloneJSON(cp.DusPerPallet || {});
    var ppr = cloneJSON(cp.PalletsPerRow || {});
    if (!Object.keys(dus).length && !Object.keys(ppr).length) return null;
    return { DusPerPallet: dus, PalletsPerRow: ppr };
  }
  function profileHasParams(){
    if (!S.current) return false;
    var cps = (S.current.params || {}).CellProfiles || {};
    return Object.keys(cps).some(function(c){
      var cp = cps[c] || {};
      return Object.keys(cp.DusPerPallet||{}).length || Object.keys(cp.PalletsPerRow||{}).length;
    });
  }
  function applyFromProfile(cell){
    if (!cell){ U.toast('Tambah cell dulu','warn'); return; }
    var v = paramsFromProfile(cell);
    if (v){
      S.ed.applyParams(cell, v);
      U.toast('Profil diterapkan ke cell '+cell+' — tekan Simpan ke template','ok');
    } else {
      // JANGAN memblokir: biarkan tabel kosong agar owner bisa mengisi.
      U.toast(profileHasParams()
        ? ('Profil belum punya parameter untuk cell '+cell+' — isi langsung di tabel')
        : 'Profil belum punya parameter — isi langsung di tabel', 'info');
    }
  }
  function wireApply(){
    var one = U.$('#p-apply-one');
    if (one) one.onclick = function(){ applyFromProfile(S.ed ? S.ed.sel() : ''); };
    var all = U.$('#p-apply-all');
    if (all) all.onclick = function(){
      if (!S.cells.length){ U.toast('Belum ada cell','warn'); return; }
      var n = 0;
      S.cells.forEach(function(c){
        var name = (c && c.name) || c;
        var v = paramsFromProfile(name);
        if (v){ S.ed.applyParams(name, v); n++; }
      });
      U.toast(n
        ? ('Profil diterapkan ke '+n+' cell — tekan Simpan ke template')
        : 'Profil belum punya parameter untuk cell mana pun — isi langsung di tabel',
        n ? 'ok' : 'info');
    };
    var clr = U.$('#p-clear');
    if (clr) clr.onclick = function(){ S.ed.clearParams(S.ed.sel()); };
  }

  // Muat profil terpilih ke editor (tombol Muat / klik daftar profil).
  function loadProfileIntoEditor(){
    var host = U.$('#p-cellparams'); if (!host) return;
    var p = currentProfileParams();
    S.ed = U.cellParamsEditor(host, {
      value: cloneJSON(p.CellSizeRows || {}),
      totals: cloneJSON(p.CellTotalRows || {}),
      cellProfiles: cloneJSON(p.CellProfiles || {}),
      sizes: S.sizes,
      cells: S.cells,
      locked: S.cellLock,
      onChange: function(value, totals, profs, locked){
        S.cellLock = locked; S.prefs.set('cellLock', locked);
      }
    });
    wireApply();
  }

  function wire(){
    U.$('#pr-new').onclick = function(){
      var name = U.$('#p-name').value.trim();
      if (!name){ U.toast('Isi nama profil dulu','warn'); return; }
      var p = readProfileParams();
      API.post('/param-profiles', { name:name, params:p }).then(function(){
        U.toast('Profil disimpan','ok'); reload();
      }).catch(function(e){ U.toast(e.message,'err'); });
    };
    U.$('#pr-update').onclick = function(){
      if (!S.current){ U.toast('Pilih profil dulu','warn'); return; }
      var name = U.$('#p-name').value.trim() || S.current.name;
      var p = readProfileParams();
      API.patch('/param-profiles/'+S.current.id, { name:name, params:p }).then(function(){
        U.toast('Profil diperbarui','ok'); reload();
      }).catch(function(e){ U.toast(e.message,'err'); });
    };
    U.$('#pr-load').onclick = function(){
      if (!S.current){ U.toast('Pilih profil dulu','warn'); return; }
      loadProfileIntoEditor();
      var nm = U.$('#p-name'); if (nm) nm.value = S.current.name;
      U.toast('Template dimuat ke editor');
    };
    U.$('#pr-clone').onclick = function(){
      if (!S.current){ U.toast('Pilih profil dulu','warn'); return; }
      var name = (U.$('#p-name').value.trim() || S.current.name) + ' (salinan)';
      API.post('/param-profiles/'+S.current.id+'/clone', { name:name }).then(function(){
        U.toast('Profil dikloning','ok'); reload();
      }).catch(function(e){ U.toast(e.message,'err'); });
    };
    U.$('#pr-rename').onclick = function(){
      if (!S.current){ U.toast('Pilih profil dulu','warn'); return; }
      var name = U.$('#p-name').value.trim();
      if (!name){ U.toast('Isi nama baru','warn'); return; }
      API.patch('/param-profiles/'+S.current.id, { name:name }).then(function(){
        U.toast('Nama profil diubah','ok'); reload();
      }).catch(function(e){ U.toast(e.message,'err'); });
    };
    U.$('#pr-del').onclick = function(){
      if (!S.current){ U.toast('Pilih profil dulu','warn'); return; }
      API.del('/param-profiles/'+S.current.id).then(function(){
        U.toast('Profil dihapus. Arsip tetap valid (snapshot).','warn');
        S.current = null; reload();
      }).catch(function(e){ U.toast(e.message,'err'); });
    };
  }

  function loadLayout(){
    return API.get('/layout').then(function(res){
      var cols = res.columns||[];
      var tb = U.$('#p-cols tbody');
      if (tb) tb.innerHTML = cols.map(function(c,i){
        return '<tr><td class="num">'+(i+1)+'</td><td class="mono">'+U.esc(c)+'</td></tr>';
      }).join('') || '<tr><td colspan="2" class="tbl-empty">tidak ada kolom</td></tr>';
      var note = U.$('#p-cols-note');
      if (note) note.textContent = cols.length+' kolom · layout '+res.version+(res.note?(' · '+res.note):'');
      var btn = U.$('#p-copy-cols');
      if (btn) btn.onclick = function(){ U.copy(cols.join('\t')); };
    }).catch(function(e){
      var note = U.$('#p-cols-note');
      if (note) note.textContent = 'Gagal memuat struktur: '+e.message;
    });
  }

  // Daftar cell & ukuran arsip aktif dipakai sebagai baris/kolom matriks
  // template. Snapshot parameter arsip TIDAK diedit di sini (lihat arsip-params).
  function loadArchiveMeta(){
    var ar = App.archiveFor('arsip') || S.archive;
    if (!ar) return;
    S.archive = ar;
    return API.get('/archives/'+ar.id+'/params').then(function(res){
      S.cells = res.cells || [];
      S.sizes = (res.sizes || []).map(function(o){ return (o && o.size) || o; });
      if (!S.sizes.length) return;
      paintEditor();
    }).catch(function(e){ U.toast(e.message,'err'); });
  }
})();
