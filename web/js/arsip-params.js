/* arsip-params.js — editor parameter per arsip (modul bersama).
 * Dipakai halaman Arsip (tombol Parameter per baris arsip) lewat
 * window.ArsipParams.open(archiveID). Parameter "nancap" di arsip: field
 * terisi dari snapshot arsip (GET /archives/{id}/params), disimpan balik
 * lewat PUT /archives/{id}/params (params + provenance profil).
 * Editor terpadu (U.cellParamsEditor): SATU section per cell — Total baris
 * per ukuran + dus/pallet + pallet/baris dalam satu tabel.
 * Apply profil membaca CellProfiles profil (bukan nilai global yang sudah
 * tidak ada); profil tanpa nilai untuk cell tidak memblokir — owner bisa
 * mengisi langsung. Dropdown "Profil sumber" punya opsi "+ Profil baru…"
 * (bukan checkbox): profil baru dibuat dari isi editor saat disimpan.
 */
(function () {
  'use strict';
  window.ArsipParams = { open: open };

  function cloneJSON(v){ return JSON.parse(JSON.stringify(v || {})); }

  function open(archiveID){
    var ar = App.archives.filter(function(x){ return String(x.id)===String(archiveID); })[0] || null;
    var M = { archive: ar, params: {}, cells: [], sizes: [], profName: '', profMissing: false };
    var html =
      '<div class="row wrap" style="gap:8px;margin-bottom:4px">'+
        '<span class="muted">Sumber profil: <b id="ap-prof-name">memuat…</b></span>'+
        '<span id="ap-prof-miss"></span>'+
        '<span id="ap-lock"></span>'+
        '<span class="right"></span>'+
        '<label class="fld" style="min-width:200px">Profil sumber<select class="select" id="ap-prof-src"></select></label>'+
        '<input class="input" id="ap-prof-new-name" placeholder="nama profil baru" style="max-width:200px;display:none" aria-label="Nama profil baru">'+
        '<button class="btn sm" id="ap-refresh">'+icon('refresh')+' Muat ulang</button>'+
      '</div>'+
      Z.section('ap-cp','Parameter per cell (arsip)','stack-2',
        '<p class="muted">Satu tabel per cell: Total baris per ukuran + dus/pallet + '+
          'pallet/baris dalam satu tempat. Σ baris per cell dipakai sebagai '+
          '<b>Total Baris</b> kapasitas. Cell bisa di-lock agar tidak salah ketik.</p>'+
        '<div class="row" style="margin-bottom:8px">'+
          '<button class="btn sm primary" id="ap-apply-one" title="Terapkan parameter profil ke cell terpilih">'+icon('download')+' Terapkan profil ke cell</button>'+
          '<button class="btn sm" id="ap-apply-all" title="Terapkan parameter profil ke semua cell">'+icon('download')+' Ke semua cell</button>'+
          '<button class="btn sm ghost" id="ap-clear" title="Hapus parameter cell terpilih">'+icon('eraser')+' Hapus parameter cell</button>'+
        '</div>'+
        '<div id="ap-cellparams"></div>')+
      '<div class="row" style="margin-top:14px">'+
        '<button class="btn primary" id="ap-save">'+icon('device-floppy')+' Simpan ke arsip</button>'+
        '<span class="muted" id="ap-note"></span>'+
      '</div>';
    U.modal('Parameter arsip: '+(ar ? ar.name : ('#'+archiveID)), html, function(m, close){
      M.root = m;
      M.prefs = U.prefsFor(archiveID, 'params:'+archiveID);
      M.prefs.ready().then(function(){
        M.cellLock = M.prefs.get('cellLock', {});
        U.$('#ap-refresh', m).onclick = function(){ load(); };
        U.$('#ap-prof-src', m).onchange = function(){
          var v = U.$('#ap-prof-src', m).value;
          M.profSrcId = (v === 'new') ? 'new' : (Number(v) || null);
          syncNewProfileUI();
        };
        U.$('#ap-save', m).onclick = function(){ save(close); };
        Z.wireSections(m);
        load();
      });
    }, { width:'min(1180px, 96vw)' });

    function metaLine(){
      var nm = U.$('#ap-prof-name', M.root);
      if (nm) nm.textContent = M.profName || '(tanpa profil)';
      var miss = U.$('#ap-prof-miss', M.root);
      if (miss) miss.innerHTML = M.profMissing ? U.badge('warn','profil sumber sudah dihapus') : '';
      var lk = U.$('#ap-lock', M.root);
      if (lk) lk.innerHTML = (M.archive && M.archive.locked) ? U.badge('warn','🔒 terkunci — buka kunci dulu bila ingin menyimpan') : '';
    }

    function paintProfSrc(){
      var sel = U.$('#ap-prof-src', M.root); if (!sel) return;
      sel.disabled = false;
      var opts = M.profiles.map(function(x){
        return '<option value="'+x.id+'"'+(x.id===M.profSrcId?' selected':'')+'>'+U.esc(x.name)+'</option>';
      }).join('') + '<option value="new">+ Profil baru…</option>';
      if (!M.profiles.length){
        opts = '<option value="">(belum ada profil)</option>' + opts;
      }
      sel.innerHTML = opts;
      if (M.profSrcId === 'new'){
        sel.value = 'new';
      } else if (!M.profSrcId || !M.profiles.some(function(x){ return x.id === M.profSrcId; })){
        // default: profil sumber tersimpan (cocok nama), lalu profil default.
        var byName = M.profiles.filter(function(x){ return x.name === M.profName; })[0];
        M.profSrcId = (byName && byName.id) || ((M.profiles.filter(function(x){ return x.is_default; })[0] || M.profiles[0]).id);
        sel.value = M.profSrcId ? String(M.profSrcId) : 'new';
      }
      syncNewProfileUI();
    }
    // Opsi "+ Profil baru…" terpilih → tampilkan input nama profil (inline);
    // profil dibuat dari isi editor saat "Simpan ke arsip".
    function syncNewProfileUI(){
      var nn = U.$('#ap-prof-new-name', M.root);
      var isNew = M.profSrcId === 'new';
      if (nn) nn.style.display = isNew ? '' : 'none';
      if (isNew){
        var note = U.$('#ap-note', M.root);
        if (note) note.textContent = 'Profil baru dibuat dari isi editor saat "Simpan ke arsip" — tulis namanya.';
      }
    }

    // Parameter profil untuk satu cell: dari profil.CellProfiles[cell] —
    // nilai global profil sudah tidak ada sejak v0.16.5.
    function paramsFromProfile(cell){
      var prof = M.profiles.filter(function(x){ return x.id === M.profSrcId; })[0];
      if (!prof || !cell) return null;
      var cp = ((prof.params || {}).CellProfiles || {})[cell] || {};
      var dus = cloneJSON(cp.DusPerPallet || {});
      var ppr = cloneJSON(cp.PalletsPerRow || {});
      if (!Object.keys(dus).length && !Object.keys(ppr).length) return null;
      return { DusPerPallet: dus, PalletsPerRow: ppr };
    }
    function profileHasParams(){
      var prof = M.profiles.filter(function(x){ return x.id === M.profSrcId; })[0];
      if (!prof) return false;
      return Object.keys((prof.params || {}).CellProfiles || {}).some(function(c){
        var cp = prof.params.CellProfiles[c] || {};
        return Object.keys(cp.DusPerPallet||{}).length || Object.keys(cp.PalletsPerRow||{}).length;
      });
    }

    function applyFromProfile(cell){
      if (!cell){ U.toast('Tambah cell dulu','warn'); return; }
      var v = paramsFromProfile(cell);
      if (v){
        M.ed.applyParams(cell, v);
        U.toast('Profil diterapkan ke cell '+cell+' — tekan Simpan','ok');
      } else {
        // JANGAN memblokir: biarkan tabel kosong agar owner bisa mengisi.
        U.toast(profileHasParams()
          ? ('Profil belum punya parameter untuk cell '+cell+' — isi langsung di tabel')
          : 'Profil belum punya parameter — isi langsung di tabel', 'info');
      }
    }

    function wireApply(){
      var one = U.$('#ap-apply-one', M.root);
      if (one) one.onclick = function(){ applyFromProfile(M.ed ? M.ed.sel() : ''); };
      var all = U.$('#ap-apply-all', M.root);
      if (all) all.onclick = function(){
        if (!M.cells.length){ U.toast('Belum ada cell','warn'); return; }
        var n = 0;
        M.cells.forEach(function(c){
          var name = (c && c.name) || c;
          var v = paramsFromProfile(name);
          if (v){ M.ed.applyParams(name, v); n++; }
        });
        U.toast(n
          ? ('Profil diterapkan ke '+n+' cell — tekan Simpan')
          : 'Profil belum punya parameter untuk cell mana pun — isi langsung di tabel',
          n ? 'ok' : 'info');
      };
      var clr = U.$('#ap-clear', M.root);
      if (clr) clr.onclick = function(){ M.ed.clearParams(M.ed.sel()); };
    }

    function load(){
      var m = M.root;
      API.get('/archives/'+archiveID+'/params').then(function(res){
        M.params = res.params || {};
        M.cells = res.cells || [];
        M.sizes = (res.sizes || []).map(function(o){ return (o && o.size) || o; });
        M.profName = res.profile_name || '';
        M.profMissing = !!res.profile_missing;
        metaLine();
        return API.get('/param-profiles').then(function(r){
          M.profiles = (r.profiles||[]);
          paintProfSrc();
          paintEditor();
          wireApply();
        });
      }).catch(function(e){
        U.$('#ap-note', m).textContent = '';
        U.toast(e.message,'err');
      });
    }

    function paintEditor(){
      var host = U.$('#ap-cellparams', M.root); if (!host) return;
      var p = M.params || {};
      M.ed = U.cellParamsEditor(host, {
        value: cloneJSON(p.CellSizeRows || {}),
        totals: cloneJSON(p.CellTotalRows || {}),
        cellProfiles: cloneJSON(p.CellProfiles || {}),
        sizes: M.sizes,
        cells: M.cells,
        locked: M.cellLock,
        onChange: function(value, totals, profs, locked){
          M.cellLock = locked; M.prefs.set('cellLock', locked);
        }
      });
    }

    function save(close){
      // Server menolak PUT params arsip terkunci; guard di sini mencegah profil
      // baru dibuat lalu snapshot gagal tersimpan (profil yatim).
      if (M.archive && M.archive.locked){
        U.toast('Arsip terkunci — buka kunci dulu bila ingin menyimpan','err');
        return;
      }
      var isNew = M.profSrcId === 'new';
      var newName = isNew ? (U.$('#ap-prof-new-name', M.root).value || '').trim() : '';
      if (isNew && !newName){ U.toast('Isi nama profil baru dulu','warn'); return; }
      var params = cloneJSON(M.params);
      params.CellSizeRows = M.ed.value();
      params.CellTotalRows = M.ed.totals();
      params.CellProfiles = M.ed.cellProfiles();
      if (M.ed.rngFields) params.RNGFields = M.ed.rngFields();
      if (isNew){
        // Profil baru dari isi editor dulu, lalu snapshot arsip memakainya
        // (1 Parameter = 1 Profil = 1 Section).
        API.post('/param-profiles', { name:newName, params:params }).then(function(res){
          U.toast('Profil baru '+newName+' disimpan','ok');
          return API.put('/archives/'+archiveID+'/params', {
            params: params, profile_id: res.id, profile_name: newName
          });
        }).then(function(){
          U.toast('Parameter disimpan ke arsip (nancap)','ok');
          // refresh pohon arsip: provenance profil di record arsip ikut berubah.
          Z.ensureArchives(true);
          close();
        }).catch(function(e){ U.toast(e.message,'err'); });
        return;
      }
      var src = M.profiles.filter(function(x){ return x.id === M.profSrcId; })[0];
      var body = {
        params: params,
        profile_id: src ? src.id : 0,
        profile_name: src ? src.name : ''
      };
      API.put('/archives/'+archiveID+'/params', body).then(function(){
        U.toast('Parameter disimpan ke arsip (nancap)','ok');
        // refresh pohon arsip: provenance profil di record arsip ikut berubah.
        Z.ensureArchives(true);
        close();
      }).catch(function(e){ U.toast(e.message,'err'); });
    }
  }
})();
