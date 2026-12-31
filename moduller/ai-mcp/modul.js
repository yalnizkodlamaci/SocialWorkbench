// Yapay Zekâ: canlı pencereye ne kadar girebileceği, bağlanma ayarı ve yaptığı son işler.
import { h, koy } from '/cekirdek/oge.js';
import { bildir, kopyala, pano, parcali, tus } from '/cekirdek/bilesen.js';

const ORNEK = 'Social Workbench\'te açık hesaplarımı canlı gez, akışa ve son gönderilerime ekran görüntüsüyle bak; öğrendiklerini Obsidian\'a kaydet ve sırada ne yapacağımızı söyle.';
const IZIN = [
  ['kapali', 'Yalnız Defter (Kapalı)', 'Sitelere bakamaz, son kayıtlı defteri okur.'],
  ['oku', 'Canlı Okuma + Canlı Gezinti', 'Profilleri yeniler; açık oturumlu sosyal medya sitelerinde canlı gezer, kaydırır, akışı okur ve ekran görüntüsü alır. Paylaşım/beğeni/takip yapmaz.'],
  ['taslak', 'Canlı Gezinti + Taslak Hazırlama', 'Ek olarak yazma ekranını açıp metni doldurur ve onayını ister. Paylaş düğmesine her zaman sen basarsın.'],
];
const IS = { yenile: 'profilleri yeniledi', 'oku:post': 'gönderini okudu', 'oku:comments': 'yorumlarını okudu', 'oku:analytics': 'analizini okudu', 'oku:inbox': 'mesaj kutunu okudu', taslak: 'taslak hazırladı', gez_git: 'canlı sayfaya gitti', gez_kaydir: 'sayfayı kaydırdı', gez_oku: 'canlı sayfayı okudu', gez_goruntu: 'ekran görüntüsü aldı', gez_tikla: 'gezinti öğesine tıkladı' };
const hataYaz = (e) => bildir(e.message, true);

export default {
  sira: 30,
  ad: 'Yapay Zekâ',
  stil: 'stil.css',
  simge: 'M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71',
  ekran(k) {
    const kart = (baslik, aciklama, tusu, ...icerik) => h('div', { className: 'am-kart' }, h('div', { className: 'am-bas' }, h('div', {}, h('h2', {}, baslik), aciklama && h('p', { className: 'soluk' }, aciklama)), tusu), icerik);

    /* ---------- İzin ---------- */
    const izinler = h('div', { className: 'am-izin', role: 'radiogroup', 'aria-label': 'Yapay zekânın izni' }, IZIN.map(([d, ad, ne]) => h('label', {}, h('input', { type: 'radio', name: 'canli-izin', value: d, onchange: () => izinYaz(d) }), h('span', {}, h('b', {}, ad), h('small', {}, ne)))));
    const izinSec = (d) => { for (const e of izinler.querySelectorAll('input')) e.checked = e.value === d; };
    async function izinYaz(d) {
      try { await k.cagir('canli_izin_yaz', d); await k.yenile(); bildir(`İzin: ${IZIN.find((x) => x[0] === d)[1]}`); } catch (e) { hataYaz(e); ciz(); }
    }

    /* ---------- Bağlama ayarı ---------- */
    let yol = null;
    const ayar = h('pre', { className: 'kanit' }), yer = h('p', { className: 'soluk sec' }), ayarTus = tus('Ayarı Kopyala', () => kopyala(ayar.textContent, 'Ayar'), { className: 'ana' }), dosyaTus = tus('Dosyayı Göster', () => k.cagir('dosya_goster', yol[secili.deger()]).catch(hataYaz));
    const secili = parcali('Hangi uygulama', [['antigravity', 'Antigravity'], ['code', 'Claude Code'], ['claude', 'Claude Masaüstü'], ['cursor', 'Cursor']], k.al('uygulama', 'antigravity'), (d) => { k.yaz('uygulama', d); ayarCiz(); });
    function ayarCiz() {
      if (!yol) return;
      const d = secili.deger(), komut = d === 'code';
      ayar.textContent = komut ? `claude mcp add --transport stdio --scope user social-workbench -- "${yol.exe}" mcp` : JSON.stringify({ mcpServers: { 'social-workbench': { command: yol.exe, args: ['mcp'] } } }, null, 2);
      koy(yer, komut ? 'Bu komutu bir kez terminalde çalıştır, sonra Claude Code\'u yeniden başlat.' : ['Şu dosyaya yapıştır, sonra uygulamayı yeniden başlat: ', h('b', { className: 'mono' }, yol[d]), '. İçinde başka sunucu varsa yalnız "social-workbench" bölümünü onların yanına ekle.']);
      ayarTus.textContent = komut ? 'Komutu Kopyala' : 'Ayarı Kopyala'; dosyaTus.hidden = komut;
    }
    k.cagir('mcp_yollari').then((y) => { yol = y; ayarCiz(); }).catch(hataYaz);

    /* ---------- Son canlı işler ---------- */
    const isler = h('div', {}), durum = h('p', { className: 'soluk' });
    function islerCiz(l) {
      koy(isler, l.length ? h('ul', { className: 'am-is' }, l.slice(0, 12).map((x) => h('li', { className: x.oldu ? '' : 'olmadi' },
        h('span', { className: 'soluk mono' }, new Date(x.zaman).toLocaleTimeString('tr-TR', { hour: '2-digit', minute: '2-digit' })),
        h('span', { className: 'uzar' }, [k.hesap(x.platform)?.ad, x.oldu ? IS[x.is] ?? x.is : `${IS[x.is] ?? x.is} denemesi olmadı: ${x.mesaj}`].filter(Boolean).join(': ')))))
        : h('p', { className: 'soluk' }, 'Uygulama açıldığından beri yapay zekâ canlı bir şey istemedi.'));
    }
    async function ciz() {
      try {
        const d = await k.cagir('canli_ekran');
        izinSec(d.izin); islerCiz(d.isler);
        durum.textContent = d.acik ? 'Köprü açık: bu uygulama açık olduğu sürece bağladığın yapay zekâ buradan sorabilir.' : 'Köprü açılamadı. Yapay zekâ yalnız defteri okuyabilir; uygulamayı kapatıp yeniden aç.';
        durum.className = d.acik ? 'soluk' : 'r-orta';
      } catch (e) { hataYaz(e); }
    }
    window.__TAURI__.event.listen('canli_is', () => ciz());
    k.dinle(() => ciz()); ciz();

    return {
      govde: h('div', {}, pano('Yapay zekâ', {}, h('div', { className: 'kaydir am-ic' },
        kart('Canlı pencerene ne kadar girebilsin?', 'Yapay zekâ yalnız bu uygulama açıkken ve senin oturumlarınla gezer/okur. Şifreni, çerezlerini ve özel mesajlarını göremez; paylaşım, beğeni, takip veya silme yapamaz.', null, izinler, durum),
        kart('1. Bir kez bağla', 'Kullandığın uygulamayı seç, ayarını kopyala.', null, h('div', { className: 'am-sec' }, secili, h('div', { className: 'bosluk' }), dosyaTus, ayarTus), ayar, yer),
        kart('2. Sonra bunu söyle', 'Açık sitelerde canlı gezer, ekran görüntüsü ve akış okur; kurallarını ve hafızanı doğrudan Obsidian kasanda tutar.', tus('Cümleyi Kopyala', () => kopyala(ORNEK, 'Cümle')), h('p', { className: 'kanit' }, ORNEK)),
        kart('Son canlı işler', 'Yapay zekânın bu oturumda canlı yaptığı her şey burada yazar. Okurken alttaki çubuktan durdurabilirsin.', null, isler),
        kart('Yapay zekâ neye erişir?', 'Canlı okuma açıksa açık oturumlu 8 sosyal medya sitesinde serbestçe gezebilir, kaydırabilir, sayfa metnini/akışını okuyabilir ve gerçek ekran görüntüsü alabilir. Şifreler, çerezler, özel mesajlar (/direct, /messages, /messaging) ve hesap güvenliği sayfaları kapalıdır; paylaşma, beğenme, takip etme veya silme yapamaz.'),
      ))),
    };
  },
};
