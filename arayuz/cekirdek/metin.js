// Sanal metin görüntüleyici: büyük dosyada bile yalnızca görünen satırlar çizilir.
import { h, koy } from './oge.js';

const BOY = 18, EN_UZUN = 4000;
const JSON_PARCA = /("(?:\\.|[^"\\])*")(\s*:)?|\b(true|false|null)\b|-?\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b/g;
const BOYA = {
  json(s) {
    const p = []; let son = 0;
    for (const m of s.matchAll(JSON_PARCA)) {
      if (m.index > son) p.push(s.slice(son, m.index));
      if (m[1]) { p.push(h('span', { className: m[2] ? 'k-ad' : 'k-yazi' }, m[1])); if (m[2]) p.push(m[2]); } else p.push(h('span', { className: m[3] ? 'k-soz' : 'k-sayi' }, m[0]));
      son = m.index + m[0].length;
    }
    p.push(s.slice(son)); return p;
  },
};

export function metinKutusu(ad) {
  const ic = h('div', { className: 'm-ic' }), kok = h('div', { className: 'metin', tabIndex: 0, 'aria-label': ad }, ic);
  let metin = '', l = [], ayar = {}, bekleyen = 0;
  function ciz() {
    const ilk = Math.max(0, Math.floor(kok.scrollTop / BOY) - 10), son = Math.min(l.length, Math.ceil((kok.scrollTop + kok.clientHeight) / BOY) + 10), boya = BOYA[ayar.boya];
    koy(ic, l.slice(ilk, son).map((s, k) => {
      const n = ilk + k, no = n + (ayar.ilkSatir ?? 1), kisa = s.length > EN_UZUN ? s.slice(0, EN_UZUN) + ` …` : s;
      return h('div', { className: 'm-satir' + (no === ayar.vurgu ? ' vurgu' : ''), 'data-n': no, stil: { top: `${n * BOY}px` } }, boya ? boya(kisa, n) : kisa);
    }));
  }
  const sonra = () => { bekleyen ||= requestAnimationFrame(() => { bekleyen = 0; ciz(); }); };
  kok.addEventListener('scroll', sonra); new ResizeObserver(sonra).observe(kok);
  return {
    el: kok, metin: () => metin,
    koy(yeni, yeniAyar = {}) {
      metin = yeni; ayar = yeniAyar; l = yeni.split(/\r\n|\n|\r/);
      if (l.length > 1 && l.at(-1) === '') l.pop();
      const enUzun = l.reduce((e, s) => Math.max(e, Math.min(s.length, EN_UZUN + 40)), 0);
      ic.style.height = `${l.length * BOY}px`; ic.style.width = `${enUzun * 6.7 + 90}px`;
      kok.scrollTop = ayar.vurgu ? Math.max(0, (ayar.vurgu - (ayar.ilkSatir ?? 1)) * BOY - kok.clientHeight / 2) : 0; kok.scrollLeft = 0; ciz();
    },
  };
}
