// Kuyruk & Zamanlayıcı: akşamdan, otomasyondan ya da yapay zekâdan gelen gönderiler burada sıraya girer.
// Saati gelince bildirim verir, tek tıkla kopyalar ve ilgili sitenin yazma ekranını açar. Paylaşan her zaman kullanıcıdır.
import { h, koy } from '/cekirdek/oge.js';
import { bildir, bosDurum, duzMetin, giris, kopyala, pano, parcali, secim, serit, tus } from '/cekirdek/bilesen.js';

const PLAT = [
  ['x', 'X (Twitter)'],
  ['instagram', 'Instagram'],
  ['reddit', 'Reddit'],
  ['youtube', 'YouTube'],
  ['linkedin', 'LinkedIn'],
  ['telegram', 'Telegram'],
  ['tiktok', 'TikTok'],
  ['facebook', 'Facebook'],
];
const PLAT_AD = Object.fromEntries(PLAT);
const DURUM_AD = { bekliyor: 'Planlandı', hazir: 'Vakti Geldi', yayinlandi: 'Yayınlandı', iptal: 'İptal' };
const hataYaz = (e) => bildir(e.message, true);
const bitti = (o) => o.durum === 'yayinlandi' || o.durum === 'iptal';
const metni = (o, alan = 'metin') => duzMetin(o[alan], o.platform === 'reddit');

function yerelSimdi() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

function yarinSaat(saat = '10:15') {
  const d = new Date();
  if (d.getHours() >= 10) d.setDate(d.getDate() + 1);
  const p = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${saat}`;
}

export default {
  sira: 25,
  ad: 'Kuyruk',
  stil: 'stil.css',
  simge: 'M12 6v6l4 2M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z',
  ekran(k) {
    let ogeler = [], seciliId = null, suz = 'aktif';
    // Form açıkken arkadan gelen değişiklik yazılanı silmez; form kapanınca görünür.
    let formAcik = false;
    const uyarilan = new Set();

    const seritKap = h('div', {});
    const listeEl = h('div', { className: 'kaydir kr-liste' });
    const sagEl = h('div', { className: 'kaydir kr-sag' });

    const suzgec = parcali('Kuyruk filtresi', [['aktif', 'Bekleyenler'], ['vakti', 'Vakti Gelen'], ['yayinlandi', 'Yayınlanan'], ['hepsi', 'Tümü']], 'aktif', (v) => {
      suz = v;
      formAcik = false;
      ciz();
    });

    const yeniBtn = tus('+ Yeni Planla', () => {
      seciliId = null;
      ciz();
      formCiz();
    }, { className: 'ana' });

    const yenileBtn = tus('Yenile', () => yukle());

    const vaktiGeldiMi = (o) => !bitti(o) && o.tarih_saat && o.tarih_saat <= yerelSimdi();

    async function durumYaz(o, durum, soz) {
      try {
        await k.cagir('kuyruk_durum', [o.id, durum]);
        bildir(soz);
        await yukle();
      } catch (e) {
        hataYaz(e);
      }
    }

    // Kartta ve ayrıntıda aynı dört düğme durur; tek tık yeter.
    function eylemler(o, ek = {}) {
      if (bitti(o)) return [tus('Bekleyene Al', () => durumYaz(o, 'bekliyor', 'Yeniden bekleyenlere alındı.'), ek)];
      return [
        o.metin && tus('Düz Metin Kopyala', () => kopyala(metni(o), 'Düz metin'), { title: 'Biçimsiz kopyalar, yapıştırınca kod bloğuna dönüşmez', ...ek }),
        o.ilk_yorum && tus('İlk Yorumu Kopyala', () => kopyala(metni(o, 'ilk_yorum'), 'İlk yorum'), { title: 'Gönderi yayınlanınca altına yazacağın yorum', ...ek }),
        tus('Yayınlandı', () => durumYaz(o, 'yayinlandi', o.ilk_yorum ? 'Yayınlandı. İlk yorumu da ekle.' : 'Yayınlandı olarak işaretlendi.'), ek),
        tus('İptal', () => durumYaz(o, 'iptal', 'İptal edildi. Tümü bölümünden geri alabilirsin.'), ek),
      ];
    }

    const uyariKutusu = (o) => o.uyarilar?.length > 0 && h('div', { className: 'kr-uyari', role: 'note' }, o.uyarilar.map((u) => h('p', {}, u)));

    async function sitedeHazirla(o) {
      try {
        const { adres, yontem } = await k.cagir('yazma_ekrani', [o.platform, metni(o), o.baslik]);
        if (o.metin) await navigator.clipboard.writeText(metni(o));
        if (o.dosya) k.cagir('dosya_goster', o.dosya).catch(hataYaz);
        bildir(`${PLAT_AD[o.platform] || o.platform} açılıyor. ${yontem === 'adres' ? 'Metin yazma ekranında hazır.' : 'Metin panoda, yapıştır.'}`);
        k.ac(o.platform, adres);
      } catch (e) {
        hataYaz(e);
      }
    }

    function formCiz(mevcut = null) {
      formAcik = true;
      const plat = secim(PLAT, mevcut?.platform ?? 'x');
      const zaman = giris({ value: mevcut?.tarih_saat ?? yarinSaat('10:15'), placeholder: '2026-12-30 10:15' });
      const baslik = giris({ value: mevcut?.baslik ?? '', placeholder: 'Kısa başlık (ör. Yeni ürünün tanıtımı)' });
      const metin = h('textarea', { className: 'kr-metin', rows: 6, value: mevcut?.metin ?? '', placeholder: 'Paylaşmaya hazır tweet / Reels açıklaması...' });
      const ilkYorum = h('textarea', { className: 'kr-metin', rows: 2, value: mevcut?.ilk_yorum ?? '', placeholder: 'Gönderinin altına yazılacak link ya da not...' });
      const dosya = giris({ value: mevcut?.dosya ?? '', placeholder: 'İsteğe bağlı video veya görsel yolu...' });
      const muzik = giris({ value: mevcut?.muzik_notu ?? '', placeholder: 'Ör. Sakin gitar, vuruş 8. saniyede' });
      const neden = giris({ value: mevcut?.neden ?? '', placeholder: 'Bu gönderiyle algoritmada neyi deniyoruz?' });

      const secTus = tus('Dosya Seç', async () => {
        const y = await k.cagir('kuyruk_dosya_sec').catch(hataYaz);
        if (y) dosya.value = y;
      });

      const kaydetTus = tus(mevcut ? 'Değişiklikleri Kaydet' : 'Kuyruğa Ekle', async () => {
        try {
          const don = await k.cagir('kuyruk_ekle', {
            id: mevcut?.id ?? null,
            platform: plat.value,
            tarih_saat: zaman.value,
            baslik: baslik.value,
            metin: metin.value,
            ilk_yorum: ilkYorum.value,
            dosya: dosya.value,
            muzik_notu: muzik.value,
            neden: neden.value,
            olusturan: mevcut?.olusturan ?? 'kullanici',
          });
          formAcik = false;
          seciliId = don.id;
          bildir('Kuyruğa kaydedildi.');
          await yukle();
        } catch (e) {
          hataYaz(e);
        }
      }, { className: 'ana' });

      const iptalTus = tus('Vazgeç', () => {
        formAcik = false;
        ciz();
      });

      const fSatir = (ad, el) => h('div', { className: 'kr-alan' }, h('label', {}, ad), el);

      koy(sagEl, h('div', { className: 'kr-form' },
        h('h2', {}, mevcut ? 'Planlı Gönderiyi Düzenle' : 'Yeni Gönderi Planla'),
        h('p', { className: 'soluk' }, 'Akşamdan hazırla, saati gelince tek tıkla kopyalayıp sitede paylaş. Otomasyon ve yapay zekâ da taslaklarını buraya düşürür.'),
        h('div', { className: 'kr-iki' }, fSatir('Platform', plat), fSatir('Tarih ve Saat (YYYY-AA-GG SS:DD)', zaman)),
        fSatir('Başlık', baslik),
        fSatir('Hazır Metin', metin),
        fSatir('İlk Yorum', ilkYorum),
        fSatir('Video / Görsel Dosyası', h('div', { className: 'kr-dosya-satir' }, dosya, secTus)),
        fSatir('Müzik / Drop Notu (Instagram için)', muzik),
        fSatir('Algoritma Hipotezi / Not', neden),
        h('div', { className: 'kr-eylem' }, kaydetTus, iptalTus),
      ));
    }

    // Elle seçip kopyalanınca da panoya biçim gitmez; yoksa Reddit gibi siteler metni kod bloğu yapar.
    const onizleme = (metin) => h('div', { className: 'kr-metin-oniz sec', oncopy: (e) => { e.preventDefault(); e.clipboardData.setData('text/plain', String(getSelection())); } }, metin);

    function detayCiz(o) {
      if (!o) {
        koy(sagEl, bosDurum('Kuyruk öğesi seç', 'Soldan bir gönderiye tıkla ya da "+ Yeni Planla" ile yarının gönderisini hazırla.'));
        return;
      }
      const hazirMi = vaktiGeldiMi(o);
      const dosyaAd = o.dosya ? o.dosya.split(/[\\/]/).pop() : '';

      koy(sagEl, h('div', { className: 'kr-detay' },
        h('div', { className: 'kr-ust-etiket' },
          h('span', { className: `kr-rozet p-${o.platform}` }, PLAT_AD[o.platform] || o.platform),
          h('span', { className: `kr-rozet ${hazirMi ? 'r-hazir' : 'r-' + o.durum}` }, hazirMi ? 'VAKTİ GELDİ' : (DURUM_AD[o.durum] || o.durum)),
          o.olusturan === 'otomasyon' && h('span', { className: 'kr-rozet r-oto' }, 'Otomasyon'),
          h('span', { className: 'soluk mono kr-saat' }, o.tarih_saat),
        ),
        h('h2', {}, o.baslik || 'Başlıksız gönderi'),
        uyariKutusu(o),
        o.neden && h('div', { className: 'kr-bilgi' }, h('strong', {}, 'Algoritma notu: '), o.neden),
        o.muzik_notu && h('div', { className: 'kr-bilgi kr-muzik' }, h('strong', {}, 'Müzik / Drop: '), o.muzik_notu),
        h('h3', {}, 'Paylaşılacak Metin'),
        onizleme(metni(o) || '(Metin yok)'),
        o.ilk_yorum && [h('h3', {}, 'İlk Yorum'), onizleme(metni(o, 'ilk_yorum'))],
        o.dosya && h('div', { className: 'kr-dosya-kutu' },
          h('div', {}, h('h3', {}, 'Hazır Dosya'), h('div', { className: 'mono sec' }, dosyaAd), h('div', { className: 'soluk kr-yol sec' }, o.dosya)),
          tus('Klasörde Göster', () => k.cagir('dosya_goster', o.dosya).catch(hataYaz), { className: 'kucuk' }),
        ),
        h('div', { className: 'kr-eylem' },
          !bitti(o) && tus('Sitede Aç & Hazırla', () => sitedeHazirla(o), { className: 'ana' }),
          eylemler(o),
          tus('Düzenle', () => formCiz(o)),
          tus('Sil', async () => {
            const evet = await k.sor({ baslik: 'Kuyruktan silinsin mi?', metin: `"${o.baslik}" kuyruktan kaldırılacak.`, evet: 'Sil' });
            if (!evet) return;
            await k.cagir('kuyruk_sil', o.id).catch(hataYaz);
            seciliId = null;
            await yukle();
          }),
        ),
      ));
    }

    function kart(o) {
      const hazir = vaktiGeldiMi(o);
      return h('div', { className: `kr-satir${o.id === seciliId && !formAcik ? ' secili' : ''}${hazir ? ' vakti' : ''}${bitti(o) ? ' bitti' : ''}` },
        h('button', { type: 'button', className: 'kr-satir-ac', onclick: () => { formAcik = false; seciliId = o.id; ciz(); } },
          h('span', { className: 'kr-satir-ust' },
            h('span', { className: `kr-rozet p-${o.platform}` }, PLAT_AD[o.platform] || o.platform),
            h('span', { className: 'mono kr-satir-saat' }, o.tarih_saat),
            hazir && h('span', { className: 'kr-canli' }, 'HAZIR'),
          ),
          h('span', { className: 'kr-satir-bas' }, o.baslik || '(Başlıksız)'),
          h('span', { className: 'kr-satir-alt soluk' }, o.dosya ? '📎 Medya hazır' : metni(o).slice(0, 72)),
        ),
        uyariKutusu(o),
        h('div', { className: 'kr-satir-tus' }, eylemler(o, { className: 'kucuk' })),
      );
    }

    function ciz() {
      const vakti = ogeler.filter(vaktiGeldiMi);
      const bekleyen = ogeler.filter((o) => !bitti(o));
      const yayin = ogeler.filter((o) => o.durum === 'yayinlandi');

      koy(seritKap, serit([
        ['Vakti Gelen', vakti.length, vakti.length ? 'r-kritik' : ''],
        ['Kuyrukta Bekleyen', bekleyen.length, ''],
        ['Yayınlanan', yayin.length, 'r-iyi'],
        ['Otomasyondan Gelen', ogeler.filter((o) => o.olusturan === 'otomasyon').length, ''],
      ]));

      const filtreli = { vakti, aktif: bekleyen, yayinlandi: yayin }[suz] ?? ogeler;
      if (!formAcik) {
        const secili = ogeler.find((x) => x.id === seciliId) ?? filtreli[0] ?? null;
        seciliId = secili?.id ?? null;
        detayCiz(secili);
      }
      const yer = listeEl.scrollTop;
      koy(listeEl, filtreli.length ? filtreli.map(kart) : bosDurum('Kuyruk boş', 'Yeni bir gönderi planla. Kendi otomasyonun da buraya ekleyebilir.'));
      listeEl.scrollTop = yer;
    }

    function saatKontrol() {
      let yeniUyari = 0;
      for (const o of ogeler) {
        if (vaktiGeldiMi(o) && !uyarilan.has(o.id)) {
          uyarilan.add(o.id);
          yeniUyari++;
        }
      }
      if (yeniUyari > 0) {
        bildir(`Kuyrukta vakti gelen ${yeniUyari} gönderi seni bekliyor!`);
        ciz();
      }
    }

    let sonVeri = '';
    async function yukle() {
      try {
        const d = await k.cagir('kuyruk_al');
        ogeler = Array.isArray(d?.ogeler) ? d.ogeler : [];
        sonVeri = JSON.stringify(ogeler);
        ciz();
        saatKontrol();
      } catch (e) {
        hataYaz(e);
      }
    }
    // Uyarılar geçen saate göre değişir; ekran yalnızca gerçekten değişince yeniden çizilir.
    async function tazele() {
      saatKontrol();
      const d = await k.cagir('kuyruk_al');
      if (JSON.stringify(d.ogeler) !== sonVeri) await yukle();
    }

    window.__TAURI__?.event?.listen('kuyruk_degisti', () => yukle());
    setInterval(() => tazele().catch(() => {}), 30000);
    yukle();

    return {
      ust: [suzgec, h('div', { className: 'bosluk' }), yenileBtn, yeniBtn],
      govde: h('div', { className: 'dikey kr-kok' },
        seritKap,
        h('div', { className: 'yatay kr-govde' },
          pano('Zamanlanmış Gönderiler', { ek: 'kr-sol' }, listeEl),
          pano('Yayın Hazırlığı', { ek: 'kr-detay-pano' }, sagEl),
        ),
      ),
    };
  },
};
