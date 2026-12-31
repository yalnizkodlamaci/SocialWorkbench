// Defter: paylaşılanlar, içlerinde ne olduğu, sayıların gelişimi, yapay zekânın notu, denemeler ve öğrenilenler.
import { adet, h, koy } from '/cekirdek/oge.js';
import { bildir, bosDurum, giris, kopyala, parcali, tus } from '/cekirdek/bilesen.js';

const DURUM = { iyi: 'İyi gitti', orta: 'Normal', zayif: 'Zayıf kaldı', yeni: 'Yeni', belirsiz: '' };
const ENGEL = { reddit: 'Filtrede', automod_filtered: 'Bekletiliyor' };
// Yenilemede okunamayan profilin nedeni, kullanıcıya söylendiği gibi.
const OLMADI = { oturum_kapali: 'oturumu kapanmış, siteyi açıp giriş yap', baska_hesap: 'sitede başka hesap açık', profil_bilinmiyor: 'sitede bir kez kendi profiline gir', durduruldu: 'durduruldu', okunamadi: 'sayılar görünmedi, siteyi açıp bak' };
const SOYLE = 'Social Workbench\'te profillerimi yenile, sonra defterime bak. Videolarımı aç, her birine karne yaz: açılışta, çizimde, müzikte, yazıda tam olarak ne olmamış, nasıl düzelir. Nerede eksiğiz listesini güncelle, denemelerin sonucunu işle.';
const NOT = { iyi: ['✓', 'İyi'], orta: ['~', 'Orta'], kotu: ['✕', 'Olmamış'], bilgi: ['♪', 'Bilgi'] };
const gun = (z) => (z ? new Date(z).toLocaleString('tr-TR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : 'Tarihi görünmüyor');
const kisa = (n) => (n >= 10000 ? `${(n / 1000).toLocaleString('tr-TR', { maximumFractionDigits: 1 })} B` : adet(n));
const hataYaz = (e) => bildir(e.message, true);
const GUN = 1440;
// Son okumanın yaşı: bir günü geçen sayı güncel sayılmaz.
const yas = (z) => { const d = (Date.now() - z) / 60000; return !z ? 'hiç okunmadı' : d < 1 ? 'az önce' : d < 60 ? `${Math.floor(d)} dk önce` : d < GUN ? `${Math.floor(d / 60)} saat önce` : `${Math.floor(d / GUN)} gün önce — güncel değil`; };
const yasYaz = (e) => { const z = Number(e.dataset.z); e.textContent = yas(z); e.classList.toggle('bayat', Date.now() - z >= GUN * 60000); return e; };

// Sayının zaman içindeki çizgisi. Tek ölçümde ya da birkaç dakika arayla okunanlarda çizgi olmaz.
function cizgi(olcum, olcu) {
  const l = olcum.filter((o) => o[olcu] != null);
  if (l.length < 2 || l.at(-1).z - l[0].z < 3600e3) return null;
  const NS = 'http://www.w3.org/2000/svg', el = (ad, o) => { const e = document.createElementNS(NS, ad); for (const k in o) e.setAttribute(k, o[k]); return e; };
  const [z0, z1] = [l[0].z, l.at(-1).z], ust = Math.max(...l.map((o) => o[olcu]), 1), alt = Math.min(...l.map((o) => o[olcu]));
  const x = (o) => 6 + ((o.z - z0) / (z1 - z0 || 1)) * 388, y = (o) => 74 - ((o[olcu] - alt) / (ust - alt || 1)) * 62;
  const s = el('svg', { viewBox: '0 0 400 84', class: 'df-cizgi', role: 'img', 'aria-label': `${gun(z0)} ile ${gun(z1)} arası, ${alt} ile ${ust}` });
  s.append(el('path', { d: `M${l.map((o) => `${x(o).toFixed(1)} ${y(o).toFixed(1)}`).join('L')}` }), el('circle', { cx: x(l.at(-1)), cy: y(l.at(-1)), r: 4 }));
  return s;
}

// Üstte müziğin gücü, altta görüntünün değişimi; iki işaret üst üste gelirse müzik çizime oturmuştur.
function dalga(s) {
  if (!s?.seviye?.length) return null;
  const NS = 'http://www.w3.org/2000/svg', el = (ad, o, ...c) => { const e = document.createElementNS(NS, ad); for (const k in o) e.setAttribute(k, o[k]); e.append(...c); return e; };
  const an = s.gorsel_guc >= 12 ? s.gorsel : s.bitmis > 1 ? s.bitmis : null, x = (t) => (t / s.sure) * 600;
  const g = el('svg', { viewBox: '0 0 600 104', class: 'df-dalga', role: 'img', 'aria-label': 'Üstte müziğin gücü, altta görüntünün değişimi' });
  s.seviye.forEach((v, i) => g.append(el('rect', { x: i * 10 + 1, width: 8, y: 50 - Math.max(1, v * 46), height: Math.max(1, v * 46), class: 'm' })));
  (s.degisim ?? []).forEach((v, i) => g.append(el('rect', { x: i * 10 + 1, width: 8, y: 54, height: Math.max(1, v * 46), class: 'g' })));
  if (s.patlama != null && s.patlama_db >= 4) g.append(el('path', { d: `M${x(s.patlama)} 0V50`, class: 'im' }));
  if (an != null) g.append(el('path', { d: `M${x(an)} 54V104`, class: 'ig' }));
  return h('div', {}, g, h('p', { className: 'df-acik' }, h('span', { className: 'm' }, 'Müziğin gücü'), h('span', { className: 'g' }, 'Görüntünün değişimi'), h('span', {}, `${s.sure.toLocaleString('tr-TR')} sn`)));
}
const satirlar = (l) => h('div', { className: 'df-karne' }, l.map((x) => h('div', { className: `n-${x.durum}` }, h('i', { title: NOT[x.durum]?.[1], 'aria-label': NOT[x.durum]?.[1] }, NOT[x.durum]?.[0]), h('div', {}, h('b', {}, x.alan), h('p', { className: 'sec' }, x.sorun), x.coz && h('p', { className: 'coz sec' }, x.coz)))));

export default {
  sira: 0,
  ad: 'Defter',
  stil: 'stil.css',
  simge: 'M5 4h12a2 2 0 0 1 2 2v14H7a2 2 0 0 1-2-2zM5 18a2 2 0 0 1 2-2h12M9 8h6M9 11h4',
  ekran(k) {
    let secili = k.al('secili'), platform = k.al('platform', ''), sonListe = '', sonSag = '';
    const suzgec = h('div', { className: 'df-suzgec' }), listeEl = h('div', { className: 'df-liste' });
    // Yazarken alanlar yeniden çizilmez; yazma bitince bekleyen değişiklik görünür.
    const sagEl = h('div', { className: 'df-sag', onfocusout: () => setTimeout(sagCiz, 50) });
    const sira = parcali('Sırala', [['yeni', 'Yeni'], ['iyi', 'En iyi'], ['zayif', 'En zayıf']], k.al('sira', 'yeni'), (d) => { k.yaz('sira', d); ciz(); });
    const is = (ad, veri) => k.cagir(ad, veri).then(k.yenile).catch(hataYaz);
    const sec = (url) => { secili = url; k.yaz('secili', url); ciz(true); };

    const hepsi = () => k.kasa().hesaplar.flatMap((x) => x.istatistik.gonderiler.map((g) => ({ ...g, p: x.id, ad: x.ad })));
    // Gösterim aynı kişiyi yeniden sayar, tekil üye saymaz; ikisi yan yana durur.
    const sayilar = (g) => [[g.izlenme, g.p === 'linkedin' ? 'gösterim' : 'izlenme'], [g.erisim, g.p === 'linkedin' ? 'tekil üye' : 'tekil kişi'], [g.begeni, g.p === 'reddit' ? 'puan' : 'beğeni'], [g.yorum, 'yorum'], [g.paylasim, 'paylaşım'], [g.kaydetme, 'kaydetme']].filter(([n]) => n != null);
    const etiket = (g) => g.engel ? h('span', { className: 'df-d engel', title: g.d.engel }, ENGEL[g.engel] ?? 'Kaldırıldı') : DURUM[g.d.durum] && h('span', { className: `df-d ${g.d.durum}` }, DURUM[g.d.durum]);
    const zamanEl = (z) => yasYaz(h('span', { className: 'df-yas', 'data-z': z ?? 0, title: 'Sayıların son okunduğu an' }));

    /* ---------- Profilleri yenileme ---------- */
    const yenileTus = tus('Tüm Profilleri Yenile', () => yenile([]), { className: 'ana', title: 'Bağlı hesaplarının kendi sayfalarını sırayla okur' });
    async function yenile(liste) {
      try {
        const { platformlar: l } = await k.cagir('canli_yenile', liste), olmayan = l.filter((p) => p.durum !== 'okundu');
        await k.yenile();
        bildir([l.length > olmayan.length && `${l.length - olmayan.length} profil yenilendi.`, ...olmayan.map((p) => `${p.ad}: ${OLMADI[p.durum] ?? 'okunamadı'}.`)].filter(Boolean).join(' ') || 'Bağlı hesap yok. Soldan bir siteye girip giriş yap.', olmayan.length > 0);
      } catch (e) { hataYaz(e); }
    }
    function canliCiz(d) {
      yenileTus.disabled = d.calisiyor; yenileTus.setAttribute('aria-busy', String(d.calisiyor));
      yenileTus.textContent = d.calisiyor ? (d.toplam > 1 ? `Okunuyor ${Math.min(d.biten + 1, d.toplam)}/${d.toplam}` : 'Okunuyor') : 'Tüm Profilleri Yenile';
      for (const e of sagEl.querySelectorAll('[data-yenile]')) e.disabled = d.calisiyor;
    }
    function gorunen() {
      const l = hepsi().filter((g) => !platform || g.p === platform), d = sira.deger();
      if (d === 'yeni') return l.sort((a, b) => (b.d.tarih ?? 0) - (a.d.tarih ?? 0));
      return l.filter((g) => g.d.kat != null && (d === 'iyi' || g.d.durum !== 'yeni')).sort((a, b) => (d === 'iyi' ? b.d.kat - a.d.kat : a.d.kat - b.d.kat));
    }

    /* ---------- Sol: gönderiler ---------- */
    function suzgecCiz() {
      const l = k.kasa().hesaplar.filter((x) => x.istatistik.gonderiler.length || x.istatistik.takipci != null), takip = (x) => (x.id === 'reddit' ? 'karma' : /youtube|telegram/.test(x.id) ? 'abone' : 'takipçi');
      if (platform && !l.some((x) => x.id === platform)) platform = '';
      koy(suzgec, [{ id: '', ad: 'Hepsi' }, ...l].map((x) => h('button', { type: 'button', className: platform === x.id ? 'secili' : '', 'aria-pressed': String(platform === x.id), onclick: () => { platform = x.id; k.yaz('platform', platform); sec(null); } },
        h('b', {}, x.ad), x.istatistik?.takipci != null && h('span', {}, `${kisa(x.istatistik.takipci)} ${takip(x)}`), x.id && zamanEl(x.istatistik.zaman))));
    }
    function listeCiz() {
      const l = gorunen();
      koy(listeEl, l.length ? l.map((g) => h('button', { type: 'button', className: `df-satir${g.url === secili ? ' secili' : ''}`, onclick: () => sec(g.url) },
        h('span', { className: 'df-ust' }, h('span', {}, `${g.ad} · ${gun(g.d.tarih)}`), etiket(g), g.ai.neden && h('span', { className: 'df-d not', title: 'Yapay zekâ notu var' }, 'Not')),
        h('span', { className: 'df-metin' }, g.baslik || 'Yazısız gönderi'),
        h('span', { className: 'df-sayi' }, sayilar(g).slice(0, 4).map(([n, a]) => h('span', {}, h('b', {}, kisa(n)), ` ${a}`)))))
        : h('div', { className: 'kaplar df-bos' }, sira.deger() === 'yeni' ? bosDurum('Defter boş', 'Soldan bir siteye girip kendi profilini aç. Gördüğün gönderiler buraya yazılır.') : bosDurum('Sıralamak için sayılar küçük', 'İzlenmesi ya da beğenisi görünen gönderiler çoğaldıkça iyi ve zayıf olan ayrılır.')));
    }

    /* ---------- Sağ: genel bakış ---------- */
    const silTus = (ad, f) => h('button', { type: 'button', className: 'df-sil', title: ad, 'aria-label': ad, onclick: f }, '✕');
    function kayitSatir(x) {
      const deneme = x.tur === 'deneme', bitti = deneme && x.durum !== 'acik', alt = [k.hesap(x.platform)?.ad, x.sonuc || x.neden].filter(Boolean).join(' · ');
      return h('li', { className: bitti ? 'bitti' : '' }, h('div', { className: 'uzar' }, h('p', { className: 'sec' }, x.metin), alt && h('small', {}, alt)),
        h('div', { className: 'df-tus' }, deneme && !bitti && [tus('Tuttu', () => is('kayit_durum', [x.id, 'tuttu']), { className: 'kucuk' }), tus('Tutmadı', () => is('kayit_durum', [x.id, 'tutmadi']), { className: 'kucuk' })],
          bitti && h('b', { className: x.durum === 'tuttu' ? 'r-iyi' : 'r-orta' }, x.durum === 'tuttu' ? 'Tuttu' : 'Tutmadı'), silTus('Sil', () => is('kayit_sil', x.id))));
    }
    const girisSatir = (yer, f) => { const e = giris({ placeholder: yer, 'aria-label': yer, onkeydown: (o) => { if (o.key === 'Enter' && e.value.trim()) { const v = e.value; e.value = ''; e.blur(); f(v); } } }); return e; };
    function genel() {
      const l = k.kasa().kayitlar.filter((x) => !platform || !x.platform || x.platform === platform), deneme = l.filter((x) => x.tur === 'deneme'), acik = deneme.filter((x) => x.durum === 'acik'), biten = deneme.filter((x) => x.durum !== 'acik'), kural = l.filter((x) => x.tur === 'kural'), eksik = l.filter((x) => x.tur === 'eksik');
      const bolum = (ad, ...icerik) => h('section', {}, h('h2', {}, ad), icerik), ul = (l2) => h('ul', { className: 'df-kayit' }, l2.map(kayitSatir));
      const tg = k.hesap('telegram'), kanalYaz = (a) => k.cagir('kanallar_yaz', a).then(k.yenile).then(() => k.cagir('kanallari_oku')).then(k.yenile).catch(hataYaz);
      const hs = platform && k.hesap(platform), ka = hs?.karma, gunluk = ka?.acilis && Math.floor((Date.now() - ka.acilis) / 86400000);
      return [
        hs && h('div', { className: 'df-okuma' }, h('span', { className: 'soluk' }, 'Son okuma: '), zamanEl(hs.istatistik.zaman), tus('Şimdi Yenile', () => yenile([platform]), { className: 'kucuk', 'data-yenile': '', disabled: k.canli().calisiyor })),
        ka && bolum('Reddit hesabın', h('div', { className: 'df-buyuk' }, [[ka.toplam, 'toplam karma'], [ka.yorum, 'yorum karması'], [ka.gonderi, 'gönderi karması'], gunluk != null && [gunluk, 'günlük hesap']].filter(Boolean).map(([n, a]) => h('div', {}, h('b', {}, adet(n)), h('span', {}, a))))),
        eksik.length > 0 && bolum('Nerede eksiğiz', h('ol', { className: 'df-eksik' }, eksik.map((x) => h('li', {}, h('p', { className: 'sec' }, !platform && h('span', { className: 'soluk' }, `${k.hesap(x.platform)?.ad}: `), h('b', {}, x.metin)), h('p', { className: 'soluk sec' }, x.neden))))),
        bolum('Sırada ne deneyelim', acik.length ? ul(acik) : h('p', { className: 'soluk' }, 'Açık deneme yok. Yapay zekâya sorunca buraya yazar, sen de ekleyebilirsin.'), girisSatir('Denemek istediğin bir şey yaz, Enter\'a bas', (v) => is('deneme_ekle', [platform, v]))),
        kural.length > 0 && bolum('Öğrendiklerimiz', ul(kural)),
        biten.length > 0 && bolum('Denenenler', ul(biten)),
        platform === 'telegram' && bolum('Kanallarım', h('ul', { className: 'df-kayit' }, tg.kanallar.map((x) => h('li', {}, h('p', { className: 'uzar' }, x.baslik || `@${x.ad}`), h('div', { className: 'df-tus' }, x.abone != null && h('span', { className: 'soluk' }, `${adet(x.abone)} abone`), silTus('Çıkar', () => kanalYaz(tg.kanallar.filter((y) => y.ad !== x.ad).map((y) => y.ad))))))), girisSatir('@kanaladin', (v) => kanalYaz([...tg.kanallar.map((x) => x.ad), v]))),
        bolum('Yapay zekâya sor', h('p', { className: 'soluk' }, 'Bu cümleyi Claude\'a söyle. Defteri okur, notlarını ve sıradaki denemeleri buraya yazar.'), h('p', { className: 'kanit' }, SOYLE), h('div', { className: 'df-tus' }, tus('Cümleyi Kopyala', () => kopyala(SOYLE, 'Cümle'), { className: 'ana' }))),
      ];
    }

    /* ---------- Sağ: bir gönderi ---------- */
    function ayrinti(g) {
      const olcu = g.izlenme != null ? 'i' : 'b', cz = cizgi(g.olcum, olcu), fark = cz && (g.olcum.at(-1)[olcu] ?? 0) - (g.olcum[0][olcu] ?? 0);
      const alan = (ad, value, placeholder) => giris({ value, placeholder, 'aria-label': ad, onchange: () => is('icerik_yaz', [g.url, konu.value, kanca.value, muzik.value]) });
      const konu = alan('Konu', g.icerik.konu, 'Ne anlatıyor?'), kanca = alan('İlk an', g.icerik.kanca, 'İlk saniyede ne görünüyor?'), muzik = alan('Müzik', g.icerik.muzik || g.muzik, 'Hangi müzik ya da ses?');
      const not = h('textarea', { className: 'df-notum', rows: 3, placeholder: 'Aklında kalsın istediğin bir şey', 'aria-label': 'Benim notum', onchange: () => is('not_yaz', [g.url, not.value]) }); not.value = g.notum;
      const satir = (ad, e) => h('label', { className: 'df-alan' }, h('span', {}, ad), e), kat = g.d.durum === 'yeni' && g.d.kat < 1 ? null : g.d.kat;
      return [
        h('div', { className: 'df-tus' }, tus('Genel Bakış', () => sec(null), { className: 'kucuk' }), h('span', { className: 'bosluk' }), tus('Sitede Aç', () => k.ac(g.p, g.url), { className: 'kucuk' })),
        h('div', { className: 'df-ust' }, h('span', {}, `${g.ad} · ${gun(g.d.tarih)}`), etiket(g)),
        h('p', { className: 'df-yazi sec' }, g.baslik || 'Yazısız gönderi'),
        h('div', { className: 'df-buyuk' }, sayilar(g).map(([n, a]) => h('div', {}, h('b', {}, adet(n)), h('span', {}, a))), kat != null && h('div', {}, h('b', { className: kat >= 1.5 ? 'r-iyi' : kat <= 0.6 ? 'r-orta' : '' }, `${kat.toLocaleString('tr-TR')} kat`), h('span', {}, 'ortalamana göre'))),
        cz && h('div', {}, cz, h('p', { className: 'soluk' }, `${gun(g.olcum[0].z)} tarihinden beri ${fark >= 0 ? '+' : ''}${adet(fark)} ${olcu === 'i' ? (g.p === 'linkedin' ? 'gösterim' : 'izlenme') : 'beğeni'}`)),
        (g.ses || (g.p === 'instagram' && g.url.includes('/reel/'))) && h('section', {}, h('h2', {}, 'Müzik videoda nasıl durmuş'), g.ses ? [(g.icerik.muzik || g.muzik) && h('p', { className: 'soluk' }, g.icerik.muzik || g.muzik), dalga(g.ses), satirlar(g.d.ses ?? []), g.ses.sarki_bas == null && !g.ses.sessiz && g.muzik && h('div', { className: 'df-tus' }, tus('Şarkının Yerini Bul', () => k.ac('youtube', `https://www.youtube.com/results?search_query=${encodeURIComponent(g.muzik.replace(/[•·]/g, ' '))}`), { className: 'kucuk' }), h('span', { className: 'soluk' }, 'YouTube\'da şarkıyı oynat, senin parçan gelince saniyesini yazar.'))] : h('p', { className: 'soluk' }, 'Sitede Aç\'a bas, video bir kez baştan sona oynasın. Müziği arkada kendisi ölçer, ses açık olmasa da olur.')),
        g.yorumlar?.length > 0 && h('section', {}, h('h2', {}, 'Son yorumlar'), h('ul', { className: 'df-kayit' }, g.yorumlar.map((y) => h('li', {}, h('div', { className: 'uzar' }, h('p', { className: 'sec' }, h('b', {}, y.kim), ` ${y.metin}`), (y.tarih || y.begeni > 0) && h('small', {}, [y.tarih && gun(y.tarih), y.begeni > 0 && `${adet(y.begeni)} beğeni`].filter(Boolean).join(' · '))))))),
        g.ai.karne?.length > 0 && h('section', {}, h('h2', {}, 'Karne'), satirlar(g.ai.karne)),
        h('section', {}, h('h2', {}, 'Neden böyle gitti'), h('p', { className: g.ai.neden ? 'sec' : 'soluk' }, g.ai.neden || 'Yapay zekâ henüz bakmadı.'),
          g.ai.dene && h('p', { className: 'df-dene sec' }, h('b', {}, 'Sonrakinde dene: '), g.ai.dene), g.d.bak.length > 0 && h('ul', { className: 'df-bak' }, g.d.bak.map((b) => h('li', {}, b)))),
        h('section', {}, h('h2', {}, 'İçinde ne var'), satir('Konu', konu), satir('İlk an', kanca), satir('Müzik', muzik), g.icerik.gorsel && h('div', { className: 'df-alan' }, h('span', {}, 'Görüntü'), h('p', { className: 'sec' }, g.icerik.gorsel)),
          h('div', { className: 'df-tus' }, tus(g.icerik.dosya ? 'Dosyayı Değiştir' : 'Dosyasını Göster', () => is('dosya_bagla', g.url), { className: 'kucuk', title: 'Bilgisayarındaki videoyu ya da fotoğrafı seç, yapay zekâ içine bakabilsin' }), g.icerik.dosya && h('span', { className: 'soluk' }, `${g.icerik.dosya.split(/[\\/]/).pop()}${g.icerik.sure_sn ? ` · ${g.icerik.sure_sn.toLocaleString('tr-TR')} sn` : ''}`))),
        h('section', {}, h('h2', {}, 'Benim notum'), not),
        h('div', { className: 'df-tus' }, tus('Defterden Çıkar', async () => { if (await k.sor({ baslik: 'Gönderi defterden çıksın mı?', metin: 'Notları ve sayı geçmişi silinir. Sitedeki gönderi durur; profiline girince yeniden eklenir.', evet: 'Çıkar' })) { secili = null; is('gonderi_sil', g.url); } }, { className: 'kucuk' })),
      ];
    }

    function sagCiz(zorla) {
      const g = secili ? hepsi().find((x) => x.url === secili) : null, s = JSON.stringify(g ?? [platform, k.kasa().kayitlar, k.hesap('telegram').kanallar, platform && [k.hesap(platform)?.istatistik.zaman, k.hesap(platform)?.karma]]);
      if (s === sonSag || (zorla !== true && sagEl.contains(document.activeElement) && document.activeElement.matches('input, textarea'))) return;
      const ayni = sagEl.dataset.url === String(g?.url); sonSag = s; sagEl.dataset.url = String(g?.url);
      koy(sagEl, g ? ayrinti(g) : genel()); if (!ayni) sagEl.scrollTop = 0;
    }
    function ciz(zorla) {
      const s = JSON.stringify([k.kasa().hesaplar, platform, sira.deger(), secili]);
      if (s !== sonListe) { sonListe = s; suzgecCiz(); listeCiz(); }
      sagCiz(zorla);
    }
    k.dinle(ciz); ciz();
    k.canliDinle(canliCiz); canliCiz(k.canli());
    setInterval(() => { for (const e of [suzgec, sagEl]) e.querySelectorAll('.df-yas').forEach(yasYaz); }, 20000);
    return {
      ust: [h('div', { className: 'bosluk' }), yenileTus, tus('Defter Klasörü', () => k.cagir('defter_klasoru').catch(hataYaz), { title: 'Obsidian\'da da açabileceğin kopya' })],
      govde: h('div', { className: 'df' }, h('div', { className: 'df-sol' }, suzgec, h('div', { className: 'df-sira' }, sira), listeEl), sagEl),
    };
  },
};
