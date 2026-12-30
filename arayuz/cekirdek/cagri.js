// Rust tarafına giden tek yol.
const { invoke } = window.__TAURI__.core;

export class Hata extends Error { constructor(e) { super(e?.mesaj ?? String(e)); this.kod = e?.kod ?? 'hata'; } }

export async function cagir(is, veri = null) {
  try { return await invoke('cagir', { is, veri }); } catch (e) { throw new Hata(e); }
}
