/* view: data — tabel + filter/sort (dropdown cell) + drawer */
(function () {
  'use strict';
  window.Views = window.Views || {};
  var S = { rows:[], sort:{key:'source_row',dir:1}, page:1, per:200, cells:[], sel:[], q:'',
    archiveId:0, picked:[], cell:null, ckd:null };
  var COLS = [['source_row','Src'],['cell','Cell'],['item_name','Item Name'],['brand','M'],['lot','Lot'],
    ['saldo_awal','Saldo Awal',1],['hasil_produksi','Hasil Prod',1],['spb','Spb',1],['tac_in','Tac In',1],
    ['tac_out','Tac Out',1],['saldo_akhir','Saldo Akhir',1],['total_pallet','Total P',1]];

  window.Views.data = { render: function(main){
    return Z.requireArchive().then(function(){
      var ar = App.archiveFor('rows');
      if (!ar) throw new Error('Belum ada arsip. Import dulu.');
      main.innerHTML =
        Z.section('rows','Data & Mutasi — '+U.esc(ar.name),'table',
          '<div class="row" style="margin-bottom:8px">'+
            '<span id="d-cell-host"></span>'+
            '<input class="input" id="d-q" placeholder="cari *wildcard*" style="width:220px">'+
            '<button class="btn sm ghost" id="d-clear">Reset</button>'+
            '<label class="fld" style="flex-direction:row;gap:6px;align-items:center;margin-left:auto">Baris/hal '+
              '<input class="input" id="d-per" type="number" value="200" style="width:80px"></label></div>'+
          '<div class="row" style="margin-bottom:6px"><span class="muted" id="d-note"></span></div>'+
          '<div class="selbar" id="d-selbar" hidden></div>'+
          '<div class="tblwrap"><table class="dt compact sticky-first" id="d-table"><thead></thead><tbody></tbody></table></div>'+
          '<div class="row" style="margin-top:8px"><button class="btn sm" id="d-prev">‹ Sebelumnya</button>'+
          '<span class="muted" id="d-page"></span><button class="btn sm" id="d-next">Berikutnya ›</button></div>', false,
          U.fmtRange(ar.period_start, ar.period_end));
      Z.wireSections(main);

      var deb = U.debounce(load, 250);
      U.$('#d-q').oninput = function(e){ S.q=e.target.value; deb(); };
      U.$('#d-clear').onclick = function(){ S.q=''; U.$('#d-q').value=''; setCells([]); load(); };
      U.$('#d-per').onchange = function(e){ S.per=Math.max(20,Number(e.target.value)||200); S.page=1; paint(); };
      U.$('#d-prev').onclick = function(){ if(S.page>1){ S.page--; paint(); } };
      U.$('#d-next').onclick = function(){ if(S.page*S.per < S.rows.length){ S.page++; paint(); } };

      S.archiveId = ar.id;
      return Promise.all([loadCells(ar.id), load()]).then(function(){
        Z.sectionPicker(main, 'rows', function(){ Router.render(); });
      });
    });
    function loadCells(id){
      return API.get('/archives/'+id+'/cells').then(function(res){
        S.cells = res.cells||[];
        S.sel = (res.selection||[]).slice();
        buildCellFilter();
      });
    }
    // Dropdown checkbox multi-cell: sekaligus filter tabel + seleksi persisten
    // (docs/rules.md §4.14: seleksi menentukan hitung & export).
    function buildCellFilter(){
      var host = U.$('#d-cell-host'); if (!host) return;
      host.innerHTML = '';
      if (!S.cells.length) return;
      var all = S.sel.length === 0;
      var items = S.cells.map(function(c){
        return { value:c, label:c, checked: all || S.sel.indexOf(c) >= 0 };
      });
      S.ckd = U.checkDropdown(host, {
        label:'Cell', icon:'adjustments', width:300, allLabel:'Semua cell',
        items:items,
        onChange:function(vals){
          setCells(vals.length === S.cells.length ? [] : vals);
          S.page = 1; load();
        }
      });
    }
    function setCells(vals){
      S.sel = vals.slice();
      API.put('/archives/'+S.archiveId+'/cells', { cells:S.sel }).catch(function(e){
        U.toast('Seleksi gagal disimpan: '+e.message, 'warn');
      });
    }
    function load(){
      var id = S.archiveId || App.current;
      var q = Z.q({ cell:S.sel.join(','), q:S.q });
      return API.get('/archives/'+id+'/rows'+q).then(function(res){ S.rows = res.rows||[]; S.page=1; paint(); });
    }
    function paint(){
      var thead = U.$('#d-table thead'), tbody=U.$('#d-table tbody'); if(!thead) return;
      thead.innerHTML = '<tr><th class="th-pick" title="Pilih semua di halaman"><input type="checkbox" id="d-all" aria-label="Pilih semua baris di halaman"></th>'+
        COLS.map(function(c){ var dir = S.sort.key===c[0] ? (S.sort.dir>0?' ▲':' ▼'):''; return '<th data-s="'+c[0]+'" class="'+(c[2]?'num':'')+(S.sort.key===c[0]?' sorted':'')+'">'+c[1]+dir+'</th>'; }).join('')+
        '<th style="width:42px"></th></tr>';
      var rows = S.rows.slice().sort(function(a,b){ var k=S.sort.key, x=a[k],y=b[k]; if(x==null)x=''; if(y==null)y=''; if(typeof x==='number'&&typeof y==='number') return (x-y)*S.sort.dir; return String(x).localeCompare(String(y))*S.sort.dir; });
      var start=(S.page-1)*S.per, slice=rows.slice(start, start+S.per);
      tbody.innerHTML = slice.map(function(r,i){
        var gi = start+i;
        var picked = S.picked.indexOf(Number(r.source_row)) >= 0;
        return '<tr data-row="'+gi+'" data-src="'+Number(r.source_row)+'" class="'+(r.mismatch?'mismatch':'')+(picked?' sel':'')+'" tabindex="0">'+
          '<td class="th-pick"><input type="checkbox" data-pick="'+Number(r.source_row)+'"'+(picked?' checked':'')+' aria-label="Pilih baris '+Number(r.source_row)+'"></td>'+
          COLS.map(function(c){ return '<td class="'+(c[2]?'num':'')+'" data-col="'+c[0]+'">'+(c[2]?U.n0(r[c[0]]):U.esc(r[c[0]]))+'</td>'; }).join('')+
          '<td><button class="btn icon ghost" data-detail="'+gi+'" title="Detail baris" aria-label="Detail baris">'+icon('eye')+'</button></td>'+
        '</tr>';
      }).join('');
      U.$('#d-note').textContent = 'menampilkan '+slice.length+' dari '+rows.length+' baris · klik baris untuk memilih · tombol mata untuk detail';
      paintSelbar();
      U.$('#d-page').textContent = 'hal '+S.page+'/'+Math.max(1,Math.ceil(rows.length/S.per));
      U.$$('#d-table thead th').forEach(function(th){ th.onclick=function(){ var k=th.getAttribute('data-s'); if(S.sort.key===k) S.sort.dir*=-1; else { S.sort.key=k; S.sort.dir=1; } paint(); }; });
      var all = U.$('#d-all');
      if (all){
        all.checked = slice.length > 0 && slice.every(function(r){ return S.picked.indexOf(Number(r.source_row))>=0; });
        all.onchange = function(){
          slice.forEach(function(r){
            var src = Number(r.source_row), i = S.picked.indexOf(src);
            if (all.checked){ if (i<0) S.picked.push(src); }
            else if (i>=0) S.picked.splice(i,1);
          });
          paint();
        };
      }
      U.$$('#d-table tbody tr').forEach(function(tr){
        var gi = Number(tr.getAttribute('data-row'));
        var src = Number(tr.getAttribute('data-src'));
        var row = rows[gi];

        var cb = tr.querySelector('[data-pick]');
        if (cb) cb.onclick = function(e){
          e.stopPropagation();
          var i = S.picked.indexOf(src);
          if (cb.checked){ if (i<0) S.picked.push(src); } else if (i>=0) S.picked.splice(i,1);
          tr.classList.toggle('sel', cb.checked);
          paintSelbar();
        };

        var det = tr.querySelector('[data-detail]');
        if (det) det.onclick = function(e){ e.stopPropagation(); drawer(row); };

        tr.onclick = function(e){
          if (e.target.closest('input,button')) return;
          var i = S.picked.indexOf(src);
          if (i >= 0) S.picked.splice(i,1); else S.picked.push(src);
          tr.classList.toggle('sel', i<0);
          if (cb) cb.checked = i<0;
          paintSelbar();
        };
        tr.onkeydown = function(e){
          if (e.key === 'Enter'){ e.preventDefault(); drawer(row); }
          if (e.key === ' '){ e.preventDefault(); tr.click(); }
        };

        // pilih sel (tanpa tooltip/salin lokasi)
        U.$$('td[data-col]', tr).forEach(function(td){
          td.tabIndex = 0;
          td.onclick = function(e){
            e.stopPropagation();
            var prev = U.$('#d-table td.cell-sel');
            if (prev) prev.classList.remove('cell-sel');
            td.classList.add('cell-sel');
            S.cell = { src: src, col: td.getAttribute('data-col') };
          };
        });
      });
    }
    function paintSelbar(){
      var box = U.$('#d-selbar');
      if (!box) return;
      if (!S.picked.length){ box.innerHTML = ''; box.hidden = true; return; }
      box.hidden = false;
      box.innerHTML = '<span><b>'+S.picked.length+'</b> baris dipilih</span>'+
        '<span class="muted mono">#'+S.picked.slice(0,8).join(', #')+(S.picked.length>8?' …':'')+'</span>'+
        '<span class="right"></span><button class="btn sm ghost" id="d-sel-clear">Bersihkan</button>';
      U.$('#d-sel-clear').onclick = function(){ S.picked = []; S.cell = null; paint(); };
    }

    function drawer(r){
      var html = '<div class="grid c2">'+Object.keys(r).map(function(k){ return '<div class="fld">'+U.esc(k)+'<div class="input" style="background:var(--surface-2)">'+U.esc(r[k])+'</div></div>'; }).join('')+'</div>';
      U.modal('Detail baris (sumber #'+r.source_row+')', html);
    }
  }};
})();