/* view: backup */
(function () {
  'use strict';
  window.Views = window.Views || {};
  window.Views.backup = { render: function(main){
    return API.get('/backups').then(function(res){ paint(res.backups||[]); })
      .catch(function(){ paint([]); });

    function paint(list){
      var rows = list.map(function(b){
        var name = typeof b==='string'?b:(b.name||b.path||JSON.stringify(b));
        return '<tr><td>'+U.esc(name)+'</td><td class="num">'+U.esc((b&&b.size)||'')+'</td>'+
          '<td>'+U.esc((b&&b.time)||'')+'</td></tr>';
      }).join('');
      main.innerHTML = Z.section('bk','Backup database','database-export',
        '<div class="row" style="margin-bottom:8px">'+
          '<button class="btn primary" id="b-make">'+icon('device-floppy')+' Buat backup DB</button>'+
          '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Restore .zgb <input type="file" id="b-file" accept=".zgb"></label>'+
          '<button class="btn" id="b-restore">'+icon('upload')+' Restore .zgb</button>'+
          '<span class="right"></span>'+
          '<button class="btn ghost" id="b-refresh">'+icon('refresh')+' Segarkan</button>'+
        '</div>'+
        '<div class="tblwrap"><table class="dt compact"><thead><tr><th>Nama</th><th class="num">Ukuran</th><th>Waktu</th></tr></thead><tbody>'+
        (rows||'<tr><td colspan="3" class="muted">Belum ada backup</td></tr>')+'</tbody></table></div>');
      Z.wireSections(main);
      U.$('#b-make').onclick=function(){ API.post('/backups').then(function(){ U.toast('Backup dibuat'); Router.render(); }).catch(function(e){U.toast(e.message);}); };
      U.$('#b-refresh').onclick=function(){ Router.render(); };
      U.$('#b-restore').onclick=function(){
        var f=U.$('#b-file').files[0]; if(!f){ U.toast('Pilih .zgb'); return; }
        var fd=new FormData(); fd.append('file',f);
        API.req('POST','/restore',fd).then(function(){ U.toast('Restore ok'); Router.render(); }).catch(function(e){ U.toast(e.message); });
      };
    }
  }};
})();