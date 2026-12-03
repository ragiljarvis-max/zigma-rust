/* ZIGMA about.js — Tentang (integrity): kredit pembuat, tidak boleh dihapus. */
(function () {
  'use strict';

  var CACHE = null;

  function fetchAbout(){
    if (CACHE) return Promise.resolve(CACHE);
    return API.get('/about').then(function(res){
      CACHE = res;
      return res;
    }).catch(function(){
      return { title:'Created by', lines:['Ragil - WHSP PK','Obi - WHFG PK'], hash:'', version:'' };
    });
  }

  function initials(name){
    var base = String(name||'').split('-')[0].trim();
    return (base.charAt(0)||'?').toUpperCase();
  }

  function closeOnlyModal(title, bodyHTML, onOpen){
    U.modal(title, bodyHTML, onOpen, { dismissible:false });
  }

  function open(){
    fetchAbout().then(function(a){
      var lines = (a.lines||[]).slice(0,2);
      var html = '<div class="about-pop">'+
        '<div class="about-badge">'+icon('users')+'</div>'+
        '<div class="about-title">'+U.esc(a.title||'Created by')+'</div>'+
        '<div class="about-lines">'+
          lines.map(function(n,i){
            return '<div class="about-line" style="--d:'+(i*130+60)+'ms">'+
              '<span class="al-ini">'+U.esc(initials(n))+'</span>'+
              '<span class="al-name">'+U.esc(n)+'</span>'+
            '</div>';
          }).join('')+
        '</div>'+
        '<div class="about-foot">'+
          '<button class="btn" data-theme-pick>'+icon('palette')+' Ganti tema</button>'+
          '<button class="btn primary" data-close>'+icon('x')+' Close</button>'+
        '</div>'+
      '</div>';
      closeOnlyModal('Tentang', html, function(m, close){
        U.$$('[data-close]', m).forEach(function(b){ b.onclick = close; });
        var pick = U.$('[data-theme-pick]', m);
        if (pick) pick.onclick = function(){ close(); if (window.zigmaThemePicker) window.zigmaThemePicker(); };
      });
    });
  }

  // ── guard integrity ──
  function ensureButton(){
    var foot = U.$('#side-foot') || U.$('#sidebar');
    if (!foot) return false;
    var btn = U.$('#side-about');
    if (btn){ normalise(btn); return true; }
    btn = document.createElement('button');
    btn.className = 'side-about';
    btn.id = 'side-about';
    btn.setAttribute('data-tip','Tentang');
    btn.setAttribute('aria-haspopup','dialog');
    btn.innerHTML = '<span class="side-ico">'+icon('info-circle')+'</span>'+
      '<span class="side-label">Tentang</span><span class="about-dot" aria-hidden="true"></span>';
    foot.appendChild(btn);
    wire();
    return true;
  }

  function normalise(btn){
    var label = btn.querySelector('.side-label');
    if (!label || label.textContent !== 'Tentang'){
      if (!label){
        label = document.createElement('span');
        label.className = 'side-label';
        btn.appendChild(label);
      }
      label.textContent = 'Tentang';
    }
    if (!btn.querySelector('.side-ico')) btn.insertAdjacentHTML('afterbegin','<span class="side-ico">'+icon('info-circle')+'</span>');
    if (!btn.querySelector('.about-dot')) btn.insertAdjacentHTML('beforeend','<span class="about-dot" aria-hidden="true"></span>');
  }

  function wire(){
    var btn = U.$('#side-about');
    if (!btn) return;
    if (btn.dataset.wired === '1') return;
    btn.dataset.wired = '1';
    btn.addEventListener('click', open);
    var ico = U.$('#side-about-ico');
    if (ico) ico.innerHTML = icon('info-circle');
  }

  function guard(){
    ensureButton();
    wire();
    var sidebar = U.$('#sidebar');
    if (!sidebar || typeof MutationObserver === 'undefined') return;
    var mo = new MutationObserver(function(){ ensureButton(); wire(); });
    mo.observe(sidebar, { childList:true, subtree:true, characterData:true });
  }

  function boot(){
    guard();
    window.addEventListener('zigma:route', function(){ setTimeout(guard, 0); });
  }

  window.About = { open: open, guard: guard, lines: function(){ return fetchAbout(); } };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
