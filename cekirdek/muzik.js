// Kendi Reel'in oynarken müziği ve görüntüyü ölçer. Ses ya da görüntü kaydedilmez, hiçbir yere gitmez;
// geriye yalnızca sayılar kalır: müzik nerede güçleniyor, görüntü nerede değişiyor, kesimler vuruşa denk mi.
(function () {
  if (window.__sw_muzik) return;
  var ADIM = 0.02, KARE = 0.1, EN = 24, BOY = 42, EN_UZUN = 180, HIZ = 8000, BANT = 16;
  var yuvarla = function (x, n) { var k = Math.pow(10, n == null ? 1 : n); return Math.round(x * k) / k; };
  var yuzdelik = function (l, p) { var s = l.slice().sort(function (a, b) { return a - b; }); return s.length ? s[Math.min(s.length - 1, Math.floor(s.length * p))] : 0; };
  var ort = function (l, a, b) { a = Math.max(0, a); b = Math.min(l.length, b); var t = 0; for (var i = a; i < b; i++) t += l[i]; return b > a ? t / (b - a) : 0; };
  var db = function (e) { return 10 * Math.log10(e + 1e-8); };
  // Ölçülemeyen küçük boşluklar komşusuyla dolar.
  var doldur = function (l) { var son = 0; for (var i = 0; i < l.length; i++) { if (l[i] == null) l[i] = son; else son = l[i]; } return l; };

  // 8 kHz'lik sesten 20 ms'lik enerji: bütünü ve 150 Hz altı.
  function enerji(x) {
    var n = Math.floor(x.length / (HIZ * ADIM)), g = Math.round(HIZ * ADIM), al = 1 - Math.exp(-2 * Math.PI * 150 / HIZ), alcak = 0, ses = new Array(n), bas = new Array(n);
    for (var q = 0; q < n; q++) { var a = 0, b = 0; for (var i = q * g; i < (q + 1) * g; i++) { alcak += al * (x[i] - alcak); a += x[i] * x[i]; b += alcak * alcak; } ses[q] = a / g; bas[q] = b / g; }
    return { ses: ses, bas: bas };
  }

  /** Sesin parmak izi: saniyede 10 kez, 100-3000 Hz arası 16 bandın gücü. */
  function parmak(x) {
    var N = 1024, adim = HIZ / 10, n = Math.max(0, Math.floor((x.length - N) / adim) + 1), l = new Uint8Array(n * BANT), re = new Float32Array(N), im = new Float32Array(N);
    var sinir = []; for (var b = 0; b <= BANT; b++) sinir.push(Math.round(100 * Math.pow(30, b / BANT) / HIZ * N));
    for (var f = 0; f < n; f++) {
      for (var i = 0, j = 0; i < N; i++) { re[j] = x[f * adim + i] * (0.5 - 0.5 * Math.cos(2 * Math.PI * i / N)); im[j] = 0; var m = N >> 1; while (m >= 1 && j & m) { j ^= m; m >>= 1; } j |= m; }
      for (var boy = 2; boy <= N; boy <<= 1) for (var a = -2 * Math.PI / boy, k = 0; k < boy / 2; k++) { var c = Math.cos(a * k), s = Math.sin(a * k); for (var p = k; p < N; p += boy) { var r = p + boy / 2, tr = re[r] * c - im[r] * s, ti = re[r] * s + im[r] * c; re[r] = re[p] - tr; im[r] = im[p] - ti; re[p] += tr; im[p] += ti; } }
      for (b = 0; b < BANT; b++) { var t = 0, u0 = sinir[b], u1 = Math.max(u0 + 1, sinir[b + 1]); for (i = u0; i < u1; i++) t += re[i] * re[i] + im[i] * im[i]; l[f * BANT + b] = Math.max(0, Math.min(255, (db(t / (u1 - u0)) + 60) * 2.5)); }
    }
    return l;
  }
  var yazi = function (l) { var s = ''; for (var i = 0; i < l.length; i++) s += String.fromCharCode(l[i]); return btoa(s); };
  var coz64 = function (s) { var y = atob(s), l = new Uint8Array(y.length); for (var i = 0; i < l.length; i++) l[i] = y.charCodeAt(i); return l; };

  /** `a` parçası `b` içinde nereye oturuyor? En az `ortak` kare üst üste gelir; a, b'den önce başlayabilir (eksi saniye). */
  function esle(a, b, ortak) {
    var n = Math.floor(a.length / BANT), m = Math.floor(b.length / BANT), puan = [], en = -1, yer = 0; ortak = Math.min(ortak || n, n, m); if (ortak < 30) return null;
    // Her bandın zaman içindeki iniş çıkışı karşılaştırılır; ses düzeyi farkı önemsizdir.
    for (var s = ortak - n; s <= m - ortak; s++) {
      var i0 = Math.max(0, -s), i1 = Math.min(n, m - s), k = i1 - i0, ab = 0, aa = 0, bb = 0;
      for (var q = 0; q < BANT; q++) { var ta = 0, tb = 0, i, x, y; for (i = i0; i < i1; i++) { ta += a[i * BANT + q]; tb += b[(i + s) * BANT + q]; } ta /= k; tb /= k; for (i = i0; i < i1; i++) { x = a[i * BANT + q] - ta; y = b[(i + s) * BANT + q] - tb; ab += x * y; aa += x * x; bb += y * y; } }
      var p = ab / (Math.sqrt(aa * bb) || 1); puan.push(p); if (p > en) { en = p; yer = s; }
    }
    // Başka bir yer de neredeyse aynı benziyorsa ve benzerlik yüksek değilse yer söylenmez.
    var ikinci = -1; puan.forEach(function (p, i) { if (Math.abs(i + (ortak - n) - yer) > 10 && p > ikinci) ikinci = p; });
    return { sn: yer / 10, benzer: yuvarla(en, 2), ikinci: yuvarla(ikinci, 2), kesin: en >= 0.75 || (en >= 0.5 && en - ikinci >= 0.08) };
  }

  // Müziğin Instagram sayfası açıkken: orada çalan 30 saniyelik parça Reel'de var mı?
  var ss = null;
  function onde(adres, iz) {
    if (!ss || ss.adres !== adres) {
      var ben = ss = { adres: adres, sonuc: null, hata: '' };
      fetch(adres).then(function (r) { if (!r.ok) throw new Error('durum ' + r.status); return r.arrayBuffer(); }).then(function (b) { return new OfflineAudioContext(1, 1, HIZ).decodeAudioData(b); })
        .then(function (a) { ben.sonuc = esle(coz64(iz), parmak(a.getChannelData(0)), 80); }).catch(function (h) { ben.hata = String(h && h.message || h).slice(0, 80); });
    }
    return ss;
  }

  // YouTube'da şarkı oynarken: son duyulan bölümde Reel'lerin ilk 12 saniyesi aranır.
  var yt = null;
  function ara(v, izler) {
    if (!v || !(v.duration > 20) || !izler.length) return null;
    if (!yt || yt.v !== v) { if (yt) yt.bitti = true; yt = { v: v, kosu: [], tur: 0, bitti: false, hata: '', bakilan: 0, bulunan: [], en: 0 }; dinle(v, yt); }
    if (yt.oku) yt.oku();
    var k = yt.kosu[yt.kosu.length - 1];
    if (!k || k.l.length < HIZ * 12 || k === yt.sonK && k.l.length - yt.bakilan < HIZ * 4) return yt;
    yt.sonK = k; yt.bakilan = k.l.length;
    var bas = Math.max(0, k.l.length - HIZ * 22), p = parmak(Float32Array.from(k.l.slice(bas)));
    izler.forEach(function (z) {
      if (yt.bulunan.some(function (b) { return b.url === z.url; })) return;
      var e = esle(coz64(z.iz).slice(0, 120 * BANT), p); if (!e) return; yt.en = Math.max(yt.en, e.benzer);
      if (e.kesin && e.benzer >= 0.6) yt.bulunan.push({ url: z.url, bas: yuvarla(k.yer + bas / HIZ + e.sn), tam: yuvarla(v.duration), benzer: e.benzer });
    });
    return yt;
  }

  /** Ölçümden sonuç. `ses`/`bas`: 20 ms'lik enerji, `kareler`: 100 ms'lik küçük gri kareler. */
  function coz(o) {
    var s = { sure: yuvarla(o.sure), sessiz: false }, ses = doldur(o.ses.slice()), bas = doldur(o.bas.slice()), sn = function (n) { return Math.round(n / ADIM); }, i;
    var ust = yuzdelik(ses, 0.95);
    s.sessiz = db(ust) < -55;
    if (!s.sessiz) {
      for (i = 0; i < ses.length && ses[i] < ust * 0.0004; i++);
      s.giris = yuvarla(i * ADIM);
      s.ilk_db = yuvarla(db(ort(ses, i, i + sn(1.5))) - db(ust));
      // Müziğin en çok güçlendiği an: sonrası ile öncesi arasındaki fark. Kısa bir düşüşten dönüş değil, güçlü bölüme çıkış aranır.
      var en = 0, yer = -1, g = sn(Math.max(1, Math.min(2.5, o.sure * 0.08)));
      for (i += sn(1.5); i < ses.length - g; i++) { var son2 = db(ort(ses, i, i + g) + ust * 1e-3), f = son2 - db(ort(ses, i - g, i) + ust * 1e-3); if (f > en && son2 > db(ust) - 6) { en = f; yer = i; } }
      if (yer >= 0) { s.patlama = yuvarla(yer * ADIM); s.patlama_db = yuvarla(en); }
      // Vuruşlar: kalın seslerin ani yükselişi.
      var ani = bas.map(function (x, n) { return n < 2 ? 0 : Math.max(0, db(x + ust * 1e-3) - db(bas[n - 2] + ust * 1e-3)); }), oa = ort(ani, 0, ani.length), iyi = 0, gec = 0, ham = [];
      for (var k = Math.floor(60 / 180 / ADIM); k <= Math.ceil(60 / 60 / ADIM); k++) {
        var t = 0, t0 = 0; for (i = k; i < ani.length; i++) t += (ani[i] - oa) * (ani[i - k] - oa); for (i = 0; i < ani.length; i++) t0 += (ani[i] - oa) * (ani[i] - oa);
        var r = t0 ? t / t0 : 0, tempo = 60 / (k * ADIM), agir = r * Math.exp(-0.5 * Math.pow(Math.log2(tempo / 110) / 0.9, 2)); ham[k] = r;
        if (agir > iyi) { iyi = agir; gec = k; }
      }
      if (gec && ham[gec] > 0.15) { var a = ham[gec - 1] || 0, b = ham[gec], c = ham[gec + 1] || 0, pay = a - 2 * b + c, kay = pay ? 0.5 * (a - c) / pay : 0; s.tempo = Math.round(60 / ((gec + Math.max(-0.5, Math.min(0.5, kay))) * ADIM)); }
      s.seviye = []; for (i = 0; i < 60; i++) s.seviye.push(yuvarla(Math.sqrt(ort(ses, Math.floor(i * ses.length / 60), Math.floor((i + 1) * ses.length / 60)) / ust), 2));
    }
    var kr = o.kareler, ks = kr.filter(Boolean).length;
    if (ks > kr.length * 0.8) {
      for (i = 1; i < kr.length; i++) if (!kr[i]) kr[i] = kr[i - 1];
      for (i = kr.length - 2; i >= 0; i--) if (!kr[i]) kr[i] = kr[i + 1];
      var fark = function (x, y) { var t = 0; for (var n = 0; n < x.length; n++) t += Math.abs(x[n] - y[n]); return t / x.length; };
      var d = kr.map(function (x, n) { return n ? fark(x, kr[n - 1]) : 0; }), son = kr[kr.length - 1], uzak = kr.map(function (x) { return fark(x, son); }), enUzak = Math.max.apply(null, uzak);
      // Beyaz sayfadan ilk çizgiye geçiş "çizimin çıktığı an" sayılmaz.
      var beyaz = function (x) { var t = 0; for (var n = 0; n < x.length; n++) if (x[n] > 225) t++; return t / x.length > 0.85; }, bz = 0;
      while (bz < kr.length && beyaz(kr[bz])) bz++;
      s.beyaz = yuvarla(bz * KARE);
      var gen = 0, gy = -1; for (i = Math.max(bz + 3, 15); i < d.length - 1; i++) { if (beyaz(kr[i]) || beyaz(kr[Math.min(kr.length - 1, i + 2)])) continue; var p = d[i] + (d[i - 1] + d[i + 1]) / 2; if (p > gen) { gen = p; gy = i; } }
      if (gy >= 0 && gen > 3) { s.gorsel = yuvarla(gy * KARE); s.gorsel_guc = yuvarla(gen); }
      for (i = uzak.length - 1; i > 0 && uzak[i - 1] < enUzak * 0.25; i--);
      if (enUzak > 6) s.bitmis = yuvarla(i * KARE);
      s.degisim = []; var du = Math.max(yuzdelik(d, 0.98), 1); for (i = 0; i < 60; i++) s.degisim.push(yuvarla(Math.min(1, Math.max.apply(null, [0].concat(d.slice(Math.floor(i * d.length / 60), Math.floor((i + 1) * d.length / 60)))) / du), 2));
      // Kesimler vuruşa denk geliyor mu?
      if (!s.sessiz) {
        var esik = Math.max(10, yuzdelik(d, 0.5) * 4), kes = []; for (i = 1; i < d.length; i++) if (d[i] > esik && d[i] >= d[i - 1] && d[i] >= (d[i + 1] || 0)) kes.push(i * KARE);
        var sert = yuzdelik(ani, 0.93), v = []; for (i = 1; i < ani.length - 1; i++) if (ani[i] > sert && ani[i] >= ani[i - 1] && ani[i] > ani[i + 1]) v.push(i * ADIM);
        s.kesim = kes.length; s.vurusta = kes.filter(function (z) { return v.some(function (y) { return Math.abs(y - z) <= 0.13; }); }).length;
      }
    }
    return s;
  }

  var is = null;
  function birak() { if (!is) return; is.bitti = true; try { is.okur && is.okur.cancel(); } catch (e) { /* kapandı */ } try { is.iz && is.iz.stop(); } catch (e) { /* kapandı */ } is = null; }

  function bagla(v, kod) {
    birak();
    var n = Math.ceil(v.duration * HIZ), ben = is = { v: v, kod: kod, sure: v.duration, n: n, ornek: null, kosu: [], tur: 0, kareler: new Array(Math.ceil(v.duration / KARE)), bitti: false, sonuc: null, hata: '' };
    var tuval = document.createElement('canvas'); tuval.width = EN; tuval.height = BOY; var c = tuval.getContext('2d', { willReadFrequently: true });
    var kare = function (_, m) {
      if (ben.bitti) return;
      var t = m ? m.mediaTime : v.currentTime, i = Math.floor(t / KARE);
      if (i >= 0 && i < ben.kareler.length && !ben.kareler[i]) {
        try { c.drawImage(v, 0, 0, EN, BOY); var p = c.getImageData(0, 0, EN, BOY).data, g = new Uint8Array(EN * BOY); for (var k = 0; k < g.length; k++) g[k] = p[k * 4] * 0.3 + p[k * 4 + 1] * 0.59 + p[k * 4 + 2] * 0.11; ben.kareler[i] = g; } catch (e) { ben.hata = 'goruntu ' + e.name; return; }
      }
      v.requestVideoFrameCallback(kare);
    };
    v.requestVideoFrameCallback(kare);
    dinle(v, ben);
  }

  // Oynayan videonun sesini 8 kHz'lik parçalara ayırır (ben.kosu). Ses açık olmasa da çalışır.
  function dinle(v, ben) {
    var oku = function (iz) {
      if (ben.bitti || ben.okunan === iz.id) return; ben.okunan = iz.id; ben.tur++;
      var okur; try { okur = new MediaStreamTrackProcessor({ track: iz }).readable.getReader(); } catch (e) { ben.hata = 'ses ' + e.name; return; }
      ben.iz = iz; ben.okur = okur;
      // Kesintisiz gelen ses tek parça toplanır; videodaki yeri bütün parçaya bakılarak bir kez bulunur.
      var ko = null, sonT = v.currentTime;
      (function sira() {
        okur.read().then(function (r) {
          if (r.done || ben.bitti) { ben.okunan = null; return; }
          var a = r.value, t = v.currentTime, m = a.numberOfFrames, hiz = a.sampleRate;
          if (t < sonT - 0.3) ben.tur++;
          if (v.paused || v.seeking || t < sonT - 0.3 || t > sonT + 0.6) ko = null;
          if (ko && t - ko.gelen / hiz - ko.yer > 0.3) ko = null; // arada ses kaybolmuş
          sonT = t;
          if (!v.paused && !v.seeking) {
            if (!ko) { ko = { l: [], gelen: 0, yer: t, top: 0, say: 0 }; ben.kosu.push(ko); if (ben.kosu.length > 12) ben.kosu.shift(); }
            ko.yer = Math.min(ko.yer, t - ko.gelen / hiz);
            var x = new Float32Array(m); a.copyTo(x, { planeIndex: 0, format: 'f32-planar' });
            for (var y = 0; y < m; y++) { ko.top += x[y]; ko.say++; if ((ko.gelen + y + 1) * HIZ / hiz >= ko.l.length + 1) { ko.l.push(ko.top / ko.say); ko.top = 0; ko.say = 0; } }
            ko.gelen += m;
          }
          a.close(); sira();
        }).catch(function (e) { ben.okunan = null; ben.hata = 'ses ' + e.name; });
      })();
    };
    try {
      ben.akis = v.captureStream(); ben.oku = function () { var l = ben.akis.getAudioTracks().filter(function (x) { return x.readyState === 'live'; }); if (l[0]) oku(l[0]); else if (!ben.tur && v.currentTime > 2) ben.sesyok = true; };
      ben.akis.addEventListener('addtrack', function () { ben.oku(); }); ben.oku();
    } catch (e) { ben.hata = 'ses ' + e.name; }
  }

  // En uzun parça esas alınır; öbürleri eksik ya da boş kalan yeri doldurur. Dönen: dolu kısmın oranı.
  function birlestir(b) {
    var o = b.ornek = new Float32Array(b.n), dolu = new Uint8Array(b.n), t = 0;
    b.kosu.slice().sort(function (p, q) { return q.l.length - p.l.length; }).forEach(function (k) {
      var bas = Math.round(k.yer * HIZ);
      for (var i = 0; i < k.l.length; i++) { var q = bas + i; if (q < 0 || q >= b.n) continue; if (!dolu[q] || (o[q] === 0 && k.l[i] !== 0)) { o[q] = k.l[i]; if (!dolu[q]) { dolu[q] = 1; t++; } } }
    });
    return t / b.n;
  }

  /** Her taramada çağrılır. Video bir kez baştan sona ölçülünce sonucu verir. */
  function bak(v, kod) {
    if (!v || !(v.duration > 1) || v.duration > EN_UZUN || !v.requestVideoFrameCallback) return null;
    if (!is || is.kod !== kod || is.v !== v || Math.abs(is.sure - v.duration) > 0.2) bagla(v, kod);
    if (is.sonuc) return is.sonuc;
    var dolu = function (l) { var t = 0; for (var i = 0; i < l.length; i++) if (l[i] != null) t++; return t / l.length; }, k = dolu(is.kareler), s = 1, i; if (!is.sesyok) { s = birlestir(is); if (is.oku) is.oku(); }
    window.__sw_muzik.durum = { kare: yuvarla(k, 2), ses: yuvarla(s, 2), tur: is.tur, hata: is.hata };
    // Ses kanalı açılırken baştaki yarım saniye boş gelebilir; dolu gelene kadar birkaç tur beklenir.
    if (!is.sesyok && is.tur < 5) { var bos = 0; for (i = 0; i < HIZ; i++) if (is.ornek[i] === 0) bos++; if (bos > HIZ * 0.12 || s < 0.97) return null; }
    if (s < 0.93 || (k < 0.85 && !/goruntu/.test(is.hata))) return null;
    var en = enerji(is.ornek); is.ses = en.ses; is.bas = en.bas; is.sonuc = coz(is); is.sonuc.iz = is.sonuc.sessiz ? '' : yazi(parmak(is.ornek)); is.bitti = true; try { is.okur.cancel(); } catch (e) { /* kapandı */ }
    return is.sonuc;
  }
  window.__sw_muzik = { bak: bak, coz: coz, birak: birak, onde: onde, ara: ara, parmak: parmak, esle: esle, yazi: yazi, durum: null };
})();
