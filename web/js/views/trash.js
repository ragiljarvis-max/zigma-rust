/* view: trash */
(function () {
  'use strict';
  window.Views = window.Views || {};
  window.Views.trash = { render: function(main){
    return API.get('/archives?trash=1').then(function(res){
      var list = (res.archives||[]).filter(function(a){ return a.deleted_at; });
      var rows = list.map(function(a){
        return '<tr><td>'+U.esc(a.name)+'</td><td>'+U.esc(a.kind)+'</td><td>'+U.esc(a.deleted_at||'')+'</td>'+
          '<td class="num">'+U.n0(a.row_count)+'</td>'+
          '<td><button class="btn sm" data-restore="'+a.id+'">'+icon('refresh')+' Restore</button> '+
          '<button class="btn sm ghost" data-hard="'+a.id+'">'+icon('trash')+' Hapus permanen</button></td></tr>';
      }).join('');
      main.innerHTML = Z.section('trash','Sampah','trash',
        '<p class="muted">Arsip terhapus dapat direstore. Hapus permanen tidak bisa dibatalkan.</p>'+
        '<div class="tblwrap"><table class="dt compact sticky-first"><thead><tr><th>Nama</th><th>Jenis</th><th>Dihapus</th><th class="num">Baris</th><th>Aksi</th></tr></thead><tbody>'+
        (rows||'<tr><td colspan="5" class="muted">Kosong</td></tr>')+'</tbody></table></div>');
      Z.wireSections(main);
      U.$$('[data-restore]', main).forEach(function(b){ b.onclick=function(){ API.post('/archives/'+b.getAttribute('data-restore')+'/restore').then(function(){ U.toast('Direstore'); Router.render(); }).catch(function(e){U.toast(e.message);}); }; });
      U.$$('[data-hard]', main).forEach(function(b){ b.onclick=function(){ if(!confirm('Hapus permanen?')) return; API.post('/archives/'+b.getAttribute('data-hard')+'/hard-delete').then(function(){ U.toast('Dihapus'); Router.render(); }).catch(function(e){U.toast(e.message);}); }; });
    });
  }};
})();