/* ZIGMA chart-types.js — registry tipe chart (ECharts) + thumbnail SVG statis.
 * dataset = { labels:[...], series:[{ label, values:[] }], metric } */
(function () {
  'use strict';

  function svg(inner){
    return '<svg viewBox="0 0 64 34" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">'+inner+'</svg>';
  }
  // thumbnail sederhana (statis, offline)
  var T = {
    bar:        svg('<line x1="10" y1="30" x2="10" y2="14"/><line x1="22" y1="30" x2="22" y2="8"/><line x1="34" y1="30" x2="34" y2="20"/><line x1="46" y1="30" x2="46" y2="12"/><line x1="4" y1="30" x2="60" y2="30"/>'),
    groupedBar: svg('<line x1="10" y1="30" x2="10" y2="16"/><line x1="16" y1="30" x2="16" y2="10"/><line x1="30" y1="30" x2="30" y2="20"/><line x1="36" y1="30" x2="36" y2="14"/><line x1="4" y1="30" x2="60" y2="30"/>'),
    stackedBar: svg('<line x1="10" y1="30" x2="10" y2="10"/><line x1="22" y1="30" x2="22" y2="14"/><line x1="34" y1="30" x2="34" y2="8"/><line x1="10" y1="20" x2="22" y2="20"/><line x1="22" y1="24" x2="34" y2="24"/><line x1="4" y1="30" x2="60" y2="30"/>'),
    line:       svg('<polyline points="6,26 18,18 30,22 42,10 58,14"/>'),
    area:       svg('<path d="M6 26 L18 18 L30 22 L42 10 L58 14 L58 30 L6 30 Z"/>'),
    stepped:    svg('<polyline points="6,26 18,26 18,16 34,16 34,22 58,22"/>'),
    scatter:    svg('<circle cx="12" cy="22" r="2"/><circle cx="22" cy="12" r="2"/><circle cx="32" cy="18" r="2"/><circle cx="44" cy="9" r="2"/><circle cx="54" cy="20" r="2"/>'),
    pie:        svg('<circle cx="32" cy="17" r="12"/><line x1="32" y1="17" x2="32" y2="5"/><line x1="32" y1="17" x2="44" y2="17"/>'),
    radar:      svg('<polygon points="32,5 52,17 44,31 20,31 12,17"/>'),
    heatmap:    svg('<rect x="8" y="6" width="12" height="10"/><rect x="22" y="6" width="12" height="10"/><rect x="36" y="6" width="12" height="10"/><rect x="8" y="18" width="12" height="10"/><rect x="22" y="18" width="12" height="10"/><rect x="36" y="18" width="12" height="10"/>'),
    treemap:    svg('<rect x="6" y="6" width="24" height="22"/><rect x="32" y="6" width="12" height="10"/><rect x="46" y="6" width="12" height="10"/><rect x="32" y="18" width="26" height="10"/>'),
    funnel:     svg('<path d="M8 6 H56 L44 16 H20 Z"/><path d="M20 18 H44 L36 28 H28 Z"/>'),
    gauge:      svg('<path d="M10 28 A22 22 0 0 1 54 28"/><line x1="32" y1="28" x2="44" y2="16"/>')
  };

  function colorAt(cs, i){
    var key = ['--accent','--ok','--warn','--accent-hover','--danger','--ink-muted'][i%6];
    return (cs.getPropertyValue(key)||'').trim() || '#5B6CF0';
  }
  function palette(){
    var cs = getComputedStyle(document.documentElement);
    return [cs.getPropertyValue('--accent').trim(), cs.getPropertyValue('--ok').trim(),
            cs.getPropertyValue('--warn').trim(), cs.getPropertyValue('--accent-hover').trim(),
            cs.getPropertyValue('--danger').trim(), cs.getPropertyValue('--ink-muted').trim()];
  }
  function base(ds){
    var cs = getComputedStyle(document.documentElement);
    var ink = cs.getPropertyValue('--ink-muted').trim(), line = cs.getPropertyValue('--line').trim();
    return {
      color: palette(),
      textStyle:{ fontFamily: cs.getPropertyValue('--font-body').trim(), color: ink },
      animationDuration: matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 500,
      tooltip:{ trigger:'axis' },
      legend:{ top:0, textStyle:{ color: ink } },
      grid:{ left:10, right:16, top:34, bottom:24, containLabel:true },
      xAxis:{ type:'category', data: ds.labels, axisLine:{ lineStyle:{ color:line } }, axisLabel:{ color:ink } },
      yAxis:{ type:'value', splitLine:{ lineStyle:{ color:line } }, axisLabel:{ color:ink } }
    };
  }

  var TYPES = [
    { id:'bar', label:'Bar', thumb:T.bar, build:function(ds){ var o=base(ds); o.series=ds.series.map(function(s){ return { name:s.label, type:'bar', data:s.values }; }); return o; } },
    { id:'groupedBar', label:'Grouped Bar', thumb:T.groupedBar, build:function(ds){ var o=base(ds); o.series=ds.series.map(function(s){ return { name:s.label, type:'bar', data:s.values }; }); return o; } },
    { id:'stackedBar', label:'Stacked Bar', thumb:T.stackedBar, build:function(ds){ var o=base(ds); o.series=ds.series.map(function(s){ return { name:s.label, type:'bar', stack:'total', data:s.values }; }); return o; } },
    { id:'line', label:'Line', thumb:T.line, build:function(ds){ var o=base(ds); o.series=ds.series.map(function(s){ return { name:s.label, type:'line', smooth:true, data:s.values }; }); return o; } },
    { id:'area', label:'Area', thumb:T.area, build:function(ds){ var o=base(ds); o.series=ds.series.map(function(s){ return { name:s.label, type:'line', smooth:true, areaStyle:{}, data:s.values }; }); return o; } },
    { id:'stepped', label:'Stepped', thumb:T.stepped, build:function(ds){ var o=base(ds); o.series=ds.series.map(function(s){ return { name:s.label, type:'line', step:'end', data:s.values }; }); return o; } },
    { id:'scatter', label:'Scatter', thumb:T.scatter, build:function(ds){ var o=base(ds); o.tooltip.trigger='item'; o.series=ds.series.map(function(s){ return { name:s.label, type:'scatter', data:s.values }; }); return o; } },
    { id:'pie', label:'Pie / Donut', thumb:T.pie, build:function(ds){ return { color:palette(), tooltip:{trigger:'item'}, legend:{bottom:0}, series:[{ type:'pie', radius:['45%','70%'], data:ds.labels.map(function(l,i){ return { name:l, value:(ds.series[0]||{values:[]}).values[i]||0 }; }) }] }; } },
    { id:'radar', label:'Radar', thumb:T.radar, build:function(ds){ var max=Math.max.apply(null, [1].concat((ds.series[0]||{values:[]}).values)); return { color:palette(), tooltip:{}, radar:{ indicator:ds.labels.map(function(l){ return { name:l, max:max*1.1 }; }) }, series:[{ type:'radar', data:ds.series.map(function(s){ return { name:s.label, value:s.values }; }) }] }; } },
    { id:'heatmap', label:'Heatmap', thumb:T.heatmap, build:function(ds){ var data=[]; ds.series.forEach(function(s,y){ s.values.forEach(function(v,x){ data.push([x,y,v]); }); }); var mx=0; data.forEach(function(d){ if(d[2]>mx) mx=d[2]; }); return { tooltip:{}, grid:{left:60,right:16,top:20,bottom:60,containLabel:true}, xAxis:{type:'category',data:ds.labels}, yAxis:{type:'category',data:ds.series.map(function(s){return s.label;})}, visualMap:{min:0,max:mx||1,calculable:true,orient:'horizontal',left:'center',bottom:0}, series:[{ type:'heatmap', data:data }] }; } },
    { id:'treemap', label:'Treemap', thumb:T.treemap, build:function(ds){ return { color:palette(), tooltip:{}, series:[{ type:'treemap', data:ds.labels.map(function(l,i){ return { name:l, value:(ds.series[0]||{values:[]}).values[i]||0 }; }) }] }; } },
    { id:'funnel', label:'Funnel', thumb:T.funnel, build:function(ds){ return { color:palette(), tooltip:{trigger:'item'}, series:[{ type:'funnel', data:ds.labels.map(function(l,i){ return { name:l, value:(ds.series[0]||{values:[]}).values[i]||0 }; }).sort(function(a,b){return b.value-a.value;}) }] }; } },
    { id:'gauge', label:'Gauge', thumb:T.gauge, build:function(ds){ var v=(ds.series[0]||{values:[0]}).values[0]||0; var mx=Math.max.apply(null,[1].concat((ds.series[0]||{values:[]}).values)); return { tooltip:{}, series:[{ type:'gauge', max:mx*1.2, progress:{show:true}, detail:{ formatter:'{value}' }, data:[{ value:v, name:ds.metric||'' }] }] }; } }
  ];

  window.CHART_TYPES = TYPES;
  window.chartType = function(id){ return TYPES.filter(function(t){ return t.id===id; })[0] || TYPES[0]; };
})();
