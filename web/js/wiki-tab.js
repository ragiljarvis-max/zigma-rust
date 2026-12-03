/* ZIGMA wiki-tab.js — tombol "Wiki Rumus" di footer sidebar, tepat di bawah
 * tombol Tentang. Route ke #/wiki (view Views.wiki). Tidak mengubah tombol
 * Tentang (dijaga about.js); hanya menyisipkan tombolnya sendiri setelahnya. */
(function () {
  'use strict';

  var ROUTE = '#/wiki';

  function buildButton(){
    var btn = document.createElement('button');
    btn.className = 'side-about side-wiki';
    btn.id = 'side-wiki';
    btn.setAttribute('data-tip', 'Wiki Rumus');
    btn.setAttribute('data-nav', 'wiki');
    btn.setAttribute('role', 'link');
    btn.setAttribute('tabindex', '0');
    btn.innerHTML = '<span class="side-ico">' + icon('book') + '</span>' +
      '<span class="side-label">Wiki Rumus</span>';
    return btn;
  }

  function wire(btn){
    if (btn.dataset.wired === '1') return;
    btn.dataset.wired = '1';
    btn.addEventListener('click', function(){ location.hash = ROUTE; });
    btn.addEventListener('keydown', function(e){
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); location.hash = ROUTE; }
    });
  }

  function ensureButton(){
    var foot = U.$('#side-foot');
    if (!foot) return false;
    var about = U.$('#side-about');
    var btn = U.$('#side-wiki');
    if (!btn){
      btn = buildButton();
      // taruh tepat setelah Tentang; kalau Tentang belum ada, tambal di akhir
      if (about && about.parentNode === foot) about.insertAdjacentElement('afterend', btn);
      else foot.appendChild(btn);
    } else if (about && about.parentNode === foot && btn.previousElementSibling !== about){
      // about.js bisa membangun ulang footer — jaga urutan wiki di bawah Tentang
      about.insertAdjacentElement('afterend', btn);
    }
    wire(btn);
    return true;
  }

  // Tandai aktif saat route wiki
  function markActive(){
    var on = (location.hash || '').replace(/^#\/?/, '') === 'wiki';
    var btn = U.$('#side-wiki');
    if (btn) btn.classList.toggle('active', on);
  }

  function guard(){
    ensureButton();
    markActive();
  }

  function boot(){
    guard();
    var sidebar = U.$('#sidebar');
    if (sidebar && typeof MutationObserver !== 'undefined'){
      var mo = new MutationObserver(function(){ ensureButton(); markActive(); });
      mo.observe(sidebar, { childList: true, subtree: true, characterData: true });
    }
    window.addEventListener('zigma:route', function(){ setTimeout(guard, 0); });
    window.addEventListener('hashchange', markActive);
  }

  window.WikiTab = { guard: guard };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();