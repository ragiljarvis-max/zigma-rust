/* view: report — Laporan Mutasi Stock Per Cell (dot-matrix, print native, PDF) */
(function () {
  'use strict';
  window.Views = window.Views || {};

  var S = { archiveId:0, ar:null, cells:[], picked:[], paper:'letter8', cpi:17, lines:false,
            start:'', end:'', prefs:null, printers:[], defPrinter:'', busy:false, xlsxSheet:'all',
            pdf:{ font:0, margin:0.25, orient:'portrait' } };

  var PAPERS = [['letter8','Letter 8×11'],['letter85','Letter 8½×11'],['a4','A4']];
  var CPIS   = [['10','10 cpi'],['12','12 cpi'],['13','13 cpi'],['15','15 cpi'],['17','17 cpi'],
                ['18','18 cpi'],['20','20 cpi'],['24','24 cpi']];
  var CPI_NOTE = {
    '10':'huruf besar — 6 angka turun ke baris kedua',
    '12':'huruf besar — kolom lebih sedikit',
    '13':'huruf agak besar',
    '15':'huruf agak besar',
    '17':'default — seimbang',
    '18':'huruf kecil — kolom lebar',
    '20':'huruf kecil & rapat — kolom terbanyak',
    '24':'huruf sangat kecil — kolom terlebar'
  };
  var PDF_FONTS   = [['0','Otomatis'],['6','6 pt'],['8','8 pt'],['10','10 pt'],['12','12 pt'],
                     ['14','14 pt'],['16','16 pt'],['20','20 pt'],['24','24 pt']];
  var PDF_MARGINS = [['0.05','0,05"'],['0.25','0,25"'],['0.5','0,5"'],['1','1"'],['1.5','1,5"']];
  var PDF_ORIENTS = [['portrait','Portrait'],['landscape','Landscape']];

  window.Views.report = { render: function(main){
    return Z.requireArchive().then(function(){
      var ar = App.archiveFor('kpi');
      if (!ar) throw new Error('Belum ada arsip. Import dulu.');
      S.ar = ar; S.archiveId = ar.id;
      S.prefs = U.prefsFor(ar.id, 'report:'+ar.id);
      return S.prefs.ready().then(function(){
        S.paper   = S.prefs.get('paper', 'letter8');
        S.cpi     = S.prefs.get('cpi', 17);
        S.lines   = S.prefs.get('lines', false);
        S.start   = S.prefs.get('start', '');
        S.end     = S.prefs.get('end', '');
        S.picked  = S.prefs.get('cells', []).slice();
        S.pdf.font   = S.prefs.get('pdf_font', 0);
        S.pdf.margin = S.prefs.get('pdf_margin', 0.25);
        S.pdf.orient = S.prefs.get('pdf_orient', 'portrait');
        S.xlsxSheet  = S.prefs.get('xlsx_sheet', 'all');
        main.innerHTML = bodyHTML(ar);
        Z.wireSections(main);
        wireToolbar(main);
        return Promise.all([loadCells(ar.id), loadPrinters()]).then(function(){
          paintCells(main);
          return loadText();
        });
      });
    });
  }};

  // cpiNote: keterangan pitch untuk UI — cpi besar = huruf kecil/rapat/kolom banyak.
  function cpiNote(cpi){ return CPI_NOTE[String(cpi)] || ''; }
  // fileHint: pola nama file unduhan (sama dengan server).
  function fileHint(ext, plain){
    var cells = pickedCells(), seg = 'semua-cell';
    if (cells.length === 1) seg = cells[0];
    else if (cells.length > 1 && cells.length <= 3) seg = cells.join('+');
    else if (cells.length > 3) seg = cells.length + '-cell';
    var d = new Date(), p2 = function(n){ return (n < 10 ? '0' : '') + n; };
    return 'Mutasi_' + seg + '_' + p2(d.getDate()) + '-' + p2(d.getMonth() + 1) + '-' +
      String(d.getFullYear()).slice(2) + (plain ? '_plain' : '') + '.' + ext;
  }
  window.Views.report.cpiNote = cpiNote;
  window.Views.report.fileHint = fileHint;

  function bodyHTML(ar){
    return Z.section('report','Laporan Mutasi Stock — '+U.esc(ar.name),'file-analytics',
      '<div class="row wrap" style="margin-bottom:10px;gap:8px">'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Arsip '+
          '<select class="select" id="r-archive" style="width:230px"></select></label>'+
        '<span id="r-cell-host"></span>'+
        '<span class="muted">Periode</span>'+
        '<span id="r-start"></span><span class="muted">s/d</span><span id="r-end"></span>'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Kertas '+
          '<select class="select" id="r-paper" style="width:130px">'+
            PAPERS.map(function(p){ return '<option value="'+p[0]+'">'+U.esc(p[1])+'</option>'; }).join('')+
          '</select></label>'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Font '+
          '<select class="select" id="r-cpi" style="width:100px">'+
            CPIS.map(function(c){ return '<option value="'+c[0]+'">'+U.esc(c[1])+'</option>'; }).join('')+
          '</select></label>'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">'+
          '<input type="checkbox" id="r-lines"> Garis tabel</label>'+
        '<span class="muted" id="r-cpi-note"></span>'+
      '</div>'+
      '<div class="row wrap" style="margin-bottom:10px;gap:8px">'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Printer '+
          '<select class="select" id="r-printer" style="width:220px"></select></label>'+
        '<button class="btn primary" id="r-print">'+icon('printer')+' Print</button>'+
        '<button class="btn" id="r-test">'+icon('printer')+' Test</button>'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Sheet '+
          '<select class="select" id="r-xlsx-mode" style="width:190px">'+
            '<option value="all">Semua cell turun (1 sheet)</option>'+
            '<option value="cell">1 cell = 1 sheet</option>'+
          '</select></label>'+
        '<button class="btn" id="r-xlsx">'+icon('file-type-xls')+' Export .xlsx</button>'+
        '<button class="btn" id="r-plain">'+icon('file-type-xls')+' XLSX Plain</button>'+
        '<button class="btn" id="r-pdf">'+icon('eye')+' Pratinjau .pdf</button>'+
        '<button class="btn" id="r-txt">'+icon('download')+' Unduh .txt</button>'+
        '<span class="right"></span><span class="muted" id="r-note"></span>'+
      '</div>'+
      '<pre class="report-pre" id="r-pre" aria-live="polite"></pre>'+
      '<p class="muted" style="margin-top:8px">Pilih <b>Font (cpi)</b> sama dengan pitch printer '+
        '(10/12/13/15/17/18/20/24 cpi) — jangan PS/proportional. Cetak printer selalu portrait (RAW); '+
        'orientasi landscape hanya untuk .pdf. Kolom Cell hanya di judul blok. '+
        'Periode hanya label judul — data baris tidak punya tanggal. '+
        'Kapasitas belum diisi tampil "-". '+
        'Sheet: <b>Semua cell turun</b> = satu sheet; <b>1 cell = 1 sheet</b> memecah workbook '+
        'per cell (LAPORAN menambah sheet TOTAL di akhir).</p>', false,
      U.fmtRange(ar.period_start, ar.period_end));
  }

  function wireToolbar(main){
    Z.archiveSelect(U.$('#r-archive', main), function(){ Router.render(); });
    U.$('#r-paper', main).value = S.paper;
    U.$('#r-cpi', main).value = String(S.cpi);
    U.$('#r-lines', main).checked = !!S.lines;
    U.$('#r-xlsx-mode', main).value = S.xlsxSheet;
    U.datePicker(U.$('#r-start', main), { value:S.start, onChange:function(v){ S.start=v; S.prefs.set('start',v); loadText(); } });
    U.datePicker(U.$('#r-end', main), { value:S.end, onChange:function(v){ S.end=v; S.prefs.set('end',v); loadText(); } });
    U.$('#r-paper', main).onchange = function(e){ S.paper=e.target.value; S.prefs.set('paper',S.paper); loadText(); };
    U.$('#r-cpi', main).onchange = function(e){
      S.cpi=Number(e.target.value); S.prefs.set('cpi',S.cpi); paintCpiNote(main); loadText();
    };
    U.$('#r-lines', main).onchange = function(e){ S.lines=!!e.target.checked; S.prefs.set('lines',S.lines); loadText(); };
    U.$('#r-xlsx-mode', main).onchange = function(e){
      S.xlsxSheet = e.target.value; S.prefs.set('xlsx_sheet', S.xlsxSheet);
    };
    paintCpiNote(main);
    U.$('#r-txt', main).onclick = function(){ window.open('/api/v1/report.txt'+query(true), '_blank'); };
    U.$('#r-xlsx', main).onclick = function(){ window.open('/api/v1/report.xlsx'+query(false), '_blank'); };
    U.$('#r-plain', main).onclick = function(){ window.open('/api/v1/report.plain.xlsx'+query(false), '_blank'); };
    U.$('#r-pdf', main).onclick = pdfModal;
    U.$('#r-test', main).onclick = testPrint;
    U.$('#r-print', main).onclick = print;
  }
  function paintCpiNote(main){
    var n = U.$('#r-cpi-note', main);
    if (n) n.textContent = cpiNote(S.cpi);
  }

  function loadCells(id){
    return API.get('/archives/'+id+'/cells').then(function(res){
      S.cells = res.cells || [];
      if (!S.picked.length) S.picked = S.cells.slice();
    }).catch(function(){ S.cells = []; });
  }
  function paintCells(main){
    var host = U.$('#r-cell-host', main); if (!host) return;
    host.innerHTML = '';
    if (!S.cells.length) return;
    S.picked = S.cells.filter(function(c){ return S.picked.indexOf(c) >= 0; });
    U.checkDropdown(host, {
      label:'Cell', icon:'adjustments', width:280, allLabel:'Semua cell',
      items: S.cells.map(function(c){ return { value:c, label:c, checked: S.picked.indexOf(c) >= 0 }; }),
      onChange:function(vals){
        S.picked = vals.length ? vals.slice() : [];
        S.prefs.set('cells', S.picked);
        loadText();
      }
    });
  }
  function loadPrinters(){
    return API.get('/printers').then(function(res){
      S.printers = res.printers || [];
      S.defPrinter = res.default || '';
      var sel = U.$('#r-printer');
      if (!sel) return;
      sel.innerHTML = S.printers.map(function(p){
        return '<option value="'+U.esc(p)+'"'+(p===S.defPrinter?' selected':'')+'>'+U.esc(p)+'</option>';
      }).join('') || '<option value="">(tidak ada printer)</option>';
      var btn = U.$('#r-print');
      if (btn) btn.disabled = !S.printers.length;
      note(S.printers.length ? '' : 'Printer tidak terdeteksi — pakai Export .xlsx.');
    }).catch(function(){ note('Daftar printer gagal dimuat — pakai Export .xlsx.'); });
  }
  function note(t){ var n = U.$('#r-note'); if (n) n.textContent = t; }

  function pickedCells(){
    if (!S.cells.length) return [];
    if (S.picked.length >= S.cells.length) return [];
    return S.picked.slice();
  }
  function query(withPeriod){
    var cells = pickedCells();
    return Z.q({
      archive:S.archiveId, cell:cells.join(','), paper:S.paper, cpi:S.cpi,
      lines:S.lines?'1':'', start:withPeriod?S.start:'', end:withPeriod?S.end:'',
      sheet:S.xlsxSheet === 'cell' ? 'cell' : ''
    });
  }
  function pdfQuery(dl){
    return Z.q({
      archive:S.archiveId, cell:pickedCells().join(','), paper:S.paper, cpi:S.cpi,
      lines:S.lines?'1':'', start:S.start, end:S.end,
      margin:S.pdf.margin, font:S.pdf.font, orient:S.pdf.orient, dl:dl?'1':'0'
    });
  }
  function loadText(){
    var pre = U.$('#r-pre'); if (!pre) return Promise.resolve();
    pre.textContent = 'memuat…';
    return API.get('/report.txt'+query(true)).then(function(blob){
      return blob.text();
    }).then(function(t){
      pre.textContent = t || '(kosong)';
      note('');
    }).catch(function(e){ pre.textContent = ''; note('Laporan gagal: '+e.message); });
  }

  // ── cetak: konfirmasi y/n dulu (tampilkan printer, kertas, cpi, garis, cell) ──
  function print(){
    if (!S.printers.length){ U.toast('Printer tidak terdeteksi — pakai Export .xlsx', 'warn'); return; }
    var printer = U.$('#r-printer').value || S.defPrinter;
    var cells = pickedCells();
    var paperLabel = PAPERS.filter(function(p){ return p[0] === S.paper; })[0];
    U.modal('Cetak laporan ke printer?',
      '<p>Laporan akan dikirim ke printer <b>'+U.esc(printer)+'</b>.</p>'+
      '<ul class="muted" style="margin:8px 0 0 18px">'+
        '<li>Kertas: '+U.esc(paperLabel ? paperLabel[1] : S.paper)+' (portrait, RAW)</li>'+
        '<li>Font: '+S.cpi+' cpi</li>'+
        '<li>Garis tabel: '+(S.lines?'ya':'tidak')+'</li>'+
        '<li>Cell: '+(cells.length ? U.esc(cells.join(', ')) : 'semua cell')+'</li>'+
      '</ul>'+
      '<div class="row" style="margin-top:12px"><button class="btn primary" id="rp-y">Ya, cetak</button>'+
        '<button class="btn ghost" data-close>Tidak</button></div>',
      function(m){
        m.querySelector('#rp-y').onclick = function(){
          U.closeModal();
          S.busy = true; note('mengirim ke '+printer+'…');
          API.post('/report/print', {
            archive:S.archiveId, cells:cells, paper:S.paper, cpi:S.cpi, lines:S.lines,
            start:S.start, end:S.end, printer:printer
          }).then(function(){
            S.busy = false; note('terkirim ke '+printer);
            U.toast('Laporan terkirim ke '+printer, 'ok');
          }).catch(function(e){
            S.busy = false;
            note('gagal cetak: '+e.message);
            U.toast('Cetak gagal — pakai Export .xlsx', 'err');
          });
        };
      });
  }

  // ── test print: halaman uji 2 baris, tak butuh arsip; tanpa printer → 409 ──
  function testPrint(){
    if (!S.printers.length){ U.toast('Printer tidak terdeteksi — pakai Export .xlsx', 'warn'); return; }
    var printer = U.$('#r-printer').value || S.defPrinter;
    S.busy = true; note('mengirim halaman uji ke '+printer+'…');
    API.post('/report/test-print', { paper:S.paper, cpi:S.cpi, lines:S.lines, printer:printer })
      .then(function(){
        S.busy = false; note('halaman uji terkirim ke '+printer);
        U.toast('Halaman uji terkirim ke '+printer, 'ok');
      }).catch(function(e){
        S.busy = false;
        note('gagal cetak uji: '+e.message);
        U.toast('Cetak uji gagal: '+e.message, 'err');
      });
  }

  // ── pratinjau .pdf: iframe + kontrol Font/Margin/Orientasi, reload debounce ──
  function pdfModal(){
    U.modal('Pratinjau .pdf',
      '<div class="row wrap" style="margin-bottom:8px;gap:8px;align-items:center">'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Font '+
          '<select class="select" id="rp-font" style="width:110px">'+
            PDF_FONTS.map(function(f){ return '<option value="'+f[0]+'">'+U.esc(f[1])+'</option>'; }).join('')+
          '</select></label>'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Margin '+
          '<select class="select" id="rp-margin" style="width:90px">'+
            PDF_MARGINS.map(function(f){ return '<option value="'+f[0]+'">'+U.esc(f[1])+'</option>'; }).join('')+
          '</select></label>'+
        '<label class="fld" style="flex-direction:row;gap:6px;align-items:center">Orientasi '+
          '<select class="select" id="rp-orient" style="width:120px">'+
            PDF_ORIENTS.map(function(f){ return '<option value="'+f[0]+'">'+U.esc(f[1])+'</option>'; }).join('')+
          '</select></label>'+
        '<span class="right"></span>'+
        '<button class="btn primary" id="rp-dl">'+icon('download')+' Unduh .pdf</button>'+
      '</div>'+
      '<iframe class="pdf-prev" id="rp-frame" title="Pratinjau laporan PDF" src="/api/v1/report.pdf'+pdfQuery(false)+'"></iframe>'+
      '<p class="muted" style="margin-top:6px">Pratinjau memakai Courier (monospaced) — lebar kolom '+
        'sama dengan cetak dot-matrix. Nama file: <b>'+U.esc(fileHint('pdf', false))+'</b>.</p>',
      function(m){
        var frame = U.$('#rp-frame', m);
        var reload = U.debounce(function(){ frame.src = '/api/v1/report.pdf'+pdfQuery(false); }, 250);
        U.$('#rp-font', m).value = String(S.pdf.font);
        U.$('#rp-margin', m).value = String(S.pdf.margin);
        U.$('#rp-orient', m).value = S.pdf.orient;
        U.$('#rp-font', m).onchange = function(e){
          S.pdf.font = Number(e.target.value); S.prefs.set('pdf_font', S.pdf.font); reload();
        };
        U.$('#rp-margin', m).onchange = function(e){
          S.pdf.margin = Number(e.target.value); S.prefs.set('pdf_margin', S.pdf.margin); reload();
        };
        U.$('#rp-orient', m).onchange = function(e){
          S.pdf.orient = e.target.value; S.prefs.set('pdf_orient', S.pdf.orient); reload();
        };
        U.$('#rp-dl', m).onclick = function(){
          U.modal('Unduh .pdf?',
            '<p>File <b>'+U.esc(fileHint('pdf', false))+'</b> akan diunduh.</p>'+
            '<div class="row" style="margin-top:12px"><button class="btn primary" id="rdl-y">Ya, unduh</button>'+
              '<button class="btn ghost" data-close>Tidak</button></div>',
            function(m2){
              m2.querySelector('#rdl-y').onclick = function(){
                U.closeModal();
                window.open('/api/v1/report.pdf'+pdfQuery(true), '_blank');
              };
            });
        };
      }, { width:'min(1000px,96vw)' });
  }
})();
