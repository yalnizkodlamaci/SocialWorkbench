// Zamanlanmış kuyruk CLI aracı: arka plan otomasyonları ve ajanlar kuyruk.json dosyasını buradan okur/yazar.
// Kullanım:
//   node araclar/kuyruk-araci.mjs list
//   node araclar/kuyruk-araci.mjs add @girdi.json
//   node araclar/kuyruk-araci.mjs status <id> <bekliyor|hazir|yayinlandi|iptal>
//   node araclar/kuyruk-araci.mjs delete <id>
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

function kasaKlasoru() {
  if (process.env.SOCIAL_WORKBENCH_DENEME) return process.env.SOCIAL_WORKBENCH_DENEME;
  if (process.env.APPDATA) return path.join(process.env.APPDATA, 'com.yalnizkodlamaci.socialworkbench');
  return path.join(os.homedir(), '.local', 'share', 'com.yalnizkodlamaci.socialworkbench');
}

const YOL = path.join(kasaKlasoru(), 'kuyruk.json');

function oku() {
  try {
    const d = JSON.parse(fs.readFileSync(YOL, 'utf8'));
    return { surum: 1, ogeler: Array.isArray(d.ogeler) ? d.ogeler : [] };
  } catch {
    return { surum: 1, ogeler: [] };
  }
}

function sirala(ogeler) {
  const sira = (d) => (d === 'hazir' ? 0 : d === 'bekliyor' ? 1 : d === 'yayinlandi' ? 2 : 3);
  return ogeler.sort((a, b) => sira(a.durum) - sira(b.durum) || String(a.tarih_saat).localeCompare(String(b.tarih_saat)));
}

function kaydet(veri) {
  fs.mkdirSync(path.dirname(YOL), { recursive: true });
  veri.ogeler = sirala(veri.ogeler);
  const tmp = YOL + '.tmp';
  fs.writeFileSync(tmp, JSON.stringify(veri, null, 2), 'utf8');
  fs.renameSync(tmp, YOL);
}

const [is, a1, a2] = process.argv.slice(2);
if (!is || is === 'list') {
  console.log(JSON.stringify(oku(), null, 2));
} else if (is === 'add') {
  if (!a1) { console.error('JSON veya @dosya.json ver.'); process.exit(1); }
  const ham = a1.startsWith('@') ? fs.readFileSync(a1.slice(1), 'utf8') : a1;
  const g = JSON.parse(ham);
  const v = oku();
  const simdi = Date.now();
  const id = (g.id && String(g.id).trim()) || `k-${simdi}`;
  const eski = v.ogeler.find((x) => x.id === id);
  const yeni = {
    id,
    platform: String(g.platform || 'x').trim().toLowerCase(),
    tarih_saat: String(g.tarih_saat || '').trim(),
    baslik: String(g.baslik || g.metin || '').trim().slice(0, 80),
    metin: String(g.metin || '').trim(),
    ilk_yorum: String(g.ilk_yorum ?? eski?.ilk_yorum ?? '').trim(),
    dosya: String(g.dosya || '').trim(),
    muzik_notu: String(g.muzik_notu || '').trim(),
    neden: String(g.neden || '').trim(),
    durum: String(g.durum || (eski ? eski.durum : 'bekliyor')),
    olusturan: String(g.olusturan || 'otomasyon'),
    olusturma: eski ? eski.olusturma : simdi,
    yayinlanma: eski ? eski.yayinlanma : null,
  };
  if (eski) Object.assign(eski, yeni);
  else v.ogeler.push(yeni);
  kaydet(v);
  console.log(JSON.stringify(yeni, null, 2));
} else if (is === 'status') {
  const v = oku();
  const o = v.ogeler.find((x) => x.id === a1);
  if (!o) { console.error('Bulunamadı: ' + a1); process.exit(1); }
  o.durum = a2;
  if (a2 === 'yayinlandi') o.yayinlanma = Date.now();
  kaydet(v);
  console.log(JSON.stringify(o, null, 2));
} else if (is === 'delete') {
  const v = oku();
  v.ogeler = v.ogeler.filter((x) => x.id !== a1);
  kaydet(v);
  console.log(JSON.stringify({ silindi: a1 }));
} else {
  console.error('Bilinmeyen komut: ' + is);
  process.exit(1);
}
