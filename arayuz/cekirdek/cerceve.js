// Uygulama çerçevesi: sol menü, içeride açılan siteler ve ortak defter verisi.
import { $, depo, h, koy, simge } from './oge.js';
import { bildir, duzMetin, kopyala, sor, tus } from './bilesen.js';
import { kapat as ipucuKapat } from './bilgi.js';
import { cagir } from './cagri.js';
import { yut } from './hatalar.js';

const pencere = window.__TAURI__.window.getCurrentWindow();
const HARF = { youtube: 'YT', x: 'X', instagram: 'IG', tiktok: 'TT', linkedin: 'LI', reddit: 'RD', facebook: 'FB', telegram: 'TG' };
const moduller = [], acilan = new Map(), dinleyen = new Set(), canliDinleyen = new Set();
let acik = null, kasa = null, sonKasa = '', sonDurum = '', durumSayac, canli = { calisiyor: false }, acilanTaslak = '';

const hesap = (id) => kasa?.hesaplar.find((x) => x.id === id);
const siteMi = (id) => id in HARF;

/* ---------- Ortak veri ---------- */
async function yenile() {
  const y = await cagir('kasa_al'), s = JSON.stringify(y);
  if (s === sonKasa) return;
  sonKasa = s; kasa = y;
  altYaz(); siteUst(); for (const f of dinleyen) f(kasa);
}

function altYaz() {
  for (const m of moduller) m.nokta?.classList.toggle('acik', Boolean(hesap(m.id)?.web_bagli));
  const n = kasa.hesaplar.reduce((t, x) => t + x.istatistik.gonderiler.length, 0), d = kasa.kayitlar.filter((k) => k.tur === 'deneme' && k.durum === 'acik').length;
  $('ozet').textContent = `Defterde ${n} gönderi${d ? ` · ${d} deneme seni bekliyor` : ''}`;
}

/* ---------- Siteler ---------- */
// Site uygulamanın üstünde çizilir; bildirimler onun altında kalacağı için üst çubuğa yazılır.
const siteYeri = () => { const r = $('site').getBoundingClientRect(); return { x: r.left, y: r.top, en: r.width, boy: r.height }; };
function siteYaz(metin, sinif = '', sure = 5000) {
  $('siteDurum').textContent = metin; $('siteDurum').className = sinif;
  clearTimeout(durumSayac); if (sure) durumSayac = setTimeout(siteUst, sure);
}
function siteUst() {
  if (!siteMi(acik)) return;
  const x = hesap(acik), z = x.istatistik.zaman, n = x.istatistik.gonderiler.length;
  sonDurum = !x.web_bagli ? 'Giriş yap, gerisi kendiliğinden olur.' : !n ? 'Kendi profiline gir, gönderilerin deftere yazılsın.' : `Defterde ${n} gönderi · son bakış ${gecen(z)}`;
  siteYaz(sonDurum, '', 0);
}
const gecen = (z) => { const d = Math.floor((Date.now() - z) / 60000); return d < 2 ? 'şimdi' : d < 60 ? `${d} dakika önce` : d < 1440 ? `${Math.floor(d / 60)} saat önce` : `${Math.floor(d / 1440)} gün önce`; };

async function siteAc(id, url) {
  $('site').hidden = false; $('siteCubuk').hidden = false;
  siteUst();
  await new Promise((r) => requestAnimationFrame(r));
  if (acik === id) await cagir('site_ac', { id, yer: siteYeri(), url: url ?? null });
}
const siteKapat = () => { $('site').hidden = true; $('siteCubuk').hidden = true; return cagir('site_gizle'); };

function siteDurum(b) {
  if (b.dustu) { siteYaz(`${b.ad} oturumu kapanmış, yeniden giriş yap.`, 'r-kritik'); yenile().catch(yut); return; }
  if (b.yeni > 0 && b.platform === acik) { yenile().catch(yut); siteYaz(`${b.yeni} yeni gönderi deftere yazıldı.`, 'r-iyi'); }
}

/* ---------- Canlı okuma ve yapay zekânın taslağı ---------- */
// Profiller okunurken ne okunduğu her ekranda görünür ve oradan durdurulur.
function canliYaz(d) {
  canli = d; $('canli').hidden = !d.calisiyor;
  if (d.calisiyor) koy($('canli'), h('i'), h('span', {}, `${d.ai ? 'Yapay zekâ istedi: ' : ''}${d.metin}${d.toplam > 1 ? ` (${Math.min(d.biten + 1, d.toplam)}/${d.toplam})` : ''}`), tus('Durdur', () => cagir('canli_dur').catch(yut), { className: 'kucuk' }));
  for (const f of canliDinleyen) f(d);
}

// Taslak sitenin kendi yazma ekranında durur. Buradaki onay yalnızca metnin onayıdır; Paylaş'a sitede kullanıcı basar.
function taslakYaz(t) {
  const kutu = $('taslak'), bekliyor = t?.durum === 'bekliyor';
  kutu.hidden = !t || t.durum === 'iptal';
  if (kutu.hidden) return;
  const karar = (k) => cagir('taslak_karar', [t.id, k]).catch((e) => bildir(e.message, true));
  const metin = duzMetin(t.metin, t.platform === 'reddit'), yapistir = t.yontem !== 'adres' && t.yazildi !== true;
  const nerede = t.yontem === 'adres' ? 'Metin sitenin yazma ekranında hazır.' : t.yazildi ? 'Metin yorum kutusunda hazır.' : t.yontem === 'kutu' && t.yazildi == null ? 'Metin yorum kutusuna yazılıyor.' : 'Bu site hazır metin almıyor, metni kopyalayıp yapıştır.';
  const git = () => { acilanTaslak = t.id; ac(t.platform, t.adres); }, kendiliginden = bekliyor && t.acilsin && acilanTaslak !== t.id;
  if (kendiliginden) acilanTaslak = t.id;
  koy(kutu,
    h('div', {}, h('h2', {}, bekliyor ? `Yapay zekâ ${t.ad} için ${t.url && t.platform !== 'reddit' ? 'bir yorum' : 'bir gönderi'} hazırladı` : 'Onayladın. Şimdi sitedeki Paylaş düğmesine sen bas.'),
      h('div', { className: 'ts-metin' }, metin), h('p', { className: 'soluk' }, bekliyor ? `${nerede} Onaylamadan paylaşılmaz.` : nerede)),
    h('div', { className: 'ts-tus' },
      h('div', {}, bekliyor ? [tus('İptal', () => karar('iptal')), tus('Onayla', async () => { if (yapistir) await kopyala(metin, 'Metin'); karar('onaylandi'); }, { className: 'ana' })]
        : [tus('Kapat', () => karar('kapat')), tus('Paylaştım', () => karar('paylastim'), { className: 'ana', title: 'Kuyrukta bekliyorsa yayınlandı olarak işaretlenir' })]),
      h('div', {}, acilanTaslak !== t.id && tus('Yazma Ekranını Aç', git, { className: 'kucuk', title: 'O sitede yazdığın bir şey vardı, silinmesin diye kendiliğinden açılmadı' }),
        (yapistir || !bekliyor) && tus('Metni Kopyala', () => kopyala(metin, 'Metin'), { className: 'kucuk' }),
        t.ilk_yorum && tus('İlk Yorumu Kopyala', () => kopyala(duzMetin(t.ilk_yorum, t.platform === 'reddit'), 'İlk yorum'), { className: 'kucuk' }),
        t.dosya && tus('Dosyayı Göster', () => cagir('dosya_goster', t.dosya).catch((e) => bildir(e.message, true)), { className: 'kucuk' }))));
  if (kendiliginden) git();
}

/* ---------- Menü ve ekranlar ---------- */
function takim(m) {
  return {
    cagir, yenile, ac, sor, gecen,
    kasa: () => kasa, hesap,
    dinle: (f) => dinleyen.add(f),
    canli: () => canli, canliDinle: (f) => canliDinleyen.add(f),
    al: (k, yoksa) => depo.al(`${m.id}:${k}`, yoksa),
    yaz: (k, v) => depo.yaz(`${m.id}:${k}`, v),
  };
}

export function ac(id, veri) {
  const m = moduller.find((x) => x.id === id) ?? moduller[0];
  ipucuKapat();
  const once = acik; acik = m.id;
  for (const [x, e] of acilan) e.ust.hidden = e.govde.hidden = x !== m;
  for (const x of moduller) { x.satir.classList.toggle('secili', x === m); x.satir.firstChild.toggleAttribute('aria-current', x === m); }
  $('sekme').textContent = m.ad; depo.yaz('modul', m.id);
  if (siteMi(m.id)) { siteAc(m.id, veri).catch((e) => siteYaz(e.message, 'r-kritik', 8000)); return; }
  if (siteMi(once)) siteKapat().catch(yut);
  if (!acilan.has(m)) {
    const { ust = [], govde, gelen } = m.ekran(takim(m));
    govde.classList.add('ekran');
    acilan.set(m, { ust: h('div', { className: 'ust-ic' }, h('div', { className: 'ust-ad' }, m.ad), ust), govde, gelen });
    $('ust').append(acilan.get(m).ust); $('sahne').append(govde);
  }
  if (veri !== undefined) acilan.get(m).gelen?.(veri);
}

function menuKur() {
  let grup = null;
  koy($('menu'), ...moduller.map((m) => {
    m.nokta = m.harf && h('i', { className: 'menu-nokta', title: 'Bağlı' });
    m.satir = h('div', { className: 'menu-satir' }, h('button', { type: 'button', title: m.ad, onclick: () => ac(m.id) }, m.harf ? h('b', { className: 'menu-harf' }, m.harf) : simge(m.simge), h('span', {}, m.ad), m.nokta));
    const g = Math.floor(m.sira / 10), cizgi = grup !== null && g !== grup && h('div', { className: 'menu-cizgi' });
    grup = g; return [cizgi, m.satir];
  }));
}

const adim = (metin, oran) => { cagir('acilis', [metin, oran]).catch(() => {}); };
const acilisBitti = () => cagir('acilis_bitti').catch(() => {});

async function basla() {
  $('winMin').onclick = () => pencere.minimize();
  $('winMax').onclick = () => pencere.toggleMaximize();
  $('winClose').onclick = () => pencere.close();
  for (const b of $('siteCubuk').querySelectorAll('[data-is]')) b.onclick = () => cagir('site_eylem', b.dataset.is).catch((e) => siteYaz(e.message, 'r-orta', 7000));
  $('siteCikis').onclick = async () => {
    const x = hesap(acik);
    await cagir('site_gizle');
    const evet = await sor({ baslik: `${x.ad} oturumu kapansın mı?`, metin: 'Oturum bu bilgisayardan silinir. Defterdeki gönderilerin kalır.', evet: 'Oturumu Kapat' });
    await siteAc(x.id);
    if (evet) { await cagir('site_cikis', x.id).catch((e) => siteYaz(e.message, 'r-kritik', 7000)); await yenile(); }
  };
  new ResizeObserver(() => { if (siteMi(acik)) cagir('site_yer', siteYeri()).catch(yut); }).observe($('site'));
  setInterval(() => { if (siteMi(acik) && !document.hidden) cagir('site_tara').catch(yut); }, 2500);

  const { listen } = window.__TAURI__.event;
  await listen('site_durum', ({ payload }) => siteDurum(payload));
  await listen('site_hata', ({ payload }) => siteYaz(String(payload), 'r-kritik', 8000));
  await listen('kasa_degisti', () => yenile().catch(yut));
  await listen('canli_durum', ({ payload }) => { canliYaz(payload); if (!payload.calisiyor) yenile().catch(yut); });
  await listen('taslak', ({ payload }) => taslakYaz(payload));

  for (const o of ['dragover', 'drop']) document.addEventListener(o, (e) => e.preventDefault());
  document.addEventListener('contextmenu', (e) => { if (!e.target.closest('input, textarea') && !String(getSelection())) e.preventDefault(); });

  await bekleyeniKur().catch(yut);
  kasa = await cagir('kasa_al'); sonKasa = JSON.stringify(kasa);
  moduller.push(...kasa.hesaplar.map((x, n) => ({ id: x.id, ad: x.ad, harf: HARF[x.id], sira: 10 + n })));
  for (const id of await cagir('moduller')) {
    try {
      const m = (await import(`/${id}/modul.js`)).default;
      if (m.stil) document.head.append(h('link', { rel: 'stylesheet', href: `/${id}/${m.stil}` }));
      moduller.push({ id, ...m }); adim('Ekranlar hazırlanıyor', 0.5);
    } catch (e) { console.error(id, e); bildir(`${id} ekranı açılamadı: ${e.message}`, true); }
  }
  moduller.sort((a, b) => a.sira - b.sira);
  menuKur(); altYaz();
  await acilisBitti();
  ac(depo.al('modul', 'defter'));
  if (hesap('telegram').kanallar.length && Date.now() - hesap('telegram').istatistik.zaman > 6 * 3600e3) setTimeout(() => cagir('kanallari_oku').catch(yut), 6000);
  guncelle().catch(yut);
}

/* ---------- Uygulama güncellemesi ---------- */
let dokunuldu = false, bakis;
for (const o of ['pointerdown', 'keydown', 'wheel']) addEventListener(o, () => { dokunuldu = true; }, { passive: true, capture: true, once: true });
const guncellemeyeBak = () => bakis ??= cagir('guncelleme_hazirla').finally(() => { bakis = undefined; });

async function bekleyeniKur() {
  if (!await cagir('guncelleme_bekliyor')) return;
  adim('Güncellemeye bakılıyor', 0.06);
  if (await Promise.race([guncellemeyeBak(), new Promise((r) => setTimeout(r, 5000, false))])) { adim('Güncelleme kuruluyor', 0.11); await cagir('guncelle'); }
}

async function guncelle() {
  // Site açıkken kullanıcı sitenin içindedir; güncelleme sonraki açılışa kalır.
  if (!await guncellemeyeBak() || dokunuldu || siteMi(acik)) return;
  const kutu = h('dialog', { 'aria-label': 'Güncelleniyor', oncancel: (e) => e.preventDefault() }, h('form', {}, h('h2', {}, 'Social Workbench güncelleniyor'), h('p', {}, 'Birkaç saniye sürer, sonra kendiliğinden açılır.')));
  document.body.append(kutu); kutu.showModal();
  try { await cagir('guncelle'); } catch (e) { kutu.remove(); throw e; }
}

basla().catch((e) => { console.error(e); acilisBitti(); bildir('Uygulama tam açılamadı: ' + e.message, true); });
