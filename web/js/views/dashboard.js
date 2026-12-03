/* view: dashboard */
(function () {
  'use strict';
  window.Views = window.Views || {};
  window.Views.dashboard = { render: function(main){
    main.innerHTML = '<div class="grid c2"><div class="card"><div class="card-b"><div class="skeleton" style="width:40%"></div></div></div></div>';
    return Z.ensureArchives().then(function(){
      var ars = App.archivesOf('archive');
      var folders = App.archivesOf('folder');
      var cur = App.currentArchive();
      var html = '';
      html += Z.section('ov', 'Ringkasan', 'dashboard',
        '<div class="kpis">'+
          kpi('Arsip aktif', U.n0(ars.length))+
          kpi('Folder', U.n0(folders.length))+
          kpi('Arsip aktif dipilih', cur?U.esc(cur.name):'—', cur?U.fmtRange(cur.period_start,cur.period_end):'')+
          kpi('Total baris', cur?U.n0(cur.row_count):'—')+
        '</div>');
      var actions = '<div class="row">'+
        '<button class="btn primary" data-go="import">'+icon('file-upload')+' Import</button>'+
        '<button class="btn" data-go="archives">'+icon('folders')+' Arsip</button>'+
        '<button class="btn" data-go="data">'+icon('table')+' Data</button>'+
        '<button class="btn" data-go="summary">'+icon('report-analytics')+' Ringkasan</button>'+
        '<button class="btn" data-go="charts">'+icon('chart-histogram')+' Grafik</button>'+
      '</div>';
      html += Z.section('quick', 'Mulai cepat', 'wand', actions);
      html += '<div id="dash-kpi"></div>';
      html += '<div id="dash-audit"></div>';
      main.innerHTML = html;
      Z.wireSections(main);
      U.$$('[data-go]', main).forEach(function(b){ b.onclick=function(){ Router.go(b.getAttribute('data-go')); }; });

      if (cur){
        API.get('/archives/'+cur.id+'/summary').then(function(res){
          var s = res.summary || {};
          U.$('#dash-kpi').innerHTML = Z.section('kpi', 'KPI arsip: '+cur.name, 'report-analytics',
            '<div class="kpis">'+
              kpi('Total Kapasitas (Pallet)', U.nf(s.CapacityPallet,2),'dihitung')+
              kpi('Terisi (Pallet)', U.n0(s.Filled),'ikut seleksi')+
              kpi('Estimasi Penuh (Hari)', U.nf(s.Days,4),'hitung penuh')+
              kpi('Okupansi', U.pct(s.Occupancy),'dus')+
            '</div>');
          Z.wireSections(U.$('#dash-kpi'));
        }).catch(function(){});
      }
      API.get('/audit').then(function(res){
        var list = (res.audit||[]).slice(0,8);
        var rows = list.map(function(a){ return '<tr><td>'+U.esc(a.time||a.created_at||'')+'</td><td>'+U.esc(a.entity||'')+'</td><td>'+U.esc(a.field||a.action||'')+'</td><td>'+U.esc(a.new_value||'')+'</td></tr>'; }).join('');
        U.$('#dash-audit').innerHTML = Z.section('audit','Aktivitas terbaru','history',
          '<div class="tblwrap"><table class="dt"><thead><tr><th>Waktu</th><th>Entitas</th><th>Aksi</th><th>Nilai</th></tr></thead><tbody>'+rows+'</tbody></table></div>');
        Z.wireSections(U.$('#dash-audit'));
      }).catch(function(){});
    });
    function kpi(l,v,s){ return '<div class="kpi"><div class="label">'+U.esc(l)+'</div><div class="value">'+v+'</div>'+(s?'<div class="sub">'+s+'</div>':'')+'</div>'; }
  }};
})();