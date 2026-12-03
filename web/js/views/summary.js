/* view: summary - KPI board (bisa diatur), visual, rekap, kualitas data, what-if */
(function () {
  'use strict';
  window.Views = window.Views || {};

  var S = { hp:1, pk:1, chart:null, lastSummary:null, lastRes:null, prefs:null,
    cells:[], cellItems:[], archiveId:0, ckd:null, donutUom:'pallet' };

  var KPI_DEFS = [
    { id:'capacity',  label:'Total Kapasitas', val:function(s){ return s.CapacityPallet; }, uom:'Pallet', sub:'dari parameter', def:'d2' },
    { id:'filled',    label:'Terisi',          val:function(s){ return s.Filled; },         uom:'Pallet', sub:'ikut seleksi', def:'none' },
    { id:'avghp',     label:'Rata - Rata HP',  val:function(s){ return s.AvgHP; },   uom:'Pallet', sub:function(s){ return 'penuh '+U.nf(s.AvgHP,4); }, def:'none' },
    { id:'avgpickup', label:'Rata - Rata Pengambilan', val:function(s){ return s.AvgPickup; }, uom:'Pallet', sub:'per periode', def:'none' },
    { id:'available', label:'Kapasitas Tersedia', val:function(s){ return s.Available; }, uom:'Pallet', sub:'pallet', def:'d2' },
    { id:'days',      label:'Estimasi Penuh',  val:function(s){ return s.Days; }, uom:'Hari', sub:'hari', def:'d2' },
    { id:'net',       label:'Pemasukan Bersih',val:function(s){ return s.Net; }, uom:'Pallet', sub:'HP - pengambilan', def:'d2' },
    { id:'totalrows', label:'Total Baris',     val:function(s){ return s.TotalRows; }, uom:'baris',
      sub:function(s){ return 'baris data '+U.n0(s.Rows); }, def:'none' },
    { id:'occupancy', label:'Okupansi',        val:function(s){ return s.Occupancy; }, uom:'%',
      sub:function(s){ var o=Number(s.Occupancy||0); return o>=85?'hampir penuh':(o>=60?'cukup padat':'longgar'); },
      tone:function(s){ var o=Number(s.Occupancy||0); return o>=85?'danger':(o>=60?'warn':'ok'); }, def:'d2' }
  ];
  var CAP_UNKNOWN_IDS = ['capacity','available','occupancy','days'];

  window.Views.summary = { render: function(main){
    return Z.requireArchive().then(function(){
      var ar = App.archiveFor('kpi');
      if (!ar) throw new Error('Belum ada arsip. Import dulu.');
      S.archiveId = ar.id;
      S.prefs = U.prefsFor(ar.id, 'summary:'+ar.id);
      S.cells = []; S.cellItems = []; S.fx = {};
      S.donutUom = S.prefs.get('donutUom', 'pallet');

      return S.prefs.ready().then(function(){
        main.innerHTML = sectionsHTML(ar);
        Z.wireSections(main);
        wireSim();
        return Promise.all([loadCells(ar.id)]).then(buildCellScope).then(function(){
          Z.sectionPicker(main, 'kpi', function(){ Router.render(); });
          Z.sectionPicker(main, 'sizes', function(){ Router.render(); });
          wireHeaders(main); // setelah picker: picker mengosongkan .right
          return run();
        });
      });
    });
  }};

  function sectionsHTML(ar){
    return Z.section('kpi','KPI - '+U.esc(ar.name),'report-analytics',
        '<div class="row" style="margin-bottom:10px"><span id="s-cell-scope"></span>'+
          '<span class="right"></span><span class="muted" id="s-scope-note"></span></div>'+
        '<div class="kpis" id="s-kpis"></div>'+
        '<p class="muted" id="s-sentence" style="margin-top:12px"></p>', false,
        U.fmtRange(ar.period_start, ar.period_end)) +
      Z.section('vis','Visual kapasitas','chart-histogram',
        '<div class="grid c3">'+
          '<div class="panel"><header>'+icon('target')+' <b>Okupansi</b></header><div class="body" style="padding:0"><div id="s-gauge" style="height:230px"></div></div></div>'+
          '<div class="panel"><header id="s-donut-head" style="cursor:pointer" title="Klik untuk switch Komposisi pallet / Komposisi dus">'+icon('chart-pie')+' <b>Komposisi <span id="s-donut-uom">pallet</span></b></header><div class="body" style="padding:0"><div id="s-donut" style="height:230px"></div></div></div>'+
          '<div class="panel"><header>'+icon('chart-bar')+' <b>Kapasitas vs terisi</b></header><div class="body" style="padding:0"><div id="s-bars" style="height:230px"></div></div></div>'+
        '</div>', false) +
      Z.section('sizes','Rekap per ukuran','table',
        '<div class="tblwrap"><table class="dt wide" id="s-sizes"><thead><tr>'+
          '<th>Ukuran</th><th class="num">Baris data</th><th class="num">Pallet</th><th class="num">Dus</th>'+
          '<th class="num">Share pallet %</th><th class="num">Share dus %</th>'+
          '<th class="num">Alokasi %</th><th class="num">Alokasi baris</th>'+
          '<th class="num">Pallet/baris</th><th class="num">Baris terpakai</th>'+
          '<th class="num">Kapasitas pallet</th><th class="num">Kapasitas dus</th></tr></thead><tbody></tbody>'+
          '<tfoot></tfoot></table></div>'+
        '<p class="muted" style="margin-top:8px">Kapasitas pallet = baris cell×ukuran × pallet/baris · '+
          'Kapasitas dus = kapasitas pallet × standar isi · Baris terpakai = pallet ÷ pallet/baris · '+
          'Okupansi = dus terisi ÷ kapasitas dus.</p>', false) +
      Z.section('quality','Kualitas data','alert-triangle',
        '<div class="kpis" id="s-quality"></div>'+
        '<div class="row" style="margin-top:10px"><span class="muted" id="s-mm-note"></span>'+
          '<span class="right"></span><button class="btn sm" id="s-mm-open">'+icon('table')+' Lihat di Data & Mutasi</button></div>'+
        '<div id="s-mm-box" style="margin-top:10px"></div>', false) +
      Z.section('sim','Simulasi (what-if)','wand',
        '<div class="row">'+
          '<label class="fld" style="flex-direction:row;gap:8px;align-items:center">Faktor avg HP '+
            '<input type="range" id="s-hp" min="0.5" max="1.5" step="0.05" value="1"> <span id="s-hp-v" class="mono">1,00x</span></label>'+
          '<label class="fld" style="flex-direction:row;gap:8px;align-items:center">Faktor pengambilan '+
            '<input type="range" id="s-pk" min="0" max="1.5" step="0.05" value="1"> <span id="s-pk-v" class="mono">1,00x</span></label>'+
          '<button class="btn sm ghost" id="s-reset">'+icon('refresh')+' Reset</button>'+
          '<span class="right"></span>'+
          '<button class="btn sm" id="s-xlsx">'+icon('download')+' XLSX</button>'+
          '<button class="btn sm" id="s-csv">'+icon('download')+' CSV</button>'+
        '</div>'+
        '<p class="muted" id="s-sim-note" style="margin-top:8px"></p>', false);
  }

  function wireHeaders(main){
    var right = U.$('[data-sec="kpi"] .right', main);
    if (!right) return;
    if (!U.$('#s-gear-host', right)){
      right.insertAdjacentHTML('beforeend', '<span id="s-gear-host" style="display:inline-block;margin-left:6px"></span>');
    }
    rebuildGear();
  }

  function rebuildGear(){
    var host = U.$('#s-gear-host'); if (!host) return;
    var hidden = S.prefs.get('hidden', []);
    host.innerHTML = '';
    // ikon mata saja (tanpa label/counter); keterangan di tooltip.
    U.checkDropdown(host, {
      label:'Tampilkan', icon:'eye', width:260, iconOnly:true,
      items: KPI_DEFS.map(function(k){ return { value:k.id, label:k.label, checked: hidden.indexOf(k.id) < 0 }; }),
      onChange: function(vals){
        S.prefs.set('hidden', KPI_DEFS.map(function(k){ return k.id; }).filter(function(id){ return vals.indexOf(id) < 0; }));
        if (S.lastSummary) paintKpis(S.lastSummary);
      }
    });
  }

  function loadCells(id){
    return API.get('/archives/'+id+'/cells').then(function(res){
      S.cells = res.cells || [];
      var sel = (res.selection || []).slice();
      S.cellItems = S.cells.map(function(c){ return { value:c, label:c, checked: sel.length ? sel.indexOf(c) >= 0 : true }; });
    }).catch(function(){ S.cells = []; S.cellItems = []; });
  }
  function buildCellScope(){
    var saved = S.prefs.get('cells', null);
    if (saved && saved.length) S.cellItems.forEach(function(it){ it.checked = saved.indexOf(it.value) >= 0; });
    var host = U.$('#s-cell-scope'); if (!host) return;
    host.innerHTML = '';
    S.ckd = U.checkDropdown(host, {
      label:'Cell', icon:'adjustments', width:280, allLabel:'Semua cell',
      items: S.cellItems,
      onChange: function(vals){ S.prefs.set('cells', vals); updateScopeNote(); run(); }
    });
    updateScopeNote();
  }
  function updateScopeNote(){
    var n = S.cellItems.filter(function(i){ return i.checked; }).length;
    var note = U.$('#s-scope-note');
    if (note) note.textContent = (n === 0 || n === S.cellItems.length) ? 'semua cell' : (n+' cell dipilih');
  }
  function scopeQuery(){
    var vals = S.cellItems.filter(function(i){ return i.checked; }).map(function(i){ return i.value; });
    var q = { scope:'all' };
    if (vals.length && vals.length < S.cellItems.length) q.cell = vals.join(',');
    return q;
  }

  function roundMode(id, def){ return S.prefs.get('round:'+id, def||'none'); }
  function paintKpis(s){
    var hidden = S.prefs.get('hidden', []);
    var shown = KPI_DEFS.filter(function(k){ return hidden.indexOf(k.id) < 0; });
    var host = U.$('#s-kpis'); if (!host) return;
    host.innerHTML = shown.map(function(k){
      var mode = roundMode(k.id, k.def);
      var unknown = !s.CapacityKnown && CAP_UNKNOWN_IDS.indexOf(k.id) >= 0;
      var disp = unknown ? '-' : U.numFmt(k.val(s), mode);
      var sub = typeof k.sub === 'function' ? k.sub(s) : k.sub;
      if (unknown) sub = 'parameter belum diisi';
      var tone = k.tone ? k.tone(s) : '';
      var opts = U.NUM_MODES.map(function(m){ return '<option value="'+m.id+'"'+(m.id===mode?' selected':'')+'>'+U.esc(m.label)+'</option>'; }).join('');
      return '<div class="kpi'+(tone?' tone-'+tone:'')+'" data-kpi="'+k.id+'">'+
        '<select class="kpi-round" data-round="'+k.id+'" title="Pembulatan nilai" aria-label="Pembulatan '+U.esc(k.label)+'">'+opts+'</select>'+
        '<div class="label">'+U.esc(k.label)+'</div>'+
        '<div class="value">'+disp+(k.uom&&!unknown?' <span class="uom">'+U.esc(k.uom)+'</span>':'')+'</div>'+
        (sub?('<div class="sub">'+U.esc(sub)+'</div>'):'')+'</div>';
    }).join('') || '<div class="empty" style="grid-column:1/-1">'+icon('x')+'<div>Semua KPI disembunyikan. Buka gear untuk memunculkan.</div></div>';
    U.$$('.kpi-round', host).forEach(function(sel){
      sel.onchange = function(){ S.prefs.set('round:'+sel.getAttribute('data-round'), sel.value); paintKpis(S.lastSummary); };
    });
  }
  function kpiCard(label, value, sub, tone){
    return '<div class="kpi'+(tone?' tone-'+tone:'')+'"><div class="label">'+label+'</div>'+
      '<div class="value">'+value+'</div>'+(sub?('<div class="sub">'+sub+'</div>'):'')+'</div>';
  }
  function sentence(s, res){
    if (!s.CapacityKnown){
      return 'Kapasitas belum diketahui — isi total baris per cell × ukuran serta pallet/baris. '+
        'Terisi '+U.numFmt(s.Filled,'none')+' pallet dari '+U.n0(res.row_count||0)+' baris.';
    }
    return 'Kapasitas '+U.numFmt(s.CapacityPallet,'d2')+' pallet; terisi '+U.numFmt(s.Filled,'none')+' pallet ('+U.numFmt(s.Occupancy,'d2')+'%); '+
      'tersedia '+U.numFmt(s.Available,'d2')+' pallet; estimasi penuh '+U.numFmt(s.Days,'d2')+' hari; '+
      U.n0(s.Mismatch)+' baris mismatch dari '+U.n0(res.row_count||0)+' baris.';
  }

  function run(){
    var q = scopeQuery();
    q.avg_hp_mult = S.hp!==1?S.hp:'';
    q.pickup_mult = S.pk!==1?S.pk:'';
    return API.get('/archives/'+S.archiveId+'/summary'+Z.q(q)).then(function(res){
      var s = res.summary||{};
      S.lastSummary = s; S.lastRes = res;
      paintKpis(s);
      U.$('#s-sentence').textContent = sentence(s, res);
      paintSizes(s);
      paintQuality(s, res);
      if (window.Chart && Chart.load) Chart.load().then(function(){ paintCharts(s); }).catch(function(){});
      else paintCharts(s);
      U.$('#s-sim-note').textContent = res.whatif
        ? 'Simulasi aktif - angka KPI mengikuti faktor di atas.'
        : 'Nilai asli (tanpa simulasi).';
    }).catch(function(e){ U.toast('Ringkasan gagal: '+e.message, 'err'); });
  }

  function paintSizes(s){
    var body = U.$('#s-sizes tbody'), foot = U.$('#s-sizes tfoot');
    if (!body) return;
    var sizes = s.Sizes||[];
    body.innerHTML = sizes.map(function(r){
      var badge = r.Canonical ? '' : ' <span class="badge warn" title="Ukuran di luar 5 standar">baru</span>';
      return '<tr><td><b>'+U.esc(r.Size)+'</b>'+badge+'</td>'+
        '<td class="num">'+U.n0(r.Rows)+'</td><td class="num">'+U.n0(r.Pallets)+'</td>'+
        '<td class="num">'+U.n0(r.Dus)+'</td>'+
        '<td class="num">'+U.nf(r.SharePallet,2)+'</td><td class="num">'+U.nf(r.ShareDus,2)+'</td>'+
        '<td class="num">'+U.nf(r.RowAlloc,2)+'</td><td class="num">'+U.nf(r.AllocRows,2)+'</td>'+
        '<td class="num">'+U.n0(r.PalletsPerRow)+'</td><td class="num">'+U.nf(r.UsedRows,2)+'</td>'+
        '<td class="num">'+U.nf(r.CapacityPallet,2)+'</td><td class="num">'+U.nf(r.CapacityDus,2)+'</td></tr>';
    }).join('') || '<tr><td colspan="12" class="tbl-empty">Tidak ada data ukuran.</td></tr>';
    var tot = sizes.reduce(function(a,r){
      a.rows+=(r.Rows||0); a.pal+=(r.Pallets||0); a.dus+=(r.Dus||0);
      a.alloc+=(r.AllocRows||0); a.used+=(r.UsedRows||0);
      a.cap+=(r.CapacityPallet||0); a.capDus+=(r.CapacityDus||0); return a;
    }, {rows:0,pal:0,dus:0,alloc:0,used:0,cap:0,capDus:0});
    if (foot) foot.innerHTML = '<tr><td>Total</td>'+
      '<td class="num">'+U.n0(tot.rows)+'</td><td class="num">'+U.n0(tot.pal)+'</td><td class="num">'+U.n0(tot.dus)+'</td>'+
      '<td class="num">100,00</td><td class="num">100,00</td><td class="num">100,00</td>'+
      '<td class="num">'+U.nf(tot.alloc,2)+'</td><td class="num"></td><td class="num">'+U.nf(tot.used,2)+'</td>'+
      '<td class="num">'+U.nf(tot.cap,2)+'</td><td class="num">'+U.nf(tot.capDus,2)+'</td></tr>';
  }

  function paintQuality(s, res){
    var box = U.$('#s-quality'); if (!box) return;
    var total = res.row_count||0;
    var pct = Number(res.mismatch_pct||0);
    box.innerHTML = [
      kpiCard('Baris mismatch', U.n0(s.Mismatch), 'dari '+U.n0(total)+' baris', s.Mismatch?'danger':'ok'),
      kpiCard('Persentase', U.nf(pct,2)+'%', pct>0?'perlu ditelusuri':'bersih', pct>0?'warn':'ok'),
      kpiCard('Total baris', U.n0(total), 'setelah filter'),
      kpiCard('Ukuran terpakai', U.n0((s.Sizes||[]).filter(function(r){return r.Pallets>0;}).length),
        'dari '+(s.Sizes||[]).length+(s.OtherSizes?(' · '+s.OtherSizes+' non-standar'):''))
    ].join('');
    var mm = res.mismatches||[];
    var info = U.$('#s-mm-note');
    if (info) info.textContent = mm.length ? ('Menampilkan '+mm.length+' mismatch pertama.') : 'Tidak ada baris mismatch.';
    var table = U.$('#s-mm-box');
    if (table){
      table.innerHTML = mm.length
        ? '<div class="tblwrap" style="max-height:260px"><table class="dt compact" id="s-mm-table"><thead><tr>'+
            '<th class="num">Baris</th><th>Cell</th><th>Item</th><th>Lot</th><th>Ukuran</th>'+
            '<th class="num">File</th><th class="num">Hitung</th><th class="num">Selisih</th>'+
          '</tr></thead><tbody>'+mm.map(function(r){
            return '<tr class="mismatch" data-src="'+r.source_row+'"><td class="num">'+r.source_row+'</td><td>'+U.esc(r.cell)+'</td>'+
              '<td>'+U.esc(r.item_name)+'</td><td>'+U.esc(r.lot)+'</td><td>'+U.esc(r.size)+'</td>'+
              '<td class="num">'+U.n0(r.saldo_file)+'</td><td class="num">'+U.n0(r.saldo_calc)+'</td>'+
              '<td class="num">'+U.n0(r.delta)+'</td></tr>';
          }).join('')+'</tbody></table></div>'
        : '';
    }
    var open = U.$('#s-mm-open');
    if (open) open.onclick = function(){ Router.go('data'); };
  }

  function paintCharts(s){
    if (!window.echarts) return;
    var T = window.zigmaChartTheme ? window.zigmaChartTheme() : {};
    var axisCommon = {
      axisLine:{ lineStyle:{ color:T.line } },
      axisLabel:{ color:T.muted, fontSize:10, fontFamily:T.font },
      splitLine:{ lineStyle:{ color:T.line, opacity:.5 } }
    };
    if (!S.chart) S.chart = {};
    var el = U.$('#s-gauge');
    if (el){
      if (S.chart.gauge) S.chart.gauge.dispose();
      S.chart.gauge = echarts.init(el);
      var occ = Math.max(0, Math.min(100, Number(s.Occupancy||0)));
      var col = occ>=85 ? T.danger : (occ>=60 ? T.warn : T.accent);
      S.chart.gauge.setOption({
        animationDuration: 900, animationEasing: 'cubicOut',
        series:[{ type:'gauge', startAngle:220, endAngle:-40, min:0, max:100, radius:'94%',
          progress:{ show:true, width:14, roundCap:true,
            itemStyle:{ color:col, shadowBlur:14, shadowColor:col } },
          axisLine:{ lineStyle:{ width:14, color:[[1, T.line]] } },
          pointer:{ show:false }, axisTick:{ show:false }, splitLine:{ show:false }, axisLabel:{ show:false }, anchor:{ show:false },
          title:{ fontSize:11, color:T.muted, offsetCenter:[0,'30%'] },
          detail:{ fontSize:28, fontWeight:800, color:col, offsetCenter:[0,'0%'], formatter:function(v){ return v.toFixed(2)+'%'; } },
          data:[{ value:Number(occ.toFixed(2)), name:'okupansi' }] }] });
    }
    var dn = U.$('#s-donut');
    if (dn){
      var head = U.$('#s-donut-head'), uomEl = U.$('#s-donut-uom');
      if (head && !head.onclick){
        head.onclick = function(){
          S.donutUom = (S.donutUom === 'pallet') ? 'dus' : 'pallet';
          S.prefs.set('donutUom', S.donutUom);
          if (S.lastSummary) paintCharts(S.lastSummary);
        };
      }
      if (uomEl) uomEl.textContent = S.donutUom;
      if (S.chart.donut) S.chart.donut.dispose();
      S.chart.donut = echarts.init(dn);
      var isDus = S.donutUom === 'dus';
      S.chart.donut.setOption({
        animationDuration: 900, animationEasing: 'cubicOut', animationDelay: function(i){ return i*70; },
        tooltip:{ trigger:'item', formatter:'{b}: {c} '+(isDus?'dus':'pallet')+' ({d}%)' },
        legend:{ bottom:0, icon:'circle', textStyle:{ fontSize:10, color:T.muted } },
        series:[{ type:'pie', radius:['46%','70%'], center:['50%','46%'], avoidLabelOverlap:true,
          padAngle:2,
          itemStyle:{ borderColor:T.surface, borderWidth:2, borderRadius:6, shadowBlur:8, shadowColor:'rgba(0,0,0,.12)' },
          label:{ show:false }, labelLine:{ show:false },
          emphasis:{ scale:true, scaleSize:6, itemStyle:{ shadowBlur:16, shadowColor:'rgba(0,0,0,.22)' } },
          data:(s.Sizes||[]).map(function(r){ return { name:r.Size, value: isDus ? (r.Dus||0) : (r.Pallets||0) }; }) }] });
    }
    var br = U.$('#s-bars');
    if (br){
      if (S.chart.bars) S.chart.bars.dispose();
      S.chart.bars = echarts.init(br);
      var sizes = (s.Sizes||[]).map(function(r){ return r.Size; });
      S.chart.bars.setOption({
        animationDuration: 800, animationEasing: 'cubicOut', animationDelay: function(i){ return i*50; },
        tooltip:{ trigger:'axis', axisPointer:{ type:'shadow' } },
        legend:{ bottom:0, icon:'roundRect', textStyle:{ fontSize:10, color:T.muted } },
        grid:{ left:8, right:8, top:10, bottom:34, containLabel:true },
        xAxis:{ type:'category', data:sizes, axisLine:axisCommon.axisLine, axisLabel:axisCommon.axisLabel },
        yAxis:{ type:'value', splitLine:axisCommon.splitLine, axisLabel:axisCommon.axisLabel },
        series:[
          { name:'Kapasitas', type:'bar', data:(s.Sizes||[]).map(function(r){ return +(r.CapacityPallet||0).toFixed(2); }),
            itemStyle:{ color:T.line, borderRadius:[4,4,0,0] }, barMaxWidth:16, barGap:'20%' },
          { name:'Terisi', type:'bar', data:(s.Sizes||[]).map(function(r){ return +(r.Pallets||0); }),
            itemStyle:{ color:T.accent, borderRadius:[4,4,0,0], shadowBlur:10, shadowColor:T.accent },
            barMaxWidth:16 }
        ] });
    }
  }

  function wireSim(){
    U.$('#s-hp').oninput = function(e){ S.hp=Number(e.target.value); U.$('#s-hp-v').textContent=U.nf(S.hp,2)+'x'; run(); };
    U.$('#s-pk').oninput = function(e){ S.pk=Number(e.target.value); U.$('#s-pk-v').textContent=U.nf(S.pk,2)+'x'; run(); };
    U.$('#s-reset').onclick = function(){
      S.hp=1; S.pk=1; U.$('#s-hp').value=1; U.$('#s-pk').value=1;
      U.$('#s-hp-v').textContent='1,00x'; U.$('#s-pk-v').textContent='1,00x'; run();
    };
    U.$('#s-xlsx').onclick = function(){ window.open('/api/v1/export.xlsx?archive='+S.archiveId,'_blank'); };
    U.$('#s-csv').onclick = function(){ window.open('/api/v1/export.csv?archive='+S.archiveId,'_blank'); };
    window.addEventListener('zigma:theme', function(){ if (S.lastSummary) paintCharts(S.lastSummary); });
    window.addEventListener('resize', function(){
      if (!S.chart) return;
      Object.keys(S.chart).forEach(function(k){ try { S.chart[k].resize(); } catch(e){} });
    });
  }
})();
