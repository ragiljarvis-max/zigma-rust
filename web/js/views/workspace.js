/* view: workspace — Sheet tabs BEFORE → PERHITUNGAN → AFTER (rumus + salin) */
(function () {
  'use strict';
  window.Views = window.Views || {};
  var K_MODE='zigma-ws-mode', K_TAB='zigma-ws-tab';
  var S = { mode:'tabs', tab:'before', mounted:{ before:true, after:true, calc:true }, data:{}, prefs:null };

  var TAB_LABEL = { before:'BEFORE', calc:'PERHITUNGAN', after:'AFTER' };
  var TAB_KEYS = ['before','calc','after'];

  // 32 kolom layout v1 (urutan sama dengan importer.LayoutV1) + label header.
  var COLS = [
    ['io_id','Io Id'],['unit','Nama Unit'],['cell','Nama Cell'],['io_value','Io Value'],
    ['sub_io_id','Sub Io Id'],['at_id','At Id'],['item_code','Item Code'],['item_name','Item Name'],
    ['tag_no','Tag No'],['brand','M'],['tile_type','T'],['size','Ukuran'],['lot','Lot Number'],
    ['saldo_awal','Saldo Awal'],['receipt','Receipt Hasil Produksi'],['inter_org_in','Inter Org In'],
    ['inter_org_out','Inter Org Out'],['issuing','Issuing'],['hasil_produksi','Hasil Produksi'],
    ['koreksi_hp','Koreksi Hasil Produksi'],['pemakaian','Pemakaian Produksi'],
    ['koreksi_pemakaian','Koreksi Pemakaian Produksi'],['transfer_hp','Transfer Hasil Produksi'],
    ['bpb','Bpb'],['bpr','Bpr'],['adjustment','Adjustment'],['spb','Spb'],['tac_in','Tac In'],
    ['tac_out','Tac Out'],['ship_confirm','Ship Confirm'],['other','Other'],['saldo_akhir_file','Saldo Akhir']
  ];
  // kolom AFTER (hasil olahan) — pakai urutan UI data-mutasi
  var AFTER_COLS = [
    ['cell','Nama Cell'],['item_name','Item Name'],['brand','M'],['lot','Lot'],['saldo_awal','Saldo Awal'],
    ['hasil_produksi','Hasil Produksi'],['spb','Spb'],['tac_in','Tac In'],['tac_out','Tac Out'],
    ['saldo_akhir','Saldo Akhir'],['total_pallet','Total P']
  ];

  window.Views.workspace = { render: function(main){
    return Z.requireArchive().then(function(){
      var ar = App.archiveFor('ws');
      if (!ar) throw new Error('Belum ada arsip. Import dulu.');
      S.mounted = { before:true, after:true, calc:true };
      S.data = {}; 
      S.prefs = U.prefsFor(ar.id, 'workspace:'+ar.id);
      try { S.mode = localStorage.getItem(K_MODE) || 'tabs'; } catch(e){}
      try { S.tab = localStorage.getItem(K_TAB) || 'before'; } catch(e){}
      if (['snippet','focus','tiled','tabs'].indexOf(S.mode) < 0) S.mode='tabs';
      if (['before','calc','after'].indexOf(S.tab) < 0) S.tab='before';

      return S.prefs.ready().then(function(){
        main.innerHTML = Z.section('ws','Workspace — '+U.esc(ar.name),'layout-columns',
          '<div class="row" style="margin-bottom:8px">'+
            '<select class="select" id="w-mode" style="width:auto">'+
              '<option value="tabs">Sheet tabs</option><option value="snippet">Snippet all</option>'+
              '<option value="focus">Focus one</option><option value="tiled">Tiled</option></select>'+
            '<span id="w-cols-host"></span>'+
            '<span class="muted" id="w-cols-note"></span>'+
            '<span class="right"></span><span class="muted" id="w-dom"></span>'+
          '</div>'+
          '<div class="tabs" id="w-tabs" hidden></div>'+
          '<div id="w-panels" class="grid c3"></div>', false, U.fmtRange(ar.period_start, ar.period_end));
        Z.wireSections(main);

        U.$('#w-mode').value = S.mode;
        U.$('#w-mode').onchange=function(e){
          S.mode=e.target.value;
          try { localStorage.setItem(K_MODE, S.mode); } catch(err){}
          paint();
        };
        buildColToggle();

        return Promise.all([
          API.get('/archives/'+ar.id+'/before').then(function(r){ S.data.before=r; }),
          API.get('/archives/'+ar.id+'/rows').then(function(r){ S.data.after=r; }),
          API.get('/archives/'+ar.id+'/summary').then(function(r){ S.data.calc=r; })
        ]).then(function(){
          paint();
          Z.sectionPicker(main, 'ws', function(){ Router.render(); });
        });
      });
    });

    // ── kolom hide/show (persist di prefs DB) ──
    function visibleCols(){
      var hidden = S.prefs.get('hiddenCols', []);
      return COLS.filter(function(c){ return hidden.indexOf(c[0]) < 0; });
    }
    function buildColToggle(){
      var host = U.$('#w-cols-host'); if (!host) return;
      host.innerHTML = '';
      var hidden = S.prefs.get('hiddenCols', []);
      var items = COLS.map(function(c){ return { value:c[0], label:c[1], checked: hidden.indexOf(c[0]) < 0 }; });
      U.checkDropdown(host, { label:'Kolom', icon:'layout-columns', width:300, allLabel:'32 kolom', items:items,
        onChange:function(vals){
          S.prefs.set('hiddenCols', COLS.map(function(c){return c[0];}).filter(function(k){ return vals.indexOf(k)<0; }));
          updateColNote();
          if (S.mode==='tabs') fill(S.tab); else ['before','after'].forEach(fill);
        } });
      updateColNote();
    }
    function updateColNote(){
      var n = visibleCols().length;
      var note = U.$('#w-cols-note');
      if (note) note.textContent = n+' dari '+COLS.length+' kolom';
    }

    function panel(key, title){
      var min = !S.mounted[key];
      return '<section class="panel'+(min?' min':'')+'" data-panel="'+key+'">'+
        '<header>'+icon(key==='before'?'file-spreadsheet':(key==='after'?'table':'report-analytics'))+' <b>'+title+'</b>'+
        '<span class="right"></span><span class="muted" data-snippet="'+key+'"></span>'+
        '<button class="btn sm ghost" data-min="'+key+'" aria-label="Ringankan panel">'+icon(min?'plus':'minus')+'</button></header>'+
        '<div class="body" data-body="'+key+'"></div></section>';
    }

    function paint(){
      var wrap = U.$('#w-panels'); if(!wrap) return;
      var tabsEl = U.$('#w-tabs');

      if (S.mode === 'tabs'){
        tabsEl.hidden = false;
        tabsEl.innerHTML = TAB_KEYS.map(function(k){
          return '<span class="tab'+(S.tab===k?' on':'')+'" data-tab="'+k+'" role="tab" tabindex="'+(S.tab===k?'0':'-1')+'">'+TAB_LABEL[k]+'</span>';
        }).join('');
        U.$$('[data-tab]', tabsEl).forEach(function(t){
          t.onclick=function(){
            S.tab = t.getAttribute('data-tab');
            try { localStorage.setItem(K_TAB, S.tab); } catch(e){}
            paint();
          };
          t.onkeydown=function(e){
            var keys=TAB_KEYS;
            var i=TAB_KEYS.indexOf(S.tab);
            if (e.key==='ArrowRight'){ S.tab=keys[(i+1)%3]; e.preventDefault(); paint(); }
            if (e.key==='ArrowLeft'){ S.tab=keys[(i+2)%3]; e.preventDefault(); paint(); }
          };
        });
        renderKeys([S.tab], true);
      } else {
        tabsEl.hidden = true;
        var keys = S.mode==='focus' ? ['after'] : ['before','after','calc'];
        renderKeys(keys, false);
      }
      var dom = document.getElementsByTagName('*').length;
      U.$('#w-dom').textContent = 'DOM: '+dom+' node · mounted: '+Object.keys(S.mounted).filter(function(k){return S.mounted[k];}).join(', ');
    }

    function renderKeys(keys, force){
      var wrap = U.$('#w-panels');
      wrap.className = S.mode==='tiled' ? 'grid c3' : 'grid';
      wrap.innerHTML = keys.map(function(k){ return panel(k, TAB_LABEL[k]); }).join('');
      U.$$('[data-min]', wrap).forEach(function(b){
        b.onclick=function(){
          var k=b.getAttribute('data-min');
          S.mounted[k]=!S.mounted[k];
          if (S.mode==='tabs' && !S.mounted[k]) S.mounted[k]=true;
          paint();
        };
      });
      keys.forEach(function(k){ if (force || S.mounted[k]) fill(k); });
    }

    function fill(key){
      var box = U.$('[data-body="'+key+'"]'); if(!box) return;
      var snip = U.$('[data-snippet="'+key+'"]');

      if (S.mode==='snippet'){
        var n = key==='before'?(S.data.before&&S.data.before.total||0):(key==='after'?(S.data.after&&S.data.after.total||0):(S.data.calc&&S.data.calc.row_count||0));
        box.innerHTML = '<div class="empty">'+icon('table')+'<div>'+U.n0(n)+' baris (snippet — tanpa DOM baris).</div></div>';
        if(snip) snip.textContent = U.n0(n)+' baris';
        return;
      }

      if (key==='calc'){
        var s = (S.data.calc&&S.data.calc.summary)||{};
        var rows = [
          ['Total Kapasitas',U.nf(s.CapacityPallet,2)],['Terisi',U.n0(s.Filled)],
          ['Tersedia',U.nf(s.Available,2)],['Estimasi Hari',U.nf(s.Days,4)],
          ['Okupansi',U.pct(s.Occupancy)]
        ];
        box.innerHTML = '<div class="tblwrap"><table class="dt" data-fxsheet="PERHITUNGAN"><tbody>'+
          rows.map(function(r,i){
            return '<tr data-fxrow="'+(i+2)+'"><td>'+r[0]+'</td><td class="num">'+r[1]+'</td></tr>';
          }).join('')+'</tbody></table></div>';
        if(snip) snip.textContent = (S.data.calc&&S.data.calc.row_count)||'';
        return;
      }

      var res = key==='before'?S.data.before:S.data.after;
      var rows = (res&&res.rows)||[];
      var sheet = key==='before' ? 'BEFORE' : 'AFTER';
      var cols = key==='before' ? visibleCols() : AFTER_COLS;
      box.innerHTML = '<div class="tblwrap"><table class="dt wide"><thead><tr>'+
        cols.map(function(c){return '<th>'+U.esc(c[1])+'</th>';}).join('')+'</tr></thead><tbody>'+
        rows.slice(0,300).map(function(r){
          return '<tr class="'+(r.mismatch?'mismatch':'')+'">'+
            cols.map(function(c){ return '<td data-field="'+c[0]+'" tabindex="0">'+U.esc(r[c[0]]==null?'':r[c[0]])+'</td>'; }).join('')+'</tr>';
        }).join('')+'</tbody></table></div>';
      if(snip) snip.textContent = rows.length+' baris';
      wireCellSelect(box);
    }

    // klik sel → seleksi saja (tanpa tooltip/salin lokasi)
    function wireCellSelect(scope){
      U.$$('tbody td[data-field]', scope).forEach(function(td){
        td.addEventListener('click', function(){
          var prev = U.$('.ws-cell-sel'); if (prev) prev.classList.remove('ws-cell-sel');
          td.classList.add('ws-cell-sel');
        });
      });
    }
  }};
})();
