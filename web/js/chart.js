/* ZIGMA chart.js — adapter ECharts: lazy-load, switcher, reaktif, export lengkap. */
(function () {
  'use strict';
  var loading = null;
  function loadECharts(){
    if (window.echarts) return Promise.resolve(window.echarts);
    if (loading) return loading;
    loading = new Promise(function(resolve, reject){
      var s = document.createElement('script'); s.src = '/vendor/echarts.min.js';
      s.onload = function(){ resolve(window.echarts); };
      s.onerror = function(){ reject(new Error('gagal memuat ECharts')); };
      document.head.appendChild(s);
    });
    return loading;
  }

  function Controller(container, opts){
    this.el = container; this.opts = opts || {};
    this.type = this.opts.type || 'bar';
    this.ds = { labels:[], series:[] };
    this.meta = {};
    this.instance = null;
    this._resize = null;
  }
  Controller.prototype.mount = function(){
    var self = this;
    return loadECharts().then(function(ec){
      self.instance = ec.init(self.el, null, { renderer:(self.opts.renderer||'canvas') });
      self._ro = new ResizeObserver(function(){ if(self.instance) self.instance.resize(); });
      self._ro.observe(self.el);
      if (self.ds.labels.length) self.draw();
      return self;
    });
  };
  Controller.prototype.setData = function(ds, meta){
    this.ds = ds || { labels:[], series:[] }; this.meta = meta || {};
    this.draw(); return this;
  };
  Controller.prototype.setType = function(id){ this.type = id; this.draw(); return this; };
  Controller.prototype.build = function(){ return chartType(this.type).build(this.ds); };
  Controller.prototype.draw = function(){
    if (!this.instance) return;
    var opt = this.build();
    var ec = getComputedStyle(document.documentElement);
    var bg = ec.getPropertyValue('--surface').trim();
    this.instance.setOption(Object.assign({ backgroundColor:'transparent' }, opt), { notMerge:true, lazyUpdate:false });
    if (this.opts.universalTransition !== false) this.instance.setOption({ universalTransition:true }, false);
  };
  Controller.prototype.refreshTheme = function(){ if(this.instance){ this.instance.dispose(); var self=this; loadECharts().then(function(ec){ var c=self.el; self.instance=ec.init(c); self.draw(); }); } };
  Controller.prototype.destroy = function(){ if(this._ro) this._ro.disconnect(); if(this.instance) this.instance.dispose(); this.instance=null; };

  Controller.prototype._title = function(){
    var m = this.meta || {};
    return 'ZIGMA · ' + (m.chart||this.type) + ' · ' + (m.metric||'') + (m.group?(' per '+m.group):'') +
      (m.archive?(' · '+m.archive):'') + (m.period?(' · '+m.period):'');
  };
  Controller.prototype.exportPNG = function(){
    if (!this.instance) return;
    var url = this.instance.getDataURL({ type:'png', pixelRatio:2, backgroundColor:getComputedStyle(document.documentElement).getPropertyValue('--surface').trim() });
    U.download(fname(this.meta,'png'), dataURLtoBlob(url));
  };
  Controller.prototype.exportSVG = function(){
    if (!this.instance) return;
    try {
      var url = this.instance.getDataURL({ type:'svg' });
      U.download(fname(this.meta,'svg'), dataURLtoBlob(url));
    } catch(e){ U.toast('Renderer SVG tidak aktif — pakai PNG.'); }
  };
  Controller.prototype.exportPNGWithTable = function(){
    if (!this.instance) return;
    var self=this;
    var chartURL = this.instance.getDataURL({ type:'png', pixelRatio:2, backgroundColor:getComputedStyle(document.documentElement).getPropertyValue('--surface').trim() });
    var img = new Image();
    img.onload = function(){
      var rows = self.ds.series;
      var labels = self.ds.labels;
      var cw = 120, xw = 160, rh = 26;
      var tableW = xw + labels.length*cw;
      var W = Math.max(img.width, tableW) + 40;
      var headerH = 54;
      var tableH = headerH + 34 + rows.length*rh + 20;
      var canvas = document.createElement('canvas');
      canvas.width = W; canvas.height = img.height + tableH + 20;
      var ctx = canvas.getContext('2d');
      var cs = getComputedStyle(document.documentElement);
      var ink = cs.getPropertyValue('--ink').trim(), line = cs.getPropertyValue('--line').trim(), surface = cs.getPropertyValue('--surface').trim();
      ctx.fillStyle = surface; ctx.fillRect(0,0,canvas.width,canvas.height);
      // judul + metadata
      ctx.fillStyle = ink; ctx.font = 'bold 16px sans-serif';
      ctx.fillText(self._title(), 20, 30);
      ctx.font = '12px monospace'; ctx.fillStyle = cs.getPropertyValue('--ink-muted').trim();
      ctx.fillText(JSON.stringify(self.meta), 20, 50);
      ctx.drawImage(img, (W-img.width)/2, 62);
      // tabel angka
      var y = img.height + 70;
      ctx.fillStyle = ink; ctx.font = 'bold 12px sans-serif'; ctx.fillText('Angka', 20, y); y += 12;
      ctx.font = '11px monospace'; ctx.fillStyle = cs.getPropertyValue('--ink-muted').trim();
      // header
      ctx.strokeStyle = line; ctx.beginPath(); ctx.moveTo(20,y+18); ctx.lineTo(20+tableW, y+18); ctx.stroke();
      ctx.fillStyle = ink; ctx.fillText('Seri', 20, y+14);
      labels.forEach(function(l,i){ ctx.fillText(short(l), 20+xw+i*cw, y+14); });
      var yy = y+34;
      rows.forEach(function(s){
        ctx.fillStyle = ink; ctx.fillText(short(s.label), 20, yy);
        s.values.forEach(function(v,i){ ctx.fillText(U.n0(v), 20+xw+i*cw, yy); });
        yy += rh;
      });
      canvas.toBlob(function(b){ U.download(fname(self.meta,'png'), b); }, 'image/png');
    };
    img.src = chartURL;
  };
  Controller.prototype.exportCSV = function(){
    var rows = [['# '+this._title()], ['meta', JSON.stringify(this.meta)], []];
    rows.push(['seri'].concat(this.ds.labels));
    this.ds.series.forEach(function(s){ rows.push([s.label].concat(s.values)); });
    U.download(fname(this.meta,'csv'), new Blob([U.csv(rows)], { type:'text/csv' }));
  };
  Controller.prototype.exportXLSX = function(){
    var m = this.meta || {};
    var q = [];
    if (m.archive) q.push('archive='+encodeURIComponent(m.archive));
    if (m.group) q.push('group='+encodeURIComponent(m.group));
    if (m.metric) q.push('metric='+encodeURIComponent(m.metric));
    if (m.by) q.push('by='+encodeURIComponent(m.by));
    if (m.cell) q.push('cell='+encodeURIComponent(m.cell));
    window.open('/api/v1/export.chart.xlsx?'+q.join('&'), '_blank');
  };

  function short(s){ s=String(s); return s.length>14 ? s.slice(0,13)+'…' : s; }
  function fname(meta, ext){ var d=new Date(), p=function(n){return String(n).padStart(2,'0');}; var ts=d.getFullYear()+p(d.getMonth()+1)+p(d.getDate())+'-'+p(d.getHours())+p(d.getMinutes())+p(d.getSeconds());
    return 'zigma_'+((meta&&meta.chart)||'chart')+'_'+((meta&&meta.archive)||'arsip').replace(/[^\w.-]+/g,'_')+'_'+ts+'.'+ext; }
  function dataURLtoBlob(u){ var m=u.split(','); var bin=atob(m[1]); var arr=new Uint8Array(bin.length); for(var i=0;i<bin.length;i++) arr[i]=bin.charCodeAt(i); return new Blob([arr], { type:m[0].split(':')[1].split(';')[0] }); }

  function openTypeMenu(anchor, current, onPick){
    var box = document.createElement('div'); box.className='chart-menu on';
    box.innerHTML = '<div class="row" style="margin-bottom:8px"><b style="font-size:12px">Pilih tipe chart</b></div>'+
      '<div class="thumbs">'+ (window.CHART_TYPES||[]).map(function(t){
        return '<button class="thumb'+(t.id===current?' on':'')+'" data-t="'+t.id+'" title="'+U.esc(t.label)+'">'+t.thumb+'<span>'+U.esc(t.label)+'</span></button>';
      }).join('') +'</div>';
    document.body.appendChild(box);
    var r = anchor.getBoundingClientRect();
    box.style.position='fixed'; box.style.top = (r.bottom+6)+'px';
    box.style.left = Math.max(8, Math.min(r.left, window.innerWidth-440))+'px';
    function close(){ box.remove(); document.removeEventListener('mousedown', onDoc); }
    function onDoc(e){ if(!box.contains(e.target) && e.target!==anchor) close(); }
    setTimeout(function(){ document.addEventListener('mousedown', onDoc); }, 0);
    U.$$('[data-t]', box).forEach(function(b){ b.onclick=function(){ onPick(b.getAttribute('data-t')); close(); }; });
    return close;
  }

  window.Chart = { Controller:Controller, load:loadECharts, openTypeMenu:openTypeMenu };
})();
