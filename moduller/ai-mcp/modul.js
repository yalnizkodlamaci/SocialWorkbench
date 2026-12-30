import { h, koy } from '/cekirdek/oge.js';
import { kopyala, pano, tus } from '/cekirdek/bilesen.js';

const ORNEK = 'Social Workbench defterime bak. Yeni gönderilerimi değerlendir, içinde ne olduğunu yaz, denemelerin sonucunu işle, sırada ne deneyeceğimi söyle.';

export default {
  sira: 30,
  ad: 'Yapay Zekâ',
  stil: 'stil.css',
  simge: 'M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71',
  ekran(k) {
    const ayar = h('pre', { className: 'kanit' });
    let metin = '';
    k.cagir('exe_yolu').then((exe) => { metin = JSON.stringify({ mcpServers: { 'social-workbench': { command: exe, args: ['mcp'] } } }, null, 2); ayar.textContent = metin; });
    const kart = (baslik, aciklama, tusu, icerik) => h('div', { className: 'am-kart' }, h('div', { className: 'am-bas' }, h('div', {}, h('h2', {}, baslik), h('p', { className: 'soluk' }, aciklama)), tusu), icerik);
    return {
      govde: h('div', {}, pano('Yapay zekâyı bağla', {}, h('div', { className: 'kaydir am-ic' },
        kart('1. Bir kez bağla', 'Bunu Claude, Antigravity veya Cursor\'ın MCP ayarına ekle ve o uygulamayı yeniden başlat.', tus('Ayarı Kopyala', () => kopyala(metin, 'Ayar'), { className: 'ana' }), ayar),
        kart('2. Sonra bunu söyle', 'Defteri okur, notlarını ve sırada ne deneyeceğini deftere yazar. Bir dahaki sefere oradan devam eder.', tus('Cümleyi Kopyala', () => kopyala(ORNEK, 'Cümle')), h('p', { className: 'kanit' }, ORNEK)),
        kart('Yapay zekâ neye erişir?', 'Yalnızca deftere: herkese açık gönderilerin, sayıları, notların ve gönderiye bağladığın dosyalar. Gizli videolarını, şifrelerini ve oturumunu göremez, senin yerine paylaşamaz.'),
      ))),
    };
  },
};
