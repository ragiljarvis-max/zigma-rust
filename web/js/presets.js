/* ZIGMA presets — nilai bawaan (data seed, bukan parameter hitung) + tombol
 * tambah. Owner memutuskan daftar awal; operator boleh menambah sendiri dan
 * tambahan disimpan di preferensi UI per arsip. */
(function(){
  'use strict';
  window.PRESETS = window.PRESETS || {};

  var SEED = {
    // pallet/baris dan baris per ukuran
    rows: [35, 40, 44, 20, 25, 32, 45, 30, 16],
    // dus/pallet
    dus: [108, 132, 96, 120]
  };

  // urutan tetap, duplikat dibuang (96 muncul sekali)
  function uniq(list){
    var out = [], seen = {};
    (list||[]).forEach(function(v){
      var n = Number(v);
      if (!isFinite(n) || n <= 0) return;
      var k = String(n);
      if (seen[k]) return;
      seen[k] = true; out.push(n);
    });
    return out;
  }

  function readExtra(kind){
    try { return JSON.parse(localStorage.getItem('zigma-preset-extra-'+kind) || '[]') || []; }
    catch(e){ return []; }
  }

  function writeExtra(kind, list){
    try { localStorage.setItem('zigma-preset-extra-'+kind, JSON.stringify(uniq(list))); } catch(e){}
  }

  function readHidden(kind){
    try { return JSON.parse(localStorage.getItem('zigma-preset-hidden-'+kind) || '[]') || []; }
    catch(e){ return []; }
  }
  function writeHidden(kind, list){
    try { localStorage.setItem('zigma-preset-hidden-'+kind, JSON.stringify(uniq(list))); } catch(e){}
  }

  // daftar preset aktif: seed + tambahan operator, minus yang disembunyikan,
  // urut, tanpa duplikat.
  PRESETS.list = function(kind){
    var seed = SEED[kind] || [];
    var hidden = readHidden(kind).map(Number);
    return uniq(seed.concat(readExtra(kind))).filter(function(v){ return hidden.indexOf(v) < 0; });
  };

  // Tambah satu nilai preset; mengembalikan daftar baru atau null bila duplikat.
  PRESETS.add = function(kind, value){
    var n = Number(value);
    if (!isFinite(n) || n <= 0) return null;
    var cur = PRESETS.list(kind);
    if (cur.indexOf(n) >= 0) return null;
    writeExtra(kind, cur.concat([n]));
    return PRESETS.list(kind);
  };

  // Sembunyikan satu nilai preset dari dropdown (seed bisa ikut tersembunyi).
  PRESETS.remove = function(kind, value){
    var n = Number(value);
    if (!isFinite(n)) return null;
    var cur = readHidden(kind);
    if (cur.map(Number).indexOf(n) < 0) cur.push(n);
    writeHidden(kind, cur);
    return PRESETS.list(kind);
  };

  // Tempel dropdown + tombol "+" ke host. onChange menerima nilai terpilih.
  PRESETS.attach = function(host, opts){
    if (!host) return;
    opts = opts || {};
    var kind = opts.kind || 'rows';
    var sel = document.createElement('select');
    sel.className = 'select';
    if (opts.compact){
      sel.className = 'select qpick';
    } else if (opts.width) sel.style.width = opts.width;
    var btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'btn sm icon ghost' + (opts.compact ? ' qpick-add' : '');
    btn.title = 'Tambah preset ' + (kind === 'dus' ? 'dus/pallet' : 'pallet/baris');
    btn.innerHTML = (window.icon ? icon('plus') : '+');

    function fill(){
      var list = PRESETS.list(kind);
      sel.innerHTML = list.map(function(v){ return '<option value="'+v+'">'+v+'</option>'; }).join('');
      if (opts.value) sel.value = String(opts.value);
    }
    fill();

    sel.onchange = function(){ if (opts.onChange) opts.onChange(Number(sel.value)); };
    btn.onclick = function(){
      var raw = window.prompt('Nilai preset baru (' + (kind === 'dus' ? 'dus/pallet' : 'pallet/baris') + ')', '');
      if (raw == null) return;
      var next = PRESETS.add(kind, raw);
      if (!next){ U.toast('Nilai tidak valid atau sudah ada','warn'); return; }
      fill();
      sel.value = String(Number(raw));
      if (opts.onChange) opts.onChange(Number(raw));
    };

    host.innerHTML = '';
    host.appendChild(sel);
    host.appendChild(btn);
    return { select: sel, button: btn, reload: fill };
  };
})();
