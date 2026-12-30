// Öğe kurma ve biçimleme.
export const $ = (id) => document.getElementById(id);

export function h(etiket, ozellik = {}, ...cocuk) {
  const e = document.createElement(etiket);
  for (const [k, v] of Object.entries(ozellik ?? {})) {
    if (v == null) continue;
    if (k === 'stil') for (const [a, b] of Object.entries(v)) e.style.setProperty(a, b);
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k in e) e[k] = v;
    else if (v !== false) e.setAttribute(k, v);
  }
  koy(e, ...cocuk);
  return e;
}

export function koy(e, ...cocuk) {
  e.replaceChildren(...cocuk.flat(5).filter((c) => c != null && c !== false));
  return e;
}

export function simge(d) {
  const NS = 'http://www.w3.org/2000/svg', s = document.createElementNS(NS, 'svg'), p = document.createElementNS(NS, 'path');
  s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('class', 'simge'); s.setAttribute('aria-hidden', 'true'); p.setAttribute('d', d); s.append(p);
  return s;
}

const sayi = (n, k = 1) => n.toLocaleString('tr-TR', { maximumFractionDigits: k });
export const boy = (b) => b < 1024 ? `${b} B` : b < 1048576 ? `${sayi(b / 1024)} KB` : `${sayi(b / 1048576)} MB`;
export const sure = (ms) => ms < 1 ? `${sayi(ms, 2)} ms` : ms < 1000 ? `${sayi(ms, ms < 10 ? 1 : 0)} ms` : `${sayi(ms / 1000, 2)} sn`;
export const adet = (n) => n.toLocaleString('tr-TR');
export const saat = (ms) => new Date(ms).toLocaleTimeString('tr-TR');
export const tarihSaat = (ms) => new Date(ms).toLocaleString('tr-TR', { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit' });
export const tarih = (ms) => new Date(ms).toLocaleDateString('tr-TR', { day: 'numeric', month: 'long', year: 'numeric' });
export const adresKok = (a) => a.trim().split(/[?#]/)[0];
export const klasorYolu = (y) => y.trim().replace(/^"|"$/g, '').replace(/([^:])[\\/]+$/, '$1');

export const depo = {
  al: (k, yoksa = null) => { try { return JSON.parse(localStorage.getItem(k)) ?? yoksa; } catch { return yoksa; } },
  yaz: (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch {} },
};
