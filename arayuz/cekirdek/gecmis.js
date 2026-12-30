// Denetim kaydının belleği: her hedefin son sonucu, önceki sonuca göre yeni ve düzelen bulgular, yoksayılanlar.
export const izi = (modul, b) => [modul, b.kural, b.yer, (b.kanit ?? '').split('\n')[0]].join('|');

export function gecmis(yoksayilan = {}) {
  let liste = [], sonlar = new Map();
  function ekle(k) {
    liste.push(k); if (!k.bulgular) return;
    const ad = `${k.modul}|${k.hedef}`, once = sonlar.get(ad)?.ilkler, ilkler = new Map();
    for (const b of k.bulgular) { const i = izi(k.modul, b); ilkler.set(i, once?.get(i) ?? k.zaman); }
    if (once) Object.assign(k, { yeni: [...ilkler.keys()].filter((i) => !once.has(i)).length, duzelen: [...once.keys()].filter((i) => !ilkler.has(i)).length });
    sonlar.set(ad, { k, ilkler });
  }
  const bulgular = (gizli) => [...sonlar.values()].flatMap(({ k, ilkler }) => k.bulgular.map((b) => { const iz = izi(k.modul, b); return { ...b, iz, modul: k.modul, hedef: k.hedef, zaman: k.zaman, ilk: ilkler.get(iz) }; })).filter((b) => (b.iz in yoksayilan) === gizli);
  return {
    ekle, hepsi: () => liste, sil: () => { liste = []; sonlar = new Map(); },
    acik: () => bulgular(false), yoksayilan: () => bulgular(true).map((b) => ({ ...b, yoksay: yoksayilan[b.iz] })),
    yoksay: (iz, neden) => { if (neden) yoksayilan[iz] = { neden, zaman: Date.now() }; else delete yoksayilan[iz]; return yoksayilan; },
  };
}
