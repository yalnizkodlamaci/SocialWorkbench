"""icons/simge.svg dosyasından uygulama simgesini üretir: python araclar/simge.py"""
import subprocess, tempfile
from pathlib import Path
from PIL import Image

KOK = Path(__file__).resolve().parent.parent / 'icons'
EDGE = next(
    y
    for y in (
        Path(r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'),
        Path(r'C:\Program Files\Microsoft\Edge\Application\msedge.exe'),
    )
    if y.exists()
)
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as g:
    g = Path(g)
    (g / 'a.html').write_text(
        f'<body style="margin:0">{(KOK / "simge.svg").read_text(encoding="utf-8").replace("<svg", "<svg width=1024 height=1024", 1)}',
        encoding='utf-8',
    )
    subprocess.run(
        [
            str(EDGE),
            '--headless',
            f'--user-data-dir={g / "p"}',
            '--default-background-color=00000000',
            '--window-size=1024,1024',
            f'--screenshot={g / "a.png"}',
            (g / 'a.html').as_uri(),
        ],
        check=True,
        capture_output=True,
        timeout=60,
    )
    im = Image.open(g / 'a.png').convert('RGBA')
    im.resize((512, 512), Image.LANCZOS).save(KOK / 'icon.png')
    im.resize((256, 256), Image.LANCZOS).save(
        KOK / 'icon.ico', sizes=[(n, n) for n in (16, 20, 24, 32, 40, 48, 64, 128, 256)]
    )
    print('Simgeler üretildi: icons/icon.png, icons/icon.ico')
