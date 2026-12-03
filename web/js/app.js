/* ZIGMA app.js — boot, store global, topbar. */
(function () {
  'use strict';
  window.Views = window.Views || {};

  var Z = window.Z = {
    ensureArchives: function(force){
      if (Z._loaded && !force) return Promise.resolve(App.archives);
      return API.get('/archives').then(function(res){
        App.archives = res.archives || []; Z._loaded = true; Z._hasData = res.has_data;
        return App.archives;
      });
    },
    current: function(id){
      if (id != null){ App.setActive([Number(id)], true); App.emit({ current:App.current }); }
      return App.current;
    },
    requireArchive: function(){
      var ar = App.currentArchive();
      if (ar) return Promise.resolve(ar);
      // App.current bisa stale (arsip dihapus / DB diganti): paksa muat ulang pohon
      return Z.ensureArchives(true).then(function(){
        var ar2 = App.currentArchive();
        if (ar2) return ar2;
        var first = App.archivesOf('archive')[0];
        if (!first) throw new Error('Belum ada arsip. Import dulu.');
        App.setActive([first.id], true);
        App.emit({ current:App.current });
        return first;
      });
    },
    archiveSelect: function(el, onChange){
      var list = App.archivesOf('archive');
      el.innerHTML = list.map(function(a){
        return '<option value="'+a.id+'"'+(a.id===App.current?' selected':'')+'>'+U.esc(a.name)+' · '+U.fmtRange(a.period_start, a.period_end)+'</option>';
      }).join('') || '<option value="">(belum ada arsip)</option>';
      el.onchange = function(){ Z.current(el.value); (onChange||function(){})(); };
    },
    emit: function(){ App.emit({ current:App.current }); window.dispatchEvent(new CustomEvent('zigma:archive',{detail:{id:App.current}})); },
    q: function(obj){ var p=[]; Object.keys(obj||{}).forEach(function(k){ if(obj[k]!==''&&obj[k]!=null) p.push(k+'='+encodeURIComponent(obj[k])); }); return p.length?('?'+p.join('&')):''; },
    section: function(id, title, iconName, bodyHTML, collapsedDefault, sub){
      var state = Z._secState || (Z._secState = readSec());
      var c = collapsedDefault===true || !!state[id];
      return '<section class="card'+(c?' collapsed':'')+'" data-sec="'+id+'">'+
        '<div class="card-h"><h3>'+icon(iconName)+' '+U.esc(title)+'</h3>'+
        (sub?'<span class="card-sub">'+U.esc(sub)+'</span>':'')+
        '<div class="right" data-sec-picker="'+U.esc(id)+'"></div><span class="ico chev" data-sec-toggle="'+id+'">'+icon('chevron-down')+'</span></div>'+
        '<div class="card-b">'+bodyHTML+'</div></section>';
    },
    // Dropdown mini di header section: pilih salah satu arsip dari set aktif.
    // Tidak dirender bila set hanya berisi 1 arsip (tidak ada pilihan).
    sectionPicker: function(root, sectionId, onPick){
      var host = U.$('[data-sec-picker="'+sectionId+'"]', root || document);
      if (!host) return null;
      host.innerHTML = '';
      if (App.archivesActive.length <= 1) return null;
      var cur = (App.sectionActive[sectionId] || App.archivesActive[0]);
      var items = App.archivesActive.map(function(id){
        var a = App.archives.filter(function(x){ return x.id===id; })[0] || {};
        return { value:id, label:(a.name || ('#'+id)) + ' · ' + U.fmtRange(a.period_start, a.period_end), checked: id===cur };
      });
      return U.checkDropdown(host, {
        label:'Arsip', icon:'folders', width:400, allLabel:'Arsip aktif', items:items,
        onChange:function(vals){
          if (!vals.length) return;
          var id = vals[vals.length-1];
          App.setSectionActive(sectionId, id);
          if (onPick) onPick(id);
        }
      });
    },
    wireSections: function(root){
      U.$$('[data-sec-toggle]', root).forEach(function(el){
        el.onclick = function(){
          var id = el.getAttribute('data-sec-toggle');
          var sec = el.closest('.card'); sec.classList.toggle('collapsed');
          var st = Z._secState; st[id] = sec.classList.contains('collapsed');
          try { localStorage.setItem('zigma-sec-vis', JSON.stringify(st)); } catch(e){}
          if (window.KV) KV.set('zigma-sec-vis', JSON.stringify(st));
        };
      });
    }
  };

  function readSec(){ try { return JSON.parse(localStorage.getItem('zigma-sec-vis')||'{}'); } catch(e){ return {}; } }

  function destroyAllRNG(){
    var stPromise = API.get('/state');
    stPromise.then(function(st){
      var count = Number((st && st.rng_count) || 0);
      if (!count){ U.toast('Tidak ada nilai RNG tersimpan','info'); return; }
      if (!window.confirm('Hapus '+count+' nilai RNG tersimpan dari seluruh arsip dan profil? Nilai manual tidak diubah.')) return;
      API.post('/rng/destroy-all', {}).then(function(){
        U.toast('Nilai RNG tersimpan dihapus','ok');
        if (window.Views && Views.params && Router.current==='params') Router.render();
        renderTopbar();
      }).catch(function(e){ U.toast(e.message,'err'); });
    }).catch(function(){ U.toast('Gagal memeriksa nilai RNG','err'); });
  }

  function refreshRNGBadge(){
    var badge=U.$('#tb-rng-count'); if(!badge) return;
    API.get('/state').then(function(st){ badge.textContent=String((st && st.rng_count) || 0); });
  }

  function renderTopbar(){
    var right = U.$('#topbar-right'); if(!right) return;
    // bersihkan popup dropdown yatim (host akan diganti)
    U.$$('.ckd-pop').forEach(function(p){ p.remove(); });
    // tema dipasang sekali; arsip dirender ulang setiap kali set berubah
    if (!U.$('#tb-theme')){
      right.innerHTML = '<span id="tb-archive-host"></span><button class="btn sm icon ghost" id="tb-destroy-rng" title="Hapus semua nilai RNG" aria-label="Hapus semua nilai RNG">'+icon('alien')+'<span class="badge warn" id="tb-rng-count" style="margin-left:4px">0</span></button><select class="select" id="tb-theme" style="width:auto"></select>';
      ZTHEMES.renderPicker(U.$('#tb-theme'));
      var rngBtn = U.$('#tb-destroy-rng');
      if (rngBtn) rngBtn.onclick = destroyAllRNG;
    }
    refreshRNGBadge();
    var host = U.$('#tb-archive-host');
    if (!host) return;
    host.innerHTML = '';
    var items = App.archivesOf('archive').map(function(a){
      return { value:a.id, label:a.name+' · '+U.fmtRange(a.period_start, a.period_end), checked: App.archivesActive.indexOf(a.id) >= 0 };
    });
    if (!items.length){
      host.innerHTML = '<span class="muted" style="font-size:12px">(belum ada arsip)</span>';
      return;
    }
    U.checkDropdown(host, {
      label:'Arsip', icon:'folders', width:400, allLabel:items.length+' arsip',
      items:items,
      onChange:function(vals){
        App.setActive(vals);
        renderTopbar();
        Router.render();
      }
    });
  }

  function wireChrome(){
    var menu=U.$('#btn-menu'); if (menu) menu.onclick=function(){ Sidebar.toggleMobile(); };
    var search=U.$('#side-search');
    if (search) search.oninput = U.debounce(function(){ Sidebar.setQuery(search.value); }, 120);
    var foot=U.$('#side-foot');
  }
  function refreshCounts(){
    var archives = App.archivesOf('archive').length;
    API.get('/archives?trash=1').then(function(res){
      var trash=(res.archives||[]).filter(function(a){return a.deleted_at;}).length;
      Sidebar.setCounts({ archives:archives, trash:trash });
    }).catch(function(){ Sidebar.setCounts({ archives:archives, trash:0 }); });
  }
  function boot(){
    Sidebar.applyState();
    Sidebar.render();
    wireChrome();
    renderTopbar();
    U.$('#side-foot').textContent = 'ZIGMA v' + (window.__ZIGMA_VERSION__||'');
    API.get('/state').then(function(st){
      window.__ZIGMA_VERSION__ = st.version;
      var f=U.$('#side-foot'); if(f) f.textContent='ZIGMA v'+st.version;
      var b=U.$('#app-ver'); if(b){ b.textContent='v'+st.version; if(st.build) b.title='build '+st.build; }
    }).catch(function(){});
    Z.ensureArchives().then(function(){
      App.restoreActive();
      renderTopbar();
      refreshCounts();
      Router.render();
    }).catch(function(e){
      U.toast(e.message);
      var main=U.$('#view');
      if (main) main.innerHTML = '<div class="empty"><p>Gagal memuat data: '+U.esc(e.message)+'</p>'+
        '<p><button class="btn primary" onclick="location.reload()">Muat ulang</button></p></div>';
      if (window.__zigmaError) window.__zigmaError('boot', e.message, e.stack);
    });

    window.addEventListener('zigma:theme', function(){
      window.dispatchEvent(new CustomEvent('zigma:retheme'));
    });
    App.on(function(){ /* topbar dirender ulang oleh pemanggil */ });
    window.addEventListener('zigma:archive', function(){ renderTopbar(); refreshCounts(); });
    var onScroll=function(){ document.body.classList.toggle('scrolled', window.scrollY>4); };
    window.addEventListener('scroll', onScroll, {passive:true}); onScroll();
  }


  window.zigmaThemePicker = function(){
    var cur = ZTHEMES.current();
    function swatch(slug){
      var o = ZTHEMES.probe(slug) || {};
      function col(v, fb){ return (v||fb||'transparent'); }
      return '<span class="swatch" aria-hidden="true">'+
        '<i style="background:'+col(o['surface'],'var(--surface)')+'"></i>'+
        '<i style="background:'+col(o['surface-2'],'var(--surface-2)')+'"></i>'+
        '<i style="background:'+col(o.accent,'var(--accent)')+'"></i>'+
        '</span>';
    }
    var html = '<div class="grid c3">'+ZTHEMES.list.map(function(t){
      return '<button class="btn theme-row'+(t.slug===cur?' on':'')+'" data-th="'+t.slug+'">'+
        swatch(t.slug)+'<span>'+U.esc(t.name)+'</span>'+
        '<span class="muted right">'+t.mode+'</span></button>';
    }).join('')+'</div>';
    U.modal('Pilih tema', html, function(m, close){
      U.$$('[data-th]', m).forEach(function(b){
        b.onclick=function(){
          ZTHEMES.apply(b.getAttribute('data-th'));
          U.$$('[data-th]', m).forEach(function(x){ x.classList.remove('on'); });
          b.classList.add('on');
          close();
        };
      });
    });
  };
  window.zigmaExport = function(){
    var ar = App.currentArchive();
    if (!ar){ U.toast('Pilih arsip dulu'); return; }
    var html = '<p class="muted">Export arsip <b>'+U.esc(ar.name)+'</b></p><div class="row" style="margin-top:10px">'+
      '<button class="btn primary" id="ex-xlsx">'+icon('download')+' XLSX (combined)</button>'+
      '<button class="btn" id="ex-pc">'+icon('download')+' XLSX per-cell</button>'+
      '<button class="btn" id="ex-csv">'+icon('download')+' CSV</button>'+
      '<button class="btn" id="ex-zip">'+icon('database-export')+' Folder .zip</button>'+
      '<button class="btn" id="ex-zgb">'+icon('database-export')+' Backup .zgb</button></div>';
    U.modal('Export', html, function(m){
      U.$('#ex-xlsx',m).onclick=function(){ window.open('/api/v1/export.xlsx?archive='+ar.id,'_blank'); };
      U.$('#ex-pc',m).onclick=function(){ window.open('/api/v1/export.xlsx?archive='+ar.id+'&mode=per-cell','_blank'); };
      U.$('#ex-csv',m).onclick=function(){ window.open('/api/v1/export.csv?archive='+ar.id,'_blank'); };
      U.$('#ex-zip',m).onclick=function(){ if(ar.parent_id) window.open('/api/v1/export.zip?folder='+ar.parent_id,'_blank'); else U.toast('Arsip tanpa folder'); };
      U.$('#ex-zgb',m).onclick=function(){ window.open('/api/v1/archives/'+ar.id+'/backup.zgb','_blank'); };
    });
  };

  // Bayangan header tabel saat konten di-scroll (delegasi sekali, semua tabel).
  function wireTableShadows(){
    document.addEventListener('scroll', function(e){
      var el = e.target;
      if (!el || !el.classList || !el.classList.contains('tblwrap')) return;
      el.classList.toggle('scrolled-y', el.scrollTop > 2);
    }, true);
  }

  // Tema chart mengikuti token CSS aktif (dipakai view yang memakai ECharts langsung).
  window.zigmaChartTheme = function(){
    var cs = getComputedStyle(document.documentElement);
    var v = function(n, fb){ var x=(cs.getPropertyValue(n)||'').trim(); return x||fb; };
    return {
      ink: v('--ink','#222'), muted: v('--ink-muted','#666'), dim: v('--ink-dim','#999'),
      line: v('--line','#ddd'), surface: v('--surface','#fff'), accent: v('--accent','#5B6CF0'),
      danger: v('--danger','#b03527'), warn: v('--warn','#9a6203'), ok: v('--ok','#177a46'),
      font: v('--font-body','sans-serif')
    };
  };

  document.addEventListener('DOMContentLoaded', function(){ wireTableShadows(); boot(); });
})();
