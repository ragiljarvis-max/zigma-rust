/* view: archives */
(function () {
  'use strict';
  window.Views = window.Views || {};
  window.Views.archives = { render: function(main){
    return Z.ensureArchives(true).then(function(){
      var folders = App.archives.filter(function(a){ return a.kind==='folder' && !a.deleted_at; });
      var ars = App.archives.filter(function(a){ return a.kind==='archive' && !a.deleted_at; });
      var body = '';
      var root = ars.filter(function(a){ return a.parent_id==null; });
      var byParent = {};
      ars.forEach(function(a){ if(a.parent_id!=null){ (byParent[a.parent_id]=byParent[a.parent_id]||[]).push(a); } });

      function archRow(a){
        return '<div class="row" style="padding:6px 0;border-bottom:1px solid var(--line)">'+
          '<button class="btn sm" data-open="'+a.id+'">'+icon('table')+' Buka</button>'+
          '<b>'+U.esc(a.name)+'</b> '+U.badge('',U.fmtRange(a.period_start,a.period_end))+
          (a.locked? U.badge('warn','🔒 terkunci'):'')+
          '<span class="muted">'+U.n0(a.row_count)+' baris</span>'+
          '<span class="right"></span>'+
          '<button class="btn sm ghost" data-params="'+a.id+'" title="Parameter arsip (snapshot)">'+icon('adjustments')+' Parameter</button>'+
          '<button class="btn sm ghost" data-set="'+a.id+'">'+icon('settings')+'</button>'+
          '<button class="btn sm ghost" data-ren="'+a.id+'">'+icon('pencil')+'</button>'+
          '<button class="btn sm ghost" data-lock="'+a.id+'">'+icon(a.locked?'lock-open':'lock')+'</button>'+
          '<button class="btn sm ghost" data-dup="'+a.id+'">'+icon('copy')+'</button>'+
          '<button class="btn sm ghost" data-zgb="'+a.id+'">'+icon('database-export')+'</button>'+
          '<button class="btn sm ghost" data-del="'+a.id+'">'+icon('trash')+'</button>'+
        '</div>';
      }
      folders.forEach(function(f){
        var kids = byParent[f.id]||[];
        body += '<div style="margin:10px 0 4px;font-weight:700;color:var(--ink-muted)">'+icon('folder')+' '+U.esc(f.name)+' <span class="muted">('+kids.length+')</span></div>';
        body += kids.map(archRow).join('') || '<div class="muted" style="padding:4px 0 4px 22px">(kosong)</div>';
      });
      body += '<div style="margin:10px 0 4px;font-weight:700;color:var(--ink-muted)">'+icon('folder')+' Tanpa folder</div>';
      body += root.map(archRow).join('') || '<div class="muted">(kosong)</div>';

      main.innerHTML = Z.section('arch','Arsip','folders',
        '<div class="row" style="margin-bottom:8px"><button class="btn" id="arch-refresh">'+icon('refresh')+' Segarkan</button>'+
        '<button class="btn ghost" id="arch-trash">'+icon('trash')+' Sampah</button>'+
        '<label class="fld" style="flex-direction:row;align-items:center;gap:6px;margin-left:auto">Restore .zgb <input type="file" id="arch-zgb-file" accept=".zgb"></label>'+
        '<button class="btn sm" id="arch-restore">'+icon('upload')+' Restore</button></div>'+ body);
      Z.wireSections(main);

      U.$('#arch-refresh').onclick = function(){ Router.render(); };
      U.$('#arch-trash').onclick = function(){ Router.go('trash'); };
      U.$('#arch-restore').onclick = function(){
        var f = U.$('#arch-zgb-file').files[0]; if(!f){ U.toast('Pilih file .zgb'); return; }
        var fd = new FormData(); fd.append('file', f);
        API.req('POST','/restore', fd).then(function(){ U.toast('Restore ok'); Router.render(); }).catch(function(e){ U.toast('Gagal: '+e.message); });
      };

      U.$$('[data-open]', main).forEach(function(b){ b.onclick=function(){ Z.current(b.getAttribute('data-open')); Router.go('data'); }; });
      U.$$('[data-ren]', main).forEach(function(b){ b.onclick=function(){ rename(b.getAttribute('data-ren')); }; });
      U.$$('[data-lock]', main).forEach(function(b){ b.onclick=function(){ toggleLock(b.getAttribute('data-lock')); }; });
      U.$$('[data-dup]', main).forEach(function(b){ b.onclick=function(){ API.post('/archives/'+b.getAttribute('data-dup')+'/duplicate').then(function(){ U.toast('Duplikat dibuat'); Router.render(); }).catch(function(e){U.toast(e.message);}); }; });
      U.$$('[data-del]', main).forEach(function(b){ b.onclick=function(){ API.del('/archives/'+b.getAttribute('data-del')).then(function(){ U.toast('Dipindah ke Sampah'); Router.render(); }).catch(function(e){U.toast(e.message);}); }; });
      U.$$('[data-zgb]', main).forEach(function(b){ b.onclick=function(){ window.open('/api/v1/archives/'+b.getAttribute('data-zgb')+'/backup.zgb','_blank'); }; });
      U.$$('[data-set]', main).forEach(function(b){ b.onclick=function(){ settings(b.getAttribute('data-set')); }; });
      U.$$('[data-params]', main).forEach(function(b){ b.onclick=function(){ ArsipParams.open(b.getAttribute('data-params')); }; });
    });

    function rename(id){
      U.modal('Rename arsip', '<label class="fld">Nama baru<input class="input" id="rn"></label><div class="row" style="margin-top:12px"><button class="btn primary" id="rn-go">Simpan</button></div>', function(m,close){
        U.$('#rn-go', m).onclick=function(){ API.patch('/archives/'+id,{name:U.$('#rn',m).value}).then(function(){ close(); Router.render(); }).catch(function(e){U.toast(e.message);}); };
      });
    }
    function toggleLock(id){
      var a = App.archives.filter(function(x){return String(x.id)===String(id);})[0]||{};
      var ep = a.locked? 'unlock':'lock';
      API.post('/archives/'+id+'/'+ep).then(function(){ U.toast(a.locked?'Dibuka':'Dikunci'); Router.render(); }).catch(function(e){U.toast(e.message);});
    }
    function settings(id){
      var a = App.archives.filter(function(x){return String(x.id)===String(id);})[0]||{};
      var html = '<div class="grid c2">'+
        kv('Nama',a.name)+kv('Jenis',a.kind)+kv('Periode',U.fmtRange(a.period_start,a.period_end))+
        kv('Baris',U.n0(a.row_count))+kv('Sheet',a.sheet||'-')+kv('Layout',a.layout_version||'-')+
        kv('SHA256',(a.sha256||'').slice(0,16)+'…')+kv('Terkunci',a.locked?'ya':'tidak')+'</div>'+
        '<div class="row" style="margin-top:14px">'+
          '<button class="btn" id="st-xlsx">'+icon('download')+' Export XLSX</button>'+
          '<button class="btn" id="st-csv">'+icon('download')+' CSV</button>'+
          '<button class="btn" id="st-zgb">'+icon('database-export')+' Backup .zgb</button>'+
          '<button class="btn" id="st-cells">'+icon('adjustments')+' Seleksi cell</button>'+
        '</div>'+
        '<p class="muted" style="margin-top:10px">Pengaturan per arsip: nama, lock, seleksi cell, export. Parameter arsip (snapshot): tombol Parameter.</p>';
      U.modal('Setelan arsip: '+a.name, html, function(m,close){
        U.$('#st-xlsx',m).onclick=function(){ window.open('/api/v1/export.xlsx?archive='+id,'_blank'); };
        U.$('#st-csv',m).onclick=function(){ window.open('/api/v1/export.csv?archive='+id,'_blank'); };
        U.$('#st-zgb',m).onclick=function(){ window.open('/api/v1/archives/'+id+'/backup.zgb','_blank'); };
        U.$('#st-cells',m).onclick=function(){ close(); Z.current(id); Router.go('data'); };
      });
    }
    function kv(k,v){ return '<div class="fld">'+U.esc(k)+'<div class="input" style="background:var(--surface-2)">'+U.esc(v==null?'-':v)+'</div></div>'; }
  }};
})();