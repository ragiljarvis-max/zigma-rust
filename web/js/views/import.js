/* view: import — drop zone berstate + parameter (profil) + periode berformat.
 * Editor parameter terpadu (U.cellParamsEditor): SATU section per cell —
 * Total baris per ukuran + dus/pallet + pallet/baris dalam satu tabel,
 * disimpan sebagai satu snapshot arsip saat import.
 * Template terpilih mengisi editor (CellSizeRows + CellProfiles dari profil —
 * bukan nilai global yang sudah tidak ada). Dropdown Template punya opsi
 * terakhir "+ Profil baru…" (bukan checkbox): bila dipilih, input nama profil
 * muncul inline dan setelah import profil baru dibuat + snapshot arsip
 * memakainya.
 */
(function () {
  'use strict';
  window.Views = window.Views || {};
  window.Views['import'] = { render: function(main){
    main.innerHTML = Z.section('imp','Import BEFORE','file-upload',
      '<div class="dropzone" id="drop" tabindex="0" role="button" aria-label="Pilih atau lepas file Excel">'+
        '<div class="dz-ico">'+icon('upload')+'</div>'+
        '<div class="dz-main">Tarik & lepas file ke sini</div>'+
        '<div class="dz-hint">atau pilih file dari komputer · .csv / .xls / .xlsx · maks 25 MB</div>'+
        '<div class="dz-actions"><label class="btn primary" for="imp-file" id="imp-pick">'+icon('folder')+' Pilih file</label></div>'+
        '<input type="file" id="imp-file" class="sr" accept=".csv,.xls,.xlsx">'+
        '<div id="imp-status" class="sr" aria-live="polite"></div>'+
      '</div>'+
      '<div id="imp-card"></div>'+
      '<div class="grid c3" style="margin-top:12px">'+
        '<label class="fld">Periode mulai<span class="dpick" id="imp-ps"></span></label>'+
        '<label class="fld">Periode akhir<span class="dpick" id="imp-pe"></span></label>'+
        '<label class="fld">Hari periode<input class="input" id="imp-days" type="number" readonly aria-readonly="true"></label>'+
        '<label class="fld">Nama (opsional)<input class="input" id="imp-name" placeholder="otomatis dari file"></label>'+
      '</div>'+
      Z.section('imp-cellparams-sec','Parameter per cell','stack-2',
        '<p class="muted">Satu tabel per cell: Total baris per ukuran + dus/pallet + '+
          'pallet/baris dalam satu tempat. Σ baris per cell dipakai sebagai '+
          '<b>Total Baris</b> kapasitas. Template mengisi editor; ubah bebas '+
          'sebelum import.</p>'+
        '<div class="row" style="margin-bottom:8px">'+
          '<label class="fld" style="min-width:200px">Template<select class="select" id="imp-prof"></select></label>'+
          '<input class="input" id="imp-prof-new-name" placeholder="nama profil baru" style="max-width:220px;display:none" aria-label="Nama profil baru">'+
          '<button class="btn sm" id="imp-prof-reload">'+icon('refresh')+' Muat</button>'+
          '<span class="muted" id="imp-prof-note"></span>'+
        '</div>'+
        '<div class="row" style="margin-bottom:8px">'+
          '<button class="btn sm primary" id="imp-apply-one" title="Terapkan parameter template ke cell terpilih">'+icon('download')+' Terapkan template ke cell</button>'+
          '<button class="btn sm" id="imp-apply-all" title="Terapkan parameter template ke semua cell">'+icon('download')+' Ke semua cell</button>'+
          '<button class="btn sm ghost" id="imp-clear-cell" title="Hapus parameter cell terpilih">'+icon('eraser')+' Hapus parameter cell</button>'+
        '</div>'+
        '<div id="imp-cellparams"></div>', false) +
      '<div class="row" style="margin-top:12px">'+
        '<button class="btn primary" id="imp-go">'+icon('file-upload')+' Import</button>'+
        '<span class="muted" id="imp-note">Nama file bebas. Struktur 32 kolom (lihat tabel di bawah). Pilih "+ Profil baru…" di Template untuk menyimpan parameter sebagai profil baru.</span>'+
      '</div>'+
      Z.section('imp-layout','Struktur file yang valid (32 kolom)','list',
        '<div class="row" style="margin-bottom:8px">'+
          '<span class="muted">Urutan kolom harus sama. Header tidak peka huruf besar/kecil.</span>'+
          '<span class="right"></span>'+
          '<button class="btn sm" id="imp-copy-cols">'+icon('copy')+' Salin header</button>'+
        '</div>'+
        '<div class="tblwrap" style="max-height:320px"><table class="dt compact sticky-first" id="imp-cols">'+
          '<thead><tr><th class="num" style="width:44px">#</th><th>Nama kolom</th></tr></thead>'+
          '<tbody><tr><td colspan="2" class="tbl-empty">memuat…</td></tr></tbody></table></div>'+
        '<p class="muted" id="imp-cols-note" style="margin-top:8px"></p>', true) +
      '');
    Z.wireSections(main);

    var drop = U.$('#drop'), fileEl = U.$('#imp-file'), card = U.$('#imp-card');
    var dragDepth = 0;
    var state = { file:null, profiles:[], sizes:[], inspect:null, detected:null, ed:null, cellLock:{} };

    function setStatus(msg){ var el=U.$('#imp-status'); if(el) el.textContent = msg; }

    function errorDrop(msg){
      drop.classList.remove('drag');
      drop.classList.add('err');
      U.toast(msg,'err');
      setStatus(msg);
    }

    function acceptFile(f){
      if (!f) return;
      var name = f.name.toLowerCase();
      if (!/\.(csv|xls|xlsx)$/.test(name)){
        errorDrop('Format harus .csv, .xls, atau .xlsx');
        return;
      }
      if (f.size > 25*1024*1024){
        errorDrop('Ukuran file melebihi 25 MB');
        return;
      }
      drop.classList.remove('err');
      state.file = f;
      state.inspect = null; state.detected = null;
      renderCard();
      setStatus('File dipilih: '+f.name);
      inspectFile(f);
    }

    // Baca file di server (tanpa menulis DB) lalu susun editor dari ukuran
    // yang benar-benar ada di file — bukan daftar hardcode.
    function inspectFile(f){
      var fd = new FormData();
      fd.append('file', f);
      var note = U.$('#imp-prof-note');
      if (note) note.textContent = 'Membaca file…';
      API.req('POST','/inspect', fd).then(function(res){
        if (state.file !== f) return; // file sudah diganti
        state.inspect = res;
        state.detected = (res.sizes||[]).map(function(s){ return s.size; });
        paintEditor(res);
        setStatus(res.row_count+' baris · '+(res.sizes||[]).length+' ukuran terdeteksi');
      }).catch(function(e){
        if (state.file !== f) return;
        state.detected = null;
        if (note) note.textContent = 'Gagal membaca file — periksa struktur 32 kolom.';
        U.toast('Gagal membaca file: '+e.message,'err');
      });
    }

    // Editor diisi dari template terpilih (CellSizeRows + CellProfiles),
    // cell hasil deteksi file masuk matriks dengan baris 0.
    function paintEditor(res){
      var prof = currentProfileParams();
      state.sizes = ((res && res.sizes) || state.detected || []).map(function(s){
        return (s && s.size) || s;
      });
      var unknown = ((res && res.sizes)||[]).filter(function(s){ return !s.standard; });
      var note = U.$('#imp-prof-note');
      if (note) note.textContent = ((res && res.row_count)||0)+' baris · '+state.sizes.length+' ukuran dari file'+
        (unknown.length ? ' · '+unknown.length+' non-standar' : '');
      U.$('#imp-days').value = U.periodDays(psPicker.value(), pePicker.value()) || '';
      var host = U.$('#imp-cellparams'); if (!host) return;
      var cellList = ((res && res.cells) || (state.inspect && state.inspect.cells) || []);
      var names = cellList.map(function(c){ return (c && c.name) || c; });
      var seed = cloneJSON(prof.CellSizeRows || {});
      names.forEach(function(n){
        if (!n || seed[n]) return;
        var row = {};
        state.sizes.forEach(function(sz){ row[sz] = 0; });
        seed[n] = row;
      });
      state.cellLock = state.cellLock || {};
      state.ed = U.cellParamsEditor(host, {
        value: seed,
        totals: cloneJSON(prof.CellTotalRows || {}),
        cellProfiles: cloneJSON(prof.CellProfiles || {}),
        sizes: state.sizes,
        cells: names,
        locked: state.cellLock,
        onChange: function(value, totals, profs, locked){
          state.cellLock = locked;
        }
      });
      wireApply();
    }

    function currentProfileParams(){
      var sel = U.$('#imp-prof');
      var id = sel ? Number(sel.value) : 0;
      var prof = state.profiles.filter(function(p){ return p.id===id; })[0];
      return (prof && prof.params) || { DusPerPallet:{}, PalletsPerRow:{}, RowAllocPct:{}, CellRows:{}, CellSizeRows:{}, CellTotalRows:{}, CellProfiles:{}, Days:0 };
    }

    function cloneJSON(v){ return JSON.parse(JSON.stringify(v || {})); }

    // Parameter template untuk satu cell: dari profil.CellProfiles[cell] —
    // nilai global profil sudah tidak ada sejak v0.16.5.
    function paramsFromProfile(cell){
      var prof = currentProfileParams();
      var cp = (prof.CellProfiles || {})[cell] || {};
      var dus = cloneJSON(cp.DusPerPallet || {});
      var ppr = cloneJSON(cp.PalletsPerRow || {});
      if (!Object.keys(dus).length && !Object.keys(ppr).length) return null;
      return { DusPerPallet: dus, PalletsPerRow: ppr };
    }
    function profileHasParams(){
      var prof = currentProfileParams();
      var cps = prof.CellProfiles || {};
      return Object.keys(cps).some(function(c){
        var cp = cps[c] || {};
        return Object.keys(cp.DusPerPallet||{}).length || Object.keys(cp.PalletsPerRow||{}).length;
      });
    }

    function applyFromProfile(cell){
      if (!cell){ U.toast('Tambah cell dulu','warn'); return; }
      var v = paramsFromProfile(cell);
      if (v){
        state.ed.applyParams(cell, v);
        U.toast('Template diterapkan ke cell '+cell,'ok');
      } else {
        // JANGAN memblokir: biarkan tabel kosong agar operator bisa mengisi.
        U.toast(profileHasParams()
          ? ('Template belum punya parameter untuk cell '+cell+' — isi langsung di tabel')
          : 'Template belum punya parameter — isi langsung di tabel', 'info');
      }
    }

    function wireApply(){
      if (!state.ed) return;
      var one = U.$('#imp-apply-one');
      if (one) one.onclick = function(){ applyFromProfile(state.ed.sel()); };
      var all = U.$('#imp-apply-all');
      if (all) all.onclick = function(){
        var names = (state.inspect && state.inspect.cells) || [];
        if (!names.length){ U.toast('Pilih file dulu','warn'); return; }
        var n = 0;
        names.forEach(function(c){
          var name = (c && c.name) || c;
          var v = paramsFromProfile(name);
          if (v){ state.ed.applyParams(name, v); n++; }
        });
        U.toast(n
          ? ('Template diterapkan ke '+n+' cell')
          : 'Template belum punya parameter untuk cell mana pun — isi langsung di tabel',
          n ? 'ok' : 'info');
      };
      var clr = U.$('#imp-clear-cell');
      if (clr) clr.onclick = function(){ state.ed.clearParams(state.ed.sel()); };
    }

    function renderCard(){
      if (!state.file){ card.innerHTML=''; return; }
      var ext = /\.xlsx$/i.test(state.file.name) ? 'xlsx' : (/\.csv$/i.test(state.file.name) ? 'csv' : 'xls');
      card.innerHTML = '<div class="filecard">'+
        icon('file-spreadsheet','fc-ico')+
        '<div><div class="fc-name">'+U.esc(state.file.name)+'</div>'+
        '<div class="fc-meta">'+ext.toUpperCase()+' · '+U.fmtSize(state.file.size)+'</div></div>'+
        '<button class="btn sm ghost fc-x" id="imp-clear" aria-label="Hapus file">'+icon('x')+' Hapus</button>'+
      '</div>';
      U.$('#imp-clear').onclick = function(e){
        e.stopPropagation();
        state.file = null; fileEl.value=''; renderCard(); setStatus('File dihapus');
        state.inspect = null; state.detected = null;
        resetParams();
      };
    }

    drop.addEventListener('click', function(e){
      if (e.target.closest('label,button')) return;
      fileEl.click();
    });
    drop.addEventListener('keydown', function(e){
      if (e.key==='Enter' || e.key===' '){ e.preventDefault(); fileEl.click(); }
    });
    drop.addEventListener('dragover', function(e){
      e.preventDefault();
      drop.classList.add('drag'); drop.classList.remove('err');
    });
    drop.addEventListener('dragenter', function(e){ e.preventDefault(); dragDepth++; drop.classList.add('drag'); });
    drop.addEventListener('dragleave', function(e){
      e.preventDefault(); dragDepth--; if (dragDepth<=0){ dragDepth=0; drop.classList.remove('drag'); }
    });
    drop.addEventListener('drop', function(e){
      e.preventDefault(); dragDepth=0; drop.classList.remove('drag');
      var f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (f) acceptFile(f);
    });
    fileEl.addEventListener('change', function(){ if (fileEl.files[0]) acceptFile(fileEl.files[0]); });

    // periode berformat Indonesia (ddd/dd/mmm/yyyy)
    var psPicker = U.datePicker(U.$('#imp-ps'), { onChange: validatePeriod });
    var pePicker = U.datePicker(U.$('#imp-pe'), { onChange: validatePeriod });
    function periodValues(){ return { ps: psPicker.value(), pe: pePicker.value() }; }
    function validatePeriod(){
      var v = periodValues();
      var days = 0;
      var note = U.$('#imp-note');
      if (v.ps && v.pe){
        var from = U.parseDate(v.ps), to = U.parseDate(v.pe);
        if (!from || !to || to < from){
          U.$('#imp-days').value = '';
          if (note){ note.textContent = 'Periode akhir lebih awal dari periode mulai atau tanggal tidak valid.'; note.style.color = 'var(--danger)'; }
          return false;
        }
        days = U.periodDays(v.ps, v.pe);
      }
      U.$('#imp-days').value = days || '';
      if (!note) return true;
      note.textContent = 'Nama file bebas. Struktur 32 kolom (lihat tabel di bawah). Pilih "+ Profil baru…" di Template untuk menyimpan parameter sebagai profil baru.';
      note.style.color = '';
      return true;
    }

    // parameter & profil
    function readParams(){
      var prof = currentProfileParams();
      var ed = state.ed;
      var out = { DusPerPallet:{}, PalletsPerRow:{},
        RowAllocPct:cloneJSON(prof.RowAllocPct||{}),
        CellRows:cloneJSON(prof.CellRows||{}),
        GridTotalRows:prof.GridTotalRows||0,
        CellSizeRows: ed ? ed.value() : {},
        CellTotalRows: ed ? ed.totals() : {},
        Days:Number(U.$('#imp-days').value)||0 };
      if (ed && ed.rngFields) out.RNGFields = ed.rngFields();
      out.CellProfiles = ed ? cloneJSON(ed.cellProfiles()) : {};
      return out;
    }
    function loadProfiles(selectID){
      return API.get('/param-profiles').then(function(res){
        state.profiles = res.profiles||[];
        var sel = U.$('#imp-prof');
        sel.innerHTML = '<option value="">(tanpa profil)</option>' + state.profiles.map(function(p){
          return '<option value="'+p.id+'"'+(p.is_default?' data-def="1"':'')+'>'+U.esc(p.name)+(p.is_default?' (default)':'')+'</option>';
        }).join('') + '<option value="new">+ Profil baru…</option>';
        sel.value = (selectID && selectID !== 'new') ? String(selectID) : (selectID === 'new' ? 'new' : '');
        syncNewProfileUI();
        applyProfile();
      });
    }
    // Opsi "+ Profil baru…" terpilih → tampilkan input nama profil (inline);
    // editor TIDAK di-reset — parameter di editor jadi isi profil baru.
    function syncNewProfileUI(){
      var sel = U.$('#imp-prof');
      var nn = U.$('#imp-prof-new-name');
      var isNew = !!sel && sel.value === 'new';
      if (nn) nn.style.display = isNew ? '' : 'none';
      if (isNew){
        var note = U.$('#imp-prof-note');
        if (note) note.textContent = 'Profil baru dibuat dari isi editor saat Import — tulis namanya.';
      }
    }
    function applyProfile(){
      if (state.inspect){ paintEditor(state.inspect); }
      else { resetParams(); var note = U.$('#imp-prof-note'); if (note) note.textContent = state.profiles.length ? 'Pilih file dulu — daftar ukuran muncul otomatis.' : 'Ukuran mengikuti isi file.'; }
    }
    U.$('#imp-prof').addEventListener('change', function(){
      syncNewProfileUI();
      // "+ Profil baru…": jangan repaint — parameter di editor jadi isi profil baru.
      if (U.$('#imp-prof').value !== 'new') applyProfile();
    });
    U.$('#imp-prof-reload').addEventListener('click', function(){ loadProfiles(); });

    U.$('#imp-go').onclick = function(){
      var f = state.file || fileEl.files[0];
      if (!f){ U.toast('Pilih file dulu','warn'); return; }
      var ps = psPicker.value(), pe = pePicker.value();
      if (!ps || !pe){ U.toast('Periode wajib diisi','warn'); return; }
      if (!validatePeriod()){ U.toast('Periode tidak valid','err'); return; }

      var fd = new FormData();
      fd.append('file', f);
      fd.append('period_start', ps);
      fd.append('period_end', pe);
      var nm = U.$('#imp-name').value.trim(); if (nm) fd.append('name', nm);
      fd.append('params', JSON.stringify(readParams()));

      var profSel = U.$('#imp-prof');
      var isNew = profSel.value === 'new';
      var profName = isNew ? (U.$('#imp-prof-new-name').value || '').trim() : '';
      if (isNew && !profName){ U.toast('Isi nama profil baru dulu','warn'); return; }

      var btn = U.$('#imp-go'); btn.disabled = true;
      var note = U.$('#imp-note'); note.textContent = 'Mengimpor…'; note.style.color='';
      var newId = null;
      var pre = isNew
        ? API.post('/param-profiles', { name: profName, params: readParams() }).then(function(res){
            U.toast('Profil baru '+profName+' disimpan','ok');
            newId = res.id;
          })
        : Promise.resolve(null);
      pre.then(function(){
        if (newId){
          fd.append('profile_id', String(newId));
        } else {
          var profID = profSel.value;
          if (profID && profID !== 'new') fd.append('profile_id', profID);
        }
        return API.req('POST','/import', fd);
      }).then(function(res){
        U.toast('Import ok'+(res.id?(' · id '+res.id):''),'ok');
        note.textContent = 'Berhasil. Baris: '+(res.row_count||res.rows||res.rows_imported||'?');
        if (newId){ loadProfiles(newId); } // daftar profil segar, profil baru terpilih
        if (res.id){ App.setActive([Number(res.id)], true); App.emit({ current:App.current }); }
        return Z.ensureArchives(true);
      }).then(function(){
        window.dispatchEvent(new CustomEvent('zigma:archive'));
        Router.go('data');
      }).catch(function(e){
        U.toast('Import gagal: '+e.message,'err');
        note.textContent = 'Gagal: '+e.message; note.style.color='var(--danger)';
      }).then(function(){ btn.disabled=false; });
    };

    resetParams();
    loadProfiles().catch(function(){});
    loadLayout().catch(function(){});

    // Tanpa file: editor kosong (bukan daftar ukuran hardcode).
    function resetParams(){
      state.sizes = [];
      state.detected = null;
      var note = U.$('#imp-prof-note');
      if (note) note.textContent = 'Ukuran mengikuti isi file.';
      var host = U.$('#imp-cellparams'); if (!host) return;
      state.ed = U.cellParamsEditor(host, {
        value:{}, totals:{}, cellProfiles:{}, sizes:[], cells:[], locked: state.cellLock || {},
        onChange: function(value, totals, profs, locked){ state.cellLock = locked; }
      });
      wireApply();
    }

    function loadLayout(){
      return API.get('/layout').then(function(res){
        var cols = res.columns||[];
        U.$('#imp-cols tbody').innerHTML = cols.map(function(c,i){
          return '<tr><td class="num">'+(i+1)+'</td><td class="mono">'+U.esc(c)+'</td></tr>';
        }).join('');
        U.$('#imp-cols-note').textContent = cols.length+' kolom · layout '+res.version+(res.note?(' · '+res.note):'');
        var btn = U.$('#imp-copy-cols');
        if (btn) btn.onclick = function(){
          U.copy(cols.join('\t'));
        };
      });
    }
  }};
})();
