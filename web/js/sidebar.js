/* ZIGMA sidebar.js — sidebar collapsible (pola atlas-go)
 * grup/pin/lebar persist, tooltip, keyboard, search, badge hitung, drawer mobile. */
(function () {
  'use strict';
  var K_SIDE='zigma-sidebar', K_GROUPS='zigma-side-groups',
      K_W='zigma-side-width', K_Q='zigma-side-q';

  var GROUPS = [
    { id:'database', label:'Database', bare:true, items:[
      { id:'database', label:'Database', icon:'database', route:'#/database' }
    ]},
    { id:'utama', label:'Utama', items:[
      { id:'dashboard', label:'Dashboard', icon:'dashboard', route:'#/dashboard' }
    ]},
    { id:'data', label:'Data', items:[
      { id:'archives', label:'Arsip', icon:'folders', route:'#/archives' },
      { id:'data', label:'Data & Mutasi', icon:'table', route:'#/data' }
    ]},
    { id:'analitik', label:'Analitik', items:[
      { id:'summary', label:'Ringkasan & KPI', icon:'report-analytics', route:'#/summary' },
      { id:'charts', label:'Grafik', icon:'chart-histogram', route:'#/charts' },
      { id:'report', label:'Laporan Mutasi Stock', icon:'file-analytics', route:'#/report' },
      { id:'explorer', label:'Eksplorasi Data', icon:'search', route:'#/explorer' },
      { id:'workspace', label:'Workspace', icon:'layout-columns', route:'#/workspace' }
    ]},
    { id:'admin', label:'Administrasi', items:[
      { id:'params', label:'Profil Parameter', icon:'adjustments', route:'#/params' },
      { id:'audit', label:'Audit', icon:'history', route:'#/audit' },
      { id:'backup', label:'Backup & Restore', icon:'database-export', route:'#/backup' },
      { id:'debug', label:'Debug', icon:'bug', action:'toggleDebug' }
    ]}
  ];
  var S = { collapsed:false, groups:{}, counts:{archives:0,trash:0}, q:'', current:'dashboard' };

  function lsGet(k,d){ try { var v=localStorage.getItem(k); return v==null?d:v; } catch(e){ return d; } }
  function lsSet(k,v){ try { localStorage.setItem(k,v); } catch(e){} if(window.KV) KV.set(k, typeof v==='string'?v:JSON.stringify(v)); }
  function jGet(k,d){ try { return JSON.parse(lsGet(k, JSON.stringify(d))); } catch(e){ return d; } }

  function tipFloat(){ var el=U.$('#side-tip-float'); if(!el){ el=U.el('div'); el.id='side-tip-float'; document.body.appendChild(el); } return el; }
  function showTip(target, text){ var f=tipFloat(), r=target.getBoundingClientRect(); f.textContent=text; f.style.left=(r.right+10)+'px'; f.style.top=(r.top+r.height/2)+'px'; f.classList.add('show'); }
  function hideTip(){ var f=U.$('#side-tip-float'); if(f) f.classList.remove('show'); }
  function isCollapsed(){ return document.body.classList.contains('side-collapsed'); }
  function isMobile(){ return matchMedia('(max-width:825px)').matches; }

  function findItem(id){
    for (var i=0;i<GROUPS.length;i++) for (var j=0;j<GROUPS[i].items.length;j++){
      var it=GROUPS[i].items[j]; if(it.id===id) return it;
    }
    return null;
  }

  function itemHTML(it){
    var active = it.id===S.current;
    return '<div class="side-leaf">'+
      '<button class="side-item'+(active?' active':'')+(!it.route&&!it.action?' soon':'')+'" data-nav="'+it.id+'" data-tip="'+U.esc(it.label)+'" role="button" tabindex="0"'+(active?' aria-current="page"':'')+'>'+
        '<span class="side-ico">'+icon(it.icon)+'</span><span class="side-label">'+U.esc(it.label)+'</span>'+
      '</button></div>';
  }
  function groupHTML(g){
    var isC = !!S.groups[g.id];
    var items = g.items.filter(function(it){
      if (!S.q) return true;
      return it.label.toLowerCase().indexOf(S.q)>=0;
    });
    if (!items.length) return '';
    if (g.bare){
      return '<div class="side-group side-group-bare" data-group="'+g.id+'">'+
        '<div class="side-group-body">'+items.map(itemHTML).join('')+'</div></div>';
    }
    return '<div class="side-group'+(isC?' collapsed':'')+'" data-group="'+g.id+'">'+
      '<button class="side-group-h" data-toggle-group="'+g.id+'" aria-expanded="'+(isC?'false':'true')+'">'+
        '<span>'+U.esc(g.label)+'</span><span class="ico chev">'+icon('chevron-down')+'</span>'+
      '</button>'+
      '<div class="side-group-body">'+items.map(itemHTML).join('')+'</div>'+
    '</div>';
  }
  function render(){
    var nav=U.$('#side-nav'); if(!nav) return;
    nav.innerHTML = GROUPS.map(groupHTML).join('');
    var bt=U.$('#brand-toggle'); if(bt) bt.innerHTML=icon('chevron-left');
    var bc=U.$('#btn-collapse'); if(bc) bc.innerHTML=icon('menu-2');
    var menu=U.$('#btn-menu'); if(menu) menu.innerHTML=icon('menu-2');
    wire();
    measureLabelWidth();
  }

  function activate(routeId, sub){
    var map={ dashboard:'dashboard', database:'database', archives:'archives', import:'import', data:'data',
      trash:'archives', summary:'summary', charts:'charts', workspace:'workspace',
      params:'params', audit:'audit', backup:'backup', debug:'debug', wiki:'wiki' };
    S.current = map[routeId] || routeId;
    U.$$('#side-nav .side-item').forEach(function(b){
      var id=b.getAttribute('data-nav');
      var on = id===S.current;
      b.classList.toggle('active', on);
      if (on) b.setAttribute('aria-current','page'); else b.removeAttribute('aria-current');
    });
  }
  function setChartSub(){ /* submenu grafik dihapus — halaman punya kontrol sendiri */ }

  function wire(){
    U.$$('#side-nav [data-nav]').forEach(function(b){
      var id=b.getAttribute('data-nav');
      var item=findItem(id);
      function go(){
        if (item && item.action && window[item.action]){ window[item.action](); closeMobile(); return; }
        if (item && item.route){ location.hash = item.route; closeMobile(); }
      }
      b.onclick=go;
      b.onkeydown=function(e){ if(e.key==='Enter'||e.key===' '){ e.preventDefault(); go(); } };
      b.onmouseenter=function(){ if(isCollapsed()) showTip(b, b.getAttribute('data-tip')); };
      b.onmouseleave=function(){ hideTip(); };
      b.onfocus=function(){ if(isCollapsed()) showTip(b, b.getAttribute('data-tip')); };
      b.onblur=function(){ hideTip(); };
    });
    U.$$('[data-toggle-group]').forEach(function(b){
      b.onclick=function(){
        var id=b.getAttribute('data-toggle-group'); S.groups[id]=!S.groups[id];
        b.closest('.side-group').classList.toggle('collapsed', S.groups[id]);
        b.setAttribute('aria-expanded', S.groups[id]?'false':'true'); saveState();
      };
    });
    var brand=U.$('#side-brand'); if(brand) brand.onclick=toggle;
    var bc=U.$('#btn-collapse'); if(bc) bc.onclick=toggle;
  }

  function saveState(){
    lsSet(K_GROUPS, JSON.stringify(S.groups));
  }

  function toggle(){
    if (isMobile()){ openMobile(); return; }
    S.collapsed=document.body.classList.toggle('side-collapsed'); hideTip();
    lsSet(K_SIDE, S.collapsed?'collapsed':'expanded');
  }
  function openMobile(){ document.body.classList.add('side-open'); var c=U.$('#btn-menu'); if(c) c.setAttribute('aria-expanded','true'); focusFirstNav(); }
  function closeMobile(){ document.body.classList.remove('side-open'); var c=U.$('#btn-menu'); if(c) c.setAttribute('aria-expanded','false'); }
  function toggleMobile(){ if(document.body.classList.contains('side-open')) closeMobile(); else openMobile(); }
  function focusFirstNav(){ var f=U.$('#side-nav .side-item'); if(f) f.focus(); }

  // keyboard navigation
  function navButtons(){ return U.$$('#side-nav .side-item').filter(function(b){ return b.offsetParent!==null; }); }
  document.addEventListener('keydown', function(e){
    if (isMobile() && e.key==='Escape' && document.body.classList.contains('side-open')){ closeMobile(); return; }
    if (!U.$('#sidebar').contains(document.activeElement)) return;
    var btns=navButtons(), i=btns.indexOf(document.activeElement);
    if (i<0) return;
    if (e.key==='ArrowDown'){ e.preventDefault(); btns[Math.min(i+1,btns.length-1)].focus(); }
    else if (e.key==='ArrowUp'){ e.preventDefault(); btns[Math.max(i-1,0)].focus(); }
    else if (e.key==='Home'){ e.preventDefault(); btns[0].focus(); }
    else if (e.key==='End'){ e.preventDefault(); btns[btns.length-1].focus(); }
  });

  // resize lebar
  function initResize(){
    var h=U.$('#side-resize'); if(!h) return;
    var dragging=false;
    h.addEventListener('pointerdown', function(e){ dragging=true; h.setPointerCapture(e.pointerId); document.body.classList.add('resizing'); });
    h.addEventListener('pointermove', function(e){ if(!dragging) return; var w=Math.max(180, Math.min(420, e.clientX)); document.documentElement.style.setProperty('--side-w', w+'px'); });
    h.addEventListener('pointerup', function(e){ if(!dragging) return; dragging=false; document.body.classList.remove('resizing'); lsSet(K_W, getComputedStyle(document.documentElement).getPropertyValue('--side-w').trim()||'236px'); });
  }

  function applyState(){
    S.groups = jGet(K_GROUPS, {});
    var w = lsGet(K_W, ''); if(w) document.documentElement.style.setProperty('--side-w', w);
    if (lsGet(K_SIDE,'')==='collapsed'){ document.body.classList.add('side-collapsed'); S.collapsed=true; }
    if (window.KV){ KV.get(K_SIDE).then(function(v){ if(v==='collapsed'){ document.body.classList.add('side-collapsed'); S.collapsed=true; measureLabelWidth(); } });
      KV.get(K_GROUPS).then(function(v){ if(v){ try{ S.groups=JSON.parse(v); }catch(e){} } }); }
    var ov=U.$('#side-overlay'); if(ov) ov.onclick=closeMobile;
    measureLabelWidth();
  }

  // Ukur lebar label terpanjang supaya transisi collapse/expand bisa
  // menyusutkan lebar (squash) alih-alih display:none yang patah.
  function measureLabelWidth(){
    var side = U.$('#sidebar'); if (!side) return;
    var was = document.body.classList.contains('side-collapsed');
    document.body.classList.remove('side-collapsed');
    var max = 0;
    U.$$('.side-label, .side-brand-txt, .side-group-h span', side).forEach(function(el){
      var w = el.scrollWidth || el.offsetWidth || 0;
      if (w > max) max = w;
    });
    if (was) document.body.classList.add('side-collapsed');
    document.documentElement.style.setProperty('--side-label-w', Math.max(64, Math.ceil(max) + 2) + 'px');
  }
  function setCounts(c){ S.counts=Object.assign({archives:0,trash:0}, c||{}); }
  function setQuery(q){ S.q=(q||'').toLowerCase().trim(); render(); }

  window.Sidebar = { render:render, activate:activate, toggle:toggle, toggleMobile:toggleMobile,
    applyState:applyState, setCounts:setCounts, setQuery:setQuery, setChartSub:setChartSub,
    closeMobile:closeMobile, groups:GROUPS, findItem:findItem };
})();
