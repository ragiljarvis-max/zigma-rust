/* ZIGMA KV — persistensi preferensi via IndexedDB (fallback localStorage).
 * Key yang dipakai: zigma-theme, zigma-sidebar, zigma-side-groups, zigma-sec-vis,
 * zigma-chart-type:<id>, zigma-nav. Semua nilai string. */
(function () {
  'use strict';
  var DB_NAME = 'zigma-kv', STORE = 'kv', VERSION = 1;
  var mem = {}, dbp = null;

  function lsGet(k){ try { return localStorage.getItem(k); } catch(e){ return null; } }
  function lsSet(k,v){ try { localStorage.setItem(k,v); } catch(e){} }
  function lsDel(k){ try { localStorage.removeItem(k); } catch(e){} }

  function openDB(){
    if (dbp) return dbp;
    dbp = new Promise(function(resolve,reject){
      if (typeof indexedDB === 'undefined' || !indexedDB){ reject(new Error('no-idb')); return; }
      var req;
      try { req = indexedDB.open(DB_NAME, VERSION); } catch(e){ reject(e); return; }
      req.onupgradeneeded = function(){ req.result.createObjectStore(STORE,{ keyPath:'k' }); };
      req.onsuccess = function(){ resolve(req.result); };
      req.onerror = function(){ reject(req.error || new Error('idb-open-failed')); };
      req.onblocked = function(){ reject(new Error('idb-blocked')); };
    });
    return dbp;
  }
  function idbRun(mode, fn){
    return openDB().then(function(db){
      return new Promise(function(resolve,reject){
        var tx, out;
        try { tx = db.transaction(STORE, mode); out = fn(tx.objectStore(STORE)); }
        catch(e){ reject(e); return; }
        tx.oncomplete = function(){ resolve(out && ('result' in out) ? out.result : undefined); };
        tx.onerror = tx.onabort = function(){ reject(tx.error || new Error('idb-tx-failed')); };
      });
    });
  }
  function idbGet(k){
    return idbRun('readonly', function(st){ return st.get(k); })
      .then(function(row){ return (row && row.v != null) ? String(row.v) : null; })
      .catch(function(){ return null; });
  }

  window.KV = {
    ready: openDB().then(function(){ return true; }).catch(function(){ return false; }),
    get: function(k){
      if (k in mem) return Promise.resolve(mem[k]);
      var ls = lsGet(k);
      if (ls !== null){ mem[k] = ls; return Promise.resolve(ls); }
      return idbGet(k).then(function(v){ if (v !== null) mem[k] = v; return v; });
    },
    set: function(k,v){
      var sv = String(v); mem[k] = sv; lsSet(k,sv);
      return idbRun('readwrite', function(st){ return st.put({ k:k, v:sv }); }).catch(function(){});
    },
    del: function(k){
      delete mem[k]; lsDel(k);
      return idbRun('readwrite', function(st){ return st.delete(k); }).catch(function(){});
    },
    keys: function(){
      return idbRun('readonly', function(st){ return st.getAll(); })
        .then(function(rows){ return (rows||[]).map(function(r){ return r.k; }); })
        .catch(function(){ return Object.keys(mem); });
    }
  };
})();
