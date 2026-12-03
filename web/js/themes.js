/* ZIGMA themes.js — engine 12 preset + picker.
 * Tiap preset mengubah >1 sumbu. Validator membandingkan token antar tema. */
(function () {
  'use strict';
  var THEMES = [
    { slug:'nimbus-soft',      name:'Nimbus Soft',      mode:'light' },
    { slug:'corporate-steel',  name:'Corporate Steel',  mode:'light' },
    { slug:'editorial',        name:'Editorial',        mode:'light' },
    { slug:'terracotta-kiln',  name:'Terracotta Kiln',  mode:'light' },
    { slug:'sage-grid',        name:'Sage Grid',        mode:'light' },
    { slug:'arctic-frost',     name:'Arctic Frost',     mode:'light' },
    { slug:'rose-pine-dawn',   name:'Rosé Pine Dawn',   mode:'light' },
    { slug:'midnight-indigo',  name:'Midnight Indigo',  mode:'dark'  },
    { slug:'carbon-tech',      name:'Carbon Tech',      mode:'dark'  },
    { slug:'obsidian-lime',    name:'Obsidian Lime',    mode:'dark'  },
    { slug:'plum-velvet',      name:'Plum Velvet',      mode:'dark'  },
    { slug:'nord-fjord',       name:'Nord Fjord',       mode:'dark'  }
  ];
  var DEF_LIGHT = 'nimbus-soft', DEF_DARK = 'midnight-indigo';
  var AXES = [
    ['surface','--bg'], ['surface-2','--surface-2'], ['ink','--ink'], ['accent','--accent'],
    ['line','--line'], ['radius','--radius-md'], ['font','--font-display'],
    ['shadow','--shadow-md'], ['pattern','--pattern'], ['motion','--dur'], ['stroke','--icon-stroke']
  ];

  function apply(slug){
    document.documentElement.setAttribute('data-theme', slug);
    try { localStorage.setItem('zigma-theme', slug); } catch(e){}
    if (window.KV) KV.set('zigma-theme', slug);
    window.dispatchEvent(new CustomEvent('zigma:theme', { detail:{ slug:slug } }));
  }
  function isDark(){ return matchMedia('(prefers-color-scheme: dark)').matches; }
  function current(){
    var t; try { t = localStorage.getItem('zigma-theme'); } catch(e){}
    return t || (isDark() ? DEF_DARK : DEF_LIGHT);
  }
  function probe(slug){
    var d = document.createElement('div'); d.setAttribute('data-theme', slug);
    d.style.cssText = 'position:absolute;left:-9999px'; document.body.appendChild(d);
    var cs = getComputedStyle(d), o = {};
    AXES.forEach(function(a){ o[a[0]] = (cs.getPropertyValue(a[1])||'').trim(); });
    d.remove(); return o;
  }
  function axesDiff(a, b){
    var p1 = probe(a), p2 = probe(b), n = 0;
    AXES.forEach(function(a){ if (p1[a[0]] !== p2[a[0]]) n++; });
    return n;
  }
  function validate(){ /* >0 sumbu beda dari nimbus-soft */
    var probs = [];
    THEMES.forEach(function(t){
      if (t.slug === DEF_LIGHT) return;
      var d = axesDiff(DEF_LIGHT, t.slug);
      if (d < 6) probs.push(t.slug + ': hanya ' + d + '/11 sumbu beda (min 6)');
    });
    return probs;
  }
  function renderPicker(el){
    if (!el) return;
    el.innerHTML = '<option disabled>Pilih tema</option>' + THEMES.map(function(t){
      var o = document.createElement('option'); o.value = t.slug; o.textContent = t.name + ' · ' + t.mode;
      if (t.slug === current()) o.selected = true; return o.outerHTML;
    }).join('');
    el.addEventListener('change', function(){ apply(el.value); });
  }
  window.ZTHEMES = { list:THEMES, apply:apply, current:current, renderPicker:renderPicker,
    validate:validate, probe:probe, defLight:DEF_LIGHT, defDark:DEF_DARK };
})();
