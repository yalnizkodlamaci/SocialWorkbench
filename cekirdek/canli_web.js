// Açık sayfada GERÇEKTEN giriş yapılmış mı, kimin hesabı ve kendi gönderilerinin sayıları ne, onu söyler.
// Sonuç Rust tarafına dönen bir JSON yazısıdır. Çerez değeri, şifre, mesaj okunmaz; yalnızca
// "oturum işareti var mı" sorulur. Başkalarının profilleri ve gönderileri hesaba yazılmaz.
// Uygulama verirse: __sw_ben hesabın bilinen adı, __sw_okuyucu sayfayı okuyucu pencerenin açtığı.
(function () {
  try {
    var host = (location.hostname || '').toLowerCase(), yol = location.pathname || '/';
    var site = function (d) { return host === d || host.endsWith('.' + d); };
    var p = site('youtube.com') ? 'youtube' : site('x.com') || site('twitter.com') ? 'x' : site('instagram.com') ? 'instagram'
      : site('reddit.com') ? 'reddit' : site('linkedin.com') ? 'linkedin' : site('tiktok.com') ? 'tiktok'
      : site('facebook.com') ? 'facebook' : site('telegram.org') || host === 't.me' ? 'telegram' : '';
    if (!p || document.readyState === 'loading') return '';

    var Y = window.__sw_oku, q = Y.q, txt = Y.txt, sayi = Y.sayi, once = Y.once, kes = Y.kes;
    var isaret = function (ad) { return new RegExp('(?:^|;\\s*)' + ad + '=[^;]').test(document.cookie); };
    var betik = function (ara) { for (var i = 0; i < document.scripts.length; i++) { var t = document.scripts[i].textContent; if (t && t.indexOf(ara) >= 0) return t; } return ''; };
    var TAKIP = 'takipçi|followers?|abone|subscribers?';
    var ilk = ''; try { ilk = decodeURIComponent(yol.split('/')[1] || ''); } catch (e) { /* bozuk adres */ }
    var ayni = function (a, b) { return !!a && a.toLowerCase() === String(b).toLowerCase(); };
    var S = window.__sw_onbellek || (window.__sw_onbellek = {}), bilinen = window.__sw_ben || '';

    // Instagram küçük resmin üstünde önce beğeniyi, sonra yorumu yazar. Beğenisi gizlenen gönderide yalnızca yorum vardır.
    var ustYazi = function (a) {
      var l = Y.hepsi('ul li', a).map(function (x) { return sayi(txt(x)); }).filter(function (n) { return n != null; });
      return l.length > 1 ? { b: l[0], y: l[1], n: 2 } : l.length ? { b: null, y: l[0], n: 1 } : null;
    };
    // Profil sayfasında bu yazı yalnızca fare gönderinin üstündeyken vardır; kullanıcı gezerken görülen not alınır.
    if (p === 'instagram' && !S.uste) {
      S.uste = {};
      document.addEventListener('mouseover', function (o) {
        var a = o.target.closest && o.target.closest('main a[href*="/p/"], main a[href*="/reel/"]');
        if (!a || /\/reels\/?$/.test(location.pathname)) return;
        setTimeout(function () {
          var l = ustYazi(a); if (l) S.uste[a.pathname] = l;
        }, 250);
      }, true);
    }
    var mz = '', sarkilar = [], yalnizBilinen = false, ok = false, cikis = false, u = '', url = '', bio = '', takipci = null, g = [], gizli = [], kanal = null, karma = null;
    var ekle = function (baslik, adres, s) {
      baslik = kes((baslik || '').replace(/\s+/g, ' ').trim(), 220);
      if (g.length >= 40 || (!baslik && !adres)) return;
      g.push({ baslik: baslik, url: (adres || '').split('?')[0], izlenme: s.i == null ? null : s.i, begeni: s.b == null ? null : s.b, yorum: s.y == null ? null : s.y, paylasim: s.p == null ? null : s.p,
        erisim: s.e == null ? null : s.e, kaydetme: s.k == null ? null : s.k, engel: s.en == null ? null : s.en, yorumlar: (s.yr || []).filter(Boolean).slice(0, 20), tarih: s.t || null, ses: s.ses || undefined, muzik: (s.m || '').slice(0, 120) });
    };

    // Gezinme çubuğundaki kendi profil bağlantısı: sabit sayfaların yanında duran tek kişi adı.
    var menudeki = function (kokler, desen, yasak, sart) {
      for (var k = 0; k < kokler.length; k++) {
        for (var n = q(kokler[k]), i = 0; n && i < 14; n = n.parentElement, i++) {
          if (n.querySelector('main, article')) break;
          var l = n.querySelectorAll('a[href^="/"]');
          for (var j = 0; j < l.length; j++) {
            var m = (l[j].getAttribute('href') || '').match(desen);
            if (m && !yasak.test(m[1]) && (!sart || sart(l[j]))) return m[1];
          }
        }
      }
      return '';
    };
    var etiketler = function (el) { return [].map.call(el.querySelectorAll('[aria-label]'), function (e) { return e.getAttribute('aria-label'); }).concat(el.getAttribute('aria-label') || '').join(' , '); };

    if (p === 'x') {
      var XY = /^(home|explore|notifications|messages|i|settings|search|compose|jobs|lists|bookmarks|communities|premium|premium_sign_up|verified|tos|privacy|login|signup|logout|chat|grok)$/i;
      var xp = q('a[data-testid="AppTabBar_Profile_Link"], nav a[aria-label="Profil"], nav a[aria-label="Profile"], header a[aria-label="Profil"], header a[aria-label="Profile"]');
      if (xp) u = (xp.getAttribute('href') || '').split('/')[1] || '';
      if (!u || XY.test(u)) u = menudeki(['a[href="/notifications"]', 'a[href="/messages"]', 'a[href="/explore"]'], /^\/(\w{1,15})$/, XY);
      ok = isaret('twid') || !!xp;
      if (!ok) u = '';
      if (ok) {
        if (!u) { try { var st = window.__INITIAL_STATE__; u = st.entities.users.entities[st.session.user_id].screen_name || ''; } catch (e) { /* yok */ } }
        // Başkasına yazılan cevap gönderi değildir: "Yanıtlar" sekmesi okunmaz, tek gönderi sayfası yalnızca defterde olanı günceller.
        yalnizBilinen = /\/status\//.test(yol);
        if (u && ayni(ilk, u) && !/\/with_replies/.test(yol)) {
          bio = txt(q('[data-testid="UserDescription"]'));
          takipci = sayi(txt(q('a[href="/' + u + '/verified_followers" i], a[href="/' + u + '/followers" i]')));
          if (takipci == null && !yalnizBilinen) takipci = once(txt(q('main') || document.body).slice(0, 5000), TAKIP);
          var bagSec = 'a[href^="/' + u + '/status/" i]', gorulen = {};
          document.querySelectorAll(bagSec).forEach(function (bag) {
            var no = (bag.getAttribute('href').match(/\/status\/(\d+)/) || [])[1];
            if (!no || gorulen[no]) return;
            // Gönderinin kutusu: başka gönderinin bağlantısını içermeyen en geniş çerçeve.
            var kutu = bag.closest('article');
            if (!kutu) for (kutu = bag; kutu.parentElement && [].every.call(kutu.parentElement.querySelectorAll('a[href*="/status/"]'), function (b) { return b.getAttribute('href').indexOf(no) >= 0; });) kutu = kutu.parentElement;
            // Alıntılanan gönderi aynı kutunun içindedir; kutu ilk bağlantının gönderisine aittir.
            if (Object.keys(gorulen).some(function (k) { return gorulen[k] === kutu; })) return;
            gorulen[no] = kutu;
            var l = etiketler(kutu), yazi = q('[data-testid="tweetText"]', kutu) || q('div[lang], span[lang], p[lang]', kutu);
            // İzlenme listede yok, gönderinin kendi sayfasında var. Kendi beğenin izleyici sayılmaz.
            var iz = once(l, 'görüntülen?me|views?') || sayi(txt(q('a[href*="/analytics"]', kutu))), bg = once(l, 'beğeni|likes?');
            if (!iz && yol.indexOf('/status/' + no) >= 0) iz = once(txt(kutu), 'görüntülen?me|views?');
            if (bg && /(^|[.\s])(liked|beğenildi|beğendin)(\s*,|\s*$)/i.test(l)) bg--;
            ekle(txt(yazi), 'https://x.com/' + u + '/status/' + no, { i: iz, b: bg, y: once(l, 'yanıt|repl'), p: once(l, 'yeniden|reposts?') });
          });
          S.ornek = Object.keys(gorulen).slice(0, 2).map(function (n) { return etiketler(gorulen[n]).replace(/\d+/g, '#').split(' , ').filter(function (t) { return t.indexOf('#') >= 0 && t.length < 60; }).slice(0, 8); });
        }
        if (u) { url = 'https://x.com/' + u; u = '@' + u; }
      }
      cikis = !ok;
    } else if (p === 'instagram') {
      ok = isaret('ds_user_id') && !q('input[name="password"], input[name="pass"]') && !/^\/(accounts\/(login|emailsignup)|challenge)/.test(yol);
      cikis = !isaret('ds_user_id');
      if (ok) {
        var yasak = /^(explore|reels|direct|accounts|stories|p|tv|create|legal|about|developer|threads|web)$/i;
        u = menudeki(['a[href="/explore/"]', 'a[href="/reels/"]', 'a[href^="/direct/inbox"]'], /^\/([A-Za-z0-9._]{1,30})\/$/, yasak, function (a) { return a.querySelector('img'); });
        if (!u) { var im = betik('viewer').replace(/\\"/g, '"').match(/"viewer":\{[^{}]{0,2500}?"username":"([A-Za-z0-9._]+)"/); if (im) u = im[1]; }
        // Tek gönderi sayfasında profil listesi yoktur; oradaki "beğenenler" bağlantısı gönderi sanılmasın.
        if (u && ayni(ilk, u) && !/^\/[\w.]+\/(p|reel)\//.test(yol)) {
          var meta = q('meta[property="og:description"], meta[name="description"]');
          takipci = once(txt(q('main header')), TAKIP);
          if (takipci == null && meta) takipci = once(meta.content, TAKIP);
          document.querySelectorAll('main a[href*="/p/"], main a[href*="/reel/"]').forEach(function (a) {
            if (!/\/(p|reel)\/[\w-]+\/?$/.test(a.pathname)) return;
            var res = q('img[alt]', a), s = {}, l = [], uy = ustYazi(a) || (S.uste && S.uste[a.pathname]);
            a.querySelectorAll('span, li, div').forEach(function (x) { if (!x.children.length && /^[\d.,]+\s?(B|Mn|K|M|bin)?$/i.test(txt(x))) l.push(sayi(txt(x))); });
            // Reels sayfasında izlenme en alttadır; beğeni ile yorum da sayfada hazır durur.
            if (/\/reels\/?$/.test(yol) && l.length > (uy ? uy.n : 0)) s.i = l[l.length - 1];
            if (uy) { s.b = uy.b; s.y = uy.y; }
            ekle(res ? res.getAttribute('alt') : '', a.href, s);
          });
        }
        // Kendi gönderisinin sayfası açıkken yazısı, beğenisi, yorumu ve müziği de not alınır.
        var ab = yol.match(/^\/(?:([\w.]+)\/)?(p|reel)\/([\w-]+)/);
        if (u && ab) {
          var kutu = q('[role="dialog"]') || q('main') || document.body, yz = ab[1] || '';
          if (!yz) [].some.call(kutu.querySelectorAll('a[href^="/"]'), function (a) { var m = (a.getAttribute('href') || '').match(/^\/([A-Za-z0-9._]{1,30})\/$/); if (m && !yasak.test(m[1])) { yz = m[1]; return true; } });
          if (ayni(yz, u)) {
            // Reel oynarken müziği ve görüntüsü ölçülür (muzik.js); şarkının hangi yerinden alındığı sayfanın kendi verisindedir.
            var vd = [].filter.call((kutu.querySelector('video') ? kutu : document).querySelectorAll('video'), function (e) { return e.readyState > 1; }).sort(function (a, b) { return b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight; })[0];
            var ses = window.__sw_muzik && !window.__sw_okuyucu && window.__sw_muzik.bak(vd, ab[3]), mb = q('a[href*="/reels/audio/"]', kutu), mno = mb && (mb.getAttribute('href').match(/\/reels\/audio\/(\d+)/) || [])[1], gadr = 'https://www.instagram.com/' + u + '/' + ab[2] + '/' + ab[3] + '/';
            if (ses) {
              ses = Object.assign({}, ses, { muzik_url: mno ? 'https://www.instagram.com/reels/audio/' + mno + '/' : '' });
              // Şarkının sayfası açılınca karşılaştırmak için yalnızca bu bilgisayarda durur.
              try { if (mno && ses.iz) localStorage.setItem('sw_muzik_' + mno, JSON.stringify({ url: gadr, ses: ses })); } catch (e) { /* yer yok */ }
            }
            S.muzikTani = JSON.stringify({ video: !!vd, olcum: window.__sw_muzik && window.__sw_muzik.durum, bitti: !!ses });
            // Sayfanın kendi başlığı ("Gönderi") gönderinin yazısı değildir.
            var bh = [].filter.call(kutu.querySelectorAll('h1'), function (e) { return !/^(gönderi|post|reels?|reel videosu)$/i.test(txt(e)); })[0];
            // Düzenlenen gönderide yazının yanındaki tarih düzenleme günüdür; yayın günü gönderinin kendi bağlantısındadır.
            var gunler = Y.hepsi('time[datetime]', kutu).filter(function (e) { var a = e.closest('a'); return !a || a.getAttribute('href').indexOf('/c/') < 0; }), kendi = gunler.filter(function (e) { var a = e.closest('a'); return a && a.getAttribute('href').indexOf(ab[3]) >= 0; });
            var gun = (kendi.length ? kendi : gunler).map(function (e) { return Date.parse(e.getAttribute('datetime')); }).filter(Boolean).sort(function (a, b) { return a - b; })[0];
            var gonder = Y.simge(kutu, /^(paylaş|share|gönder|send)$/i), yeniden = Y.simge(kutu, /^(yeniden paylaş|repost)/i);
            ekle(Y.igYazi(kutu) || txt(bh), gadr, { ses: ses || undefined, m: txt(q('a[href*="/reels/audio/"]', kutu)), t: gun, yr: Y.igYorumlar(kutu),
              b: Y.simge(kutu, /^(beğen|like|unlike)/i), y: Y.simge(kutu, /^(yorum yap|comment)/i), p: gonder == null && yeniden == null ? null : (gonder || 0) + (yeniden || 0) });
          }
        }
        // Kendi Reel'inde kullandığın müziğin sayfası: Reel'deki parça şarkının neresinden alınmış?
        var am = yol.match(/^\/reels\/audio\/(\d+)/), kayit = null;
        if (u && am && window.__sw_muzik) {
          try { kayit = JSON.parse(localStorage.getItem('sw_muzik_' + am[1])); } catch (e) { /* yok */ }
          var au = q('audio'), src = au && (au.currentSrc || au.src || (q('source', au) || {}).src), sr = kayit && src ? window.__sw_muzik.onde(src, kayit.ses.iz) : null;
          mz = JSON.stringify({ muzikSayfa: 1, kayit: !!kayit, kaynak: src ? src.slice(0, 40) : '', sonuc: sr && sr.sonuc, hata: sr && sr.hata });
          if (sr && sr.sonuc) ekle('', kayit.url, { ses: Object.assign({}, kayit.ses, { onde: !!sr.sonuc.kesin }) });
        }
        // Analiz sayfasında menü yoktur; o sayfayı yalnızca gönderinin sahibi görür.
        if (!u && /^\/insights\//.test(yol)) u = bilinen;
        if (u) { url = 'https://www.instagram.com/' + u + '/'; u = '@' + u; }
      }
    } else if (p === 'tiktok') {
      var tk = null, tv = false;
      try { tk = JSON.parse(document.getElementById('__UNIVERSAL_DATA_FOR_REHYDRATION__').textContent).__DEFAULT_SCOPE__['webapp.app-context'].user || null; tv = true; } catch (e) { /* veri yok */ }
      if (tk && tk.uniqueId) { u = tk.uniqueId; bio = tk.signature || ''; }
      if (!u) { var tn = q('a[data-e2e="nav-profile"]'), tm = tn && (tn.getAttribute('href') || '').match(/^\/@([\w.-]{2,})/); if (tm) u = tm[1]; }
      ok = !!u; cikis = !ok && tv;
      if (ok) {
        if (ayni(ilk, '@' + u)) {
          takipci = sayi(txt(q('[data-e2e="followers-count"]')));
          document.querySelectorAll('[data-e2e="user-post-item"]').forEach(function (a) {
            var bag = q('a[href*="/video/"], a[href*="/photo/"]', a), r = q('img[alt]', a);
            ekle(r ? r.getAttribute('alt') : '', bag ? bag.href : '', { i: sayi(txt(q('[data-e2e="video-views"]', a))) });
          });
        }
        url = 'https://www.tiktok.com/@' + u; u = '@' + u;
      }
    } else if (p === 'reddit') {
      // Reddit'e "ben kimim" diye sorulur; cevap bir sonraki taramada okunur.
      var bk = Y.getir('/api/me.json').veri, ben = bk ? bk.data || {} : null, acik = q('shreddit-app[user-logged-in="true"]');   // hesap menüsü düğmesi oturum yokken de var, ona bakılmaz
      if (ben && ben.name) {
        u = ben.name; takipci = ben.total_karma == null ? null : ben.total_karma; bio = (ben.subreddit && ben.subreddit.public_description) || '';
        karma = { toplam: ben.total_karma || 0, yorum: ben.comment_karma || 0, gonderi: ben.link_karma || 0, acilis: Math.round((ben.created_utc || 0) * 1000) };
        // Filtreye takılan gönderi yazarına normal görünür; neden kaldırıldığı kullanıcının kendi gönderi listesindedir.
        var kendiListe = /^\/(user|u)\//.test(yol) || /\/comments\//.test(yol) ? Y.cocuklar(Y.getir('/user/' + encodeURIComponent(u) + '/submitted.json?limit=40&raw_json=1').veri) : [], yazilan = {};
        kendiListe.forEach(function (d) {
          if (!d.permalink || !ayni(d.author, u)) return;
          yazilan[d.permalink] = 1;
          ekle(d.title, 'https://www.reddit.com' + d.permalink, { b: Math.max(0, d.score || 0), y: d.num_comments, t: d.created_utc ? Math.round(d.created_utc * 1000) : null, en: d.removed_by_category || '' });
        });
        document.querySelectorAll('shreddit-post').forEach(function (a) {
          var adr = a.getAttribute('permalink') || '';
          if (!ayni(a.getAttribute('author'), u) || yazilan[adr]) return;
          var serit = txt(q('[slot*="removed"], [slot*="moderation"], [slot*="filtered"]', a)), en = a.getAttribute('removed-by-category') || (/filt(er|re)/i.test(serit) ? 'reddit' : /moderat/i.test(serit) ? 'moderator' : null);
          ekle(a.getAttribute('post-title'), 'https://www.reddit.com' + adr, { b: sayi(a.getAttribute('score')), y: sayi(a.getAttribute('comment-count')), t: Date.parse(a.getAttribute('created-timestamp')) || null, en: en });
        });
      }
      ok = !!u || !!acik; cikis = !ok && (!!ben || !!q('#login-button, a[href*="reddit.com/login"], a[href^="/login"]'));
      if (u) { url = 'https://www.reddit.com/user/' + u + '/'; u = 'u/' + u; }
    } else if (p === 'linkedin') {
      ok = (isaret('liap') || !!q('.global-nav__me')) && !/^\/(login|uas|checkpoint|signup|authwall)/.test(yol);
      cikis = !isaret('liap') && !q('.global-nav__me');
      if (ok) {
        if (!S.li) {
          document.querySelectorAll('code').forEach(function (c) {
            var t = c.textContent || ''; if (S.li || t.indexOf('voyager.common.Me') < 0) return;
            var m = t.match(/"publicIdentifier":"([^"]+)"/); if (m) S.li = m[1];
          });
          var la = q('.feed-identity-module a[href*="/in/"], .profile-card-member-details a[href*="/in/"]'), lm = la && la.href.match(/\/in\/([^/?#]+)/);
          if (!S.li && lm) S.li = lm[1];
        }
        // Kendi profili: /in/me buraya çevirdi ya da sayfada profili düzenleme bağlantısı var.
        if (!S.li && ilk === 'in' && yol.split('/')[2] && yol.split('/')[2] !== 'me') {
          var lk = yol.split('/')[2], ln = (performance.getEntriesByType('navigation')[0] || {}).name || '';
          if (/\/in\/me(\/|$)/.test(ln) || q('a[href*="/in/' + lk + '/edit/"], a[href*="/in/' + lk + '/overlay/"][href*="edit"]')) S.li = lk;
          // Analiz bağlantısını yalnızca gönderinin sahibi görür.
          if (!S.li && (ayni(lk, bilinen) || q('a[href*="/analytics/post-summary/"]'))) S.li = lk;
        }
        // Akış, gönderi ve analiz sayfalarında soldaki kimlik kartı giriş yapan kişinindir.
        if (!S.li && /^\/(feed|analytics|sharing)(\/|$)/.test(yol)) {
          var kk = q('#feedIdentityModuleComponentRef a[href*="/in/"], main aside a[href*="/in/"]'), km = kk && kk.href.match(/\/in\/([^/?#]+)/);
          if (km) S.li = km[1];
        }
        if (S.li) {
          u = S.li; try { u = decodeURIComponent(u); } catch (e) { /* olduğu gibi */ }
          url = 'https://www.linkedin.com/in/' + S.li + '/';
          if (ilk === 'in' && ayni(yol.split('/')[2], S.li)) {
            // Eski sayfa "38 takipçi", yenisi "Takipçiler 38" yazar.
            var lt = txt(q('main')).slice(0, 4000), tk2 = lt.match(/(?:takipçiler|followers)\s+(\d[\d.,]*(?:\s?(?:bin|mn|k|m|b))?)(?![a-zçğıöşü\d])/i);
            takipci = tk2 ? sayi(tk2[1]) : once(lt, TAKIP);
            document.querySelectorAll('.feed-shared-update-v2').forEach(function (a) {
              var urn = a.getAttribute('data-urn') || '';
              ekle(txt(q('.update-components-text, .feed-shared-update-v2__description', a)), urn ? 'https://www.linkedin.com/feed/update/' + urn + '/' : '',
                { b: sayi(txt(q('.social-details-social-counts__reactions-count', a))), y: sayi(txt(q('.social-details-social-counts__comments', a))), i: once(txt(a), 'gösterim|impressions?') });
            });
          }
          // Yeni sayfa: her kendi gönderinin altında analiz bağlantısı var, gönderinin numarası da orada yazar.
          if (/\/recent-activity\/|^\/feed\/update\//.test(yol)) document.querySelectorAll('a[href*="/analytics/post-summary/"]').forEach(function (b) {
            var urn = (decodeURIComponent(b.getAttribute('href')).match(/urn:li:\w+:\d+/) || [])[0], kart = b.parentElement;
            for (; kart && kart.tagName !== 'MAIN' && !q('[data-testid="expandable-text-box"], button[aria-label]', kart); kart = kart.parentElement);
            if (!urn || !kart || kart.tagName === 'MAIN') return;
            // Yazısız gönderide bağlantıdan sonraki ilk yazı yorumdur, gönderinin değildir.
            var yk = q('[data-testid="expandable-text-box"]', kart); if (yk && !(yk.compareDocumentPosition(b) & 4)) yk = null;
            ekle(txt(yk).replace(/\s*…\s*(daha fazla|more)$/i, ''), 'https://www.linkedin.com/feed/update/' + urn + '/',
              { i: once(txt(b), 'gösterim|impressions?'), b: Y.dugme(kart, /^(tepki düğmesi|reaction button)/i), y: Y.dugme(kart, /^(yorum yap|comment)$/i), p: Y.dugme(kart, /^(paylaş|yeniden paylaş|yeniden yayınla|repost)$/i) });
          });
        }
      }
    } else if (p === 'facebook') {
      var fb = betik('CurrentUserInitialData').match(/"CurrentUserInitialData",\[\],\{[^}]*?"USER_ID":"(\d+)"[^}]*?"NAME":("(?:[^"\\]|\\.)*")/);
      ok = fb ? fb[1] !== '0' : isaret('c_user');
      cikis = !ok;
      if (ok && fb) {
        try { u = JSON.parse(fb[2]); } catch (e) { /* adsız */ }
        url = 'https://www.facebook.com/profile.php?id=' + fb[1];
        if (location.href.indexOf('id=' + fb[1]) >= 0) takipci = once(txt(q('[role="main"]')).slice(0, 3000), TAKIP);
      }
    } else if (p === 'youtube') {
      var giris = window.ytcfg && window.ytcfg.get ? window.ytcfg.get('LOGGED_IN') : undefined, kno = yol.match(/^\/channel\/(UC[\w-]+)/);
      if (host.indexOf('studio.') === 0) {
        // Tek videonun sayfasında soldaki ad kanalın değil videonundur; oturum açık olmasa Studio zaten açılmaz.
        ok = !!kno || (/^\/video\//.test(yol) && !!q('ytcp-app')); u = kno ? txt(q('#entity-name')) : '';
        if (kno) url = 'https://www.youtube.com/channel/' + kno[1];
        takipci = sayi(txt(q('ytcd-channel-facts-item .metric-value-big')));
        document.querySelectorAll('ytcp-video-row').forEach(function (a) {
          var t = q('#video-title', a), h = t && (t.getAttribute('href') || (t.closest('a') && t.closest('a').getAttribute('href')) || ''), v = h && h.match(/\/video\/([\w-]{6,})/);
          var hucre = function (s) { return sayi(txt(q('.tablecell-' + s, a))); };
          // Yalnızca herkese açık videolar. Görünürlüğü okunamayan da gizli sayılır.
          var gor = txt(q('.tablecell-visibility', a)), adres = v ? 'https://youtu.be/' + v[1] : '';
          if (!/^(herkese açık|public)(?![a-zçğıöşü])/i.test(gor)) { if (adres) gizli.push(adres); S.gorunurluk = (S.gorunurluk || []).concat(gor.slice(0, 20)).slice(-6); return; }
          var tr = txt(q('.tablecell-date', a)).match(/(\d{1,2})\s+([A-Za-zçğıöşüÇĞİÖŞÜ]{3})[a-zçğıöşü]*\.?\s+(20\d\d)/), ay = tr ? ['oca', 'şub', 'mar', 'nis', 'may', 'haz', 'tem', 'ağu', 'eyl', 'eki', 'kas', 'ara'].indexOf(tr[2].toLocaleLowerCase('tr')) : -1;
          var gn = ay >= 0 ? new Date(+tr[3], ay, +tr[1], 12).getTime() : null;
          ekle(txt(t), v ? 'https://youtu.be/' + v[1] : '', { t: gn, i: hucre('views'), y: hucre('comments'), b: once(txt(q('.tablecell-likes', a)), 'beğen|likes?') || sayi(txt(q('.likes-label, [class*="likes-label"]', a))) });
          if (!S.begeni) S.ornek = [[].map.call(a.querySelectorAll('[class*="like"]'), function (e) { return e.className + ':' + txt(e).replace(/\d+/g, '#').slice(0, 40); }).slice(0, 6)];
        });
      } else {
        ok = giris === true; cikis = giris === false;
        // Şarkı burada oynuyorsa Reel'lerdeki parçalar içinde aranır (izleri uygulama verir).
        if (yol === '/watch' && window.__sw_muzik && window.__sw_izler) {
          var yv = q('video.html5-main-video') || q('video'), ar = yv && !yv.paused ? window.__sw_muzik.ara(yv, window.__sw_izler) : null;
          if (ar) { sarkilar = ar.bulunan; mz = JSON.stringify({ youtube: 1, aranan: window.__sw_izler.length, dinlenen: Math.round(ar.kosu.reduce(function (t, k) { return t + k.l.length; }, 0) / 8000), tur: ar.tur, en: ar.en, bulunan: ar.bulunan, hata: ar.hata }); }
        }
      }
    } else if (p === 'telegram' && host === 't.me') {
      // Kanalın herkese açık sayfası; oturum ve sohbetlerle ilgisi yoktur.
      var kad = (yol.match(/^\/s\/(\w{4,32})/) || [])[1] || (yol.match(/^\/(\w{4,32})\/?$/) || [])[1] || '';
      kanal = { ad: kad, baslik: txt(q('.tgme_channel_info_header_title, .tgme_page_title')), abone: null };
      document.querySelectorAll('.tgme_channel_info_counter').forEach(function (c) { if (/subscriber|abone|member|üye/i.test(txt(c))) kanal.abone = sayi(txt(q('.counter_value', c))); });
      if (kanal.abone == null) kanal.abone = once(txt(q('.tgme_page_extra')).replace(/(\d) (?=\d)/g, '$1'), 'subscribers?|abone|members?|üye');
      document.querySelectorAll('.tgme_widget_message[data-post]:not(.service_message)').forEach(function (m) {
        ekle(txt(q('.tgme_widget_message_text', m)), 'https://t.me/' + m.getAttribute('data-post'), { i: sayi(txt(q('.tgme_widget_message_views', m))), t: Date.parse((q('time[datetime]', m) || document.body).getAttribute('datetime')) || null });
      });
      g.reverse();
    } else if (p === 'telegram') {
      ok = !!localStorage.getItem('user_auth'); cikis = !ok;
    }

    // Kendi gönderisinin analiz sayfası: gösterim ile erişilen tekil kişi ayrı sayılardır.
    // X ve YouTube analizi, gönderi listesindeki izlenmenin gerisinden gelir; defterde listedeki kalır.
    var ak = ok && /^(linkedin|instagram)$/.test(p) && Y.analizKoku(), az = ak ? Y.sayilar(Y.olcumler(ak)) : null;
    if (az && (az.i != null || az.e != null)) {
      var no2 = (decodeURIComponent(yol).match({ linkedin: /(urn:li:\w+:\d+)/, instagram: /\/media\/(\d+)/ }[p]) || [])[1] || '';
      // Instagram analiz adresinde gönderinin numarası yazar; gönderinin adresi aynı numaranın 64'lük yazımıdır.
      if (p === 'instagram' && no2) { var kn = BigInt(no2), kd = '', HARF = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_'; while (kn > 0n) { kd = HARF[Number(kn % 64n)] + kd; kn /= 64n; } no2 = kd; }
      var aadr = !no2 ? '' : p === 'linkedin' ? 'https://www.linkedin.com/feed/update/' + no2 + '/' : url + 'reel/' + no2 + '/';
      yalnizBilinen = true;
      // Instagram'ın "Paylaşımlar" sayısında yeniden paylaşım yoktur; gönderinin kendi sayfasındaki toplam esas alınır.
      if (aadr) ekle('', aadr, { i: az.i, e: az.e, b: az.b, y: az.y, k: az.k, p: p === 'linkedin' ? az.p : null });
    }

    // Kendi profil fotoğrafı 96 piksele küçültülür; bir sonraki taramada hazır olur.
    var RESIM = { x: function (k) { return q('a[href="/' + k + '/photo" i] img') || q('a[href="/' + k + '" i] img'); }, instagram: function (k) { return q('a[href="/' + k + '/" i] img'); },
      youtube: function () { return [].find.call(document.images, function (i) { return /^https:\/\/yt3\.(ggpht|googleusercontent)\.com\//.test(i.src); }); },
      tiktok: function () { return q('a[data-e2e="nav-profile"] img, [data-e2e="user-avatar"] img'); }, linkedin: function () { return q('.global-nav__me img, .feed-identity-module img[class*="photo"], main a[href*="/in/' + S.li + '"] img:not([alt=""])'); } };
    var ri = kanal ? q('.tgme_channel_info_header img, .tgme_page_photo_image') : ok && u && RESIM[p] ? RESIM[p](u.replace(/^@/, '')) : null;
    if (ri && ri.src && S.resimden !== ri.src && /^https:/.test(ri.src)) {
      S.resimden = ri.src;
      var im = new Image(); im.crossOrigin = 'anonymous';
      im.onload = function () { try { var t = document.createElement('canvas'); t.width = t.height = 96; t.getContext('2d').drawImage(im, 0, 0, 96, 96); S.resim = t.toDataURL('image/jpeg', 0.86); } catch (e) { /* site izin vermiyor */ } };
      im.src = ri.src.replace(/_(normal|bigger|x96)\./, '_200x200.');
    }

    if (window.__sw_muzik && !(p === 'instagram' && ab)) window.__sw_muzik.birak();

    // Bir şey okunamadıysa nedeni bulunsun diye yalnızca sayfanın yapısı yazılır (yazı, mesaj, ad yok).
    var tani = '';
    if (!u || !g.length || (/^(x|youtube)$/.test(p) && !g.some(function (y) { return y.begeni != null && y.izlenme != null; }))) {
      var adlar = {};
      document.querySelectorAll('[data-testid]').forEach(function (e) { var t = e.getAttribute('data-testid').replace(/(UserAvatar-Container-).*/, '$1*').replace(/\d{4,}/g, '#'); adlar[t] = (adlar[t] || 0) + 1; });
      tani = JSON.stringify({ yol: yol.split('/').slice(0, 2).join('/').replace(u ? u.replace(/^@|^u\//, '') : '\u0000', '*'), hazir: document.readyState, gorunur: document.visibilityState, en: innerWidth, ok: ok, ad: !!u, sifre: !!q('input[type="password"]'), baglanti: document.links.length, resim: document.images.length, etiket: ['article', 'main', 'nav', 'header', 'time', '[role=group]', 'a[href*="/status/"]', 'a[href*="/p/"]', 'a[href*="/reel/"]'].map(function (e) { return e + '=' + document.querySelectorAll(e).length; }).join(' '), gorunum: [].slice.call(document.querySelectorAll('[data-view-name], [data-urn]'), 0, 400).reduce(function (o, e) { var t = e.getAttribute('data-view-name') || 'urn:' + e.getAttribute('data-urn').replace(/\d+/g, '#'); if (Object.keys(o).length < 25) o[t.slice(0, 50)] = 1; return o; }, {}), ornek: S.ornek, gorunurluk: S.gorunurluk, adlar: adlar });
    }

    if (p === 'instagram' && ab && S.muzikTani) tani = S.muzikTani;
    if (mz) tani = mz;
    return JSON.stringify({ tani: tani, p: p, ok: ok, cikis: cikis, gizli: gizli, yalniz_bilinen: yalnizBilinen, kanal: kanal, karma: karma, u: kes(u, 80), url: url, bio: kes(bio, 300), takipci: takipci, resim: S.resim || '', gonderiler: g, sarkilar: sarkilar });
  } catch (e) { return ''; }
})()
