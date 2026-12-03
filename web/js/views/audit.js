/* view: audit */
(function () {
  'use strict';
  window.Views = window.Views || {};
  window.Views.audit = { render: function(main){
    return API.get('/audit').then(function(res){
      var list = res.audit||[];
      var rows = list.map(function(a){
        return '<tr><td>'+U.esc(a.time||a.created_at||'')+'</td><td>'+U.esc(a.entity||'')+'</td><td>'+U.esc(a.field||'')+'</td>'+
          '<td>'+U.esc(a.old_value||'')+'</td><td>'+U.esc(a.new_value||a.action||'')+'</td><td>'+U.esc(a.actor||'')+'</td></tr>';
      }).join('');
      main.innerHTML = Z.section('audit','Audit log','history',
        '<div class="row" style="margin-bottom:8px"><input class="input" id="a-q" placeholder="cari…" style="width:220px"></div>'+
        '<div class="tblwrap"><table class="dt compact sticky-first" id="a-table"><thead><tr><th>Waktu</th><th>Entitas</th><th>Field</th><th>Lama</th><th>Baru</th><th>Aktor</th></tr></thead><tbody>'+
        (rows||'<tr><td colspan="6" class="muted">Kosong</td></tr>')+'</tbody></table></div>');
      Z.wireSections(main);
      U.$('#a-q').oninput=function(e){ var q=e.target.value.toLowerCase();
        U.$$('#a-table tbody tr').forEach(function(tr){ tr.style.display = tr.textContent.toLowerCase().indexOf(q)>=0?'':'none'; }); };
    });
  }};
})();