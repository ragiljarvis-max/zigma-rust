/* ZIGMA debug.js — inspector elemen + panel diagnosa (paritas atlas-go, frontend-only). */
(function () {
  'use strict';
  var DBG = { on:false, target:null, showAll:false };
  var boxEl, chipEl, panelEl;

  function ensure(){
    if (boxEl) return;
    boxEl = U.el('div'); boxEl.id='dbg-box'; document.body.appendChild(boxEl);
    chipEl = U.el('div'); chipEl.id='dbg-chip'; document.body.appendChild(chipEl);
    panelEl = U.el('div'); panelEl.id='dbg-panel';
    panelEl.innerHTML =
      '<div class="dbg-head"><span class="dbg-tag">DEBUG</span><span class="dbg-link" data-copy>copy</span></div>'+
      '<div id="dbg-body"></div>'+
      '<div class="dbg-actions"><span class="dbg-link" data-showall>show all</span><span class="dbg-link" data-clear>clear</span></div>';
    document.body.appendChild(panelEl);
    U.$('[data-showall]', panelEl).onclick=function(){ DBG.showAll=!DBG.showAll; renderPanel(); };
    U.$('[data-copy]', panelEl).onclick=function(){ copyInfo(); };
    U.$('[data-clear]', panelEl).onclick=function(){ API.log.length=0; renderPanel(); };
  }

  function isUI(t){ return t instanceof Element && !!t.closest('[data-debug-ui], .sidebar, .topbar'); }
  function isModal(t){ return t instanceof Element && !!t.closest('#modal-bg, .chart-menu'); }

  function selector(el){
    if (!el || el===document.body) return 'body';
    var id = el.id ? '#'+el.id : '';
    var cl = (el.className && typeof el.className==='string') ? '.'+el.className.trim().split(/\s+/).slice(0,2).join('.') : '';
    return el.tagName.toLowerCase()+id+cl;
  }
  function info(el){
    var cs = getComputedStyle(el), r = el.getBoundingClientRect();
    var attrs = {}; Array.prototype.slice.call(el.attributes).forEach(function(a){ attrs[a.name]=a.value; });
    return {
      selector: selector(el), tag: el.tagName.toLowerCase(),
      size: Math.round(r.width)+' × '+Math.round(r.height),
      rect: { x:Math.round(r.x), y:Math.round(r.y), w:Math.round(r.width), h:Math.round(r.height) },
      dataset: Object.assign({}, el.dataset),
      attrs: attrs,
      style: { color:cs.color, background:cs.backgroundColor, font:cs.fontFamily, border:cs.borderTopWidth+' '+cs.borderTopColor },
      text: (el.textContent||'').trim().slice(0,140)
    };
  }
  function chipText(el){
    var r = el.getBoundingClientRect();
    var id = el.id ? '#'+el.id : (el.className && typeof el.className==='string' ? '.'+el.className.trim().split(/\s+/)[0] : '');
    return el.tagName.toLowerCase()+id+'  '+Math.round(r.width)+'×'+Math.round(r.height);
  }

  function onMove(e){
    var t = e.target;
    if (isUI(t) || isModal(t) || t===boxEl || t===chipEl || t===panelEl){ boxEl.style.display='none'; chipEl.style.display='none'; return; }
    var r = t.getBoundingClientRect();
    boxEl.style.display='block'; boxEl.style.left=r.left+'px'; boxEl.style.top=r.top+'px';
    boxEl.style.width=r.width+'px'; boxEl.style.height=r.height+'px';
    chipEl.style.display='block'; chipEl.textContent=chipText(t);
    chipEl.style.left=(r.left)+'px'; chipEl.style.top=(r.top-24)+'px';
    DBG.target = t;
  }
  function onClick(e){
    var t = e.target;
    if (isUI(t) || isModal(t)) return;
    e.preventDefault(); e.stopPropagation();
    DBG.target = t; renderPanel();
    U.copy(JSON.stringify(info(t), null, 2));
  }
  function onKey(e){
    if (e.key==='Escape' && DBG.on){ toggle(); }
    if ((e.ctrlKey||e.metaKey) && e.shiftKey && (e.key==='D'||e.key==='d')){ e.preventDefault(); toggle(); }
  }

  function renderPanel(){
    ensure();
    if (!DBG.on){ panelEl.classList.remove('on'); return; }
    panelEl.classList.add('on');
    var body = U.$('#dbg-body'); var h='';
    if (DBG.target){
      var i = info(DBG.target);
      h += row('tag', i.tag) + row('selector', i.selector) + row('ukuran', i.size) + row('teks', i.text);
      if (DBG.showAll){
        h += '<div class="dbg-attrs"><table>'+Object.keys(i.attrs).map(function(k){ return '<tr><td>'+U.esc(k)+'</td><td>'+U.esc(i.attrs[k])+'</td></tr>'; }).join('')+'</table></div>';
      }
    } else { h += '<div class="dbg-row"><b>Hover lalu klik elemen (kecuali UI/modal).</b></div>'; }
    h += '<div style="height:6px"></div>';
    h += row('versi', (window.__ZIGMA_VERSION__||'-'));
    h += row('tema', ZTHEMES.current());
    h += row('sidebar', document.body.classList.contains('side-collapsed')?'collapsed':'expanded');
    h += row('route', (location.hash||'#/dashboard'));
    h += row('nodes', String(document.getElementsByTagName('*').length));
    h += row('api', String(API.log.length)+' req');
    var last = API.log[API.log.length-1];
    if (last) h += row('req', last.method+' '+last.status+' '+last.ms+'ms');
    if (performance.memory) h += row('mem', Math.round(performance.memory.usedJSHeapSize/1048576)+' MB');
    body.innerHTML = h;
  }
  function row(k,v){ return '<div class="dbg-row"><span>'+U.esc(k)+'</span><b>'+U.esc(v==null?'':v)+'</b></div>'; }
  function copyInfo(){ U.copy(JSON.stringify({ target: DBG.target?info(DBG.target):null, api:API.log.slice(-50), theme:ZTHEMES.current(), route:location.hash }, null, 2)); }

  function toggle(){
    DBG.on = !DBG.on;
    ensure();
    document.body.classList.toggle('zigma-debug', DBG.on);
    if (DBG.on){
      document.addEventListener('mousemove', onMove, true);
      document.addEventListener('click', onClick, true);
      renderPanel();
      U.toast('Debug aktif — hover/klik elemen, ESC keluar');
    } else {
      document.removeEventListener('mousemove', onMove, true);
      document.removeEventListener('click', onClick, true);
      boxEl.style.display='none'; chipEl.style.display='none'; panelEl.classList.remove('on');
    }
    if (window.KV) KV.set('zigma-debug', DBG.on?'1':'0');
  }

  window.toggleDebug = toggle;
  document.addEventListener('keydown', onKey);
  if (window.KV) KV.get('zigma-debug').then(function(v){ if (v==='1') toggle(); });
})();
