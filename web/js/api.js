/* ZIGMA api.js — klien /api/v1 + log request (dipakai debug). */
(function () {
  'use strict';
  var API = { base:'/api/v1', log:[] };

  function rec(method, url, status, ms, err){
    API.log.push({ t:Date.now(), method:method, url:url, status:status, ms:Math.round(ms), err:err||'' });
    if (API.log.length > 200) API.log.shift();
    window.dispatchEvent(new CustomEvent('zigma:api', { detail:{ method:method,url:url,status:status,ms:ms } }));
  }

  API.req = function(method, path, body, opts){
    opts = opts || {};
    var url = path.indexOf('http')===0 ? path : (API.base + path);
    var init = { method:method, headers:{} };
    if (body != null && !(body instanceof FormData)){
      init.headers['Content-Type']='application/json'; init.body = JSON.stringify(body);
    } else if (body instanceof FormData){ init.body = body; }
    if (opts.signal) init.signal = opts.signal;
    var t0 = performance.now();
    return fetch(url, init).then(function(r){
      var ct = r.headers.get('content-type')||'';
      var parse = (method==='GET' && !/json/.test(ct)) ? r.blob() : r.json().catch(function(){ return {}; });
      return parse.then(function(j){
        rec(method, url, r.status, performance.now()-t0);
        if (!r.ok) throw new Error((j && (j.error||j.message)) || ('HTTP '+r.status));
        return j;
      });
    }).catch(function(e){ rec(method, url, 0, performance.now()-t0, String(e)); throw e; });
  };
  API.get   = function(p,o){ return API.req('GET', p, null, o); };
  API.post  = function(p,b,o){ return API.req('POST', p, b, o); };
  API.put   = function(p,b,o){ return API.req('PUT', p, b, o); };
  API.patch = function(p,b,o){ return API.req('PATCH', p, b, o); };
  API.del   = function(p,b,o){ return API.req('DELETE', p, b, o); };
  API.state = function(){ return API.get('/state'); };
  window.API = API;
})();
