// Sanal tablo: on binlerce satırda bile yalnızca görünenler çizilir.
import { h, koy } from './oge.js';
import { bosDurum } from './bilesen.js';

export function tablo({ ad, sutunlar, satirBoyu = 28, secince, acinca, bos }) {
  const enAz = sutunlar.reduce((t, s) => t + (s.en ?? s.enAz ?? 120), 0);
  const bas = h('div', { className: 't-satir t-bas', role: 'row' }), ic = h('div', { className: 't-ic', role: 'rowgroup' }), bosYer = h('div');
  const kok = h('div', { className: 'tablo', role: 'grid', tabIndex: 0, 'aria-label': ad, stil: { '--sutun': sutunlar.map((s) => s.en ? `${s.en}px` : `minmax(${s.enAz ?? 120}px, ${s.oran}fr)`).join(' '), '--en': `${enAz}px`, '--boy': `${satirBoyu}px` } }, bas, ic, bosYer);
  let ham = [], l = [], secili = null, sira = null, cizilen = new Map(), bekleyen = 0;

  koy(bas, sutunlar.map((s, n) => h('div', { role: 'columnheader', className: s.sayi ? 'sayi' : '' }, h('button', { type: 'button', tabIndex: -1, onclick: () => sirala(n) }, s.ad))));
  function sirala(n) {
    sira = sira?.n !== n ? { n, yon: 1 } : sira.yon === 1 ? { n, yon: -1 } : null;
    [...bas.children].forEach((b, m) => { b.toggleAttribute('aria-sort', false); if (sira?.n === m) b.setAttribute('aria-sort', sira.yon === 1 ? 'ascending' : 'descending'); b.firstChild.textContent = sutunlar[m].ad + (sira?.n === m ? (sira.yon === 1 ? ' ↑' : ' ↓') : ''); });
    diz(); ciz(true);
  }
  function diz() {
    if (!sira) { l = ham; return; }
    const { al } = sutunlar[sira.n], bosMu = (x) => x == null || x === '';
    l = [...ham].sort((a, b) => {
      const x = al(a), y = al(b);
      if (bosMu(x) || bosMu(y)) return bosMu(x) - bosMu(y);
      return (typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y), 'tr', { numeric: true })) * sira.yon;
    });
  }
  function satir(s, n) {
    const e = h('div', { className: 't-satir', role: 'row', 'aria-rowindex': n + 2, 'aria-selected': s === secili, stil: { transform: `translateY(${n * satirBoyu}px)` } }, sutunlar.map((k) => {
      const i = k.ciz ? k.ciz(s) : k.al(s), metin = i == null || i instanceof Node ? null : String(i);
      return h('div', { role: 'gridcell', className: `${k.sayi ? 'sayi' : ''} ${k.mono ? 'mono' : ''}`, title: metin?.length > 12 ? metin : null }, i instanceof Node ? i : metin);
    }));
    e.addEventListener('mousedown', (o) => { if (!o.button) sec(s); });
    if (acinca) e.addEventListener('dblclick', () => acinca(s));
    return e;
  }
  function ciz(bastan = false) {
    ic.style.height = `${l.length * satirBoyu}px`; kok.setAttribute('aria-rowcount', l.length + 1);
    if (bastan) { ic.replaceChildren(); cizilen = new Map(); }
    const ilk = Math.max(0, Math.floor(kok.scrollTop / satirBoyu) - 6), son = Math.min(l.length, Math.ceil((kok.scrollTop + kok.clientHeight) / satirBoyu) + 6);
    for (const [n, e] of cizilen) if (n < ilk || n >= son) { e.remove(); cizilen.delete(n); }
    for (let n = ilk; n < son; n++) if (!cizilen.has(n)) { const e = satir(l[n], n); cizilen.set(n, e); ic.append(e); }
    bosYer.hidden = l.length > 0;
  }
  const sonraCiz = () => { bekleyen ||= requestAnimationFrame(() => { bekleyen = 0; ciz(); }); };
  function sec(s, kaydir = false) {
    secili = s; for (const [n, e] of cizilen) e.setAttribute('aria-selected', l[n] === s);
    if (kaydir && s) { const y = l.indexOf(s) * satirBoyu, gorunen = kok.clientHeight - 27; if (y < kok.scrollTop) kok.scrollTop = y; else if (y + satirBoyu > kok.scrollTop + gorunen) kok.scrollTop = y + satirBoyu - gorunen; ciz(); }
    secince?.(s);
  }
  kok.addEventListener('scroll', sonraCiz); new ResizeObserver(sonraCiz).observe(kok);
  kok.addEventListener('keydown', (e) => {
    if (e.target !== kok || !l.length) return;
    const sayfa = Math.max(1, Math.floor(kok.clientHeight / satirBoyu) - 2), n = l.indexOf(secili), y = { ArrowDown: n + 1, ArrowUp: n < 0 ? 0 : n - 1, PageDown: n + sayfa, PageUp: n - sayfa, Home: 0, End: l.length - 1 }[e.key];
    if (y != null) { e.preventDefault(); sec(l[Math.max(0, Math.min(l.length - 1, y))], true); } else if (e.key === 'Enter' && secili) acinca?.(secili);
  });

  const t = {
    el: kok, secili: () => secili, sayi: () => l.length,
    koy(yeni) { ham = yeni; diz(); if (secili && !l.includes(secili)) sec(null); ciz(true); },
    ekle(yeni) { const altta = kok.scrollTop + kok.clientHeight >= ic.offsetHeight + 20; ham = ham.concat(yeni); diz(); ciz(!!sira); if (altta && !secili) kok.scrollTop = ic.offsetHeight; },
    bos(e) { koy(bosYer, e); },
    sec: (s) => sec(s, true),
  };
  t.bos(bos ?? bosDurum('Gösterilecek satır yok')); t.koy([]);
  return t;
}
