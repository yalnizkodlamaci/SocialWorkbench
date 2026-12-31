function (metin) {
  // Yapay zekânın hazırladığı yorumu açık gönderinin boş yorum kutusuna yazar. Göndermez; dolu kutuya dokunmaz.
  var gorunur = function (e) { var r = e.getBoundingClientRect(); return r.width > 40 && r.height > 8 && getComputedStyle(e).visibility !== 'hidden'; };
  var adi = function (e) { return (e.getAttribute('aria-label') || '') + ' ' + (e.getAttribute('aria-placeholder') || '') + ' ' + (e.getAttribute('placeholder') || ''); };
  var yazi = function (e) { return (e.value == null ? e.innerText : e.value).replace(/[\u200b\ufeff]/g, '').trim(); };
  var duz = function (s) { return s.replace(/\s+/g, ''); };
  var bul = function () { return [].filter.call(document.querySelectorAll('textarea, [contenteditable="true"][role="textbox"]'), function (e) { return /yorum|comment/i.test(adi(e)) && gorunur(e); })[0]; };
  var bak = function (e) { return !e || !yazi(e) ? 'yok' : duz(yazi(e)) === duz(metin) ? 'yazildi' : 'dolu'; };
  var k = bul();
  if (!k || yazi(k)) return bak(k);
  k.scrollIntoView({ block: 'center' });
  k.focus();
  if (k.value != null || metin.indexOf('\n') < 0) document.execCommand('insertText', false, metin);
  else {
    // Zengin yazı kutusu satırları düz metin yapıştırılınca bozmaz.
    var v = new DataTransfer(); v.setData('text/plain', metin);
    k.dispatchEvent(new ClipboardEvent('paste', { clipboardData: v, bubbles: true, cancelable: true }));
  }
  // Instagram imleç gelince kutuyu yeniden kurar; sonuç o an duran kutudan okunur.
  return bak(bul());
}
