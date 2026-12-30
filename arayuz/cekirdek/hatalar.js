// Yerel hata günlüğü köprüsü.
const { invoke } = window.__TAURI__.core, SABIT = document.querySelector('script[data-dugme]')?.dataset.dugme;
const yolla = (komut, veri) => invoke(komut, veri).catch(() => false);

function hata(e, yer = '') {
  if (e == null || /ResizeObserver loop/.test(e.message ?? e)) return;
  const beklenen = !(e instanceof Error || e.stack) || e.kod !== undefined || e.name === 'AbortError';
  const yigin = String(e.stack ?? yer).split('\n').map((x) => x.trim()).filter((x) => x && !x.startsWith(`${e.name}:`)).slice(0, 20);
  yolla('hata_yaz', { ileti: e.message ? `${e.name ?? 'Error'}: ${e.message}` : String(e), yigin, beklenen });
}
export const yut = (e) => { if (e?.kod === undefined && /^(TypeError|ReferenceError|RangeError|QuotaExceededError)$/.test(e?.name)) hata(e); };
addEventListener('error', (o) => { if (o.error || o.message) hata(o.error ?? Object.assign(new Error(o.message), { stack: `${o.filename}:${o.lineno}:${o.colno}` })); });
addEventListener('unhandledrejection', (o) => hata(o.reason));
addEventListener('click', (o) => {
  const b = o.target.closest?.('button, a, [role="button"], [role="tab"], summary'); if (!b) return;
  const ad = b.id ? `#${b.id}` : SABIT && b.matches(SABIT) ? b.textContent.trim().slice(0, 40) : b.classList[0] ? `.${b.classList[0]}` : b.tagName.toLowerCase();
  yolla('hata_adim', { metin: `Tık: ${ad}` });
}, { capture: true, passive: true });
