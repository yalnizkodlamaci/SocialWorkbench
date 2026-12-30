"""Üst alandaki derin kehribar-altın sahneyi ve açılış kartını çizer:
    python araclar/ust-gorsel.py
Palet: derin obsidiyen (#090501) -> yanık bronz (#5c2d06) -> sıcak kehribar (#f59e0b) -> altın parıltı (#fde68a).
Çıktılar:
  - arayuz/ust.webp (2560x88 @ 2x)
  - cekirdek/acilis.png (540x320 @ 2x = 1080x640)
"""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

KOK = Path(__file__).resolve().parent.parent
YAZI = 'C:/Windows/Fonts/consola.ttf'
YAZI_KALIN = 'C:/Windows/Fonts/consolab.ttf'
BASLIK_YAZI = 'C:/Windows/Fonts/trebucbd.ttf'
ALT_YAZI = 'C:/Windows/Fonts/trebuc.ttf'

KOD = '''User-agent: GPTBot | PerplexityBot | OAI-SearchBot | Allow: /
<script type="application/ld+json">{"@type":"Organization","sameAs":[...]}</script>
og:image 1200x630 (1.91:1) · WhatsApp <300KB · twitter:card summary_large_image
llms.txt · sitemap.xml · canonical · hreflang="tr" · SSR HTML OK
TTFB: 78ms · Content-Encoding: br · LCP Image WebP · Cache-Control: max-age=31536000
CTA Above-the-Fold · wa.me/+90 · tel: · GA4 + Meta Pixel + Clarity Active
YouTube 16:9 · Reels/Shorts/TikTok 9:16 Safe-Zone · Hook < 3.0s · CTR +4.8%
Watch Time · Completion Rate · Save/Share Velocity · Zero External-Link Penalty
Competitor Delta: GEO +34 · SEO +22 · CRO +41 · Social Cards 6/6 Verified
Instagram 125ch · LinkedIn 140ch · YouTube 60ch · X 280ch · Reddit Organic'''.split('\n')


def bulanik(d, r):
    return np.asarray(
        Image.fromarray(np.uint8(np.clip(d, 0, 1) * 255)).filter(ImageFilter.GaussianBlur(r)),
        dtype=np.float32,
    ) / 255


def gurultu(R, W, H, katman):
    t = np.zeros((H, W), np.float32)
    for n in range(katman):
        k = 2 ** n
        ham = R.random((max(2, 2 * k), max(4, int(W / H * 2 * k))), dtype=np.float32)
        t += np.asarray(Image.fromarray(ham).resize((W, H), Image.BICUBIC)) / (2 ** n)
    t -= t.min()
    return t / max(t.max(), 1e-6)


def tuval(W, H):
    i = Image.new('L', (W, H), 0)
    return i, ImageDraw.Draw(i)


def dizi(i):
    return np.asarray(i, dtype=np.float32) / 255


def ag(R, W, H, adet, uzak, en, parlak):
    i, c = tuval(W, H)
    n = np.stack([R.uniform(-80, W + 80, adet), R.uniform(-70, H + 70, adet)], 1)
    for a in range(adet):
        d = np.hypot(*(n[a + 1:] - n[a]).T)
        for b in np.nonzero(d < uzak)[0]:
            c.line([tuple(n[a]), tuple(n[a + 1 + b])], fill=int(255 * parlak * (1 - d[b] / uzak)), width=en)
        r = R.uniform(1.5, 4.0)
        c.ellipse([n[a][0] - r, n[a][1] - r, n[a][0] + r, n[a][1] + r], fill=int(255 * min(1, parlak * 1.9)))
    return dizi(i)


def izgaralar(W, H, adim=44):
    i, c = tuval(W, H)
    for x in range(0, W, adim):
        c.line([(x, 0), (x, H)], fill=42, width=1)
    for y in range(0, H, adim):
        c.line([(0, y), (W, y)], fill=42, width=1)
    return dizi(i)


def kod_satirlari(R, W, H, boyut=12):
    i, c = tuval(W, H)
    y = ImageFont.truetype(YAZI, boyut)
    x = -100
    satir_boy = boyut + 2
    while x < W:
        en, n = int(R.integers(320, 560)), int(R.integers(0, len(KOD)))
        for s in range(-1, H // satir_boy + 2):
            if R.random() < 0.34:
                continue
            m = KOD[(n + s) % len(KOD)].strip()[: int(R.integers(22, 78))]
            c.text((x + int(R.integers(0, 5)) * 20, 3 + s * satir_boy), m, font=y, fill=int(255 * R.uniform(0.20, 0.70)))
        x += en + int(R.integers(40, 220))
    return dizi(i)


def sinyal_dalgalari(W, H, CX):
    """Yayın & erişim dalgaları"""
    i, c = tuval(W, H)
    for rad in (120, 220, 340, 480, 660):
        c.arc([CX - rad, H - rad * 0.65, CX + rad, H + rad * 0.65], 190, 350, fill=90, width=2)
    return dizi(i)


def renklendir_kehribar(R, d, altin_vurgu):
    """Derin obsidiyen -> yanık kehribar -> sıcak amber (#f59e0b) -> parlak altın (#fde68a)."""
    x = [0.0, 0.14, 0.34, 0.58, 0.80, 0.98, 1.12]
    r = np.interp(d, x, [4, 34, 108, 186, 236, 252, 255])
    g = np.interp(d, x, [2, 16, 52, 106, 158, 206, 240])
    b = np.interp(d, x, [1, 3, 7, 14, 24, 90, 175])
    r = np.clip(r + altin_vurgu * 28, 0, 255)
    g = np.clip(g + altin_vurgu * 44, 0, 255)
    b = np.clip(b + altin_vurgu * 12, 0, 255)
    rgb = np.stack([r, g, b], -1) + R.random((*d.shape, 1)) - 0.5
    return Image.fromarray(np.uint8(np.clip(rgb, 0, 255)))


def ust_ciz():
    EN, BOY, KAT = 2560, 88, 2
    W, H = EN * KAT, BOY * KAT
    CX = W // 2
    R = np.random.default_rng(4040)
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)

    duman = gurultu(R, W, H, 6)
    isik = np.exp(-(((xx - CX) / 860) ** 2 + ((yy - H * 1.05) / (H * 0.88)) ** 2))
    sol_amber = np.exp(-(((xx - (CX - 700)) / 680) ** 2 + ((yy - H * 0.65) / (H * 0.95)) ** 2))
    sag_altin = np.exp(-(((xx - (CX + 620)) / 740) ** 2 + ((yy - H * 0.55) / (H * 0.9)) ** 2))

    d = duman ** 2.1 * (0.14 + 0.28 * np.exp(-((xx - CX) / 1050) ** 2)) + isik * (0.24 + 0.30 * duman) + 0.16 * sol_amber + 0.14 * sag_altin
    for _ in range(14):
        x, y, r = R.uniform(0, W), R.uniform(-30, H + 30), R.uniform(90, 340)
        d += R.uniform(0.05, 0.14) * np.exp(-(((xx - x) / r) ** 2 + ((yy - y) / (r * 0.42)) ** 2))

    d += 0.13 * izgaralar(W, H, 48)
    d += 0.32 * bulanik(sinyal_dalgalari(W, H, CX), 1.4)
    ag1 = bulanik(ag(R, W, H, 240, 250, 4, 0.60), 5)
    ag2 = bulanik(ag(R, W, H, 125, 330, 2, 0.58), 1.1)
    d += 0.58 * ag1 + 0.54 * ag2

    k = bulanik(kod_satirlari(R, W, H, 12), 0.55)
    d += 0.68 * k + 0.30 * bulanik(k, 6)

    d *= 1 - 0.055 * (np.arange(H)[:, None] % 4 < 1)
    kenar = np.clip(np.minimum(xx, W - xx) / 680, 0, 1) ** 0.75
    d *= kenar
    d = np.clip(d, 0, 1.12) + R.normal(0, 0.004, d.shape).astype(np.float32)

    altin_vurgu = (sag_altin * 0.7 + ag2 * 0.55) * kenar
    return renklendir_kehribar(R, d, altin_vurgu)


def acilis_ciz():
    W, H = 1080, 640
    R = np.random.default_rng(8181)
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)

    duman = gurultu(R, W, H, 5)
    isik = np.exp(-(((xx - W * 0.38) / 480) ** 2 + ((yy - 150) / 210) ** 2))
    altin = np.exp(-(((xx - W * 0.76) / 360) ** 2 + ((yy - 130) / 180) ** 2))

    d = duman ** 2.0 * 0.24 + isik * (0.34 + 0.28 * duman) + altin * 0.22
    d += 0.14 * izgaralar(W, H, 40)
    ag1 = bulanik(ag(R, W, H, 110, 190, 3, 0.58), 3.2)
    ag2 = bulanik(ag(R, W, H, 65, 230, 2, 0.55), 0.9)
    d += 0.50 * ag1 + 0.46 * ag2
    k = bulanik(kod_satirlari(R, W, H, 15), 0.5)
    d += 0.54 * k + 0.26 * bulanik(k, 5)

    dikey_maske = np.clip(1.0 - (yy - 190) / 195.0, 0.0, 1.0) ** 1.45
    d *= dikey_maske
    d = np.clip(d, 0, 1.1)
    im = renklendir_kehribar(R, d, (altin * 0.7 + ag2 * 0.45) * dikey_maske).convert('RGBA')

    c = ImageDraw.Draw(im)
    c.rectangle([0, 0, W - 1, H - 1], outline=(245, 158, 11, 120), width=2)
    c.line([(0, 1), (W, 1)], fill=(253, 230, 138, 160), width=2)

    icon_yol = KOK / 'icons' / 'icon.png'
    if icon_yol.exists():
        simge = Image.open(icon_yol).convert('RGBA').resize((136, 136), Image.LANCZOS)
        im.alpha_composite(simge, (60, 82))

    perde = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    pc = ImageDraw.Draw(perde)
    pc.rounded_rectangle([198, 72, 950, 224], radius=24, fill=(12, 7, 2, 160))
    perde = perde.filter(ImageFilter.GaussianBlur(18))
    im = Image.alpha_composite(im, perde)
    c = ImageDraw.Draw(im)

    f_bas = ImageFont.truetype(BASLIK_YAZI, 60)
    f_alt = ImageFont.truetype(ALT_YAZI, 25)
    c.text((226, 98), 'Social Workbench', font=f_bas, fill=(0, 0, 0, 210))
    c.text((224, 95), 'Social Workbench', font=f_bas, fill=(255, 250, 238, 255))
    c.text((230, 176), 'Görünürlük, AI Arama (GEO), SEO ve Büyüme Tezgâhı', font=f_alt, fill=(0, 0, 0, 190))
    c.text((228, 174), 'Görünürlük, AI Arama (GEO), SEO ve Büyüme Tezgâhı', font=f_alt, fill=(246, 226, 186, 250))

    return im.convert('RGB')


if __name__ == '__main__':
    ust_hedef = KOK / 'arayuz' / 'ust.webp'
    ust_hedef.parent.mkdir(parents=True, exist_ok=True)
    ust_ciz().save(ust_hedef, quality=88, method=6)
    print(f'{ust_hedef} ({ust_hedef.stat().st_size // 1024} KB)')

    acilis_hedef = KOK / 'cekirdek' / 'acilis.png'
    acilis_hedef.parent.mkdir(parents=True, exist_ok=True)
    acilis_ciz().save(acilis_hedef, optimize=True)
    print(f'{acilis_hedef} ({acilis_hedef.stat().st_size // 1024} KB)')
