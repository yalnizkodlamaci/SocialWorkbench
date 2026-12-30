//! Yükleme penceresi. Program başlar başlamaz, web görünümü daha yüklenmeden çizilir; ana pencere arkada hazırlanırken
//! neyin yüklendiğini yazar. Zemin `acilis.png` görselidir (540x320 @ 2x).

use std::{collections::VecDeque, ptr::{null, null_mut}, sync::{Mutex, atomic::{AtomicU8, Ordering}}, thread, time::{Duration, Instant}};
use windows_sys::{Win32::{
    Foundation::{CloseHandle, COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::{Gdi::*, GdiPlus::*},
    System::{LibraryLoader::GetModuleHandleW, Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE}},
    UI::{HiDpi::*, Shell::SHCreateMemStream, WindowsAndMessaging::*},
}, w};

pub struct Tema {
    pub ad: &'static str,
    pub resim: &'static [u8],
    pub vurgu: u32,
    pub yazi: u32,
    pub soluk: u32,
    pub ray: u32,
}

const EN: i32 = 540;
const BOY: i32 = 320;
const SATIR: usize = 4;
const EN_AZ_ADIM: Duration = Duration::from_millis(44);
const EN_AZ_SURE: Duration = Duration::from_millis(1400);

const KAPALI: u8 = 0;
const ACIK: u8 = 1;
const DOLDU: u8 = 2;
static ASAMA: AtomicU8 = AtomicU8::new(KAPALI);
static KUYRUK: Mutex<VecDeque<(String, f32)>> = Mutex::new(VecDeque::new());
static BITTI: Mutex<bool> = Mutex::new(false);

pub fn zaten_acik(kimlik: &str) -> bool {
    let ad: Vec<u16> = format!("{kimlik}-sim").encode_utf16().chain([0]).collect();
    unsafe {
        let m = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, ad.as_ptr());
        !m.is_null() && { CloseHandle(m); true }
    }
}

pub fn ac(tema: &'static Tema, gizli: bool) {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    ASAMA.store(ACIK, Ordering::SeqCst);
    thread::spawn(move || unsafe {
        if pencere(tema, gizli).is_none() {
            ASAMA.store(KAPALI, Ordering::SeqCst);
        }
    });
}

pub fn adim(metin: impl Into<String>, oran: f32) {
    if ASAMA.load(Ordering::SeqCst) == ACIK {
        KUYRUK.lock().unwrap().push_back((metin.into(), oran.clamp(0., 1.)));
    }
}

pub fn dolsun() {
    *BITTI.lock().unwrap() = true;
    for _ in 0..400 {
        if ASAMA.load(Ordering::SeqCst) != ACIK {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

pub fn kapat() {
    if ASAMA.load(Ordering::SeqCst) == KAPALI {
        return;
    }
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(320));
        ASAMA.store(KAPALI, Ordering::SeqCst);
    });
}

struct Cizim {
    tema: &'static Tema,
    olcek: f32,
    zemin: HDC,
    tuval: HDC,
    yazi: HFONT,
    satirlar: Vec<String>,
    hedef: f32,
    dolu: f32,
    son_adim: Instant,
    bas: Instant,
}

fn renk(c: u32) -> COLORREF {
    ((c & 0xFF) << 16) | (c & 0xFF00) | (c >> 16)
}

impl Cizim {
    fn p(&self, n: i32) -> i32 {
        (n as f32 * self.olcek).round() as i32
    }

    fn ilerle(&mut self) -> bool {
        let bitti = *BITTI.lock().unwrap();
        let sure = self.bas.elapsed().as_secs_f32() / EN_AZ_SURE.as_secs_f32();
        if self.son_adim.elapsed() >= EN_AZ_ADIM {
            if let Some((m, o)) = KUYRUK.lock().unwrap().pop_front_if(|(_, o)| *o <= sure + 0.1) {
                self.satirlar.push(m);
                if self.satirlar.len() > SATIR {
                    self.satirlar.remove(0);
                }
                self.hedef = self.hedef.max(o);
                self.son_adim = Instant::now();
            }
        }
        let bos = KUYRUK.lock().unwrap().is_empty();
        if bitti && bos {
            self.hedef = 1.;
        }
        let hedef = self.hedef.min(sure);
        self.dolu += (hedef - self.dolu).max(0.) * 0.28;
        bitti && bos && sure >= 1. && self.dolu > 0.985
    }

    unsafe fn metin(&self, m: &str, x: i32, y: i32, sag: i32, c: u32, bicim: DRAW_TEXT_FORMAT) {
        unsafe {
            let u: Vec<u16> = m.encode_utf16().collect();
            let mut r = RECT { left: self.p(x), top: self.p(y), right: self.p(sag), bottom: self.p(y + 22) };
            SetTextColor(self.tuval, renk(c));
            DrawTextW(self.tuval, u.as_ptr(), u.len() as i32, &mut r, bicim | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
        }
    }

    unsafe fn kutu(&self, x: i32, y: i32, sag: f32, alt: i32, c: u32) {
        unsafe {
            let f = CreateSolidBrush(renk(c));
            FillRect(self.tuval, &RECT { left: self.p(x), top: self.p(y), right: (sag * self.olcek).round() as i32, bottom: self.p(alt) }, f);
            DeleteObject(f);
        }
    }

    unsafe fn ciz(&self, hedef: HDC) {
        unsafe {
            let t = self.tema;
            BitBlt(self.tuval, 0, 0, self.p(EN), self.p(BOY), self.zemin, 0, 0, SRCCOPY);
            let son = self.satirlar.len().saturating_sub(1);
            for (n, m) in self.satirlar.iter().enumerate() {
                let (y, suren) = (166 + n as i32 * 23, n == son && self.dolu < 0.985);
                self.kutu(32, y + 8, 38., y + 14, if suren { t.vurgu } else { t.soluk });
                self.metin(m, 50, y, 440, if suren { t.yazi } else { t.soluk }, DT_LEFT);
                if !suren {
                    self.metin("tamam", 440, y, 510, t.soluk, DT_RIGHT);
                }
            }
            self.metin(if self.dolu > 0.985 { "Hazır" } else { "Yükleniyor" }, 30, 266, 300, t.soluk, DT_LEFT);
            self.metin(&format!("%{}", ((self.dolu * 100.).round() as i32).min(if self.dolu > 0.985 { 100 } else { 99 })), 400, 266, 510, t.yazi, DT_RIGHT);
            self.kutu(30, 293, 510., 297, t.ray);
            self.kutu(30, 293, 30. + 480. * if self.dolu > 0.985 { 1. } else { self.dolu }, 297, t.vurgu);
            BitBlt(hedef, 0, 0, self.p(EN), self.p(BOY), self.tuval, 0, 0, SRCCOPY);
        }
    }
}

unsafe extern "system" fn olay(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let c = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut Cizim;
        match m {
            WM_TIMER if !c.is_null() => {
                let c = &mut *c;
                match ASAMA.load(Ordering::SeqCst) {
                    KAPALI => { DestroyWindow(h); }
                    ACIK => {
                        let doldu = c.ilerle();
                        let dc = GetDC(h);
                        c.ciz(dc);
                        ReleaseDC(h, dc);
                        if doldu {
                            SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                            let _ = ASAMA.compare_exchange(ACIK, DOLDU, Ordering::SeqCst, Ordering::SeqCst);
                        }
                    }
                    _ => {}
                }
                0
            }
            WM_PAINT if !c.is_null() => {
                let mut p: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(h, &mut p);
                (*c).ciz(dc);
                EndPaint(h, &p);
                0
            }
            WM_ERASEBKGND => 1,
            WM_CLOSE => 0,
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

unsafe fn pencere(tema: &'static Tema, gizli: bool) -> Option<()> {
    unsafe {
        let ornek = GetModuleHandleW(null());
        let olcek = GetDpiForSystem() as f32 / 96.;
        let (en, boy) = ((EN as f32 * olcek).round() as i32, (BOY as f32 * olcek).round() as i32);
        let sinif = WNDCLASSW {
            lpfnWndProc: Some(olay),
            hInstance: ornek,
            hIcon: LoadIconW(ornek, 32512 as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_APPSTARTING),
            lpszClassName: w!("SocialWorkbenchAcilis"),
            ..std::mem::zeroed()
        };
        RegisterClassW(&sinif);
        let mut alan: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &raw mut alan as *mut _, 0);
        let baslik: Vec<u16> = tema.ad.encode_utf16().chain([0]).collect();
        let h = CreateWindowExW(
            WS_EX_APPWINDOW,
            sinif.lpszClassName,
            baslik.as_ptr(),
            WS_POPUP,
            if gizli { -9000 } else { (alan.left + alan.right - en) / 2 },
            (alan.top + alan.bottom - boy) / 2,
            en,
            boy,
            null_mut(),
            null_mut(),
            ornek,
            null(),
        );
        if h.is_null() {
            return None;
        }
        let ekran = GetDC(h);
        let tuval = |_| {
            let d = CreateCompatibleDC(ekran);
            SelectObject(d, CreateCompatibleBitmap(ekran, en, boy));
            d
        };
        let (zemin, on) = (tuval(0), tuval(1));
        let mut jeton = 0usize;
        GdiplusStartup(&mut jeton, &GdiplusStartupInput { GdiplusVersion: 1, ..std::mem::zeroed() }, null_mut());
        let (mut resim, mut g): (*mut GpBitmap, *mut GpGraphics) = (null_mut(), null_mut());
        GdipCreateBitmapFromStream(SHCreateMemStream(tema.resim.as_ptr(), tema.resim.len() as u32), &mut resim);
        GdipCreateFromHDC(zemin, &mut g);
        if resim.is_null() || g.is_null() {
            DestroyWindow(h);
            return None;
        }
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        GdipDrawImageRectI(g, resim as *mut GpImage, 0, 0, en, boy);
        GdipDeleteGraphics(g);
        GdipDisposeImage(resim as *mut GpImage);
        let yazi = CreateFontW(-(13. * olcek).round() as i32, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, CLEARTYPE_QUALITY as u32, 0, w!("Trebuchet MS"));
        SelectObject(on, yazi);
        SetBkMode(on, TRANSPARENT as i32);

        let c = Box::into_raw(Box::new(Cizim {
            tema,
            olcek,
            zemin,
            tuval: on,
            yazi,
            satirlar: Vec::new(),
            hedef: 0.,
            dolu: 0.,
            son_adim: Instant::now() - EN_AZ_ADIM,
            bas: Instant::now(),
        }));
        SetWindowLongPtrW(h, GWLP_USERDATA, c as isize);
        ShowWindow(h, if gizli { SW_SHOWNOACTIVATE } else { SW_SHOW });
        UpdateWindow(h);
        if !gizli {
            SetForegroundWindow(h);
        }
        SetTimer(h, 1, 15, None);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let c = Box::from_raw(c);
        DeleteDC(c.zemin);
        DeleteDC(c.tuval);
        DeleteObject(c.yazi);
        GdiplusShutdown(jeton);
        Some(())
    }
}
