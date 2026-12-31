// Modüllerin ortak bileşenleri: açıklamalı alan, sekme, pano, bölücü, onay kutusu, bildirim.
import { $, depo, h, koy, simge } from './oge.js';
import { bilgi } from './bilgi.js';

let sonAlan = 0;
export function alan(etiket, tanim, giris, { yan = false } = {}) {
  giris.id ||= `alan${++sonAlan}`;
  return h('div', { className: 'alan' + (yan ? ' yan' : '') }, h('div', { className: 'alan-ust' }, h('label', { htmlFor: giris.id }, etiket), tanim && bilgi(etiket, tanim)), giris);
}
export function kutucuk(etiket, tanim, secili = false, degisince) {
  const g = h('input', { type: 'checkbox', checked: secili, onchange: () => degisince?.(g.checked) });
  const e = h('div', { className: 'isaret' }, h('label', {}, g, etiket), tanim && bilgi(etiket, tanim));
  e.giris = g;
  return e;
}
export const giris = (ek) => h('input', { type: 'text', spellcheck: false, autocomplete: 'off', ...ek });
export const secim = (liste, deger, ek) => { const s = h('select', ek, liste.map((x) => Array.isArray(x) ? h('option', { value: x[0] }, x[1]) : h('option', { value: x }, x))); if (deger != null) s.value = deger; return s; };
export const tus = (metin, is, ek = {}) => h('button', { type: 'button', ...ek, className: `tus ${ek.className ?? ''}`, onclick: is }, metin);
export const kucukTus = (metin, is, ek) => tus(metin, is, { className: 'kucuk', ...ek });

export function parcali(ad, liste, deger, degisince) {
  const e = h('div', { className: 'seg', role: 'radiogroup', 'aria-label': ad });
  const sec = (d, haber = true) => {
    deger = d;
    for (const b of e.children) { const s = b.dataset.deger === String(d); b.setAttribute('aria-checked', s); b.tabIndex = s ? 0 : -1; }
    if (haber) degisince?.(d);
  };
  koy(e, liste.map(([d, m]) => h('button', { type: 'button', role: 'radio', 'data-deger': d, onclick: () => sec(d) }, m)));
  oklarla(e, (b) => b.click());
  sec(deger, false);
  return Object.assign(e, { sec, deger: () => deger });
}

export function sekmeler(ad, liste, degisince) {
  const cubuk = h('div', { className: 'sekmeler', role: 'tablist', 'aria-label': ad });
  const sec = (n) => {
    liste.forEach((s, m) => { const b = cubuk.children[m]; b.setAttribute('aria-selected', m === n); b.tabIndex = m === n ? 0 : -1; s.el.hidden = m !== n; });
    cubuk.secili = n; degisince?.(n);
  };
  koy(cubuk, liste.map((s, n) => h('button', { type: 'button', role: 'tab', onclick: () => sec(n) }, s.ad, s.sayi != null && h('small', {}, s.sayi))));
  oklarla(cubuk, (b) => b.click());
  cubuk.say = (n, s) => { const b = cubuk.children[n]; b.querySelector('small')?.remove(); if (s != null && s !== '') b.append(h('small', {}, String(s))); };
  cubuk.sec = sec; sec(0);
  return cubuk;
}

function oklarla(kap, sec) {
  kap.addEventListener('keydown', (e) => {
    const l = [...kap.children], n = l.indexOf(document.activeElement), yon = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (n < 0 || !yon) return;
    e.preventDefault(); const y = l[(n + yon + l.length) % l.length]; sec(y); y.focus();
  });
}

export const pano = (baslik, { sag, esnek = true, sarar = false, ek = '', stil } = {}, ...govde) => h('section', { className: `pano ${esnek ? 'esnek' : ''} ${ek}`, stil }, h('div', { className: 'pano-bas' + (sarar ? ' sarar' : '') }, baslik, h('div', { className: 'bosluk' }), sag), govde);

export function bolucu(yon, hedef, { ad, ters = false, enAz = 140, enCok = 900, ilk }) {
  const ozellik = yon === 'd' ? 'width' : 'height', yaz = (b) => { hedef.style[ozellik] = `${Math.round(Math.max(enAz, Math.min(enCok, b)))}px`; };
  hedef.style.flex = 'none'; hedef.style.setProperty(`max-${ozellik}`, '58%'); yaz(depo.al('boyut:' + ad) ?? ilk);
  const e = h('div', { className: 'bolucu ' + yon, role: 'separator', tabIndex: 0, 'aria-orientation': yon === 'd' ? 'vertical' : 'horizontal', 'aria-label': 'Bölme boyutu', title: 'Sürükleyerek boyutlandır, çift tıklayarak sıfırla' });
  const boyut = () => hedef.getBoundingClientRect()[ozellik], sakla = () => depo.yaz('boyut:' + ad, Math.round(boyut()));
  e.addEventListener('pointerdown', (o) => {
    if (o.button) return;
    const bas = yon === 'd' ? o.clientX : o.clientY, b = boyut();
    e.setPointerCapture(o.pointerId); e.classList.add('tutulu');
    const cek = (m) => yaz(b + ((yon === 'd' ? m.clientX : m.clientY) - bas) * (ters ? -1 : 1));
    e.addEventListener('pointermove', cek);
    e.addEventListener('lostpointercapture', () => { e.removeEventListener('pointermove', cek); e.classList.remove('tutulu'); sakla(); }, { once: true });
  });
  e.addEventListener('dblclick', () => { yaz(ilk); sakla(); });
  return e;
}

export const bosDurum = (baslik, metin) => h('div', { className: 'bos' }, h('b', {}, baslik), metin && h('p', {}, metin));
export const hataDurumu = (e) => h('div', { className: 'bos hata', role: 'alert' }, h('b', {}, e.kod === 'iptal' ? 'Durduruldu' : 'Tamamlanamadı'), h('p', {}, e.message));
export const bilgiSatiri = (ad, deger) => h('div', { className: 'bilgi-satir' }, h('span', {}, ad), h('span', {}, deger));
export const serit = (liste) => h('div', { className: 'serit' }, liste.map(([ad, d, sinif]) => h('div', {}, h('span', {}, ad), h('b', { className: d === 0 ? 'sifir' : sinif ?? '', title: String(d) }, typeof d === 'number' ? d.toLocaleString('tr-TR') : d))));

/** Sitelere yapıştırınca kod bloğuna dönüşmeyen metin: kod çiti, satır başı boşluğu ve görünmez işaretler atılır.
 *  `isaretli`: yapıştırılacak yer `**kalın**` gibi işaretleri anlıyor (Reddit), öyleyse onlar kalır. */
export function duzMetin(s, isaretli = false) {
  let m = String(s ?? '').replace(/\r\n?/g, '\n').replace(/[\u00a0\u202f]/g, ' ').replace(/[\u200b\u2060\ufeff]/g, '').replace(/^[ \t]*(```|~~~).*\n?/gm, '').replace(/^(?: {4,}|\t+) */gm, '');
  if (!isaretli) m = m.replace(/\*\*([^*\n]+)\*\*/g, '$1').replace(/`([^`\n]+)`/g, '$1').replace(/^#{1,6} +/gm, '').replace(/\[([^\]\n]+)\]\((https?:[^)\s]+)\)/g, '$1 $2');
  return m.trim();
}

export async function kopyala(metin, ad = 'Metin') {
  try { await navigator.clipboard.writeText(metin); bildir(`${ad} panoya kopyalandı.`); } catch { bildir('Panoya kopyalanamadı.', true); }
}

export function sor({ baslik, metin, evet, hayir = 'Vazgeç' }) {
  return new Promise((r) => {
    const k = h('dialog', { 'aria-label': baslik }, h('form', { method: 'dialog' }, h('h2', {}, baslik), h('p', {}, metin), h('div', { className: 'son' }, tus(hayir, () => k.close('')), h('button', { className: 'tus ana', value: 'evet' }, evet))));
    k.addEventListener('close', () => { r(k.returnValue === 'evet'); document.body.append($('bildirim'), $('ipucu')); k.remove(); });
    document.body.append(k); k.showModal(); k.querySelector('.ana').focus();
  });
}

let bildirimSayaci;
export function bildir(metin, sorun = false) {
  const b = $('bildirim');
  (document.querySelector('dialog[open]') ?? document.body).append(b);
  b.textContent = metin; b.className = 'acik' + (sorun ? ' sorun' : '');
  clearTimeout(bildirimSayaci); bildirimSayaci = setTimeout(() => { b.className = ''; }, Math.max(sorun ? 6000 : 2600, metin.length * 55));
}
export const kapatmaSimgesi = () => simge('M6 6l12 12M18 6L6 18');
