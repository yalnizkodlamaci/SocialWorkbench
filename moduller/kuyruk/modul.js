// Kuyruk & Zamanlayıcı: akşamdan veya arka plan otomasyonundan hazırlanan gönderiler burada sıraya girer.
// Saati gelince bildirim verir, tek tıkla kopyalar ve güvenli biçimde ilgili sitede hazırlar (bot/ban riski yok).
import { h, koy } from '/cekirdek/oge.js';
import { bildir, bosDurum, giris, kopyala, pano, parcali, secim, serit, tus } from '/cekirdek/bilesen.js';

const PLAT = [
  ['x', 'X (Twitter)'],
  ['instagram', 'Instagram'],
  ['reddit', 'Reddit'],
  ['youtube', 'YouTube'],
  ['linkedin', 'LinkedIn'],
  ['telegram', 'Telegram'],
];
const PLAT_AD = Object.fromEntries(PLAT);
const DURUM_AD = { bekliyor: 'Planlandı', hazir: 'Vakti Geldi', yayinlandi: 'Yayınlandı', iptal: 'İptal' };
const hataYaz = (e) => bildir(e.message, true);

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

function siteAdresi(o) {
  if (o.platform === 'x') return `https://x.com/compose/post?text=${encodeURIComponent(o.metin || '')}`;
  if (o.platform === 'instagram') return 'https://www.instagram.com/';
  if (o.platform === 'reddit') return 'https://www.reddit.com/submit';
  if (o.platform === 'linkedin') return 'https://www.linkedin.com/feed/';
  if (o.platform === 'youtube') return 'https://studio.youtube.com/';
  if (o.platform === 'telegram') return 'https://web.telegram.org/';
  return null;
}

export default {
  sira: 25,
  ad: 'Kuyruk',
  stil: 'stil.css',
  simge: 'M12 6v6l4 2M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z',
  ekran(k) {
    let ogeler = [], seciliId = null, yeniMod = false, suz = 'aktif', uyarilan = new Set();

    const seritKap = h('div', {});
    const listeEl = h('div', { className: 'kaydir kr-liste' });
    const sagEl = h('div', { className: 'kaydir kr-sag' });

    const suzgec = parcali('Kuyruk filtresi', [['aktif', 'Bekleyenler'], ['vakti', 'Vakti Gelen'], ['yayinlandi', 'Yayınlanan'], ['hepsi', 'Tümü']], 'aktif', (v) => {
      suz = v;
      ciz();
    });

    const yeniBtn = tus('+ Yeni Planla', () => {
      yeniMod = true;
      seciliId = null;
      ciz();
    }, { className: 'ana' });

    const yenileBtn = tus('Yenile', () => yukle());

    const vaktiGeldiMi = (o) => o.durum !== 'yayinlandi' && o.durum !== 'iptal' && o.tarih_saat && o.tarih_saat <= yerelSimdi();

    async function sitedeHazirla(o) {
      if (o.metin) await kopyala(o.metin, 'Gönderi metni');
      if (o.dosya) {
        k.cagir('dosya_goster', o.dosya).catch(() => {});
      }
      const url = siteAdresi(o);
      bildir(`${PLAT_AD[o.platform] || o.platform} açılıyor${o.metin ? ' · metin panoda' : ''}.`);
      k.ac(o.platform, url);
    }

    function formCiz(mevcut = null) {
      const plat = secim(PLAT, mevcut?.platform ?? 'x');
      const zaman = giris({ value: mevcut?.tarih_saat ?? yarinSaat('10:15'), placeholder: '2026-12-30 10:15' });
      const baslik = giris({ value: mevcut?.baslik ?? '', placeholder: 'Kısa başlık (ör. Yeni ürünün tanıtımı)' });
      const metin = h('textarea', { className: 'kr-metin', rows: 6, value: mevcut?.metin ?? '', placeholder: 'Paylaşmaya hazır tweet / Reels açıklaması...' });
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
            dosya: dosya.value,
            muzik_notu: muzik.value,
            neden: neden.value,
            olusturan: mevcut?.olusturan ?? 'kullanici',
          });
          yeniMod = false;
          seciliId = don.id;
          bildir('Kuyruğa kaydedildi.');
          await yukle();
        } catch (e) {
          hataYaz(e);
        }
      }, { className: 'ana' });

      const iptalTus = tus('Vazgeç', () => {
        yeniMod = false;
        ciz();
      });

      const fSatir = (ad, el) => h('div', { className: 'kr-alan' }, h('label', {}, ad), el);

      koy(sagEl, h('div', { className: 'kr-form' },
        h('h2', {}, mevcut ? 'Planlı Gönderiyi Düzenle' : 'Yeni Gönderi Planla'),
        h('p', { className: 'soluk' }, 'Akşamdan hazırla, saati gelince tek tıkla kopyalayıp sitede paylaş. Arka plan otomasyonu da kendi taslaklarını buraya düşürür.'),
        h('div', { className: 'kr-iki' }, fSatir('Platform', plat), fSatir('Tarih ve Saat (YYYY-AA-GG SS:DD)', zaman)),
        fSatir('Başlık', baslik),
        fSatir('Hazır Metin', metin),
        fSatir('Video / Görsel Dosyası', h('div', { className: 'kr-dosya-satir' }, dosya, secTus)),
        fSatir('Müzik / Drop Notu (Instagram için)', muzik),
        fSatir('Algoritma Hipotezi / Not', neden),
        h('div', { className: 'kr-eylem' }, kaydetTus, iptalTus),
      ));
    }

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
        o.neden && h('div', { className: 'kr-bilgi' }, h('strong', {}, 'Algoritma notu: '), o.neden),
        o.muzik_notu && h('div', { className: 'kr-bilgi kr-muzik' }, h('strong', {}, 'Müzik / Drop: '), o.muzik_notu),
        h('div', { className: 'kr-kutu-bas' }, h('h3', {}, 'Paylaşılacak Metin'), tus('Metni Kopyala', () => kopyala(o.metin, 'Metin'), { className: 'kucuk' })),
        h('pre', { className: 'kr-metin-oniz sec' }, o.metin || '(Metin yok)'),
        o.dosya && h('div', { className: 'kr-dosya-kutu' },
          h('div', {}, h('h3', {}, 'Hazır Dosya'), h('div', { className: 'mono sec' }, dosyaAd), h('div', { className: 'soluk kr-yol sec' }, o.dosya)),
          tus('Klasörde Göster', () => k.cagir('dosya_goster', o.dosya).catch(hataYaz), { className: 'kucuk' }),
        ),
        h('div', { className: 'kr-eylem' },
          tus('Sitede Aç & Hazırla', () => sitedeHazirla(o), { className: 'ana' }),
          o.durum !== 'yayinlandi'
            ? tus('Yayınlandı ✓', async () => { await k.cagir('kuyruk_durum', [o.id, 'yayinlandi']).catch(hataYaz); bildir('Yayınlandı olarak işaretlendi.'); await yukle(); })
            : tus('Bekleyene Al', async () => { await k.cagir('kuyruk_durum', [o.id, 'bekliyor']).catch(hataYaz); await yukle(); }),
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

    function ciz() {
      const vakti = ogeler.filter(vaktiGeldiMi);
      const bekleyen = ogeler.filter((o) => o.durum !== 'yayinlandi' && o.durum !== 'iptal');
      const yayin = ogeler.filter((o) => o.durum === 'yayinlandi');

      koy(seritKap, serit([
        ['Vakti Gelen', vakti.length, vakti.length ? 'r-kritik' : ''],
        ['Kuyrukta Bekleyen', bekleyen.length, ''],
        ['Yayınlanan', yayin.length, 'r-iyi'],
        ['Otomasyondan Gelen', ogeler.filter((o) => o.olusturan === 'otomasyon').length, ''],
      ]));

      const filtreli = ogeler.filter((o) => {
        if (suz === 'vakti') return vaktiGeldiMi(o);
        if (suz === 'aktif') return o.durum !== 'yayinlandi' && o.durum !== 'iptal';
        if (suz === 'yayinlandi') return o.durum === 'yayinlandi';
        return true;
      });

      if (!filtreli.length) {
        koy(listeEl, bosDurum('Kuyruk boş', 'Yeni bir gönderi planla. Kendi otomasyonun da buraya ekleyebilir.'));
      } else {
        koy(listeEl, filtreli.map((o) => {
          const hazir = vaktiGeldiMi(o);
          return h('button', {
            type: 'button',
            className: `kr-satir${o.id === seciliId && !yeniMod ? ' secili' : ''}${hazir ? ' vakti' : ''}${o.durum === 'yayinlandi' ? ' bitti' : ''}`,
            onclick: () => { yeniMod = false; seciliId = o.id; ciz(); },
          },
            h('div', { className: 'kr-satir-ust' },
              h('span', { className: `kr-rozet p-${o.platform}` }, PLAT_AD[o.platform] || o.platform),
              h('span', { className: 'mono kr-satir-saat' }, o.tarih_saat),
              hazir && h('span', { className: 'kr-canli' }, 'HAZIR'),
            ),
            h('div', { className: 'kr-satir-bas' }, o.baslik || '(Başlıksız)'),
            h('div', { className: 'kr-satir-alt soluk' }, o.dosya ? '📎 Medya hazır' : (o.metin || '').slice(0, 62)),
          );
        }));
      }

      if (yeniMod) {
        formCiz(null);
      } else {
        const secili = ogeler.find((x) => x.id === seciliId) ?? filtreli[0] ?? null;
        seciliId = secili?.id ?? null;
        detayCiz(secili);
      }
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

    async function yukle() {
      try {
        const d = await k.cagir('kuyruk_al');
        ogeler = Array.isArray(d?.ogeler) ? d.ogeler : [];
        ciz();
        saatKontrol();
      } catch (e) {
        hataYaz(e);
      }
    }

    window.__TAURI__?.event?.listen('kuyruk_degisti', () => yukle());
    setInterval(saatKontrol, 30000);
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
