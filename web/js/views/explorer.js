/* view: explorer — Eksplorasi Data: filter multi-baris (AND) di atas tabel.
 * Buka = tabel tanpa filter (unfiltered). Baris filter adalah draf (S.filters,
 * persist per arsip); yang berlaku untuk tabel & export adalah S.applied —
 * diisi lewat tombol Apply / klik sel tabel, dikosongkan lewat Tampilkan semua.
 */
(function () {
  'use strict';
  window.Views = window.Views || {};

  var COLS = [
    ['source_row','Src',1],['cell','Cell'],['item_name','Item Name'],['brand','M'],
    ['lot','Lot'],['size','Ukuran'],['saldo_awal','S.Awal',1],['hasil_produksi','HP',1],
    ['spb','Spb',1],['tac_in','T.in',1],['tac_out','T.Out',1],['saldo_akhir','S.Akhir',1],
    ['total_pallet','Total P',1]
  ];
  var TEXT_MODES = [['contains','mengandung'],['eq','sama dengan'],['starts','diawali'],
    ['ends','diakhiri'],['filled','ada isi'],['empty','kosong']];
  var NUM_MODES  = [['eq','='],['gt','>'],['gte','≥'],['lt','<'],['lte','≤'],
    ['filled','ada isi'],['empty','kosong']];
  // Mode teks: nilai bisa multi-baris (satu nilai per baris, hasil = OR).
  function isMultiVal(colId, mode){
    return !colIsNum(colId) && mode !== 'filled' && mode !== 'empty';
  }
  // Pecah nilai multi-baris jadi daftar nilai (trim, buang kosong, dedupe).
  function splitVals(val){
    var seen = {}, out = [];
    String(val == null ? '' : val).split('\n').forEach(function(line){
      var v = line.trim();
      if (v && !seen[v]){ seen[v] = 1; out.push(v); }
    });
    return out;
  }

  var S = { archiveId:0, ar:null, main:null, rows:[], filters:[], applied:[], prefs:null, page:1, per:200 };

  window.Views.explorer = { render: function(main){
    return Z.requireArchive().then(function(){
      var ar = App.archiveFor('rows');
      if (!ar) throw new Error('Belum ada arsip. Import dulu.');
      S.ar = ar; S.archiveId = ar.id; S.main = main;
      S.prefs = U.prefsFor(ar.id, 'explorer:'+ar.id);
      return S.prefs.ready().then(function(){
        S.filters = normalize(S.prefs.get('filters', []));
        S.applied = []; // buka = tabel unfiltered
        main.innerHTML = bodyHTML(ar);
        Z.wireSections(main);
        wire(main);
        paintFilters(main);
        return load();
      });
    });
  }};

  // filterForCell: klik sel → aturan filter. Teks → contains, angka → eq,
  // sel kosong → empty (tak perlu nilai).
  function filterForCell(col, raw){
    var v = raw == null ? '' : String(raw);
    var mode = 'contains';
    if (v === '') mode = 'empty';
    else if (colIsNum(col)) mode = 'eq';
    return { col: col, mode: mode, val: v };
  }
  window.Views.explorer.filterForCell = filterForCell;

  function normalize(list){
    var out = [];
    (list || []).forEach(function(f){
      if (!f || !colById(f.col)) return;
      out.push({ col:f.col, mode:modeFor(f.col, f.mode), val:f.val==null?'':String(f.val) });
    });
    return out;
  }
  function colById(id){ for (var i=0;i<COLS.length;i++) if (COLS[i][0]===id) return COLS[i]; return null; }
  function colLabel(id){ var c = colById(id); return c ? c[1] : id; }
  function colIsNum(id){ var c = colById(id); return !!(c && c[2]); }
  function modesFor(id){ return colIsNum(id) ? NUM_MODES : TEXT_MODES; }
  function modeFor(id, mode){
    var ok = modesFor(id).some(function(m){ return m[0]===mode; });
    return ok ? mode : modesFor(id)[0][0];
  }
  function modeLabel(id, mode){
    var m = modesFor(id).filter(function(x){ return x[0]===mode; })[0];
    return m ? m[1] : mode;
  }
  function modeNeedsVal(mode){ return mode !== 'filled' && mode !== 'empty'; }

  function bodyHTML(ar){
    return Z.section('explore','Eksplorasi Data — '+U.esc(ar.name),'search',
      '<div class="flt card" id="x-flt">'+
        '<button type="button" class="flt-h" id="x-flt-toggle" aria-expanded="true">'+
          icon('filter')+' <b>Filter</b>'+
          '<span class="muted" id="x-flt-count"></span>'+
          '<span class="ico chev">'+icon('chevron-up')+'</span></button>'+
        '<div class="flt-b open" id="x-flt-body">'+
          '<div id="x-rows"></div>'+
          '<div class="row wrap" style="margin-top:8px;gap:6px">'+
            '<button class="btn sm" id="x-add">'+icon('plus')+' Tambah filter</button>'+
            '<button class="btn sm primary" id="x-apply">Terapkan</button>'+
            '<button class="btn sm ghost" id="x-all">'+icon('eraser')+' Tampilkan semua</button>'+
            '<button class="btn sm ghost" id="x-clear">Bersihkan semua</button>'+
            '<span class="right"></span><button class="btn sm" id="x-xlsx">'+icon('file-type-xls')+' Export .xlsx</button>'+
          '</div>'+
        '</div>'+
      '</div>'+
      '<div class="row" style="margin:8px 0"><span class="muted" id="x-note"></span>'+
        '<span class="right"></span><span class="muted" id="x-page"></span></div>'+
      '<div class="tblwrap"><table class="dt" id="x-table"><thead></thead><tbody></tbody></table></div>'+
      '<div class="row" style="margin-top:8px"><button class="btn sm" id="x-prev">‹ Sebelumnya</button>'+
        '<button class="btn sm" id="x-next">Berikutnya ›</button></div>'+
      '<p class="muted" style="margin-top:8px">Setiap baris filter = satu aturan; hasil tabel adalah <b>gabungan semua baris</b> (OR). '+
        'Pada kolom teks, nilai bisa multi-baris: <b>satu nilai per baris</b> — mis. 3 nama item di kolom Item Name akan memunculkan semua yang cocok. '+
        'Mengubah filter <b>belum memfilter tabel</b> — tekan <b>Terapkan</b> dulu. '+
        'Klik sel tabel → <b>Tambahkan</b> sebagai filter (teks: mengandung, angka: sama dengan, sel kosong: kosong) — juga baru berlaku setelah Terapkan. '+
        'Export .xlsx memakai filter yang <b>sedang berlaku</b>.</p>', false,
      U.fmtRange(ar.period_start, ar.period_end));
  }

  function wire(main){
    var toggle = U.$('#x-flt-toggle', main), body = U.$('#x-flt-body', main);
    toggle.onclick = function(){
      var open = body.classList.toggle('open');
      toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
      toggle.querySelector('.chev').innerHTML = icon(open ? 'chevron-up' : 'chevron-down');
    };
    U.$('#x-add', main).onclick = function(){
      S.filters.push({ col:'item_name', mode:'contains', val:'' });
      persist(); paintFilters(main);
    };
    U.$('#x-apply', main).onclick = function(){
      if (!S.filters.length){ U.toast('Belum ada baris filter — tambah dulu', 'warn'); return; }
      S.applied = S.filters.slice(); paintFilters(main); load();
      U.toast(countVals(S.applied)+' nilai filter diterapkan', 'ok');
    };
    U.$('#x-all', main).onclick = function(){
      if (!S.applied.length){ U.toast('Tabel sudah tanpa filter'); return; }
      S.applied = []; paintFilters(main); load();
    };
    U.$('#x-clear', main).onclick = function(){
      if (!S.filters.length && !S.applied.length){ U.toast('Memang sudah bersih'); return; }
      S.filters = []; S.applied = []; persist(); paintFilters(main); load();
      U.toast('Semua filter dibersihkan — tabel tanpa filter', 'ok');
    };
    U.$('#x-xlsx', main).onclick = function(){
      window.open('/api/v1/explore/export.xlsx?archive='+S.archiveId+(filterQuery() ? '&'+filterQuery().slice(1) : ''), '_blank');
    };
    U.$('#x-prev', main).onclick = function(){ if (S.page>1){ S.page--; paint(); } };
    U.$('#x-next', main).onclick = function(){ if (S.page*S.per < S.rows.length){ S.page++; paint(); } };
  }

  function persist(){ S.prefs.set('filters', S.filters); }
  // jumlah total nilai filter (multi-baris dihitung per nilai)
  function countVals(list){
    var n = 0;
    (list || []).forEach(function(f){
      n += isMultiVal(f.col, f.mode) ? Math.max(1, splitVals(f.val).length) : 1;
    });
    return n;
  }

  // ── render baris filter (draf) ──
  // tinggi textarea otomatis mengikuti jumlah baris nilai (flexible)
  function autoGrow(ta){
    if (!ta) return;
    ta.classList.add('auto');
    ta.style.height = 'auto';
    ta.style.height = Math.max(30, ta.scrollHeight) + 'px';
  }
  function paintFilters(main){
    var host = U.$('#x-rows', main); if (!host) return;
    host.innerHTML = S.filters.map(function(f, i){
      var modes = modesFor(f.col).map(function(m){
        return '<option value="'+m[0]+'"'+(m[0]===f.mode?' selected':'')+'>'+U.esc(m[1])+'</option>';
      }).join('');
      var on = S.applied.some(function(g){ return g.col===f.col && g.mode===f.mode && g.val===f.val; });
      var multi = isMultiVal(f.col, f.mode);
      var nLines = multi ? Math.max(1, splitVals(f.val).length) : 1;
      return '<div class="flt-row" data-ix="'+i+'"'+(on?' data-on="1"':'')+'>'+
        '<select class="select x-col" aria-label="Kolom">'+
          COLS.map(function(c){ return '<option value="'+c[0]+'"'+(c[0]===f.col?' selected':'')+'>'+U.esc(c[1])+'</option>'; }).join('')+
        '</select>'+
        '<select class="select x-mode" aria-label="Cara">'+modes+'</select>'+
        (multi
          ? '<textarea class="input x-val auto" rows="'+nLines+'" placeholder="satu nilai per baris — hasilnya gabungan"'+(modeNeedsVal(f.mode)?'':' disabled')+'>'+U.esc(f.val)+'</textarea>'
          : '<input class="input x-val" value="'+U.esc(f.val)+'" placeholder="nilai"'+(modeNeedsVal(f.mode)?'':' disabled')+'>')+
        '<button type="button" class="btn icon ghost x-del" aria-label="Hapus baris filter">'+icon('x')+'</button>'+
      '</div>';
    }).join('') || '<div class="muted" style="padding:4px 0">Belum ada filter — tambah baris atau klik sel tabel.</div>';

    var cnt = U.$('#x-flt-count', main);
    if (cnt) cnt.textContent = S.filters.length
      ? (S.filters.length+' baris · '+countVals(S.filters)+' nilai' + (S.applied.length ? ' · '+countVals(S.applied)+' berlaku' : ' · belum diterapkan'))
      : '';
    U.$('#x-apply', main).disabled = !S.filters.length;
    U.$('#x-all', main).disabled = !S.applied.length;
    U.$('#x-clear', main).disabled = !S.filters.length && !S.applied.length;

    U.$$('.flt-row', host).forEach(function(row){
      var ix = Number(row.getAttribute('data-ix'));
      row.querySelector('.x-col').onchange = function(e){
        S.filters[ix].col = e.target.value;
        S.filters[ix].mode = modeFor(S.filters[ix].col, S.filters[ix].mode);
        persist(); paintFilters(main);
      };
      row.querySelector('.x-mode').onchange = function(e){
        S.filters[ix].mode = e.target.value;
        persist(); paintFilters(main);
      };
      var valEl = row.querySelector('.x-val');
      if (valEl){
        if (valEl.tagName === 'TEXTAREA'){
          autoGrow(valEl);
          valEl.oninput = function(e){
            S.filters[ix].val = e.target.value;
            autoGrow(e.target);
            persist();
          };
        } else {
          valEl.oninput = function(e){
            S.filters[ix].val = e.target.value;
            persist();
          };
        }
      }
      row.querySelector('.x-del').onclick = function(){
        S.filters.splice(ix, 1); persist(); paintFilters(main);
      };
    });
  }

  function filterQuery(){
    // selalu OR: tiap nilai multi-baris dikirim sebagai aturan f= terpisah
    var p = [];
    S.applied.forEach(function(f){
      if (isMultiVal(f.col, f.mode)){
        splitVals(f.val).forEach(function(v){
          p.push('f='+encodeURIComponent(f.col+'|'+f.mode+'|'+v));
        });
      } else {
        var v = modeNeedsVal(f.mode) ? f.val : '';
        p.push('f='+encodeURIComponent(f.col+'|'+f.mode+'|'+v));
      }
    });
    if (!p.length) return '';
    return '?logic=or&'+p.join('&');
  }

  function load(){
    return API.get('/archives/'+S.archiveId+'/rows'+filterQuery()).then(function(res){
      S.rows = res.rows || []; S.page = 1; paint();
    }).catch(function(e){ U.toast('Eksplorasi gagal: '+e.message, 'err'); });
  }

  // ── popover "Tambahkan sebagai filter" dari klik sel tabel ──
  var pop = null;
  function closePop(){
    if (pop && pop.parentNode) pop.parentNode.removeChild(pop);
    pop = null;
    document.removeEventListener('mousedown', outsidePop, true);
    document.removeEventListener('keydown', onPopKey, true);
  }
  function outsidePop(e){ if (pop && !pop.contains(e.target)) closePop(); }
  function onPopKey(e){ if (e.key === 'Escape'){ e.preventDefault(); closePop(); } }

  function cellPopover(td, col, value){
    closePop();
    var f = filterForCell(col, value);
    pop = document.createElement('div');
    pop.className = 'cell-pop';
    pop.innerHTML = '<b>Tambahkan sebagai filter</b>'+
      '<p class="muted" style="margin:4px 0 8px">'+U.esc(colLabel(f.col))+' '+
        U.esc(modeLabel(f.col, f.mode))+' '+(f.val ? '"'+U.esc(f.val)+'"' : '(kosong)')+
        '<br>Tabel belum berubah — tekan <b>Terapkan</b> untuk memfilter.</p>'+
      '<div class="row" style="gap:6px"><button class="btn sm primary" id="cp-add">Tambahkan</button>'+
        '<button class="btn sm ghost" data-close>Tutup</button></div>';
    document.body.appendChild(pop);
    var r = td.getBoundingClientRect();
    var w = 250, h = pop.offsetHeight || 150;
    var x = Math.min(r.left, window.innerWidth - w - 8);
    var y = r.bottom + 6;
    if (y + h > window.innerHeight - 8) y = Math.max(8, r.top - h - 6);
    pop.style.left = Math.max(8, x)+'px'; pop.style.top = y+'px'; pop.style.width = w+'px';
    pop.querySelector('[data-close]').onclick = closePop;
    pop.querySelector('#cp-add').onclick = function(){
      // sudah ada baris dengan kolom+mode sama? tambahkan nilai ke baris itu (multi-baris),
      // kalau tidak ada buat baris baru. Tabel TIDAK diubah — hanya draf.
      var existing = null;
      for (var i=0;i<S.filters.length;i++){
        if (S.filters[i].col===f.col && S.filters[i].mode===f.mode){ existing = S.filters[i]; break; }
      }
      if (existing && isMultiVal(f.col, f.mode) && f.val){
        var vals = splitVals(existing.val);
        if (vals.indexOf(f.val) < 0){ vals.push(f.val); existing.val = vals.join('\n'); }
      } else if (!S.filters.some(function(g){ return g.col===f.col && g.mode===f.mode && g.val===f.val; })){
        S.filters.push(f);
      }
      persist(); paintFilters(S.main); closePop();
      U.toast('Filter ditambahkan ke draf — tekan Terapkan untuk memfilter', 'ok');
    };
    document.addEventListener('mousedown', outsidePop, true);
    document.addEventListener('keydown', onPopKey, true);
  }

  function paint(){
    var thead = U.$('#x-table thead'), tbody = U.$('#x-table tbody');
    if (!thead || !tbody) return;
    thead.innerHTML = '<tr>'+COLS.map(function(c){
      return '<th'+(c[2]?' class="num"':'')+'>'+U.esc(c[1])+'</th>';
    }).join('')+'</tr>';
    var from = (S.page-1)*S.per, to = Math.min(S.rows.length, from+S.per);
    var html = '';
    for (var i=from;i<to;i++){
      var r = S.rows[i];
      html += '<tr>'+COLS.map(function(c){
        var v = r[c[0]];
        return '<td class="cellpick'+(c[2]?' num':'')+'" data-col="'+c[0]+'" title="Klik untuk tambahkan sebagai filter">'+
          (v==null?'':U.esc(v))+'</td>';
      }).join('')+'</tr>';
    }
    tbody.innerHTML = html || '<tr><td colspan="'+COLS.length+'" class="muted">Tidak ada baris cocok.</td></tr>';
    U.$('#x-note').textContent = S.rows.length+' baris'+
      (S.applied.length ? ' · '+S.applied.length+' filter berlaku' : ' · tanpa filter');
    U.$('#x-page').textContent = S.rows.length ? ('halaman '+S.page+' / '+Math.max(1, Math.ceil(S.rows.length/S.per))) : '';
    U.$('#x-prev').disabled = S.page<=1;
    U.$('#x-next').disabled = S.page*S.per >= S.rows.length;
    U.$$('.cellpick', tbody).forEach(function(td){
      td.onclick = function(){
        var rowIx = Array.prototype.indexOf.call(td.parentNode.parentNode.children, td.parentNode);
        var row = S.rows[from + rowIx];
        cellPopover(td, td.getAttribute('data-col'), row ? row[td.getAttribute('data-col')] : '');
      };
    });
  }
})();
