// "i" simgeleri: üstüne gelince ya da klavyeyle odaklanınca açıklama çıkar, Esc kapatır.
import { $, h, koy } from './oge.js';

const kutu = $('ipucu');
let acik = null, sayac;

export function bilgi(ad, tanim) {
  const t = typeof tanim === 'string' ? { ne: tanim } : tanim;
  if (!t?.ne) return null;
  const e = h('button', { type: 'button', className: 'i', 'aria-label': `${ad} nedir?`, onclick: (o) => { o.preventDefault(); ac(e, ad, t); } }, 'i');
  e.addEventListener('pointerenter', () => { clearTimeout(sayac); sayac = setTimeout(() => ac(e, ad, t), 90); });
  e.addEventListener('pointerleave', kapanacak);
  e.addEventListener('focus', () => { if (e.matches(':focus-visible')) ac(e, ad, t); });
  e.addEventListener('blur', kapat);
  return e;
}

function ac(e, ad, t) {
  clearTimeout(sayac); kapat(); acik = e;
  koy(kutu, h('b', {}, ad), h('p', {}, t.ne),
    t.sonuc && h('div', {}, h('h3', {}, 'Ne işe yarar?'), h('p', {}, t.sonuc)));
  (e.closest('dialog') ?? document.body).append(kutu);
  kutu.hidden = false; e.setAttribute('aria-expanded', 'true'); e.setAttribute('aria-describedby', 'ipucu');
  const r = e.getBoundingClientRect(), k = kutu.getBoundingClientRect();
  let x = r.left - 10, y = r.bottom + 7;
  if (y + k.height > innerHeight - 8) y = r.top - k.height - 7;
  if (y < 34) { y = Math.max(34, Math.min(r.top - 20, innerHeight - k.height - 8)); x = r.right + 10; }
  kutu.style.left = `${Math.max(8, Math.min(x, innerWidth - k.width - 8))}px`; kutu.style.top = `${y}px`;
}

function kapanacak() { clearTimeout(sayac); sayac = setTimeout(kapat, 140); }
export function kapat() {
  if (!acik) return;
  acik.removeAttribute('aria-expanded'); acik.removeAttribute('aria-describedby'); acik = null; kutu.hidden = true;
}
kutu.addEventListener('pointerenter', () => clearTimeout(sayac));
kutu.addEventListener('pointerleave', kapanacak);
document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && acik) { e.preventDefault(); kapat(); } }, true);
document.addEventListener('scroll', kapat, true);
window.addEventListener('resize', kapat);
