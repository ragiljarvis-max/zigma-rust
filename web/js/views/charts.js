/* view: charts — ECharts + switcher thumbnail + export lengkap */
(function () {
  'use strict';
  window.Views = window.Views || {};
  var S = { type:'bar', metric:'pallet', group:'cell', scope:'group', heat:false, ctrl:null, ds:null, meta:{},
    archiveId:0, prefs:null, cellItems:[] };

  window.Views.charts = { render: function(main, route){
    var param = (route && route.param) || null;
    if (param==='trend'){ S.scope='trend'; S.heat=false; }
    else if (param==='heatmap'){ S.heat=true; S.scope='group'; }
    return Z.requireArchive().then(function(ar){
      main.innerHTML = Z.section('chart','Grafik — '+U.esc(ar.name),'chart-histogram',
        '<div class="row" style="margin-bottom:8px">'+
          '<button class="type-badge" id="c-type"><span id="c-type-thumb"></span><span id="c-type-name">Bar</span> <span class="ico">'+icon('chevron-down')+'</span></button>'+
          '<select class="select" id="c-metric" style="width:auto"><option value="pallet">Pallet</option><option value="dus">Dus</option><option value="rows">Baris</option></select>'+
          '<select class="select" id="c-group" style="width:auto"><option value="cell">per Cell</option><option value="size">per Ukuran</option><option value="brand">per Merek</option></select>'+
          '<select class="select" id="c-scope" style="width:auto"><option value="group">per grup</option><option value="trend">tren periode</option></select>'+
          '<label class="fld" style="flex-direction:row;gap:6px;align-items:center"><input type="checkbox" id="c-heat"> matriks cell x ukuran</label>'+
          '<span id="c-cell-scope"></span>'+
          '<span class="right"></span>'+
          '<button class="btn sm" id="c-png">'+icon('photo')+' PNG</button>'+
          '<button class="btn sm" id="c-png2">'+icon('photo')+' PNG+angka</button>'+
          '<button class="btn sm" id="c-svg">'+icon('download')+' SVG</button>'+
          '<button class="btn sm" id="c-csv">'+icon('download')+' CSV</button>'+
          '<button class="btn sm" id="c-xlsx">'+icon('download')+' XLSX</button>'+
        '</div>'+
        '<div class="chartbox" id="c-box"><div id="chart"></div><div class="fallback"><div class="tblwrap"><table class="dt" id="c-table"></table></div></div></div>'+
        '<p class="muted" id="c-note" style="margin-top:8px"></p>');
      Z.wireSections(main);

      var key = 'zigma-chart-type:'+ar.id;
      var p = (window.KV? KV.get(key) : Promise.resolve(localStorage.getItem(key)));
      S.archiveId = ar.id;
      S.prefs = U.prefsFor(ar.id, 'charts:'+ar.id);
      S.cellItems = [];
      S.prefs.ready().then(function(){
        buildCellScope(ar.id);
        Promise.resolve(p).then(function(v){ if(v) S.type=v; paintType(); return setup(ar); });
      });

      function paintType(){
        var t = chartType(S.type);
        U.$('#c-type-name').textContent = t.label;
        U.$('#c-type-thumb').innerHTML = t.thumb;
      }
      U.$('#c-type').onclick = function(){
        Chart.openTypeMenu(U.$('#c-type'), S.type, function(id){
          S.type=id; paintType(); if(window.KV) KV.set(key,id); try{localStorage.setItem(key,id);}catch(e){}
          if (S.ctrl){ S.ctrl.setType(id); S.meta.chart = chartType(id).label; }
        });
      };
      ['c-metric','c-group','c-scope'].forEach(function(id){ U.$('#'+id).onchange=function(){ S[id.slice(2)]=U.$('#'+id).value; load(); }; });
      U.$('#c-heat').onchange=function(e){ S.heat=e.target.checked; load(); };
      U.$('#c-png').onclick=function(){ S.ctrl&&S.ctrl.exportPNG(); };
      U.$('#c-png2').onclick=function(){ S.ctrl&&S.ctrl.exportPNGWithTable(); };
      U.$('#c-svg').onclick=function(){ S.ctrl&&S.ctrl.exportSVG(); };
      U.$('#c-csv').onclick=function(){ S.ctrl&&S.ctrl.exportCSV(); };
      U.$('#c-xlsx').onclick=function(){ S.ctrl&&S.ctrl.exportXLSX(); };
      window.addEventListener('zigma:retheme', function(){ if(S.ctrl) S.ctrl.refreshTheme(); });
      window.addEventListener('zigma:archive', function(){ if(S.ctrl) S.ctrl.destroy(); });

      function buildCellScope(id){
        return API.get('/archives/'+id+'/cells').then(function(res){
          var sel = (res.selection||[]).slice();
          var items = (res.cells||[]).map(function(c){ return { value:c, label:c, checked: sel.length ? sel.indexOf(c)>=0 : true }; });
          var saved = S.prefs.get('cells', null);
          if (saved && saved.length) items.forEach(function(it){ it.checked = saved.indexOf(it.value)>=0; });
          S.cellItems = items;
          var host = U.$('#c-cell-scope'); if (!host) return;
          host.innerHTML = '';
          U.checkDropdown(host, { label:'Cell', icon:'adjustments', width:280, allLabel:'Semua cell', items:items,
            onChange:function(vals){ S.prefs.set('cells', vals); load(); } });
        }).catch(function(){});
      }
      function cellQ(){
        var vals = S.cellItems.filter(function(i){ return i.checked; }).map(function(i){ return i.value; });
        var parts = ['scope=all'];
        if (vals.length && vals.length < S.cellItems.length) parts.push('cell='+encodeURIComponent(vals.join(',')));
        return parts.join('&');
      }
      function setup(ar){
        if (S.ctrl) { S.ctrl.destroy(); S.ctrl=null; }
        S.ctrl = new Chart.Controller(U.$('#chart'), { type:S.type });
        return S.ctrl.mount().then(load).catch(function(e){
          U.$('#c-box').classList.add('nograph'); U.$('#c-note').textContent='ECharts gagal: '+e.message; load();
        });
      }
      function load(){
        var ar = App.currentArchive(); if(!ar) return Promise.resolve();
        var url;
        var cq = cellQ();
        if (S.heat && S.scope!=='trend') url = '/series?archive='+ar.id+'&'+cq+'&group=cell&by=size&metric='+S.metric;
        else if (S.scope==='trend') url = '/series?'+cq+'&scope=trend&metric='+S.metric;
        else url = '/series?archive='+ar.id+'&'+cq+'&group='+S.group+'&metric='+S.metric;
        return API.get(url).then(function(res){
          var ds;
          if (res.kind==='heatmap'){ ds = { labels:res.x, series:res.series.map(function(s){ return { label:s.label, values:s.values }; }) }; }
          else { ds = { labels:res.labels, series:[{ label:res.metric||S.metric, values:res.values }] }; }
          S.ds = ds;
          S.meta = { chart:chartType(S.type).label, metric:S.metric, group:S.heat?'cell×ukuran':S.scope, by:S.heat?'size':'',
            archive:ar.name, period:U.fmtRange(ar.period_start,ar.period_end).replace(' – ','→'), cell:'' };
          U.$('#c-note').textContent = 'label: '+ds.labels.length+' · seri: '+ds.series.length+' · tipe: '+chartType(S.type).label+' · ikut filter + seleksi';
          if (S.ctrl && S.ctrl.instance){ S.ctrl.setData(ds, S.meta); U.$('#c-box').classList.remove('nograph'); }
          renderFallback(ds);
        }).catch(function(e){ U.toast('series: '+e.message); });
      }
      function renderFallback(ds){
        var head = '<tr><th>'+U.esc(S.metric)+'</th>'+ds.labels.map(function(l){ return '<th class="num">'+U.esc(l)+'</th>'; }).join('')+'</tr>';
        var body = ds.series.map(function(s){ return '<tr><td>'+U.esc(s.label)+'</td>'+s.values.map(function(v){ return '<td class="num">'+U.n0(v)+'</td>'; }).join('')+'</tr>'; }).join('');
        U.$('#c-table').innerHTML = head+body;
      }
    });
  }};
})();