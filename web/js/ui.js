/* ZIGMA ui.js — helper kecil. */
(function () {
  'use strict';
  var U = {};
  U.$  = function(s, r){ return (r||document).querySelector(s); };
  U.$$ = function(s, r){ return Array.prototype.slice.call((r||document).querySelectorAll(s)); };
  U.el = function(tag, cls, txt){ var e=document.createElement(tag); if(cls) e.className=cls; if(txt!=null) e.textContent=txt; return e; };
  U.esc = function(s){ return String(s==null?'':s).replace(/[&<>"']/g, function(c){ return ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[c]; }); };
  U.n0 = function(n){ return Number(n||0).toLocaleString('id-ID'); };
  U.nf = function(n,d){ return Number(n||0).toLocaleString('id-ID',{minimumFractionDigits:d,maximumFractionDigits:d}); };
  U.pct = function(n){ return U.nf(n,2)+'%'; };

  // ── format tanggal Indonesia: ddd/dd/mmm/yyyy ──
  var HARI = ['Min','Sen','Sel','Rab','Kam','Jum','Sab'];
  var BULAN = ['Jan','Feb','Mar','Apr','Mei','Jun','Jul','Agu','Sep','Okt','Nov','Des'];
  U.parseDate = function(iso){
    if (!iso) return null;
    var m = /^(\d{4})-(\d{2})-(\d{2})/.exec(String(iso));
    if (!m) return null;
    var d = new Date(Number(m[1]), Number(m[2])-1, Number(m[3]));
    return isNaN(d.getTime()) ? null : d;
  };
  U.fmtDate = function(iso){
    var d = U.parseDate(iso);
    if (!d) return String(iso||'');
    var dd = String(d.getDate()); if (dd.length<2) dd='0'+dd;
    return HARI[d.getDay()]+'/'+dd+'/'+BULAN[d.getMonth()]+'/'+d.getFullYear();
  };
  U.fmtRange = function(a,b){
    if (!a && !b) return '';
    if (!b) return U.fmtDate(a);
    if (!a) return U.fmtDate(b);
    return U.fmtDate(a)+' – '+U.fmtDate(b);
  };
  // ── periode: jumlah hari inklusif dari rentang ISO (YYYY-MM-DD) ──
  // Hari periode adalah turunan rentang, bukan input. 1–17 Okt = 17 hari.
  U.periodDays = function(start, end){
    var a = U.parseDate(start), b = U.parseDate(end);
    if (!a || !b || b < a) return 0;
    var ms = Date.UTC(b.getFullYear(), b.getMonth(), b.getDate()) -
             Date.UTC(a.getFullYear(), a.getMonth(), a.getDate());
    return Math.floor(ms / 86400000) + 1;
  };

  U.fmtSize = function(bytes){
    var n = Number(bytes||0);
    if (n < 1024) return n+' B';
    if (n < 1024*1024) return (n/1024).toFixed(1).replace('.',',')+' KB';
    return (n/1024/1024).toFixed(2).replace('.',',')+' MB';
  };


  // ── date picker berformat Indonesia (ddd/dd/mmm/yyyy) ──
  U.datePicker = function(host, opts){
    opts = opts || {};
    var iso = opts.value || '';
    var onChange = opts.onChange || function(){};
    host.classList.add('dpick');
    host.innerHTML =
      '<button type="button" class="dp-btn" aria-haspopup="dialog" aria-expanded="false">'+
        '<span class="dp-ico">'+icon('calendar')+'</span>'+
        '<span class="dp-text">'+(iso?U.fmtDate(iso):'Pilih tanggal')+'</span>'+
      '</button>'+
      '<input type="date" class="sr dp-native" value="'+U.esc(iso)+'" tabindex="-1" aria-hidden="true">';

    var btn = host.querySelector('.dp-btn');
    var txt = host.querySelector('.dp-text');
    var native = host.querySelector('.dp-native');
    var pop = null;
    var view = iso ? U.parseDate(iso) : new Date();
    if (!view) view = new Date();
    var viewY = view.getFullYear(), viewM = view.getMonth();

    function close(){
      if (pop && pop.parentNode) pop.parentNode.removeChild(pop);
      pop = null;
      btn.setAttribute('aria-expanded','false');
      document.removeEventListener('mousedown', outside, true);
      document.removeEventListener('keydown', onKey, true);
    }

    function outside(e){
      if (pop && !pop.contains(e.target) && !host.contains(e.target)) close();
    }

    function onKey(e){
      if (e.key === 'Escape'){ e.preventDefault(); close(); btn.focus(); }
    }

    function setValue(next, silent){
      iso = next || '';
      txt.textContent = iso ? U.fmtDate(iso) : 'Pilih tanggal';
      native.value = iso;
      host.setAttribute('data-iso', iso);
      if (!silent) onChange(iso);
    }

    function paint(){
      var first = new Date(viewY, viewM, 1);
      var startDow = first.getDay();
      var daysInMonth = new Date(viewY, viewM + 1, 0).getDate();
      var today = new Date();
      var sel = U.parseDate(iso);

      var cells = [];
      for (var i = 0; i < startDow; i++) cells.push('<span class="dp-d dp-blank"></span>');
      for (var d = 1; d <= daysInMonth; d++){
        var cur = new Date(viewY, viewM, d);
        var curIso = cur.getFullYear()+'-'+pad2(cur.getMonth()+1)+'-'+pad2(d);
        var cls = 'dp-d';
        if (sel && cur.toDateString() === sel.toDateString()) cls += ' on';
        if (cur.toDateString() === today.toDateString()) cls += ' today';
        if (cur.getDay() === 0) cls += ' sun';
        cells.push('<button type="button" class="'+cls+'" data-d="'+curIso+'">'+d+'</button>');
      }

      pop.innerHTML =
        '<div class="dp-head">'+
          '<button type="button" class="btn icon ghost dp-prev" aria-label="Bulan sebelumnya">'+icon('chevron-left')+'</button>'+
          '<b>'+BULAN[viewM]+' '+viewY+'</b>'+
          '<button type="button" class="btn icon ghost dp-next" aria-label="Bulan berikutnya">'+icon('chevron-right')+'</button>'+
        '</div>'+
        '<div class="dp-dow">'+['Min','Sen','Sel','Rab','Kam','Jum','Sab'].map(function(x){return '<span>'+x+'</span>';}).join('')+'</div>'+
        '<div class="dp-grid">'+cells.join('')+'</div>'+
        '<div class="dp-foot">'+
          '<button type="button" class="btn sm ghost dp-today">Hari ini</button>'+
          '<button type="button" class="btn sm ghost dp-clear">Kosongkan</button>'+
        '</div>';

      pop.querySelector('.dp-prev').onclick = function(){ if(--viewM < 0){ viewM = 11; viewY--; } paint(); };
      pop.querySelector('.dp-next').onclick = function(){ if(++viewM > 11){ viewM = 0; viewY++; } paint(); };
      pop.querySelector('.dp-today').onclick = function(){
        var t = new Date();
        setValue(t.getFullYear()+'-'+pad2(t.getMonth()+1)+'-'+pad2(t.getDate()));
        close();
      };
      pop.querySelector('.dp-clear').onclick = function(){ setValue(''); close(); };
      U.$$('[data-d]', pop).forEach(function(b){
        b.onclick = function(){ setValue(b.getAttribute('data-d')); close(); btn.focus(); };
      });
    }

    btn.onclick = function(){
      if (pop){ close(); return; }
      pop = document.createElement('div');
      pop.className = 'dp-pop';
      document.body.appendChild(pop);
      var r = btn.getBoundingClientRect();
      var w = 268, h = 320;
      var x = r.left, y = r.bottom + 6;
      if (x + w > window.innerWidth - 8) x = Math.max(8, window.innerWidth - w - 8);
      if (y + h > window.innerHeight - 8) y = Math.max(8, r.top - h - 6);
      pop.style.left = x+'px'; pop.style.top = y+'px';
      btn.setAttribute('aria-expanded','true');
      paint();
      document.addEventListener('mousedown', outside, true);
      document.addEventListener('keydown', onKey, true);
    };

    native.addEventListener('change', function(){ setValue(native.value); });

    host._setDate = function(v){ setValue(v||'', true); };
    host._date = function(){ return iso; };
    setValue(iso, true);
    return { value: function(){ return iso; }, set: function(v){ setValue(v, true); } };
  };

  function pad2(n){ return (n<10?'0':'')+n; }


  U.debounce = function(fn,ms){ var h; return function(){ var a=arguments,c=this; clearTimeout(h); h=setTimeout(function(){ fn.apply(c,a); }, ms); }; };
  U.toast = function(msg, kind){
    var t = U.$('#toast'); if(!t){ return; }
    t.className = 'toast' + (kind ? (' '+kind) : '');
    var ic = kind==='ok' ? 'circle-check' : (kind==='err' ? 'alert-circle' : (kind==='warn' ? 'alert-triangle' : 'info-circle'));
    t.innerHTML = (window.icon? icon(ic):'') + '<span>'+U.esc(msg)+'</span>';
    t.style.display='flex'; clearTimeout(t._h);
    t._h = setTimeout(function(){ t.style.display='none'; }, 3800);
  };
  U.modal = function(title, bodyHTML, onOpen, opts){
    var bg = U.$('#modal-bg'), m = U.$('#modal'); if(!bg||!m) return;
    opts = opts || {};
    var dismissible = opts.dismissible !== false;
    var prev = document.activeElement;
    m.style.width = opts.width || '';
    m.innerHTML = '<div class="card-h"><h3>'+U.esc(title)+'</h3>'+
      (dismissible?'<div class="right"><button class="btn icon ghost" data-close aria-label="Tutup">'+icon('x')+'</button></div>':'')+
      '</div><div class="card-b">'+bodyHTML+'</div>';
    bg.classList.add('on'); document.body.style.overflow='hidden';
    function focusables(){ return U.$$('button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])', m).filter(function(e){return e.offsetParent!==null;}); }
    function onKey(e){
      if (e.key==='Escape'){ if(!dismissible){ e.preventDefault(); return; } close(); return; }
      if (e.key==='Tab'){ var f=focusables(); if(!f.length) return; var first=f[0], last=f[f.length-1];
        if (e.shiftKey && document.activeElement===first){ e.preventDefault(); last.focus(); }
        else if (!e.shiftKey && document.activeElement===last){ e.preventDefault(); first.focus(); } }
    }
    function close(){ bg.classList.remove('on'); document.body.style.overflow=''; document.removeEventListener('keydown', onKey, true); if(prev&&prev.focus) try{prev.focus();}catch(e){} }
    U.$$('[data-close]', m).forEach(function(b){ b.onclick = close; });
    bg.onclick = function(e){ if(dismissible && e.target===bg) close(); };
    document.addEventListener('keydown', onKey, true);
    var f = focusables(); if (f[0]) f[0].focus();
    if(onOpen) onOpen(m, close);
  };
  U.closeModal = function(){ var bg=U.$('#modal-bg'); if(bg){ bg.classList.remove('on'); document.body.style.overflow=''; } };
  U.copy = function(text){
    if (navigator.clipboard) return navigator.clipboard.writeText(text).then(function(){ U.toast('Disalin'); }, function(){ U.toast('Gagal menyalin'); });
    try { var ta=U.el('textarea'); ta.value=text; document.body.appendChild(ta); ta.select(); document.execCommand('copy'); ta.remove(); U.toast('Disalin'); } catch(e){ U.toast('Gagal menyalin'); }
  };
  U.download = function(name, blob){
    var a = U.el('a'); a.href = (blob instanceof Blob) ? URL.createObjectURL(blob) : blob;
    a.download = name; document.body.appendChild(a); a.click();
    setTimeout(function(){ if (blob instanceof Blob) URL.revokeObjectURL(a.href); a.remove(); }, 400);
  };
  U.csv = function(rows){
    return rows.map(function(r){ return r.map(function(v){ var s=String(v==null?'':v); return /[",\n]/.test(s) ? '"'+s.replace(/"/g,'""')+'"' : s; }).join(','); }).join('\n');
  };
  U.badge = function(kind, text){ return '<span class="badge '+(kind||'')+'">'+U.esc(text)+'</span>'; };

  // ── dropdown checkbox multi-pilih (bukan pill) ──
  // host: elemen kontainer. opts: {label, items:[{value,label,checked}], onChange(values), width}
  U.checkDropdown = function(host, opts){
    opts = opts || {};
    var items = opts.items || [];
    host.classList.add('ckd');
    function checkedCount(){ return items.filter(function(i){ return i.checked; }).length; }
    function renderBtn(){
      var n = checkedCount();
      var txt = n === 0 ? (opts.allLabel || 'Semua') : (n === items.length ? (opts.allLabel || 'Semua') : n+' dipilih');
      if (opts.btnText) txt = typeof opts.btnText === 'function' ? opts.btnText(n, items.length) : opts.btnText;
      // iconOnly: tombol ikon saja (tanpa teks); keterangan penuh di tooltip.
      if (opts.iconOnly){
        host.innerHTML =
          '<button type="button" class="ckd-btn ckd-icon" title="'+U.esc((opts.label||'')+': '+txt)+'" '+
            'aria-haspopup="listbox" aria-label="'+U.esc((opts.label||'')+': '+txt)+'" aria-expanded="false">'+
            '<span class="ico">'+icon(opts.icon || 'list')+'</span>'+
            '<span class="ico ckd-caret">'+icon('chevron-down')+'</span>'+
          '</button>';
      } else {
        host.innerHTML =
          '<button type="button" class="ckd-btn" aria-haspopup="listbox" aria-expanded="false">'+
            '<span class="ico">'+icon(opts.icon || 'list')+'</span>'+
            '<span class="ckd-txt">'+U.esc(opts.label || '')+': '+U.esc(txt)+'</span>'+
            '<span class="ico ckd-caret">'+icon('chevron-down')+'</span>'+
          '</button>';
      }
      host.querySelector('.ckd-btn').onclick = open;
    }
    var pop = null;
    function close(){
      if (pop && pop.parentNode) pop.parentNode.removeChild(pop);
      pop = null;
      var b = host.querySelector('.ckd-btn'); if (b) b.setAttribute('aria-expanded','false');
      document.removeEventListener('mousedown', outside, true);
      document.removeEventListener('keydown', onKey, true);
    }
    function outside(e){ if (pop && !pop.contains(e.target) && !host.contains(e.target)) close(); }
    function onKey(e){ if (e.key === 'Escape'){ e.preventDefault(); close(); } }
    function values(){ return items.filter(function(i){ return i.checked; }).map(function(i){ return i.value; }); }
    function open(){
      if (pop){ close(); return; }
      pop = document.createElement('div');
      pop.className = 'ckd-pop';
      pop.innerHTML =
        '<div class="ckd-head"><b>'+U.esc(opts.label || '')+'</b>'+
          '<button type="button" class="btn sm ghost ckd-all">Semua</button>'+
          '<button type="button" class="btn sm ghost ckd-none">Kosongkan</button></div>'+
        '<div class="ckd-list">'+ (items.length ? items.map(function(it,ix){
          return '<label class="ckd-opt"><input type="checkbox" data-ix="'+ix+'"'+(it.checked?' checked':'')+'>'+
            '<span>'+U.esc(it.label)+'</span></label>';
        }).join('') : '<div class="muted" style="padding:8px">tak ada pilihan</div>') +'</div>';
      document.body.appendChild(pop);
      var r = host.getBoundingClientRect();
      var w = opts.width || 280, h = Math.min(pop.offsetHeight || 320, 360);
      var x = Math.min(r.left, window.innerWidth - w - 8);
      var y = r.bottom + 6;
      if (y + h > window.innerHeight - 8) y = Math.max(8, r.top - h - 6);
      pop.style.left = Math.max(8, x)+'px'; pop.style.top = y+'px'; pop.style.width = w+'px';
      host.querySelector('.ckd-btn').setAttribute('aria-expanded','true');
      U.$$('[data-ix]', pop).forEach(function(cb){
        cb.onchange = function(){ items[Number(cb.getAttribute('data-ix'))].checked = cb.checked; renderBtn(); (opts.onChange||function(){})(values()); };
      });
      pop.querySelector('.ckd-all').onclick = function(){ items.forEach(function(i){ i.checked = true; }); close(); renderBtn(); (opts.onChange||function(){})(values()); };
      pop.querySelector('.ckd-none').onclick = function(){ items.forEach(function(i){ i.checked = false; }); close(); renderBtn(); (opts.onChange||function(){})(values()); };
      document.addEventListener('mousedown', outside, true);
      document.addEventListener('keydown', onKey, true);
    }
    renderBtn();
    return { values: values, refresh: renderBtn };
  };

  // ── preferensi per arsip (localStorage) ──
  // U.prefs(scope) -> { get(k,def), set(k,v), all() } dengan key "zigma-pref:<scope>".
  U.prefs = function(scope){
    var key = 'zigma-pref:' + scope;
    var data = {};
    try { data = JSON.parse(localStorage.getItem(key) || '{}') || {}; } catch(e){ data = {}; }
    function save(){ try { localStorage.setItem(key, JSON.stringify(data)); } catch(e){} }
    return {
      get: function(k, def){ return k in data ? data[k] : def; },
      set: function(k, v){ data[k] = v; save(); return v; },
      all: function(){ return data; }
    };
  };

  // ── preferensi per arsip di DB (via /archives/{id}/prefs) ──
  // Nilai disimpan JSON-string di server. Tulis di-debounce.
  U.prefsFor = function(archiveID, scope){
    var cacheKey = 'zigma-pref:' + (scope || archiveID);
    var mem = null, ready = null, timer = null;
    function flush(){
      if (!mem) return;
      var payload = {};
      Object.keys(mem).forEach(function(k){ payload[k] = JSON.stringify(mem[k]); });
      API.put('/archives/'+archiveID+'/prefs', { prefs: payload }).catch(function(){});
    }
    function schedule(){ clearTimeout(timer); timer = setTimeout(flush, 400); }
    function load(){
      if (ready) return ready;
      ready = API.get('/archives/'+archiveID+'/prefs').then(function(res){
        var raw = res.prefs || {};
        var out = {};
        Object.keys(raw).forEach(function(k){ try { out[k] = JSON.parse(raw[k]); } catch(e){ out[k] = raw[k]; } });
        // migrasi sekali dari localStorage lama
        var legacy = {};
        try { legacy = JSON.parse(localStorage.getItem(cacheKey) || '{}') || {}; } catch(e){}
        var migrated = false;
        Object.keys(legacy).forEach(function(k){ if (!(k in out)){ out[k] = legacy[k]; migrated = true; } });
        mem = out;
        if (migrated) schedule();
        return mem;
      }).catch(function(){ mem = {}; return mem; });
      return ready;
    }
    return {
      ready: load,
      get: function(k, def){ return (mem && k in mem) ? mem[k] : def; },
      set: function(k, v){ if (!mem) mem = {}; mem[k] = v; schedule(); return v; },
      all: function(){ return mem || {}; }
    };
  };

  // ── editor parameter terpadu per cell ──
  // Satu section, satu profil: tabel per cell memuat Total baris per ukuran
  // (CellSizeRows), dus/pallet & pallet/baris (CellProfiles), plus batas
  // Total baris cell (CellTotalRows, otomatis >= Σ baris ukuran).
  // opts:
  //   value        {cell:{size:rows}} — CellSizeRows
  //   totals       {cell:n}           — CellTotalRows (batas, >= Σ)
  //   cellProfiles {cell:{DusPerPallet{sz},PalletsPerRow{sz}}}
  //   sizes        [nama ukuran]
  //   cells        [nama cell hasil deteksi] (datalist tambah cell)
  //   locked       {cell:true}
  //   sel          cell aktif awal
  //   onChange(value, totals, cellProfiles, locked)
  U.cellParamsEditor = function(host, opts){
    opts = opts || {};
    var value = opts.value || {};
    var totals = opts.totals || {};
    var profs = opts.cellProfiles || {};
    var sizes = opts.sizes || [];
    var known = opts.cells || [];
    var locked = opts.locked || {};
    var sel = opts.sel || '';
    var rng = { totals:{}, sizes:{}, params:{} };
    var onChange = opts.onChange || function(){};
    var addInput = '';

    function num(n){ return Number(n||0)||0; }
    function names(){ return Object.keys(value); }
    function cellTotal(c){ var t=0; Object.keys(value[c]||{}).forEach(function(s){ t += num(value[c][s]); }); return t; }
    function grand(){ return names().reduce(function(a,c){ return a + cellTotal(c); }, 0); }
    function rngPick(list){ return list[Math.floor(Math.random()*list.length)]; }
    // Pallet/baris & baris masuk akal 16–45; slack menjaga total > Σ agar
    // provenance RNG terlihat (server menolak total < Σ).
    var RNG_ROWS = [35,40,44,20,25,32,45,30,16];
    var RNG_SLACK = [0,0,0,4,8,12];

    function pickSel(){
      var ns = names();
      if (!sel || ns.indexOf(sel) < 0) sel = ns[0] || '';
      return sel;
    }
    function rngCell(c){
      if (!value[c] || locked[c]) return false;
      sizes.forEach(function(sz){
        value[c][sz] = rngPick(RNG_ROWS);
        rng.sizes[c+'|'+sz] = true;
      });
      var sum = cellTotal(c);
      totals[c] = Math.max(num(totals[c]), sum + rngPick(RNG_SLACK));
      rng.totals[c] = true;
      return true;
    }
    function rngAll(){
      var ns = names();
      if (!ns.length){ U.toast('Belum ada cell','warn'); return; }
      ns.forEach(function(c){ if (!locked[c]){ rngCell(c); rngParams(c); } });
      paint(); emit();
      U.toast('RNG diterapkan ke '+ns.length+' cell (baris + parameter)','ok');
    }
    // dus/pallet & pallet/baris diacak per ukuran — hanya cell itu.
    function rngParams(c){
      if (!sizes.length) return null;
      var dusList = PRESETS.list('dus'), rowList = PRESETS.list('rows');
      if (!dusList.length) dusList = [108, 132, 96, 120];
      if (!rowList.length) rowList = [35, 40, 44, 20, 25, 32, 45, 30, 16];
      var dus = {}, ppr = {};
      sizes.forEach(function(sz){ dus[sz] = rngPick(dusList); ppr[sz] = rngPick(rowList); });
      profs[c] = { DusPerPallet: dus, PalletsPerRow: ppr };
      Object.keys(dus).forEach(function(sz){ rng.params[c+'|'+sz+'|dus'] = 'dus'; });
      Object.keys(ppr).forEach(function(sz){ rng.params[c+'|'+sz+'|ppr'] = 'ppr'; });
      return true;
    }
    function rngParamsAll(){
      var ns = names();
      if (!ns.length){ U.toast('Belum ada cell','warn'); return; }
      ns.forEach(function(c){ if (!locked[c]) rngParams(c); });
      paint(); emit();
      U.toast('Parameter '+ns.length+' cell diacak','ok');
    }
    // Terapkan parameter profil ke satu cell (c) atau semua cell (c=null).
    // Profil tanpa nilai utk cell tetap diterima: entri dibuat agar owner
    // bisa mengisi (tambah parameter baru), bukan diblokir.
    function applyParams(c, v){
      var targets = c ? [c] : names();
      if (!targets.length){ U.toast('Belum ada cell','warn'); return; }
      var base = v || { DusPerPallet:{}, PalletsPerRow:{} };
      targets.forEach(function(t){
        if (locked[t]) return;
        profs[t] = JSON.parse(JSON.stringify(base));
      });
      paint(); emit();
    }
    function clearParams(c){
      if (!c) return;
      delete profs[c];
      paint(); emit();
    }
    function addCell(name){
      if (!name){ U.toast('Isi nama cell dulu','warn'); return; }
      if (value[name]){ U.toast('Cell sudah ada','warn'); return; }
      var row = {}; sizes.forEach(function(sz){ row[sz] = 0; });
      value[name] = row;
      if (num(totals[name]) <= 0) totals[name] = 0;
      sel = name;
      paint(); emit();
    }
    function removeCell(c){
      if (!c) return;
      delete value[c]; delete totals[c]; delete locked[c]; delete profs[c];
      delete rng.totals[c];
      Object.keys(rng.sizes).forEach(function(k){ if (k.split('|')[0] === c) delete rng.sizes[k]; });
      Object.keys(rng.params).forEach(function(k){
        if (rng.params[k]){
          var c = k.split('|')[0];
          if (c === cell) delete rng.params[k];
        }
      });
      sel = '';
      paint(); emit();
    }

    // tulis Total baris satu cell×ukuran (dari rekap matriks antar-cell);
    // batas cell ikut naik — tidak boleh di bawah Σ ukuran.
    function setRowValue(c, sz, v){
      if (!value[c]) value[c] = {};
      value[c][sz] = v;
      var sum = cellTotal(c);
      if (num(totals[c]) < sum) totals[c] = sum;
      mirrorRow(c, sz, v);
      syncCells(c, sum);
      emit();
    }
    // cermin nilai input antara rekap matriks dan tabel per-cell, tanpa
    // repaint penuh (input yang sedang fokus tidak disentuh).
    function mirrorRow(c, sz, v){
      var key = encodeURIComponent(c)+'|'+encodeURIComponent(sz);
      U.$$('[data-cpe="Row:'+key+'"], [data-cper="Row:'+key+'"]', host).forEach(function(el){
        if (el !== document.activeElement) el.value = String(v);
      });
    }
    // sinkron ulang angka turunan tanpa repaint (input tetap fokus):
    // Σ per cell di rekap, Total baris cell di rekap + panel, label Σ ukuran.
    function syncCells(c, sum){
      U.$$('[data-csum]', host).forEach(function(el){
        if (el.getAttribute('data-csum') === c) el.innerHTML = '<b>'+U.n0(sum)+'</b>';
      });
      U.$$('[data-ctot]', host).forEach(function(el){
        if (el.getAttribute('data-ctot') === c && el !== document.activeElement) el.value = String(num(totals[c]));
      });
      if (c === pickSel()){
        var tIn = U.$('#cpe-total', host);
        if (tIn && tIn !== document.activeElement) tIn.value = String(num(totals[c]));
        var sEl = U.$('[data-csumsel]', host);
        if (sEl) sEl.innerHTML = 'Σ ukuran: <b>'+U.n0(cellTotal(c))+'</b> — total tidak boleh lebih kecil.';
      }
    }
    // Total baris cell (batas kapasitas) — dari panel cell terpilih atau rekap.
    function setTotalValue(c, v, el){
      var sum = cellTotal(c);
      if (v < sum){
        if (el) el.value = String(sum);
        U.toast('Total baris cell ' + c + ' minimal ' + sum + ' (jumlah baris ukuran)', 'warn');
        totals[c] = sum;
      } else {
        totals[c] = v;
      }
      syncCells(c, sum);
      emit();
    }

    function emit(){ onChange(value, totals, profs, locked); }

    function paint(){
      var cur = pickSel();
      if (!sizes.length){
        host.innerHTML = '<div class="tbl-empty">Pilih arsip/file dulu — daftar ukuran muncul otomatis.</div>';
        emit();
        return;
      }
      var ns = names();
      var filled = ns.filter(function(n){ return !!profs[n]; }).length;
      var cellOpts = ns.map(function(n){
        return '<option value="'+U.esc(n)+'"'+(n===cur?' selected':'')+'>'+U.esc(n)+(profs[n]?' •':'')+'</option>';
      }).join('');
      var knownOpts = known.map(function(c){ return '<option value="'+U.esc(c)+'"></option>'; }).join('');

      var rows = '', lk = false;
      if (cur){
        lk = !!locked[cur];
        rows = sizes.map(function(sz){
          var rows0 = (value[cur]||{})[sz];
          var pm = profs[cur] || {};
          var d = (pm.DusPerPallet||{})[sz];
          var pr = (pm.PalletsPerRow||{})[sz];
          var key = encodeURIComponent(cur)+'|'+encodeURIComponent(sz);
          function field1(kind, val, dlId){
            // satu field combobox: pilih dari dropdown (datalist), ketik manual,
            // atau tambah/hapus opsi dropdown lewat tombol + & hapus.
            var pkind = (kind === 'Dus') ? 'dus' : 'rows';
            var list = PRESETS.list(pkind);
            var optsHtml = list.map(function(v){ return '<option value="'+v+'"></option>'; }).join('');
            return '<div class="qcell">'+
              '<input class="input combo" style="width:84px;text-align:right" type="number" min="0" list="'+dlId+'" '+
                'data-cpe="'+kind+':'+key+'" value="'+(val==null?'':val)+'"'+(lk?' disabled':'')+'>'+
              '<datalist id="'+dlId+'">'+optsHtml+'</datalist>'+
              (lk ? '' :
              '<button class="btn sm icon ghost" data-cpadd="'+kind+':'+key+'" title="Tambah nilai ini ke dropdown">'+icon('plus')+'</button>'+
              '<button class="btn sm icon ghost" data-cpdel="'+kind+':'+key+'" title="Hapus nilai terpilih dari dropdown">'+icon('trash')+'</button>')+
            '</div>';
          }
          return '<tr><td><b>'+U.esc(sz)+'</b></td>'+
            '<td class="num">'+field1('Row', rows0, 'dl-'+encodeURIComponent('Row:'+key))+'</td>'+
            '<td class="num">'+field1('Dus', d, 'dl-'+encodeURIComponent('Dus:'+key))+'</td>'+
            '<td class="num">'+field1('Ppr', pr, 'dl-'+encodeURIComponent('Ppr:'+key))+'</td></tr>';
        }).join('');
      }
      var curMark = cur && profs[cur] ? ' •' : '';
      // Rekap matriks Total baris SEMUA cell × ukuran (baris=cell, kolom=ukuran)
      // — di section terpadu yang sama; nilai saling mengikuti tabel per cell.
      var recap = ns.map(function(c){
        var lkc = !!locked[c];
        var tds = sizes.map(function(sz){
          var key = encodeURIComponent(c)+'|'+encodeURIComponent(sz);
          var v = (value[c]||{})[sz];
          return '<td class="num"><input class="input" style="width:80px;text-align:right" type="number" min="0" data-cper="Row:'+key+'" value="'+(v==null?'':v)+'"'+(lkc?' disabled':'')+'></td>';
        }).join('');
        return '<tr><td><b>'+U.esc(c)+'</b>'+(profs[c]?' •':'')+'</td>'+tds+
          '<td class="num" data-csum="'+U.esc(c)+'"><b>'+U.n0(cellTotal(c))+'</b></td>'+
          '<td class="num"><input class="input" style="width:92px;text-align:right" type="number" min="0" data-ctot="'+U.esc(c)+'" value="'+num(totals[c])+'"'+(lkc?' disabled':'')+'></td></tr>';
      }).join('');
      host.innerHTML =
        '<div class="row" style="margin-bottom:6px">'+
          '<input class="input" id="cpe-add" list="cpe-cell-list" placeholder="Nama cell (mis. PKF-FG21)" style="max-width:220px" value="'+U.esc(addInput)+'">'+
          '<datalist id="cpe-cell-list">'+knownOpts+'</datalist>'+
          '<button class="btn sm" id="cpe-add-go">'+icon('plus')+' Tambah cell</button>'+
          '<label class="fld" style="min-width:170px">Cell<select class="select" id="cpe-cell">'+(cellOpts||'<option value="">(belum ada cell)</option>')+'</select></label>'+
          '<button class="btn sm icon ghost" id="cpe-lock" title="'+(lk?'Buka kunci cell ini':'Kunci cell ini')+'">'+icon(lk?'lock-open':'lock')+'</button>'+
          '<button class="btn sm icon ghost" id="cpe-del" title="Hapus cell ini dari matriks">'+icon('trash')+'</button>'+
          '<span class="right"></span>'+
          '<span class="muted">terisi: <b>'+filled+'</b> cell</span>'+
        '</div>'+
        '<div class="tblwrap" style="max-height:320px"><table class="dt compact"><thead><tr>'+
          '<th>Ukuran</th><th class="num" style="width:190px">Total baris</th>'+
          '<th class="num" style="width:190px">Dus/pallet</th>'+
          '<th class="num" style="width:190px">Pallet/baris</th>'+
        '</tr></thead><tbody>'+(rows||'<tr><td colspan="4" class="tbl-empty">belum ada cell</td></tr>')+'</tbody></table></div>'+
        '<p class="muted" style="margin:10px 0 4px">Rekap <b>Total baris semua cell × ukuran</b> — satu pandangan lintas cell; isi di sini atau di tabel per cell, nilainya saling mengikuti.</p>'+
        '<div class="tblwrap" style="max-height:260px"><table class="dt compact"><thead><tr>'+
          '<th>Cell</th>'+
          sizes.map(function(sz){ return '<th class="num">'+U.esc(sz)+'</th>'; }).join('')+
          '<th class="num">Σ baris</th><th class="num" style="width:110px">Total baris cell</th>'+
        '</tr></thead><tbody>'+(recap||'<tr><td colspan="'+(sizes.length+3)+'" class="tbl-empty">belum ada cell</td></tr>')+'</tbody></table></div>'+
        '<div class="row" style="margin-top:8px">'+
          '<label class="fld" style="flex-direction:row;align-items:center;gap:6px">Total baris cell'+U.esc(curMark)+
            '<input class="input" style="width:92px;text-align:right" type="number" min="0" id="cpe-total" value="'+num(totals[cur])+'"'+(lk?' disabled':'')+'></label>'+
          '<span class="muted" data-csumsel>Σ ukuran: <b>'+U.n0(cellTotal(cur))+'</b> — total tidak boleh lebih kecil.</span>'+
          '<span class="right"></span>'+
          '<button class="btn sm" id="cpe-rng-cell" title="Acak baris ukuran + parameter cell ini">'+icon('dice-5')+' RNG cell ini</button>'+
          '<button class="btn sm primary" id="cpe-rng-all" title="Acak baris ukuran + parameter SEMUA cell">'+icon('dice-5')+' RNG semua</button>'+
        '</div>'+
        '<p class="muted" style="margin-top:6px">Satu section, satu profil: tabel per cell (Total baris per ukuran + dus/pallet + pallet/baris) + rekap Total baris semua cell × ukuran. Cell bertanda • punya parameter sendiri; kosong = kapasitas cell 0 sampai diisi.</p>';

      var addEl = U.$('#cpe-add', host), addGo = U.$('#cpe-add-go', host);
      if (addEl) addEl.oninput = function(){ addInput = addEl.value; };
      if (addGo) addGo.onclick = function(){
        var name = (U.$('#cpe-add', host).value || '').trim();
        addInput = '';
        addCell(name);
      };
      var cellSel = U.$('#cpe-cell', host);
      if (cellSel) cellSel.onchange = function(){ sel = cellSel.value; paint(); };
      var lockBtn = U.$('#cpe-lock', host);
      if (lockBtn) lockBtn.onclick = function(){ locked[cur] = !locked[cur]; paint(); emit(); };
      var delBtn = U.$('#cpe-del', host);
      if (delBtn) delBtn.onclick = function(){ removeCell(cur); };
      var totalIn = U.$('#cpe-total', host);
      if (totalIn) totalIn.oninput = function(){ setTotalValue(cur, num(totalIn.value), totalIn); };
      var rngOne = U.$('#cpe-rng-cell', host);
      if (rngOne) rngOne.onclick = function(){
        if (!cur){ U.toast('Belum ada cell','warn'); return; }
        var didR = rngCell(cur);
        var didP = rngParams(cur);
        if (!didR && !didP){ U.toast('Ukuran belum terdeteksi','warn'); return; }
        paint(); emit();
        U.toast('Cell '+cur+' diacak (baris + parameter)','ok');
      };
      var rngAllBtn = U.$('#cpe-rng-all', host);
      if (rngAllBtn) rngAllBtn.onclick = rngAll;

      U.$$('[data-cpe]', host).forEach(function(el){
        el.oninput = function(){
          var raw = el.getAttribute('data-cpe');
          var i = raw.indexOf(':');
          var kind = raw.slice(0, i);
          var rest = raw.slice(i+1);
          var bar = rest.indexOf('|');
          var c = decodeURIComponent(rest.slice(0, bar));
          var sz = decodeURIComponent(rest.slice(bar+1));
          var v = num(el.value);
          if (kind === 'Row'){
            setRowValue(c, sz, v);
            return;
          } else {
            if (!profs[c]) profs[c] = { DusPerPallet:{}, PalletsPerRow:{} };
            if (kind === 'Dus') profs[c].DusPerPallet[sz] = v; else profs[c].PalletsPerRow[sz] = v;
          }
          emit();
        };
      });
      U.$$('[data-cpadd]', host).forEach(function(b){
        b.onclick = function(){
          var key = b.getAttribute('data-cpadd');           // "Kind:cell|ukuran" (sudah ter-encode)
          var el = U.$('[data-cpe="'+key+'"]', host);        // sama persis dgn atribut input
          if (!el) return;
          var kind = key.split(':')[0];
          var pkind = kind === 'Dus' ? 'dus' : 'rows';
          var next = PRESETS.add(pkind, el.value);
          if (!next){ U.toast('Nilai tidak valid atau sudah ada','warn'); return; }
          paint(); emit();
          U.toast('Nilai '+el.value+' ditambahkan ke dropdown','ok');
        };
      });
      U.$$('[data-cpdel]', host).forEach(function(b){
        b.onclick = function(){
          var key = b.getAttribute('data-cpdel');
          var el = U.$('[data-cpe="'+key+'"]', host);
          if (!el || el.value === ''){ U.toast('Isi nilai dulu yang mau dihapus dari dropdown','warn'); return; }
          var kind = key.split(':')[0];
          var pkind = kind === 'Dus' ? 'dus' : 'rows';
          PRESETS.remove(pkind, el.value);
          paint(); emit();
          U.toast('Nilai '+el.value+' dihapus dari dropdown','ok');
        };
      });
      // Rekap matriks antar-cell: tulis Total baris per cell×ukuran dari sini —
      // nilainya dicerminkan ke tabel per cell (setRowValue → mirrorRow).
      U.$$('[data-cper]', host).forEach(function(el){
        el.oninput = function(){
          var raw = el.getAttribute('data-cper'); // 'Row:<cell>|<size>'
          var bar = raw.indexOf('|');
          var c = decodeURIComponent(raw.slice(4, bar));
          var sz = decodeURIComponent(raw.slice(bar+1));
          setRowValue(c, sz, num(el.value));
        };
      });
      // Total baris cell (batas kapasitas) langsung dari rekap.
      U.$$('[data-ctot]', host).forEach(function(el){
        el.oninput = function(){ setTotalValue(el.getAttribute('data-ctot'), num(el.value), el); };
      });
    }

    paint();
    emit();
    return {
      paint: paint,
      value: function(){ return value; },
      totals: function(){ return totals; },
      cellProfiles: function(){ return profs; },
      locked: function(){ return locked; },
      sel: function(){ return pickSel(); },
      total: grand,
      rngCell: rngCell,
      rngAll: rngAll,
      rngParams: rngParams,
      rngParamsAll: rngParamsAll,
      applyParams: applyParams,
      clearParams: clearParams,
      addCell: addCell,
      removeCell: removeCell,
      rngFields: function(){
        var out = [];
        Object.keys(rng.totals).forEach(function(c){ if (rng.totals[c]) out.push('CellTotalRows:'+c); });
        Object.keys(rng.sizes).forEach(function(k){ if (rng.sizes[k]) out.push('CellSizeRows:'+k); });
        Object.keys(rng.params).forEach(function(k){
        if (rng.params[k]){
          var parts = k.split('|'); // cell | ukuran | {dus|ppr}
          out.push((parts[2]==='dus'?'DusPerPallet:':'PalletsPerRow:')+parts[0]+'|'+parts[1]);
        }
      });
        return out;
      }
    };
  };

  // ── format angka KPI menurut mode pembulatan ──
  // mode: 'none' (tanpa desimal) | 'd1' | 'd2' | 'ceil' (bulat ke atas) | 'floor' (bulat ke bawah)
  U.NUM_MODES = [
    { id:'none',  label:'Tanpa desimal' },
    { id:'d1',    label:'1 desimal' },
    { id:'d2',    label:'2 desimal' },
    { id:'ceil',  label:'Bulat ke atas' },
    { id:'floor', label:'Bulat ke bawah' }
  ];
  U.numFmt = function(n, mode){
    var x = Number(n||0);
    switch (mode){
      case 'd1':    return U.nf(x,1);
      case 'd2':    return U.nf(x,2);
      case 'ceil':  return U.n0(Math.ceil(x));
      case 'floor': return U.n0(Math.floor(x));
      default:      return U.n0(Math.round(x));
    }
  };
  window.U = U;
})();
