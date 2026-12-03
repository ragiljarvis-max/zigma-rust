/* ZIGMA wiki.js — Wiki Rumus: dokumentasi semua formula perhitungan ZIGMA.
 * Sumber kebenaran: calc/calc.go, calc/rekap.go, calc/normalize.go,
 * calc/period.go, calc/rng.go, handlers.go. Halaman ini hanya menampilkan
 * rumusnya, tidak menghitung ulang apa pun. Bahasa Indonesia. */
(function () {
  'use strict';

  // Setiap section = satu kartu rumus. searchIndex dibangun dari sini supaya
  // kolom pencarian mencocokkan judul + isi + kata kunci.
  var SECTIONS = [
    {
      id: 'identitas-saldo',
      title: 'Identitas Saldo (Saldo Kalkulasi)',
      tag: 'Baris data',
      keys: 'saldo kalkulasi saldo awal mutasi identity balance',
      body:
        '<p>Rumus inti tiap baris data. ZIGMA menghitung <b>saldo kalkulasi</b> (' +
        '<code>SaldoCalc</code>) dari saldo awal ditambah seluruh mutasi, lalu ' +
        'membandingkannya dengan <b>saldo akhir</b> hasil input.</p>' +
        '<div class="formula">SaldoCalc = SaldoAwal<br>' +
        '&nbsp;&nbsp;+ ReceiptHP + InterOrgIn − InterOrgOut − Issuing<br>' +
        '&nbsp;&nbsp;+ HasilProd + KoreksiHP − Pemakaian + KoreksiPemakaian<br>' +
        '&nbsp;&nbsp;+ TransferHP + Bpb + Bpr + Adjustment<br>' +
        '&nbsp;&nbsp;+ Spb + TacIn + TacOut + ShipConfirm + Other</div>' +
        '<p><b>Aturan tanda:</b> pemasukan (ReceiptHP, InterOrgIn, HasilProd, ' +
        'KoreksiHP, TransferHP, Bpb, Bpr, Adjustment, Spb, TacIn) dan ' +
        'KoreksiPemakaian menambah; pengeluaran (InterOrgOut, Issuing, Pemakaian, ' +
        'TacOut, ShipConfirm) mengurangi. <code>Other</code> ikut dijumlahkan ' +
        'sebagaimana adanya (bisa positif/negatif dari file).</p>' +
        '<p class="muted">Fungsi: <code>calc.BalanceIdentity()</code> di ' +
        '<code>calc/calc.go</code>.</p>'
    },
    {
      id: 'mismatch',
      title: 'Mismatch (Selisih Saldo)',
      tag: 'Kualitas data',
      keys: 'mismatch selisih kualitas data baris tidak cocok',
      body:
        '<p>Sebuah baris ditandai <b>mismatch</b> bila saldo kalkulasi tidak sama ' +
        'dengan saldo akhir hasil input:</p>' +
        '<div class="formula">Mismatch = (SaldoCalc ≠ SaldoAkhir)</div>' +
        '<p>Total baris bermasalah dilaporkan pada kartu kualitas data sebagai ' +
        '<code>Summary.Mismatch</code> (jumlah baris, bukan selisih rupiah/dus). ' +
        'Saldo kalkulasi tetap dipakai untuk semua hitung lanjutan (Total Pallet, ' +
        'Rekap), sedangkan SaldoAkhir hanya jadi pembanding.</p>' +
        '<p class="muted">Dihitung di <code>calc.Compute()</code>: ' +
        '<code>Mismatch: calc != r.SaldoAkhir</code>.</p>'
    },
    {
      id: 'ukuran',
      title: 'Normalisasi Ukuran',
      tag: 'Baris data',
      keys: 'ukuran size normalisasi item name 30x30 kanonik',
      body:
        '<p>Ukuran sebuah baris diambil <b>prioritas dari Item Name</b>, kolom ' +
        'Ukuran hanya cadangan:</p>' +
        '<div class="formula">SizeOf = cocok pola angka×angka di ItemName' +
        '<br>&nbsp;&nbsp;? NormalizeSize(ItemName)<br>&nbsp;&nbsp;: NormalizeSize(Ukuran)</div>' +
        '<p>Normalisasi: huruf besar, terima pemisah <code>x</code>/<code>X</code>/' +
        '<code>×</code>, koma/titik desimal, lalu rangkai jadi ' +
        '<code>angkaXangka</code>.</p>' +
        '<p>Contoh: <code>K ALPHA BLACK 30.00X30.00 (B)</code> → ' +
        '<code>30X30</code>. Lima ukuran kanonik berurutan tetap: ' +
        '<code>30X30, 25X40, 40X40, 20X40, 30X60</code> (' +
        '<code>IsCanonicalSize</code>).</p>' +
        '<p class="muted">Fungsi: <code>calc.NormalizeSize()</code>, ' +
        '<code>calc.SizeOf()</code> di <code>calc/normalize.go</code>.</p>'
    },
    {
      id: 'brand',
      title: 'Kode Brand',
      tag: 'Baris data',
      keys: 'brand asia platinum kode item f1a f1p normalize',
      body:
        '<p>Brand diringkas jadi satu huruf dari kolom Brand, lalu dari ItemCode ' +
        'bila Brand tak dikenali:</p>' +
        '<div class="formula">Brand mengandung ASIA → "A"<br>' +
        'Brand mengandung PLATINUM → "P"<br>' +
        'ItemCode memuat F1A/F2B/F2Q/F2S → "A"<br>' +
        'ItemCode memuat F1P → "P"<br>' +
        'lainnya → "" (kosong)</div>' +
        '<p class="muted">Fungsi: <code>calc.NormalizeBrand()</code>.</p>'
    },
    {
      id: 'total-pallet',
      title: 'Total Pallet (Total P)',
      tag: 'Konversi',
      keys: 'total pallet ceil dus per pallet konversi bulat',
      body:
        '<p>Mengubah saldo dus menjadi jumlah pallet penuh (dibulatkan ke atas, ' +
        'pallet sebagian tetap dihitung 1):</p>' +
        '<div class="formula">TotalP = SaldoCalc ≤ 0 ? 0<br>' +
        '&nbsp;&nbsp;: isi ≤ 0 ? 0<br>&nbsp;&nbsp;: ⌈ SaldoCalc ÷ isi ⌉</div>' +
        '<p>dengan <code>isi = DusPerPallet</code> ukuran baris tersebut. Nilai ' +
        'sebelum pembulatan disimpan sebagai <code>UnroundedHP = SaldoCalc ÷ isi</code>.</p>' +
        '<p><b>Parameter efektif:</b> bila cell baris punya profil per cell ' +
        '(<code>CellProfiles</code>), nilai DusPerPallet & PalletsPerRow milik ' +
        'profil itu menimpa nilai global (<code>calc.Params.ForCell()</code>).</p>' +
        '<p class="muted">Fungsi: <code>calc.TotalP()</code>, ' +
        '<code>calc.unrounded()</code>.</p>'
    },
    {
      id: 'total-baris',
      title: 'Total Baris Gudang',
      tag: 'Kapasitas',
      keys: 'total baris grid matriks cell rows sumber prioritas',
      body:
        '<p>Total baris gudang diambil dari sumber pertama yang terisi (urutan ' +
        'prioritas):</p>' +
        '<div class="formula">TotalRows =<br>' +
        '&nbsp;&nbsp;1) Σ semua sel matriks CellSizeRows (cell×ukuran) bila &gt; 0<br>' +
        '&nbsp;&nbsp;2) Σ CellRows bila &gt; 0 (model lama)<br>' +
        '&nbsp;&nbsp;3) GridTotalRows (model paling lama)</div>' +
        '<p class="muted">Fungsi: <code>calc.Params.TotalRows()</code>, ' +
        '<code>matrixTotal()</code>.</p>'
    },
    {
      id: 'alokasi-baris',
      title: 'Alokasi Baris per Ukuran',
      tag: 'Kapasitas',
      keys: 'alokasi baris allocrows persen matriks rowalloc',
      body:
        '<p>Baris yang dialokasikan untuk satu ukuran:</p>' +
        '<div class="formula">AllocRows(ukuran) =<br>' +
        '&nbsp;&nbsp;matriks aktif ? Σ baris ukuran itu dari semua cell<br>' +
        '&nbsp;&nbsp;: RowAllocPct(ukuran) ÷ 100 × TotalRows</div>' +
        '<p>Persentase alokasi yang tampil di rekap:</p>' +
        '<div class="formula">RowAlloc% = TotalRows &gt; 0' +
        '<br>&nbsp;&nbsp;? AllocRows ÷ TotalRows × 100<br>' +
        '&nbsp;&nbsp;: RowAllocPct(ukuran)</div>' +
        '<p class="muted">Fungsi: <code>calc.Params.AllocRows()</code>; ' +
        'diisi di <code>ComputeSummary</code>.</p>'
    },
    {
      id: 'kapasitas',
      title: 'Kapasitas Pallet & Dus',
      tag: 'Kapasitas',
      keys: 'kapasitas capacity pallet dus tersedia available',
      body:
        '<p>Kapasitas tiap ukuran dan total keseluruhan:</p>' +
        '<div class="formula">CapacityPallet(ukuran) = AllocRows × PalletsPerRow<br>' +
        'CapacityDus(ukuran) = CapacityPallet × DusPerPallet<br>' +
        'CapacityPallet(total) = Σ CapacityPallet semua ukuran<br>' +
        'CapacityDus(total) = Σ CapacityDus semua ukuran</div>' +
        '<p>Kapasitas dianggap <b>diketahui</b> bila totalnya positif:</p>' +
        '<div class="formula">CapacityKnown = CapacityPallet(total) &gt; 0</div>' +
        '<p>Bila parameter kosong (kapasitas 0), semua turunannya — kapasitas ' +
        'tersedia, okupansi, dan estimasi hari — dipaksa 0 supaya dashboard tidak ' +
        'menampilkan okupansi palsu.</p>' +
        '<p class="muted">Dihitung di <code>calc.ComputeSummary()</code> ' +
        '(<code>calc/rekap.go</code>).</p>'
    },
    {
      id: 'baris-terpakai',
      title: 'Baris Terpakai (UsedRows)',
      tag: 'Kapasitas',
      keys: 'baris terpakai usedrows terisi rekap ukuran',
      body:
        '<p>Seberapa penuh alokasi baris sebuah ukuran, dihitung dalam satuan ' +
        'baris (bisa pecahan):</p>' +
        '<div class="formula">UsedRows(ukuran) = PalletsPerRow &gt; 0' +
        '<br>&nbsp;&nbsp;? Pallets(ukuran) ÷ PalletsPerRow : (tidak diisi)</div>' +
        '<p><code>Pallets(ukuran)</code> adalah Σ TotalP seluruh baris berukuran ' +
        'itu. <code>AllocRows</code> pada rekap ditampilkan berdampingan sebagai ' +
        'pembilang alokasi (kolom H dan L pada sheet PERHITUNGAN).</p>'
    },
    {
      id: 'pemasukan-harian',
      title: 'Rata-rata Pemasukan Harian (AvgHP)',
      tag: 'KPI',
      keys: 'avg hp pemasukan harian receipt rata-rata pallet',
      body:
        '<p>Rata-rata pemasukan (ReceiptHP) per baris, dikonversi ke pallet:</p>' +
        '<div class="formula">AvgHP = Σ ukuran: isi(ukuran) &gt; 0 dan ada baris' +
        '<br>&nbsp;&nbsp;? ( Σ ReceiptHP(ukuran) ÷ jumlah baris(ukuran) ) ÷ isi(ukuran)<br>' +
        '&nbsp;&nbsp;: +0</div>' +
        '<p>Artinya rata-rata dihitung <b>per ukuran</b> lalu dijumlahkan antar ' +
        'ukuran (bukan satu rata-rata dari seluruh baris campur ukuran).</p>'
    },
    {
      id: 'pengambilan-harian',
      title: 'Rata-rata Pengambilan Harian (AvgPickup)',
      tag: 'KPI',
      keys: 'avg pickup pengambilan spb rata-rata ceil pallet',
      body:
        '<p>Rata-rata pengambilan (Spb) per baris, dibulatkan ke atas per ukuran ' +
        'lalu dijumlahkan antar ukuran:</p>' +
        '<div class="formula">AvgPickup = Σ ukuran: isi(ukuran) &gt; 0 dan ada baris' +
        '<br>&nbsp;&nbsp;? ⌈ | Σ Spb(ukuran) ÷ jumlah baris(ukuran) | ÷ isi(ukuran) ⌉<br>' +
        '&nbsp;&nbsp;: +0</div>' +
        '<p>Nilai mutasi Spb bisa negatif di file, sehingga diambil nilai mutlak ' +
        'sebelum dibagi dan dibulatkan.</p>'
    },
    {
      id: 'net-dan-hari',
      title: 'Pemasukan Bersih & Estimasi Hari',
      tag: 'KPI',
      keys: 'net bersih hari days estimasi habis available avghp',
      body:
        '<p>Dua KPI turunan dari rata-rata di atas:</p>' +
        '<div class="formula">Net = AvgHP − AvgPickup<br>' +
        'Available = CapacityPallet(total) − Filled<br>' +
        'Days = AvgHP &gt; 0 ? Available ÷ AvgHP : 0</div>' +
        '<p><code>Filled</code> = Σ TotalP seluruh baris (total pallet terisi ' +
        'saat ini). <code>Net</code> positif berarti gudang menimbun, negatif ' +
        'berarti lebih banyak keluar. <code>Days</code> memperkirakan berapa hari ' +
        'sisa kapasitas tersedia akan penuh dengan laju pemasukan sekarang.</p>' +
        '<p>Bila kapasitas tak diketahui: <code>Available</code>, ' +
        '<code>Occupancy</code>, dan <code>Days</code> semua 0.</p>'
    },
    {
      id: 'okupansi',
      title: 'Okupansi',
      tag: 'KPI',
      keys: 'okupansi occupancy persen terisi kapasitas dus',
      body:
        '<p>Persentase keterisian gudang, dihitung pada satuan dus:</p>' +
        '<div class="formula">Occupancy = CapacityDus(total) &gt; 0' +
        '<br>&nbsp;&nbsp;? DusTotal ÷ CapacityDus(total) × 100 : 0</div>' +
        '<p><code>DusTotal</code> = Σ SaldoCalc seluruh baris. Bila kapasitas 0 ' +
        '(parameter belum diisi) okupansi ditahan di 0, bukan 100% atau NaN.</p>'
    },
    {
      id: 'pangsa',
      title: 'Pangsa Ukuran (Share)',
      tag: 'Rekap',
      keys: 'share pangsa persen pallet dus komposisi donut',
      body:
        '<p>Komposisi tiap ukuran terhadap total, dua versi (dipakai donut ' +
        'Ringkasan):</p>' +
        '<div class="formula">SharePallet(ukuran) = Filled &gt; 0' +
        '<br>&nbsp;&nbsp;? Pallets(ukuran) ÷ Filled × 100 : 0<br>' +
        'ShareDus(ukuran) = DusTotal &gt; 0<br>&nbsp;&nbsp;? Dus(ukuran) ÷ DusTotal × 100 : 0</div>' +
        '<p>Daftar ukuran pada rekap: 5 ukuran kanonik dulu (urutan tetap), lalu ' +
        'ukuran lain urut abjad — supaya Σ kolom selalu sama dengan total. Ukuran ' +
        'yang hanya ada di matriks (belum ada baris data) tetap tampil bila ' +
        'alokasi barisnya &gt; 0, agar kapasitasnya tidak hilang.</p>'
    },
    {
      id: 'periode',
      title: 'Panjang Periode (Hari)',
      tag: 'Periode',
      keys: 'periode hari perioddays inklusif tanggal',
      body:
        '<p>Jumlah hari kalender antara dua tanggal ISO <code>YYYY-MM-DD</code>, ' +
        '<b>inklusif</b> (kedua ujung dihitung):</p>' +
        '<div class="formula">PeriodDays(mulai, akhir) =<br>' +
        '&nbsp;&nbsp;( akhir − mulai ) dalam hari + 1</div>' +
        '<p>Validasi: tanggal harus valid; periode akhir tidak boleh lebih awal ' +
        'dari periode mulai (bila lewat, dikembalikan galat berbahasa Indonesia).</p>' +
        '<p class="muted">Fungsi: <code>calc.PeriodDays()</code> di ' +
        '<code>calc/period.go</code>.</p>'
    },
    {
      id: 'scope-cell',
      title: 'Parameter Efektif per Cell & Scope',
      tag: 'Parameter',
      keys: 'cell profil override scope flatten per cell efektif',
      body:
        '<p>Parameter bisa ditimpa per cell. Urutan resolusinya:</p>' +
        '<div class="formula">ForCell(cell) =<br>' +
        '&nbsp;&nbsp;profil cell ada ? nilai global ditimpa profil cell : nilai global</div>' +
        '<p>Untuk rekap yang bekerja per ukuran (bukan per cell), semua profil ' +
        'cell digabung jadi satu peta global:</p>' +
        '<div class="formula">FlattenCellProfiles: DusPerPallet & PalletsPerRow global<br>' +
        '&nbsp;&nbsp;ditimpa setiap profil cell (hanya nilai &gt; 0)</div>' +
        '<p><code>ScopeCells(sel)</code> membatasi matriks hanya ke cell terpilih. ' +
        'Bila tak ada satu pun cell terpilih yang cocok dengan nama di matriks, ' +
        'matriks dipertahankan apa adanya agar kapasitas tetap terhitung (nama ' +
        'cell di data boleh tidak identik dengan di matriks).</p>' +
        '<p><code>NormalizeCellTotals</code> mengisi <code>CellTotalRows</code> ' +
        'yang kosong dengan Σ baris ukuran cell itu (yang sudah lebih besar tidak ' +
        'diubah).</p>' +
        '<p class="muted">Fungsi: <code>calc.Params.ForCell()</code>, ' +
        '<code>FlattenCellProfiles()</code>, <code>ScopeCells()</code>, ' +
        '<code>NormalizeCellTotals()</code> di <code>calc/rng.go</code>.</p>'
    },
    {
      id: 'validasi',
      title: 'Validasi Parameter',
      tag: 'Parameter',
      keys: 'validasi validate melebihi total baris negatif batas',
      body:
        '<p>Parameter matriks divalidasi sebelum disimpan:</p>' +
        '<ul>' +
        '<li>Baris per cell×ukuran tidak boleh negatif.</li>' +
        '<li>Σ baris ukuran dalam satu cell &gt; 0 wajib punya ' +
        '<code>CellTotalRows</code> &gt; 0.</li>' +
        '<li>Σ baris ukuran tidak boleh melebihi ' +
        '<code>CellTotalRows</code> cell itu — galatnya menyebut nama cell dan ' +
        'angkanya: <i>cell "X" memiliki N baris, melebihi total baris per cell M</i>.</li>' +
        '<li>Profil per cell: wajib punya nama cell; DusPerPallet & ' +
        'PalletsPerRow tidak boleh negatif.</li>' +
        '</ul>' +
        '<p class="muted">Fungsi: <code>calc.ValidateCellSizeRows()</code>, ' +
        '<code>ValidateCellProfiles()</code>.</p>'
    },
    {
      id: 'whatif',
      title: 'Simulasi What-If (KPI)',
      tag: 'KPI',
      keys: 'what if simulasi multiplikator avg_hp_mult pickup_mult',
      body:
        '<p>Ringkasan & KPI mendukung pengali simulasi lewat parameter URL: ' +
        '<code>avg_hp_mult</code> (pengali AvgHP, harus &gt; 0) dan ' +
        '<code>pickup_mult</code> (pengali AvgPickup, ≥ 0):</p>' +
        '<div class="formula">AvgHP\' = AvgHP × avg_hp_mult<br>' +
        'AvgPickup\' = AvgPickup × pickup_mult<br>' +
        'Net\' = AvgHP\' − AvgPickup\'<br>' +
        'Days\' = AvgHP\' &gt; 0 ? Available ÷ AvgHP\' : 0</div>' +
        '<p>Okupansi & kapasitas tidak berubah oleh simulasi (hanya laju ' +
        'pemasukan/pengambilan). Flag <code>whatif</code> ditandai true agar UI ' +
        'menampilkan indikator simulasi.</p>' +
        '<p class="muted">Diterapkan di <code>handlers.go</code> setelah ' +
        '<code>ComputeSummary</code>.</p>'
    },
    {
      id: 'rng',
      title: 'Penanda RNG (Dadu) & Provenance',
      tag: 'Parameter',
      keys: 'rng dadu acak destroy provenance penanda random',
      body:
        '<p>Nilai parameter yang lahir dari tombol dadu ditandai di ' +
        '<code>RNGFields</code> berformat <code>&lt;field&gt;:&lt;kunci&gt;</code> ' +
        '(mis. <code>DusPerPallet:40X40</code>, atau ' +
        '<code>CellSizeRows:C1|30X30</code> untuk matriks). Tanda ini hanya ' +
        'provenance — tidak mengubah hitungan.</p>' +
        '<div class="formula">IsRNG(field, kunci) = tanda ada di RNGFields<br>' +
        'DestroyRNG: nolkan semua nilai bertanda RNG, buang tandanya<br>' +
        '&nbsp;&nbsp;(nilai ketikan manual tetap)</div>' +
        '<p>Indikator jumlah RNG di topbar memakai <code>RNGCount()</code>. ' +
        'Dengan begitu tombol "hapus semua RNG" tidak menghapus angka yang ' +
        'operator ketik manual.</p>'
    }
  ];

  var state = { q: '', total: SECTIONS.length };

  function esc(s){ return U.esc(s); }

  function cardHTML(sec){
    return '<article class="card wiki-card" data-wiki-card data-keys="' +
      esc((sec.title + ' ' + sec.keys).toLowerCase()) + '" id="wiki-' + sec.id + '">' +
      '<div class="wiki-card-h"><h3>' + esc(sec.title) + '</h3>' +
      '<span class="wiki-tag">' + esc(sec.tag) + '</span></div>' +
      '<div class="wiki-card-b">' + sec.body + '</div></article>';
  }

  function navHTML(){
    return SECTIONS.map(function(sec){
      return '<button class="wiki-nav-item" data-wiki-go="' + sec.id + '">' +
        esc(sec.title) + '</button>';
    }).join('');
  }

  function applyFilter(){
    var q = state.q.trim().toLowerCase();
    var cards = U.$$('[data-wiki-card]');
    var shown = 0;
    cards.forEach(function(card){
      var hay = card.getAttribute('data-keys') || '';
      var on = !q || hay.indexOf(q) >= 0;
      card.style.display = on ? '' : 'none';
      if (on) shown++;
    });
    var info = U.$('#wiki-count');
    if (info) info.textContent = shown + ' dari ' + state.total + ' rumus';
    // sembunyikan heading grup yang semua anaknya tersaring
    U.$$('.wiki-group').forEach(function(group){
      var any = U.$$('[data-wiki-card]', group).some(function(c){
        return c.style.display !== 'none';
      });
      group.style.display = any ? '' : 'none';
    });
  }

  function scrollTo(id){
    var el = U.$('#wiki-' + id);
    if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function render(root){
    document.title = 'Wiki Rumus';
    var html =
      '<div class="wiki-head card">' +
        '<div class="wiki-head-t"><h2>' + icon('book') + ' Wiki Rumus</h2>' +
        '<p class="muted">Semua formula perhitungan ZIGMA — dari identitas saldo ' +
        'sampai KPI kapasitas. Rumus diambil langsung dari kode mesin hitung ' +
        '(paket <code>calc</code>), bukan diperkirakan.</p></div>' +
        '<div class="wiki-tools">' +
          '<input type="search" class="input" id="wiki-q" placeholder="Cari rumus… (mis. okupansi, pallet, mismatch)" value="' + esc(state.q) + '" />' +
          '<span class="muted" id="wiki-count">' + state.total + ' rumus</span>' +
        '</div>' +
      '</div>' +
      '<div class="wiki-layout">' +
        '<nav class="wiki-nav card" aria-label="Daftar rumus">' + navHTML() + '</nav>' +
        '<div class="wiki-body">' +
          wikiGroup('Alur baris data', ['identitas-saldo','mismatch','ukuran','brand','total-pallet']) +
          wikiGroup('Kapasitas gudang', ['total-baris','alokasi-baris','kapasitas','baris-terpakai']) +
          wikiGroup('KPI & ringkasan', ['pemasukan-harian','pengambilan-harian','net-dan-hari','okupansi','pangsa','whatif']) +
          wikiGroup('Periode & parameter', ['periode','scope-cell','validasi','rng']) +
        '</div>' +
      '</div>';
    root.innerHTML = html;

    var q = U.$('#wiki-q');
    if (q) q.oninput = function(){ state.q = q.value; applyFilter(); };
    U.$$('[data-wiki-go]').forEach(function(b){
      b.onclick = function(){ scrollTo(b.getAttribute('data-wiki-go')); };
    });
    applyFilter();
    return Promise.resolve();
  }

  function wikiGroup(title, ids){
    var byId = {};
    SECTIONS.forEach(function(s){ byId[s.id] = s; });
    var cards = ids.map(function(id){ return byId[id]; }).filter(Boolean).map(cardHTML).join('');
    return '<section class="wiki-group"><h3 class="wiki-group-h">' + esc(title) +
      '</h3>' + cards + '</section>';
  }

  window.Views = window.Views || {};
  window.Views.wiki = { render: render };
})();