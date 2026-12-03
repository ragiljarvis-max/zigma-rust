/* ZIGMA router.js — hash router + store global. */
(function () {
  'use strict';
  window.Views = window.Views || {};
  var K_ACTIVE = 'zigma-archive-active', K_SECACTIVE = 'zigma-section-active';

  var App = window.App = {
    archives: [], current: null, params: null,
    archivesActive: [], sectionActive: {},
    listeners: [],
    on: function(fn){ App.listeners.push(fn); },
    emit: function(ev){ App.listeners.forEach(function(f){ f(ev); }); },
    archivesOf: function(kind){ return App.archives.filter(function(a){ return a.kind===kind && !a.deleted_at; }); },
    currentArchive: function(){ return App.archives.filter(function(a){ return a.id===App.current && a.kind==='archive' && !a.deleted_at; })[0] || null; },

    // ── set arsip aktif (topbar) ──
    // Semua section ikut arsip pertama dari set; pilihan per-section direset.
    setActive: function(ids, silent){
      var valid = App.archivesOf('archive').map(function(a){ return a.id; });
      var set = (ids||[]).map(Number).filter(function(id, i, arr){
        return valid.indexOf(id) >= 0 && arr.indexOf(id) === i;
      });
      if (!set.length){
        var first = App.archivesOf('archive')[0];
        set = first ? [first.id] : [];
      }
      App.archivesActive = set;
      App.sectionActive = {};
      App.current = set[0] || null;
      persist(K_ACTIVE, JSON.stringify(set));
      persist(K_SECACTIVE, '{}');
      persist('zigma-archive', String(App.current||''));
      App.emit({ active:set, current:App.current });
      if (!silent) window.dispatchEvent(new CustomEvent('zigma:archive', { detail:{ id:App.current, active:set } }));
    },

    // ── pilih satu arsip untuk satu section (dari set aktif) ──
    setSectionActive: function(sectionId, archiveId){
      var id = Number(archiveId);
      if (App.archivesActive.indexOf(id) < 0) return;
      App.sectionActive[sectionId] = id;
      persist(K_SECACTIVE, JSON.stringify(App.sectionActive));
      window.dispatchEvent(new CustomEvent('zigma:section', { detail:{ section:sectionId, id:id } }));
    },

    // arsip yang harus dipakai sebuah section (fallback ke arsip aktif pertama)
    archiveFor: function(sectionId){
      var id = App.sectionActive[sectionId] || App.archivesActive[0] || App.current;
      return App.archives.filter(function(a){ return a.id===id && a.kind==='archive' && !a.deleted_at; })[0] || App.currentArchive();
    },

    // ── restore dari localStorage, buang id stale ──
    restoreActive: function(){
      var saved = [];
      try { saved = JSON.parse(localStorage.getItem(K_ACTIVE) || '[]') || []; } catch(e){ saved = []; }
      var valid = App.archivesOf('archive').map(function(a){ return a.id; });
      saved = saved.map(Number).filter(function(id){ return valid.indexOf(id) >= 0; });
      if (!saved.length){
        var legacy = 0;
        try { legacy = Number(localStorage.getItem('zigma-archive')); } catch(e){}
        if (legacy && valid.indexOf(legacy) >= 0) saved = [legacy];
      }
      if (!saved.length && valid.length) saved = [valid[0]];
      App.archivesActive = saved;
      App.current = saved[0] || null;
      try { App.sectionActive = JSON.parse(localStorage.getItem(K_SECACTIVE) || '{}') || {}; } catch(e){ App.sectionActive = {}; }
      Object.keys(App.sectionActive).forEach(function(k){
        if (saved.indexOf(App.sectionActive[k]) < 0) delete App.sectionActive[k];
      });
    }
  };

  function persist(key, val){
    try { localStorage.setItem(key, val); } catch(e){}
    if (window.KV) { try { KV.set(key, val); } catch(e){} }
  }

  var ROUTES = {
    database:{ title:'Database' },
    dashboard:{ title:'Dashboard' }, archives:{ title:'Arsip' }, import:{ title:'Import' },
    data:{ title:'Data & Mutasi' }, trash:{ title:'Sampah' }, summary:{ title:'Ringkasan & KPI' }, report:{ title:'Laporan Mutasi Stock' },
    explorer:{ title:'Eksplorasi Data' },
    charts:{ title:'Grafik' }, workspace:{ title:'Workspace' }, params:{ title:'Profil Parameter' },
    audit:{ title:'Audit' }, backup:{ title:'Backup & Restore' },
    wiki:{ title:'Wiki Rumus' }
  };

  function parse(){
    var h = (location.hash||'').replace(/^#\/?/, '');
    var parts = h.split('/').filter(Boolean);
    var id = parts[0] || 'dashboard';
    if (!ROUTES[id]) id = 'dashboard';
    return { id:id, param: parts[1] || null, parts: parts };
  }

  function render(){
    var r = parse();
    var view = window.Views && window.Views[r.id];
    var main = U.$('#view');
    var crumb = U.$('#crumb');
    if (crumb) crumb.innerHTML = '<b>'+U.esc(ROUTES[r.id].title)+'</b>';
    if (window.Sidebar){
      if (r.id==='charts') Sidebar.setChartSub(r.param);
      Sidebar.activate(r.id, r.id==='charts' ? (r.param==='trend'?'charts-trend':(r.param==='heatmap'?'charts-heat':'charts-all')) : undefined);
    }
    var top = U.$('#topbar-right');
    // topbar TIDAK dibersihkan: dropdown arsip di sana milik chrome, bukan view.
    if (!view){ main.innerHTML = '<div class="empty"><p>Halaman <b>'+U.esc(r.id)+'</b> tidak dikenal.</p><p><button class="btn" onclick="location.hash=\'#/dashboard\'">Ke Dashboard</button></p></div>'; if(window.__zigmaError){window.__zigmaError('router','view tidak terdaftar: '+r.id);} return; }
    Promise.resolve(view.render(main, r)).then(function(){ animate(main); }).catch(function(e){
      main.innerHTML = '<div class="empty">Gagal memuat: '+U.esc(e.message)+'</div>';
    });
    try { localStorage.setItem('zigma-nav', r.id); if(window.KV) KV.set('zigma-nav', r.id); } catch(e){}
    window.dispatchEvent(new CustomEvent('zigma:route', { detail:r }));
  }

  // Animasi transisi section (mirip transisi slide PowerPoint). Dimatikan
  // otomatis oleh media query prefers-reduced-motion di CSS, dan dilewati
  // total kalau perangkat lemah (kartu banyak / RAM kecil) supaya tidak
  // memicu layout+paint berulang. `void offsetWidth` memaksa reflow tiap
  // kartu — itu biaya nyata, jadi jumlahnya dibatasi.
  var ANIM_BUDGET = 8;
  function animate(root){
    if (!root) return;
    if (window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    var cards = U.$$('.card', root);
    if (cards.length > ANIM_BUDGET) return;
    cards.forEach(function(card, i){
      card.classList.remove('tx');
      card.style.setProperty('--tx-i', String(Math.min(i, 5)));
      card.classList.add('tx');
    });
  }

  function go(id, param){ location.hash = '#/'+id+(param?'/'+param:''); }

  window.Router = { render:render, go:go, parse:parse, animate:animate };
  window.addEventListener('hashchange', render);
})();
