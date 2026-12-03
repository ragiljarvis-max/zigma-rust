/* view: database — hub Import & Export */
(function () {
  'use strict';
  window.Views = window.Views || {};

  window.Views.database = { render: function(main){
    return Z.ensureArchives().then(function(){
      var ar = App.currentArchive();
      var withArchives = App.archivesOf('archive');

      main.innerHTML =
        '<div class="grid c2">'+
          card('import', 'Import', 'file-upload', 'Masukkan file BEFORE (.csv, .xls, .xlsx) dengan struktur 32 kolom. Nilai parameter dapat dipilih dari profil.',
            '<button class="btn primary" data-go="import">'+icon('upload')+' Buka Import</button>') +
          card('export', 'Export', 'download', 'Unduh hasil olahan: XLSX combined (BEFORE + AFTER), per-cell, CSV, folder ZIP, atau backup .zgb.',
            '<button class="btn primary" data-go="export">'+icon('download')+' Pilih Export</button>') +
        '</div>'+
        Z.section('db-stat','Arsip aktif','archive',
          ar ? ('<div class="kpis">'+
            kpi('Nama', U.esc(ar.name))+
            kpi('Periode', U.fmtRange(ar.period_start, ar.period_end))+
            kpi('Jumlah baris', U.n0(ar.row_count))+
            kpi('Status', ar.locked ? 'Terkunci' : 'Terbuka')+
          '</div>'+
          '<div class="row" style="margin-top:12px">'+
            '<button class="btn sm" data-go="data">'+icon('table')+' Data & Mutasi</button>'+
            '<button class="btn sm" data-go="workspace">'+icon('layout-columns')+' Workspace</button>'+
            '<button class="btn sm" data-go="summary">'+icon('report-analytics')+' Ringkasan & KPI</button>'+
          '</div>')
          : '<div class="empty">'+icon('folders')+'<div>Belum ada arsip. Mulai dengan Import.</div></div>',
          false, ar ? U.fmtRange(ar.period_start, ar.period_end) : '') +
        Z.section('db-all','Semua arsip','folders',
          withArchives.length
            ? '<div class="tblwrap"><table class="dt compact" id="db-table"><thead><tr><th>Nama</th><th>Periode</th><th class="num">Baris</th><th>Status</th></tr></thead><tbody>'+
              withArchives.map(function(a){
                return '<tr data-id="'+a.id+'"><td>'+U.esc(a.name)+'</td><td>'+U.esc(U.fmtRange(a.period_start,a.period_end))+'</td>'+
                  '<td class="num">'+U.n0(a.row_count)+'</td><td>'+(a.locked?U.badge('warn','terkunci'):U.badge('ok','terbuka'))+'</td></tr>';
              }).join('')+'</tbody></table></div>'
            : '<div class="empty">'+icon('folders')+'<div>Belum ada arsip.</div></div>',
          false);

      Z.wireSections(main);

      U.$$('[data-go]', main).forEach(function(b){
        b.onclick = function(){
          var t = b.getAttribute('data-go');
          if (t === 'export'){ if (window.zigmaExport) window.zigmaExport(); return; }
          Router.go(t);
        };
      });
      U.$$('#db-table tbody tr', main).forEach(function(tr){
        tr.onclick = function(){
          Z.current(Number(tr.getAttribute('data-id')));
          Z.emit();
          U.toast('Arsip aktif: '+ (App.currentArchive()||{}).name, 'ok');
          Router.go('database');
        };
      });
    });
  }};

  function card(key, title, ic, desc, actions){
    return '<section class="card" data-sec="db-'+key+'">'+
      '<div class="card-h"><h3>'+icon(ic)+' '+U.esc(title)+'</h3></div>'+
      '<div class="card-b">'+
        '<p class="muted">'+U.esc(desc)+'</p>'+
        '<div class="row" style="margin-top:12px">'+actions+'</div>'+
      '</div></section>';
  }
  function kpi(label, value){
    return '<div class="kpi"><div class="label">'+label+'</div><div class="value" style="font-size:15px">'+value+'</div></div>';
  }
})();
