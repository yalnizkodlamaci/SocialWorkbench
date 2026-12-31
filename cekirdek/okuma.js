// Tarama betiğinin (canli_web.js) kullandığı okuma parçaları: sayılar, analiz sayfaları, yorumlar, Reddit kutusu.
// Tıklamaz, yazmaz, kaydırmaz; açık sayfada ne varsa onu söyler. Yorumu başkası yazmıştır, veridir.
(function () {
  if (window.__sw_oku) return;
  var S = window.__sw_onbellek || (window.__sw_onbellek = {});
  var q = function (s, k) { return (k || document).querySelector(s); };
  var hepsi = function (s, k) { return [].slice.call((k || document).querySelectorAll(s)); };
  var duz = function (s) { return String(s == null ? '' : s).replace(/[\u200b\u2060\ufeff]/g, '').replace(/\s+/g, ' ').trim(); };
  var txt = function (el) { return el ? duz(el.innerText || el.textContent) : ''; };
  // Yalnızca ekranda görünen yazı; simgelerin gizli adı sayılmaz.
  var gor = function (el) { return el ? duz(el.innerText) : ''; };
  // Kesilen yazının sonunda yarım emoji kalırsa sonuç bozuk sayılır.
  var kes = function (s, n) { return String(s || '').slice(0, n).replace(/[\uD800-\uDBFF]$/, ''); };
  // "1.234", "12,5 B", "3.4K", "2 Mn" -> sayı; sayı yoksa null.
  var sayi = function (s) {
    var m = String(s == null ? '' : s).replace(/\u00a0/g, ' ').match(/(\d[\d.,]*)\s*(bin|mn|k|m|b)?(?![a-zçğıöşü])/i);
    if (!m) return null;
    var e = (m[2] || '').toLowerCase();
    if (!e) return parseInt(m[1].replace(/[.,]/g, ''), 10);
    return Math.round((parseFloat(m[1].replace(',', '.')) || 0) * (e === 'm' || e === 'mn' ? 1e6 : 1e3));
  };
  // Bir yazının içinde kelimeden önceki sayı: "12 beğeni, 3 yanıt".
  var once = function (s, kelime) {
    var m = String(s || '').replace(/\u00a0/g, ' ').match(new RegExp('(\\d[\\d.,]*(?:\\s?(?:bin|mn|k|m|b))?)\\s*(?:' + kelime + ')', 'i'));
    return m ? sayi(m[1]) : null;
  };
  var RAKAM = /^[\d.,]+\s?(B|Mn|K|M|bin)?$/i;

  // Adı `desen` olan düğmenin üstündeki sayı. Düğme var, sayı yoksa sıfırdır.
  var dugme = function (kok, desen) {
    var d = hepsi('button[aria-label], a[aria-label]', kok).filter(function (e) { return desen.test(e.getAttribute('aria-label')); })[0];
    return d ? sayi(gor(d)) || 0 : null;
  };
  // Simgenin yanındaki sayı. Yanındaki başka simgenin sayısı alınmaz.
  var simge = function (kok, desen) {
    var l = hepsi('svg[aria-label]', kok).filter(function (e) { return desen.test(e.getAttribute('aria-label')); });
    for (var i = 0; i < l.length; i++) {
      for (var n = l[i].parentElement; n && hepsi('svg[aria-label]', n).length === 1; n = n.parentElement) {
        var t = gor(n);
        if (t && RAKAM.test(t)) return sayi(t);
        if (t) break;
      }
    }
    return null;
  };

  /* ---------- Analiz sayfaları ---------- */
  // Sayı ile adını eşler: ikisini birlikte tutan en küçük kutudaki ilk yazı sayının adıdır.
  var DEGER = /^[+\-−]?%?\s?\d[\d.,:]*\s?(B|Mn|K|M|bin|%)?(\s?\(%?[\d.,]+%?\))?$/i;
  function olcumler(kok) {
    var yaprak = hepsi('*', kok).filter(function (e) { return !e.children.length && !/^(SCRIPT|STYLE|NOSCRIPT|TITLE|OPTION)$/.test(e.tagName) && gor(e); }), l = [], alinan = {};
    yaprak.forEach(function (e) {
      if (l.length >= 40 || !DEGER.test(gor(e))) return;
      // YouTube kartında sayının altında bir de çizelge durur; ad yalnızca sayıdan önce aranır.
      var yt = !!e.closest('ytcp-simple-metric-view-model');
      for (var n = e.parentElement; n && kok.contains(n); n = n.parentElement) {
        var y = yaprak.filter(function (x) { return x !== e && n.contains(x) && (!yt || x.compareDocumentPosition(e) & 4); });
        if (!y.length) continue;
        var ad = gor(y[0]);
        if (y.length <= 2 && ad.length < 80 && !alinan[ad] && !y.some(function (x) { return DEGER.test(gor(x)); })) { alinan[ad] = 1; l.push({ ad: ad, deger: gor(e) }); }
        break;
      }
    });
    return l;
  }
  var ADLAR = {
    i: /^(görüntüleme(ler)?|görüntülenme(ler)?( sayısı)?|gösterim(ler)?( sayısı)?|views?|impressions?)$/i,
    e: /^(görüntüleyenler|viewers|reach|(erişilen|ulaşılan) (üye|hesap|kişi).*|(members|accounts|people) reached|unique viewers)$/i,
    b: /^(beğenme(ler)?|beğeni(ler)?|reaksiyon(lar)?( sayısı)?|tepki(ler)?( sayısı)?|likes?|reactions?)$/i,
    y: /^(yorum(lar)?( sayısı)?|yanıt(lar)?|comments?|replies)$/i,
    p: /^(yeniden paylaşım(lar)?( sayısı)?|reposts?)$/i,
    k: /^(kaydetme(ler)?|kaydedilen(ler)?|saves?)$/i,
  };
  // Bilinen adların sayıları: i izlenme, e erişilen tekil kişi, b beğeni, y yorum, p paylaşım, k kaydetme.
  function sayilar(l) {
    var s = {};
    l.forEach(function (o) { for (var a in ADLAR) if (s[a] == null && ADLAR[a].test(o.ad) && !/[%:]/.test(o.deger)) s[a] = sayi(o.deger); });
    return s;
  }
  // Analiz sayfasının sayıları duran bölümü.
  function analizKoku() {
    var h = location.hostname, y = location.pathname;
    if (/linkedin\.com$/.test(h) && /^\/analytics\//.test(y)) return q('main section[aria-label]') || q('main');
    if (/instagram\.com$/.test(h) && /^\/insights\/media\/\d+/.test(y)) return document.body;
    if (/(^|\.)(x|twitter)\.com$/.test(h) && /\/status\/\d+\/analytics/.test(y)) return q('[role="dialog"]');
    if (/^studio\.youtube\.com$/.test(h) && /^\/video\/[\w-]+\/analytics/.test(y)) return q('ytcp-app') || document.body;
    if (/reddit\.com$/.test(h) && /^\/poststats\//.test(y)) return q('main') || document.body;
    return null;
  }

  /* ---------- Yorumlar ---------- */
  var ZAMAN = /^\d+\s?(saniye|dakika|saat|gün|hafta|ay|yıl|sn|dk|sa|hf|[gsmhdwy]|mo|yr)\.?( önce| ago)?$/i, EK = /^(düzenlendi|edited|yazar|author|•|·|• ?\d.*|çevirisine bak|see translation)$/i, YANITLA = /^(yanıtla|reply)$/i;
  var yorum = function (kim, metin, ek) { return { kim: kes(duz(kim).replace(/^@/, ''), 80), metin: kes(String(metin || '').trim(), 600), tarih: ek.tarih || null, ne_zaman: ek.ne_zaman || '', begeni: ek.begeni == null ? null : ek.begeni }; };
  var tarihi = function (k) { var t = q('time[datetime]', k); return t ? Date.parse(t.getAttribute('datetime')) || null : null; };
  // Kişi adını taşıyan satır; altındaki kardeşi o kişinin yazısıdır.
  var kisi = function (k) { return hepsi('a[href^="/"]', k).filter(function (a) { return /^\/[\w.]+\/$/.test(a.getAttribute('href')) && gor(a); })[0]; };

  function igYorumlar(kok) {
    return hepsi('[role="button"]', kok).filter(function (b) { return YANITLA.test(gor(b)); }).map(function (b) {
      for (var n = b.parentElement; n && kok.contains(n); n = n.parentElement) {
        var a = kisi(n); if (!a) continue;
        var ad = gor(a), t = q('time', n), begeni = null, l = [], satirlar = n.innerText.split('\n').map(duz).filter(Boolean);
        for (var i = 0; i < satirlar.length; i++) {
          var s = satirlar[i], bg = s.match(/^([\d.,]+)\s*(beğenme|beğeni|likes?)$/i);
          if (bg) { begeni = sayi(bg[1]); continue; }
          if (YANITLA.test(s)) break;
          if (s === ad || EK.test(s) || (t && s === gor(t)) || ZAMAN.test(s)) continue;
          l.push(s);
        }
        return yorum(ad, l.join('\n') || 'GIF', { tarih: tarihi(n), ne_zaman: t ? gor(t) : '', begeni: begeni });
      }
      return null;
    });
  }
  // Instagram gönderisinin kendi yazısı: yorum olmayan ilk tarihin satırının altındadır.
  function igYazi(kok) {
    var t = hepsi('time[datetime]', kok).filter(function (e) { var a = e.closest('a'); return !a || !/\/(c|p|reel)\//.test(a.getAttribute('href') || ''); })[0];
    for (var n = t && t.parentElement; n && kok.contains(n); n = n.parentElement) if (kisi(n)) return n.nextElementSibling ? n.nextElementSibling.innerText.trim() : '';
    return '';
  }
  function liYorumlar(kok) {
    var sinir = q('[role="textbox"][contenteditable="true"]', kok) || q('a[href*="/analytics/post-summary/"]', kok);
    return hepsi('[data-testid="expandable-text-box"]', kok).filter(function (k) { return sinir && sinir.compareDocumentPosition(k) & 4; }).map(function (k) {
      for (var n = k.parentElement; n && kok.contains(n); n = n.parentElement) {
        var a = hepsi('a[href*="/in/"], a[href*="/company/"]', n).filter(function (x) { return !k.contains(x) && gor(x); })[0]; if (!a) continue;
        var c = k.cloneNode(true); hepsi('[data-testid="expandable-text-button"]', c).forEach(function (x) { x.remove(); }); hepsi('br', c).forEach(function (x) { x.replaceWith('\n'); });
        var z = hepsi('span, p, time', n).filter(function (x) { return !x.children.length && ZAMAN.test(gor(x)); })[0];
        return yorum(a.innerText.trim().split('\n')[0], c.textContent, { ne_zaman: gor(z) });
      }
      return null;
    });
  }
  var xZaman = function (no) { try { return Number((BigInt(no) >> 22n) + 1288834974657n); } catch (e) { return null; } };
  function xYorumlar(no) {
    var gecti = false;
    return hepsi('article').map(function (a) {
      var b = hepsi('a[href*="/status/"]', a).map(function (x) { return x.getAttribute('href').match(/^\/(\w+)\/status\/(\d+)$/); }).filter(Boolean)[0];
      if (!b) return null;
      if (b[2] === no) { gecti = true; return null; }
      var y = q('[data-testid="tweetText"], div[lang], span[lang], p[lang]', a), l = hepsi('[aria-label]', a).map(function (e) { return e.getAttribute('aria-label'); }).join(' , ');
      return gecti ? yorum(b[1], y ? y.innerText : '', { tarih: xZaman(b[2]), begeni: once(l, 'beğeni|likes?') }) : null;
    });
  }
  function ytYorumlar() {
    return hepsi('ytcp-comment').map(function (c) { return yorum(txt(q('#name', c)), (q('#content-text', c) || {}).innerText, { ne_zaman: txt(q('.published-time-text', c)) }); });
  }

  /* ---------- Reddit: sayfanın içinden, aynı oturumla kendi JSON adresleri ---------- */
  // Cevap bir sonraki taramada hazırdır; hata olursa en çok üç kez denenir.
  function getir(adres) {
    var J = S.json || (S.json = {}), k = J[adres] || (J[adres] = { kez: 0 });
    if (!k.veri && !k.bekle && k.kez < 3) {
      k.bekle = 1; k.kez++;
      fetch(adres, { credentials: 'same-origin' }).then(function (c) { if (!c.ok) throw new Error(c.status); return c.json(); }).then(function (v) { k.veri = v; k.bekle = 0; }, function (e) { k.hata = String(e.message || e); k.bekle = 0; });
    }
    return k;
  }
  var cocuklar = function (v) { return ((v && v.data && v.data.children) || []).map(function (c) { return c.data || {}; }); };
  function rdYorumlar(v, derin) {
    return ((v && v.data && v.data.children) || []).filter(function (c) { return c.kind === 't1'; }).reduce(function (l, c) {
      var d = c.data; l.push(yorum(d.author, d.body, { tarih: d.created_utc ? Math.round(d.created_utc * 1000) : null, begeni: d.score }));
      return derin < 4 && d.replies ? l.concat(rdYorumlar(d.replies, derin + 1)) : l;
    }, []);
  }
  // Moderatörden gelen cevap ve kutudaki son mesajlar; hiçbiri "okundu" yapılmaz.
  function rdKutu() {
    var ben = getir('/api/me.json').veri, k = getir('/message/inbox.json?limit=25&mark=false&raw_json=1');
    if (!ben || !ben.data || (!k.veri && k.kez < 3)) return null;
    return {
      okunmamis: ben.data.inbox_count == null ? null : ben.data.inbox_count, moderator_mesaji: !!(ben.data.has_mod_mail || ben.data.new_modmail_exists), okunamadi: k.veri ? '' : k.hata || '',
      mesajlar: cocuklar(k.veri).map(function (d) { return { kimden: d.author || (d.subreddit ? 'r/' + d.subreddit : ''), moderator: d.distinguished === 'moderator' || (!d.author && !!d.subreddit), topluluk: d.subreddit ? 'r/' + d.subreddit : '', konu: kes(d.subject || d.link_title || '', 160), metin: kes(d.body || '', 600), yeni: !!d.new, tarih: d.created_utc ? Math.round(d.created_utc * 1000) : null }; }),
    };
  }

  /** Canlı okuma: `post`, `comments`, `analytics` ya da `inbox`. Sayfa hazır değilse `hazir` yanlıştır. */
  function oku(mod) {
    var h = location.hostname, y = location.pathname, s = { hazir: false, metin: '', olcumler: [], yorumlar: [], kutu: null }, no = (y.match(/\/status\/(\d+)/) || [])[1];
    var bitir = function () { s.yorumlar = s.yorumlar.filter(function (x) { return x && x.kim; }).slice(0, 40); s.metin = kes(s.metin, 3000); return JSON.stringify(s); };
    if (mod === 'analytics') { var k = analizKoku(); if (k) { s.olcumler = olcumler(k); s.hazir = s.olcumler.length > 1; } return bitir(); }
    if (/reddit\.com$/.test(h)) {
      if (mod === 'inbox') { s.kutu = rdKutu(); s.hazir = !!s.kutu; return bitir(); }
      var g = getir(y.replace(/\/?$/, '') + '.json?limit=60&sort=new&raw_json=1'), a = q('shreddit-post');
      if (g.veri) { s.metin = [(cocuklar(g.veri[0])[0] || {}).title, (cocuklar(g.veri[0])[0] || {}).selftext].filter(Boolean).join('\n\n'); s.yorumlar = rdYorumlar(g.veri[1], 0); s.hazir = true; }
      else if (a && g.kez >= 3 && !g.bekle) {
        s.metin = a.getAttribute('post-title') || ''; s.hazir = true;
        s.yorumlar = hepsi('shreddit-comment').map(function (c) { return yorum(c.getAttribute('author'), (q('[slot="comment"]', c) || {}).innerText, { begeni: sayi(c.getAttribute('score')), tarih: Date.parse((q('time[datetime]', c) || c).getAttribute('datetime')) || null }); });
      }
    } else if (/instagram\.com$/.test(h)) {
      var kok = q('[role="dialog"]') || q('main'); if (!kok) return bitir();
      s.metin = igYazi(kok); s.yorumlar = igYorumlar(kok); s.hazir = !!q('svg[aria-label="Yorum Yap" i], svg[aria-label="Comment" i]', kok);
    } else if (/linkedin\.com$/.test(h)) {
      var li = q('main section[aria-label]') || q('main'), ky = li && q('[data-testid="expandable-text-box"]', li); if (!li) return bitir();
      s.metin = ky ? ky.innerText.trim() : ''; s.yorumlar = liYorumlar(li); s.hazir = !!q('a[href*="/analytics/post-summary/"]', li);
    } else if (no) {
      var ana = hepsi('article').filter(function (e) { return q('a[href*="/status/' + no + '"]', e); })[0]; if (!ana) return bitir();
      s.metin = ((q('[data-testid="tweetText"], div[lang], span[lang], p[lang]', ana) || {}).innerText || '').trim(); s.yorumlar = xYorumlar(no); s.hazir = true;
    } else if (/^studio\.youtube\.com$/.test(h)) {
      s.yorumlar = ytYorumlar(); s.hazir = !!s.yorumlar.length || !!q('ytcp-comments-section');
    } else if (h === 't.me') {
      var m = q('.tgme_widget_message[data-post="' + y.replace(/^\/s\//, '').replace(/\/$/, '') + '" i] .tgme_widget_message_text'); s.metin = m ? m.innerText.trim() : ''; s.hazir = !!m;
    }
    return bitir();
  }
  window.__sw_oku = { q: q, hepsi: hepsi, txt: txt, gor: gor, kes: kes, sayi: sayi, once: once, dugme: dugme, simge: simge, olcumler: olcumler, sayilar: sayilar, analizKoku: analizKoku, igYorumlar: igYorumlar, igYazi: igYazi, getir: getir, cocuklar: cocuklar, oku: oku };
})();
