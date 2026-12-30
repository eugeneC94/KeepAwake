#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
use std::{
    mem::zeroed,
    ptr::null,
    time::{Duration, Instant},
};
type H = isize;
type S = *const u16;
#[repr(C)]
struct Class {
    style: u32,
    proc: unsafe extern "system" fn(H, u32, usize, H) -> H,
    a: i32,
    b: i32,
    instance: H,
    icon: H,
    cursor: H,
    brush: H,
    menu: S,
    name: S,
}
#[repr(C)]
struct Msg {
    h: H,
    m: u32,
    w: usize,
    l: H,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: &Class) -> u16;
    fn CreateWindowExW(
        e: u32,
        c: S,
        t: S,
        s: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        p: H,
        id: H,
        i: H,
        d: H,
    ) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: H) -> H;
    fn GetMessageW(m: &mut Msg, h: H, a: u32, b: u32) -> i32;
    fn TranslateMessage(m: &Msg) -> i32;
    fn DispatchMessageW(m: &Msg) -> H;
    fn IsDialogMessageW(h: H, m: &mut Msg) -> i32;
    fn LoadCursorW(i: H, s: S) -> H;
    fn LoadIconW(i: H, s: S) -> H;
    fn SendMessageW(h: H, m: u32, w: usize, l: H) -> H;
    fn ShowWindow(h: H, c: i32) -> i32;
    fn EnableWindow(h: H, v: i32) -> i32;
    fn SetWindowTextW(h: H, s: S) -> i32;
    fn GetWindowTextW(h: H, s: *mut u16, n: i32) -> i32;
    fn PostQuitMessage(n: i32);
    fn SetTimer(h: H, id: usize, n: u32, f: H) -> usize;
    fn KillTimer(h: H, id: usize) -> i32;
    fn SendInput(n: u32, p: *const [u32; 10], sz: i32) -> u32;
    fn MapVirtualKeyW(v: u32, t: u32) -> u32;
    fn GetKeyNameTextW(l: i32, s: *mut u16, n: i32) -> i32;
    fn InvalidateRect(h: H, r: H, b: i32) -> i32;
    fn FillRect(d: H, r: &[i32; 4], b: H) -> i32;
    fn GetSystemMetrics(n: i32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(s: S) -> H;
    fn GetLocalTime(t: &mut [u16; 8]);
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
        h: i32,
        w: i32,
        e: i32,
        o: i32,
        b: i32,
        i: u32,
        u: u32,
        s: u32,
        c: u32,
        a: u32,
        k: u32,
        q: u32,
        p: u32,
        f: S,
    ) -> H;
    fn SetBkColor(d: H, c: u32) -> u32;
    fn SetTextColor(d: H, c: u32) -> u32;
    fn CreateSolidBrush(c: u32) -> H;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
const KEYS: [u32; 9] = [126, 124, 125, 127, 135, 162, 160, 145, 144];
const LABELS:[&str;5]=[
"執行間隔（5–3600 秒）|定時按鍵|自訂按鍵|滑鼠抖動|測試一次|開始執行|停止執行|已停止|下次執行|秒|上次送出|輸入失敗|按任意鍵，Esc 取消|測試已送出|請選擇一種方式|弱|中|強|隨系統|淺色|深色|取消",
"执行间隔（5–3600 秒）|定时按键|自定义按键|鼠标抖动|测试一次|开始运行|停止运行|已停止|下次运行|秒|上次发送|输入失败|按任意键，Esc 取消|测试已发送|请选择一种方式|弱|中|强|跟随系统|浅色|深色|取消",
"Interval (5–3600 s)|Simulate keystrokes|Custom key|Move mouse|Test once|Start|Stop|Stopped|Next in|s|Last sent|Input failed|Press a key or Esc to cancel|Test sent|Select an action|Low|Medium|High|System|Light|Dark|Cancel",
"間隔（5–3600 秒）|定時キー|キーを指定|マウス移動|テスト|開始|停止|停止中|次の操作まで|秒|前回|失敗|キーを押すか Esc で取消|送信済み|操作を選択|弱|中|強|システム|ライト|ダーク|取消",
"간격 (5–3600 초)|키보드|키 지정|마우스 이동|테스트|시작|중지|중지됨|다음 실행|초|최근 전송|실패|키 입력 또는 Esc로 취소|전송 완료|동작 선택|약|중|강|시스템|라이트|다크|취소"];
fn path() -> std::io::Result<std::path::PathBuf> {
    use std::os::windows::fs::MetadataExt;
    let f = std::path::PathBuf::from(
        std::env::var_os("LOCALAPPDATA").ok_or(std::io::ErrorKind::NotFound)?,
    )
    .join("KeepAwakeRust")
    .join("options.txt");
    extern "system" {
        fn GetDriveTypeW(p: S) -> u32;
    }
    let root = f
        .ancestors()
        .find(|p| p.has_root() && p.parent().is_none())
        .ok_or(std::io::ErrorKind::InvalidInput)?;
    if unsafe { GetDriveTypeW(wide(&root.to_string_lossy()).as_ptr()) } != 3 {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    for p in f.ancestors() {
        match std::fs::symlink_metadata(p) {
            Ok(md) if md.file_attributes() & 0x400 != 0 => {
                return Err(std::io::ErrorKind::PermissionDenied.into())
            }
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => (),
        }
    }
    Ok(f)
}
fn read_config() -> std::io::Result<String> {
    use std::io::Read;
    let mut s = String::new();
    std::fs::File::open(path()?)?
        .take(4097)
        .read_to_string(&mut s)?;
    if s.len() > 4096 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(s)
}
struct App {
    h: H,
    c: [H; 26],
    popup: Option<Menu>,
    hidden: bool,
    settings: bool,
    selected: [std::cell::Cell<usize>; 14],
    items: [std::cell::RefCell<Vec<String>>; 14],
    listen: bool,
    due: Option<Instant>,
    last: String,
    custom: u32,
    lang: usize,
    brush: [H; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Draw {
    kind: u32,
    id: u32,
    item: u32,
    action: u32,
    state: u32,
    h: H,
    d: H,
    r: [i32; 4],
    data: usize,
}
extern "system" {
    fn GetDlgCtrlID(h: H) -> i32;
    fn DrawTextW(d: H, s: S, n: i32, r: &mut [i32; 4], f: u32) -> i32;
    fn GetWindowRect(h: H, r: &mut [i32; 4]) -> i32;
    fn CreatePopupMenu() -> H;
    fn DestroyMenu(h: H) -> i32;
    fn AppendMenuW(m: H, f: u32, i: usize, s: S) -> i32;
    fn TrackPopupMenu(m: H, f: u32, x: i32, y: i32, r: i32, h: H, b: H) -> i32;
    fn AdjustWindowRect(r: &mut [i32; 4], s: u32, m: i32) -> i32;

    fn SelectObject(d: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn SetBkMode(d: H, m: i32) -> i32;
}
const INK: u32 = 0x3e2a18;
const BG: [u32; 7] = [
    INK, 0xf8f4ef, 0x25190f, 0xffffff, 0x3f2f20, 0xf9f6f1, 0x574331,
];
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(t: &mut usize, i: *const usize, o: H) -> i32;
    fn GdiplusShutdown(t: usize);
    fn GdipCreateFromHDC(d: H, g: &mut H) -> i32;
    fn GdipDeleteGraphics(g: H) -> i32;
    fn GdipSetSmoothingMode(g: H, n: i32) -> i32;
    fn GdipCreatePath(n: i32, p: &mut H) -> i32;
    fn GdipAddPathArc(p: H, x: f32, y: f32, w: f32, h: f32, s: f32, a: f32) -> i32;
    fn GdipClosePathFigure(p: H) -> i32;
    fn GdipDeletePath(p: H) -> i32;
    fn GdipCreatePen1(c: u32, w: f32, u: i32, p: &mut H) -> i32;
    fn GdipSetPenLineJoin(p: H, k: i32) -> i32;
    fn GdipDeletePen(p: H) -> i32;
    fn GdipCreateSolidFill(c: u32, b: &mut H) -> i32;
    fn GdipDeleteBrush(b: H) -> i32;
    fn GdipDrawPath(g: H, p: H, path: H) -> i32;
    fn GdipFillPath(g: H, b: H, path: H) -> i32;
    fn GdipDrawLines(g: H, p: H, pts: *const [f32; 2], n: i32) -> i32;
    fn GdipDrawPolygon(g: H, p: H, pts: *const [f32; 2], n: i32) -> i32;
    fn GdipDrawEllipse(g: H, p: H, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipLoadImageFromStream(s: H, b: &mut H) -> i32;
    fn GdipDrawImageRectI(g: H, i: H, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDisposeImage(i: H) -> i32;
}
#[link(name = "shlwapi")]
extern "system" {
    fn SHCreateMemStream(p: *const u8, n: u32) -> H;
}
extern "system" {
    fn TrackMouseEvent(info: *const usize) -> i32;
}
fn argb(c: u32) -> u32 {
    0xff000000 | (c.swap_bytes() >> 8)
}
fn mix(x: u32, y: u32, t: u32) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|n| ((((x >> n) & 255) * (100 - t) + ((y >> n) & 255) * t) / 100) << n)
        .sum()
}
struct Canvas(H);
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.0);
        }
    }
}
impl Canvas {
    unsafe fn new(d: H) -> Self {
        let mut g = 0;
        GdipCreateFromHDC(d, &mut g);
        GdipSetSmoothingMode(g, 4);
        Self(g)
    }
    unsafe fn pen(c: u32, w: f32) -> H {
        let mut p = 0;
        GdipCreatePen1(argb(c), w, 2, &mut p);
        GdipSetPenLineJoin(p, 2);
        p
    }
    unsafe fn shape(&self, r: [f32; 4], diam: f32, fill: u32, border: Option<(u32, f32)>) {
        let [x, y, w, h] = r;
        let mut path = 0;
        GdipCreatePath(0, &mut path);
        for (xx, yy, angle) in [
            (x, y, 180.),
            (x + w - diam, y, 270.),
            (x + w - diam, y + h - diam, 0.),
            (x, y + h - diam, 90.),
        ] {
            GdipAddPathArc(path, xx, yy, diam, diam, angle, 90.);
        }
        GdipClosePathFigure(path);
        let mut b = 0;
        GdipCreateSolidFill(argb(fill), &mut b);
        GdipFillPath(self.0, b, path);
        GdipDeleteBrush(b);
        if let Some((c, w)) = border {
            let p = Self::pen(c, w);
            GdipDrawPath(self.0, p, path);
            GdipDeletePen(p);
        }
        GdipDeletePath(path);
    }
    unsafe fn stroke(&self, c: u32, w: f32, pts: &[[f32; 2]]) {
        let p = Self::pen(c, w);
        GdipDrawLines(self.0, p, pts.as_ptr(), pts.len() as i32);
        GdipDeletePen(p);
    }
    unsafe fn gear(&self, x: f32, y: f32) {
        let mut pts = [[0.; 2]; 32];
        for (i, pt) in pts.iter_mut().enumerate() {
            let a = (i as f32 - 1.5) * std::f32::consts::PI / 16.;
            let r = if matches!(i % 4, 1 | 2) { 9.2 } else { 7. };
            *pt = [x + r * a.cos(), y + r * a.sin()];
        }
        let p = Self::pen(0xffffff, 1.56);
        GdipDrawPolygon(self.0, p, pts.as_ptr(), 32);
        GdipDrawEllipse(self.0, p, x - 3.1, y - 3.1, 6.2, 6.2);
        GdipDeletePen(p);
    }
}
thread_local! {
static HOT:std::cell::Cell<H>=const{std::cell::Cell::new(0)};
static CHECK:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
static LOGO:std::cell::Cell<H>=const{std::cell::Cell::new(0)};
}
unsafe fn hover(m: &Msg) {
    if m.m == 0x200 || m.m == 0x2a3 {
        let target = if m.m == 0x200 && matches!(GetDlgCtrlID(m.h), 5..=15 | 24 | 25) {
            m.h
        } else {
            0
        };
        let old = HOT.with(|x| x.replace(target));
        if old != target {
            if old != 0 {
                InvalidateRect(old, 0, 0);
            }
            if target != 0 {
                TrackMouseEvent([24usize | (2usize << 32), target as usize, 0].as_ptr());
                InvalidateRect(target, 0, 0);
            }
        }
    }
}
unsafe fn draw(a: Paint, v: &Draw) {
    let w = v.r[2];
    let h = v.r[3];
    let d = CreateCompatibleDC(v.d);
    let b = CreateCompatibleBitmap(v.d, w, h);
    if d == 0 || b == 0 {
        if d != 0 {
            DeleteDC(d);
        }
        if b != 0 {
            DeleteObject(b);
        }
        render(a, v);
        return;
    }
    let old = SelectObject(d, b);
    let mut copy = *v;
    copy.d = d;
    render(a, &copy);
    BitBlt(v.d, 0, 0, w, h, d, 0, 0, 0xcc0020);
    SelectObject(d, old);
    DeleteObject(b);
    DeleteDC(d);
}
unsafe fn render(a: Paint, v: &Draw) {
    let d = v.d;
    let [_, _, w, h] = v.r;
    let id = v.id;
    let muted = v.state & 4 != 0;
    let back = if id == 14 {
        0
    } else if id == 10 || id == 11 {
        1 + a.dark as usize
    } else {
        3 + a.dark as usize
    };
    FillRect(d, &v.r, a.brush[back]);
    let menu = matches!(id, 6 | 9 | 12 | 13);
    let check = matches!(id, 5 | 8 | 24 | 25);
    let accent = if a.dark { 0xface87 } else { 0xa05a0e };
    let ink = if muted {
        if a.dark {
            0x998877
        } else {
            0x808080
        }
    } else if a.dark {
        0xf5f5f5
    } else {
        INK
    };
    let hot = !muted && HOT.with(|x| x.get() == v.h);
    let focus = !muted && v.state & 16 != 0;
    let (mut bg, fg) = match id {
        11 => (if a.run { 0x353cac } else { 0x6b7400 }, 0xffffff),
        14 => (0x594634, 0xffffff),
        _ if menu || check => (BG[back], ink),
        _ if a.dark => (0x534d21, 0xd4ff7f),
        _ => (0xedf0d7, 0x5a5f00),
    };
    let mut r = v.r;
    let mut b = [0; 128];
    let n = GetWindowTextW(v.h, b.as_mut_ptr(), 128);
    let f = SelectObject(d, SendMessageW(v.h, 49, 0, 0));
    SetBkMode(d, 1);
    let mut bounds = [0; 4];
    if id == 14 {
        DrawTextW(d, b.as_ptr(), n, &mut bounds, 0x420);
    }
    {
        let g = Canvas::new(d);
        let y = h as f32 / 2.;
        if check {
            let checked = CHECK.with(|c| c.get() & (1 << id) != 0);
            let color = if muted {
                0x998877
            } else if hot || focus {
                accent
            } else {
                0xb86000
            };
            let edge = if checked || hot || focus {
                color
            } else {
                0x908070
            };
            g.shape(
                [0.5, y - 6.5, 12., 12.],
                4.,
                if checked { color } else { bg },
                Some((edge, 1.)),
            );
            if checked {
                g.stroke(
                    0xffffff,
                    1.5,
                    &[[2.5, y - 0.5], [5., y + 2.], [10., y - 3.5]],
                );
            }
            r[0] += 17;
        } else if menu {
            let active = hot || focus;
            let edge = if active {
                accent
            } else if a.dark {
                0x908070
            } else {
                0xcbbcae
            };
            g.shape(
                [2., 2., (w - 4) as f32, (h - 4) as f32],
                (h - 4) as f32,
                if active { mix(bg, accent, 9) } else { bg },
                Some((edge, if active { 2. } else { 1. })),
            );
            let x = (w - h / 2 - 4) as f32;
            g.stroke(
                if muted { ink } else { accent },
                2.,
                &[[x - 5., y - 2.], [x, y + 3.], [x + 5., y - 2.]],
            );
            r[0] = 10;
            r[2] -= 32;
        } else {
            bg = if muted {
                mix(BG[back], bg, 35)
            } else if v.state & 1 != 0 {
                mix(bg, 0, 20)
            } else if hot {
                mix(bg, 0xffffff, 12)
            } else {
                bg
            };
            g.shape(
                [1., 1., (w - 2) as f32, (h - 2) as f32],
                if id == 11 {
                    (h - 2) as f32
                } else {
                    (h * 2 / 3) as f32
                },
                bg,
                None,
            );
            if id == 14 {
                g.gear(((w - bounds[2] - 28) / 2 + 10) as f32, y);
                r[0] = 28;
            }
        }
    }
    SetTextColor(
        d,
        if muted && !menu && !check {
            0xc0c0c0
        } else {
            fg
        },
    );
    DrawTextW(
        d,
        b.as_ptr(),
        n,
        &mut r,
        if check { 0x8824 } else { 0x8825 },
    );
    SelectObject(d, f);
}
unsafe extern "system" fn wnd(h: H, m: u32, w: usize, l: H) -> H {
    let a = COLORS.with(|c| c.get());
    if a.gear != 0 {
        match m {
            0x111 if w >> 16 == 0 => {
                SendCommand::post(h, w & 65535);
                return 0;
            }
            0x1a => {
                SendCommand::post(h, 99);
                return 0;
            }
            5 => {
                if w == 1 {
                    SendCommand::post(h, 97)
                }
                return 0;
            }
            6 if w & 65535 == 0 => {
                SendCommand::post(h, 97);
            }
            0x8050 => {
                match l {
                    0x202 | 0x203 => SendCommand::post(h, 96),
                    0x205 => SendCommand::post(h, 95),
                    _ => (),
                }
                return 0;
            }
            _ if m != 0 && TASKBAR.with(|v| v.get() == m) => {
                SendCommand::post(h, 94);
                return 0;
            }
            43 => {
                draw(a, &*(l as *const Draw));
                return 1;
            }
            0x138 | 0x133 | 0x135 => {
                let id = GetDlgCtrlID(l);
                let i = if matches!(id, 1 | 2 | 16 | 17) {
                    0
                } else if id == 4 {
                    5 + a.dark as usize
                } else {
                    3 + a.dark as usize
                };
                SetBkColor(w as H, BG[i]);
                SetTextColor(
                    w as H,
                    match id {
                        1 => 0xffffff,
                        2 => 0xe9dcca,
                        16 => {
                            if a.run {
                                0xd4ff7f
                            } else {
                                0xd3d3d3
                            }
                        }
                        17 => 0xd3d3d3,
                        18 | 20 => {
                            if a.dark {
                                0xdec4b0
                            } else {
                                0x77634e
                            }
                        }
                        _ => {
                            if a.dark {
                                0xf5f5f5
                            } else {
                                INK
                            }
                        }
                    },
                );
                return a.brush[i];
            }
            20 => {
                let d = w as H;
                let back = a.brush[1 + a.dark as usize];
                FillRect(d, &[0, 0, 464, 480], back);
                FillRect(d, &[0, 0, 464, 110], a.brush[0]);
                {
                    let g = Canvas::new(d);
                    GdipDrawImageRectI(g.0, a.icon, 13, 4, 70, 70);
                }
                FillRect(d, &[20, 126, 444, 392], a.brush[3 + a.dark as usize]);
                if !a.settings {
                    for y in [201, 299] {
                        FillRect(d, &[36, y, 412, y + 2], back);
                    }
                }
                return 1;
            }
            16 => {
                SendCommand::post(h, 98);
                return 0;
            }
            2 => {
                PostQuitMessage(0);
                return 0;
            }
            _ => (),
        }
    }
    DefWindowProcW(h, m, w, l)
}
struct SendCommand;
impl SendCommand {
    unsafe fn post(h: H, id: usize) {
        extern "system" {
            fn PostMessageW(h: H, m: u32, w: usize, l: H) -> i32;
        }
        PostMessageW(h, 0x8001, id, 0);
    }
}
unsafe fn say(h: H, t: &str) {
    SetWindowTextW(h, wide(t).as_ptr());
}
unsafe fn font(size: i32, b: i32) -> H {
    CreateFontW(
        -size,
        0,
        0,
        0,
        b,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        wide("Microsoft JhengHei UI").as_ptr(),
    )
}
unsafe fn send(v: u32) -> bool {
    let mut a = [[0u32; 10]; 2];
    for i in 0..2 {
        a[i][0] = 1;
        a[i][2] = v | (MapVirtualKeyW(v, 0) << 16);
        a[i][3] = (matches!(v, 33..=40 | 45 | 46 | 163 | 165) as u32) + 2 * i as u32;
    }
    SendInput(2, a.as_ptr(), 40) == 2
}
unsafe fn motion(n: usize) -> bool {
    let steps: &[(i32, i32)] = match n {
        0 => &[(1, 0), (-1, 0)],
        1 => &[(5, 0), (5, 0), (0, 5), (-5, 0), (-5, 0), (0, -5)],
        _ => &[(15, 0), (0, 15), (-15, 0), (0, -15)],
    };
    let mut ok = true;
    for &(x, y) in steps {
        for _ in 0..if n == 2 { 4 } else { 1 } {
            let mut a = [0; 10];
            a[2] = x as u32;
            a[3] = y as u32;
            a[5] = 1;
            ok &= SendInput(1, &a, 40) == 1;
            std::thread::sleep(Duration::from_millis([40, 25, 15][n]));
        }
    }
    ok
}

const EXTRA:[&str;5]=[
"執行間隔|設定|語言|外觀|5~3600s|移動後嘗試回到原位|按下開始後，依設定間隔送出。|●  執行中|F15（推薦）|左 Ctrl|左 Shift|淺色模式|深色模式",
"运行间隔|设置|语言|外观|5~3600s|移动后尝试回到原位|开始后按设置的间隔发送。|●  运行中|F15（推荐）|左 Ctrl|左 Shift|浅色模式|深色模式",
"Interval|Settings|Language|Appearance|5~3600s|Try to return to start|The first action runs after one interval.|●  Running|F15 (recommended)|Left Ctrl|Left Shift|Light|Dark",
"実行間隔|設定|言語|外観|5~3600s|元の位置に戻します|開始後、設定した間隔が経つと初回の操作を行います。|●  実行中|F15（推奨）|左 Ctrl|左 Shift|ライト|ダーク",
"실행 간격|설정|언어|화면 모드|5~3600s|원래 위치로 복귀 시도|시작 후 설정한 시간이 지나면 처음 실행됩니다.|●  실행 중|F15 (권장)|왼쪽 Ctrl|왼쪽 Shift|라이트|다크"];
impl App {
    fn x(&self, i: usize) -> &'static str {
        EXTRA[self.lang].split('|').nth(i).unwrap()
    }
    unsafe fn page(&self) {
        for i in [3, 4, 5, 6, 7, 8, 9, 18, 19, 20, 23] {
            ShowWindow(self.c[i], if self.settings { 0 } else { 5 });
        }
        for i in [12, 13, 15, 21, 22, 24, 25] {
            ShowWindow(self.c[i], if self.settings { 5 } else { 0 });
        }
        paint(self);
        InvalidateRect(self.h, 0, 1);
    }
    unsafe fn choose(&mut self, i: usize, delta: i32) {
        let old = self.idx(i);
        let items = self.items[i].borrow().clone();
        if delta == 0 {
            drop(items);
            self.dropdown(i);
            return;
        }
        let sel = (old as i32 + delta).clamp(0, items.len() as i32 - 1) as usize;
        self.selected[i].set(sel);
        say(self.c[i], &items[sel]);
        InvalidateRect(self.c[i], 0, 1);
        if i == 12 {
            self.lang = sel;
            let v = self.vk();
            self.keys(v);
            self.localize(self.idx(9), self.idx(13));
        }
        if i == 13 {
            self.recolor();
        }
    }
    unsafe fn recolor(&self) {
        paint(self);
        InvalidateRect(self.h, 0, 1);
        for &h in &self.c[1..] {
            InvalidateRect(h, 0, 1);
        }
    }
    unsafe fn idx(&self, i: usize) -> usize {
        self.selected[i].get()
    }
    unsafe fn checked(&self, i: usize) -> bool {
        CHECK.with(|x| x.get() & (1 << i) != 0)
    }
    unsafe fn dark(&self) -> bool {
        match self.idx(13) {
            2 => true,
            1 => false,
            _ => {
                #[link(name = "advapi32")]
                extern "system" {
                    fn RegGetValueW(
                        h: H,
                        k: S,
                        n: S,
                        f: u32,
                        t: H,
                        v: *mut u32,
                        len: &mut u32,
                    ) -> i32;
                }
                let mut v = 1u32;
                RegGetValueW(
                    -2147483647,
                    wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
                        .as_ptr(),
                    wide("AppsUseLightTheme").as_ptr(),
                    16,
                    0,
                    &mut v,
                    &mut 4,
                );
                v == 0
            }
        }
    }
    unsafe fn seconds(&self) -> u64 {
        let mut s = [0; 12];
        let n = GetWindowTextW(self.c[4], s.as_mut_ptr(), 12);
        String::from_utf16_lossy(&s[..n as usize])
            .parse::<u64>()
            .unwrap_or(30)
            .clamp(5, 3600)
    }
    unsafe fn vk(&self) -> u32 {
        *KEYS.get(self.idx(6)).unwrap_or(&self.custom)
    }
    fn t(&self, i: usize) -> &'static str {
        LABELS[self.lang].split('|').nth(i).unwrap()
    }
    unsafe fn list(&self, i: usize, items: &[&str], sel: usize) {
        self.selected[i].set(sel);
        *self.items[i].borrow_mut() = items.iter().map(|s| s.to_string()).collect();
        say(self.c[i], items[sel]);
    }
    unsafe fn keys(&mut self, v: u32) {
        let mut names = vec![
            self.x(8),
            "F13",
            "F14",
            "F16",
            "F24",
            self.x(9),
            self.x(10),
            "Scroll Lock × 2",
            "Num Lock × 2",
        ];
        let mut b = [0; 64];
        let n = GetKeyNameTextW((MapVirtualKeyW(v, 4) << 16) as i32, b.as_mut_ptr(), 64);
        let extra = format!("{}  (VK {})", String::from_utf16_lossy(&b[..n as usize]), v);
        let i = KEYS.iter().position(|&k| k == v).unwrap_or(9);
        if i == 9 {
            self.custom = v;
            names.push(&extra);
        }
        self.list(6, &names, i);
    }
    unsafe fn localize(&self, n: usize, theme: usize) {
        say(self.c[24], option(self.lang, 0));
        say(self.c[25], option(self.lang, 1));
        for (id, k) in [(5, 1), (8, 3), (10, 4)] {
            say(self.c[id], self.t(k));
        }
        for (id, k) in [(3, 0), (14, 1), (21, 2), (22, 3), (18, 4), (20, 5)] {
            say(self.c[id], self.x(k));
        }
        say(self.c[19], "s");
        self.list(9, &[self.t(15), self.t(16), self.t(17)], n);
        self.list(13, &[self.t(18), self.x(11), self.x(12)], theme);
    }
    unsafe fn refresh(&self) {
        let run = self.due.is_some();
        let key = self.checked(5);
        let mouse = self.checked(8);
        let edit = !run && !self.listen;
        for (i, v) in [
            (4, edit),
            (23, edit),
            (14, !self.listen),
            (5, edit),
            (6, edit && key),
            (7, !run && key),
            (8, edit),
            (9, edit && mouse),
            (10, edit && (key || mouse)),
            (11, !self.listen && (key || mouse)),
            (12, !self.listen),
            (13, !self.listen),
        ] {
            EnableWindow(self.c[i], v as i32);
        }
        COLORS.with(|p| {
            let mut c = p.get();
            c.run = run;
            p.set(c)
        });
        say(
            self.c[16],
            if run {
                self.x(7).to_string()
            } else {
                format!("●  {}", self.t(7))
            }
            .as_str(),
        );
        say(self.c[7], self.t(if self.listen { 21 } else { 2 }));
        say(self.c[11], self.t(if run { 6 } else { 5 }));
        if run || (!self.last.is_empty() && !self.listen && (key || mouse)) {
            self.status()
        } else {
            say(
                self.c[2],
                if self.listen {
                    self.t(12)
                } else if key || mouse {
                    self.x(6)
                } else {
                    self.t(14)
                },
            );
        }
    }
    unsafe fn status(&self) {
        say(self.c[2], &self.last);
    }
    unsafe fn schedule(&mut self) {
        let n = self.seconds();
        say(self.c[4], &n.to_string());
        self.due = Some(Instant::now() + Duration::from_secs(n));
        SetTimer(self.h, 1, n as u32 * 1000, 0);
    }
    unsafe fn fire(&mut self) {
        let mut ok = true;
        if self.checked(5) {
            let v = self.vk();
            ok = send(v);
            if matches!(v, 20 | 144 | 145) {
                std::thread::sleep(Duration::from_millis(50));
                ok &= send(v);
            }
        }
        if self.checked(8) {
            ok &= motion(self.idx(9));
        }
        {
            let mut t = [0; 8];
            GetLocalTime(&mut t);
            self.last = format!(
                "{} {:02}:{:02}:{:02}",
                self.t(if ok { 10 } else { 11 }),
                t[4],
                t[5],
                t[6]
            );
            if self.due.is_some() {
                self.schedule();
            }
            self.status();
        }
    }
    unsafe fn command(&mut self, id: usize) {
        if (5..=15).contains(&id) || matches!(id, 24 | 25) {
            if IsWindowEnabled(self.c[id]) == 0 {
                return;
            }
        }
        match id {
            7 => self.listen = !self.listen,
            10 => {
                self.fire();
                return;
            }
            11 => {
                if self.due.take().is_some() {
                    KillTimer(self.h, 1);
                } else {
                    self.schedule();
                }
            }
            6 | 9 | 12 | 13 => self.choose(id, 0),
            14 | 15 => {
                self.settings = !self.settings;
                self.page();
            }
            94 => {
                if self.hidden && !tray(self.h, 0) {
                    self.restore()
                }
                return;
            }
            95 => {
                if self.hidden {
                    self.tray_menu()
                }
                return;
            }
            96 => {
                self.restore();
                return;
            }
            97 => {
                self.dismiss();
                return;
            }
            98 => {
                self.dismiss();
                if !self.checked(25) {
                    PostQuitMessage(0);
                    return;
                }
                if self.hidden {
                    return;
                }
                if tray(self.h, 0) {
                    let _ = self.save();
                    self.hidden = true;
                    ShowWindow(self.h, 0);
                } else {
                    // Never hide a window without a working notification icon.
                    ShowWindow(self.h, 6);
                }
                return;
            }
            24 | 25 => {
                if id == 24 && !set_startup(!self.checked(24)) {
                    extern "system" {
                        fn MessageBoxW(h: H, t: S, c: S, f: u32) -> i32;
                    }
                    MessageBoxW(
                        self.h,
                        wide(option(self.lang, 4)).as_ptr(),
                        wide("KeepAwake").as_ptr(),
                        48,
                    );
                    return;
                }
                CHECK.with(|x| x.set(x.get() ^ (1 << id)));
                InvalidateRect(self.c[id], 0, 0);
                if id == 25 {
                    let _ = self.save();
                }
                return;
            }
            99 => {
                if self.idx(13) == 0 {
                    self.recolor()
                }
                return;
            }
            5 | 8 => {
                CHECK.with(|x| x.set(x.get() ^ (1 << id)));
                InvalidateRect(self.c[id], 0, 0);
            }
            _ => return,
        }
        self.refresh();
    }
    unsafe fn save(&self) -> std::io::Result<()> {
        let f = path()?;
        std::fs::create_dir_all(f.parent().unwrap())?;
        let tmp = f.with_extension(format!("{}.tmp", std::process::id()));
        use std::io::Write;
        let mut file = std::fs::File::create_new(&tmp)?;
        writeln!(
            file,
            "{} {} {} {} {} {} {} {}",
            self.seconds(),
            self.checked(5) as u8,
            self.checked(8) as u8,
            self.vk(),
            self.idx(9),
            self.lang,
            self.idx(13),
            self.checked(25) as u8
        )?;
        drop(file);
        std::fs::rename(tmp, f)
    }
}
#[derive(Clone, Copy, Default)]
struct Paint {
    gear: H,
    icon: H,
    settings: bool,
    run: bool,
    dark: bool,
    brush: [H; 7],
}
thread_local! {static COLORS:std::cell::Cell<Paint>=Default::default();}
unsafe fn paint(a: &App) {
    COLORS.with(|c| {
        c.set(Paint {
            gear: a.c[0],
            icon: LOGO.with(|x| x.get()),
            settings: a.settings,
            run: a.due.is_some(),
            dark: a.dark(),
            brush: a.brush,
        })
    });
}

const OPTIONS: [&str; 5] = [
    "開機後自動啟動|關閉視窗時縮至系統匣|顯示主視窗|結束|無法更新登入啟動設定。",
    "开机后自动启动|关闭窗口时缩至系统托盘|显示主窗口|退出|无法更新启动设置。",
    "Launch at sign-in|Close to system tray|Show window|Exit|Cannot update startup settings.",
    "ログイン時に起動|閉じるときにトレイへ|ウィンドウを表示|終了|起動設定を変更できません。",
    "로그인 시 자동 시작|닫을 때 트레이로|창 표시|종료|시작 설정을 변경할 수 없습니다.",
];
fn option(lang: usize, i: usize) -> &'static str {
    OPTIONS[lang].split('|').nth(i).unwrap()
}

#[link(name = "advapi32")]
extern "system" {
    fn RegSetKeyValueW(h: H, k: S, n: S, t: u32, data: S, size: u32) -> i32;
    fn RegDeleteKeyValueW(h: H, k: S, n: S) -> i32;
    #[link_name = "RegGetValueW"]
    fn ReadStartup(h: H, k: S, n: S, f: u32, t: H, v: *mut u32, len: &mut u32) -> i32;
}
const HKCU: H = -2147483647;
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
fn startup_value() -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let mut s = vec![34];
    s.extend(std::env::current_exe().unwrap().as_os_str().encode_wide());
    s.extend([34, 0]);
    s
}
unsafe fn startup_enabled() -> bool {
    let mut data = [0u16; 1024];
    let mut size = 2048;
    ReadStartup(
        HKCU,
        wide(RUN).as_ptr(),
        wide("KeepAwakeRust").as_ptr(),
        2,
        0,
        data.as_mut_ptr().cast(),
        &mut size,
    ) == 0
        && data[..size as usize / 2] == startup_value()
}
unsafe fn set_startup(on: bool) -> bool {
    let key = wide(RUN);
    let name = wide("KeepAwakeRust");
    if on {
        let v = startup_value();
        v.len() <= 260
            && RegSetKeyValueW(
                HKCU,
                key.as_ptr(),
                name.as_ptr(),
                1,
                v.as_ptr(),
                (v.len() * 2) as u32,
            ) == 0
    } else {
        startup_enabled() && RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr()) == 0
    }
}
#[repr(C)]
struct TrayData {
    size: u32,
    h: H,
    id: u32,
    flags: u32,
    msg: u32,
    icon: H,
    tip: [u16; 128],
    state: u32,
    mask: u32,
    info: [u16; 256],
    timeout: u32,
    title: [u16; 64],
    infoflags: u32,
    guid: [u8; 16],
    balloon: H,
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(action: u32, d: &TrayData) -> i32;
}
extern "system" {
    fn GetCursorPos(p: &mut [i32; 2]) -> i32;
    fn SetForegroundWindow(h: H) -> i32;
    fn RegisterWindowMessageW(t: S) -> u32;
    fn DestroyWindow(h: H) -> i32;
    fn GetClientRect(h: H, r: &mut [i32; 4]) -> i32;
    fn BeginPaint(h: H, p: *mut usize) -> H;
    fn EndPaint(h: H, p: *const usize) -> i32;
    fn CreateCompatibleDC(d: H) -> H;
    fn CreateCompatibleBitmap(d: H, w: i32, h: i32) -> H;
    fn DeleteDC(d: H) -> i32;
    fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, a: i32, b: i32, op: u32) -> i32;
    fn MonitorFromWindow(h: H, flags: u32) -> H;
    fn GetMonitorInfoW(h: H, p: *mut i32) -> i32;
    fn IsWindowEnabled(h: H) -> i32;

}
thread_local! {static TASKBAR:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};}
unsafe fn tray(h: H, action: u32) -> bool {
    let mut d: TrayData = zeroed();
    d.size = std::mem::size_of::<TrayData>() as u32;
    d.h = h;
    d.id = 1;
    d.msg = 0x8050;
    d.flags = 7;
    d.icon = LoadIconW(GetModuleHandleW(null()), 1 as S);
    let tip = wide("KeepAwake v1.1.0");
    d.tip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(action, &d) != 0
}
impl App {
    unsafe fn restore(&mut self) {
        ShowWindow(self.h, 9);
        SetForegroundWindow(self.h);
        if self.hidden {
            tray(self.h, 2);
            self.hidden = false;
        }
    }
    unsafe fn tray_menu(&mut self) {
        let m = CreatePopupMenu();
        let mut pt = [0; 2];
        GetCursorPos(&mut pt);
        for i in 0..2 {
            AppendMenuW(m, 0, i + 1, wide(option(self.lang, i + 2)).as_ptr());
        }
        SetForegroundWindow(self.h);
        let pick = TrackPopupMenu(m, 0x182, pt[0], pt[1], 0, self.h, 0);
        DestroyMenu(m);
        match pick {
            1 => self.restore(),
            2 => PostQuitMessage(0),
            _ => (),
        }
    }
}
// A non-activating owned window keeps dropdown clicks in the main event loop.
struct Menu {
    h: H,
    id: usize,
    index: usize,
    armed: Option<usize>,
    height: i32,
    n: usize,
}
struct PopupView {
    labels: Vec<Vec<u16>>,
    font: H,
    index: usize,
    height: i32,
}
thread_local! {static POPUP:std::cell::RefCell<Option<PopupView>>=const{std::cell::RefCell::new(None)};}
unsafe extern "system" fn popup_proc(h: H, m: u32, w: usize, l: H) -> H {
    match m {
        33 => 3,
        20 => 1,
        15 => {
            let mut ps = [0usize; 16];
            let d = BeginPaint(h, ps.as_mut_ptr());
            let mut r = [0; 4];
            GetClientRect(h, &mut r);
            let a = COLORS.with(|c| c.get());
            POPUP.with(|p| {
                if let Some(v) = p.borrow().as_ref() {
                    let f = SelectObject(d, v.font);
                    SetBkMode(d, 1);
                    SetTextColor(d, if a.dark { 0xffffff } else { INK });
                    let active = CreateSolidBrush(if a.dark { 0x765333 } else { 0xfdebd8 });
                    for (i, t) in v.labels.iter().enumerate() {
                        let y = i as i32 * v.height;
                        let mut rect = [0, y, r[2], y + v.height];
                        FillRect(
                            d,
                            &rect,
                            if i == v.index {
                                active
                            } else {
                                a.brush[5 + a.dark as usize]
                            },
                        );
                        rect[0] = 10;
                        DrawTextW(d, t.as_ptr(), -1, &mut rect, 0x8824);
                    }
                    SelectObject(d, f);
                    DeleteObject(active);
                }
            });
            EndPaint(h, ps.as_ptr());
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
impl App {
    unsafe fn dismiss(&mut self) {
        if let Some(p) = self.popup.take() {
            DestroyWindow(p.h);
            POPUP.with(|x| *x.borrow_mut() = None);
        }
    }
    unsafe fn dropdown(&mut self, i: usize) {
        let same = self.popup.as_ref().is_some_and(|p| p.id == i);
        self.dismiss();
        if same {
            return;
        }
        let mut r = [0; 4];
        GetWindowRect(self.c[i], &mut r);
        let index = self.idx(i);
        let items = self.items[i].borrow();
        let n = items.len();
        let mut monitor = [0i32; 10];
        monitor[0] = 40;
        GetMonitorInfoW(MonitorFromWindow(self.h, 2), monitor.as_mut_ptr());
        let room = (monitor[8] - r[3]).max(r[1] - monitor[6]);
        let height = ((room - 8) / n as i32).clamp(18, r[3] - r[1]);
        let size = n as i32 * height + 2;
        let y = if r[3] + 3 + size <= monitor[8] {
            r[3] + 3
        } else {
            r[1] - 3 - size
        };
        let labels = items
            .iter()
            .enumerate()
            .map(|(j, s)| wide(&format!("{}  {}", if j == index { "✓" } else { "　" }, s)))
            .collect();
        POPUP.with(|v| {
            *v.borrow_mut() = Some(PopupView {
                labels,
                font: SendMessageW(self.c[i], 49, 0, 0),
                index,
                height,
            })
        });
        let h = CreateWindowExW(
            0x08000080,
            wide("AwakeChoices").as_ptr(),
            wide("").as_ptr(),
            0x80800000,
            r[0],
            y,
            r[2] - r[0],
            size,
            self.h,
            0,
            GetModuleHandleW(null()),
            0,
        );
        if h != 0 {
            self.popup = Some(Menu {
                h,
                id: i,
                index,
                height,
                n,
                armed: None,
            });
            ShowWindow(h, 4);
        }
    }
    unsafe fn menu_message(&mut self, m: &Msg) -> bool {
        let Some(p) = self.popup.as_mut() else {
            return false;
        };
        let id = p.id;
        let mut commit = false;
        if m.h != p.h && m.m == 514 {
            p.armed = None;
        }
        if m.h == p.h && matches!(m.m, 512 | 513 | 514 | 515) {
            let row = (m.l >> 16) as i16 as i32 / p.height;
            if row < 0 || row as usize >= p.n {
                return true;
            }
            p.index = row as usize;
            if m.m == 513 {
                p.armed = Some(p.index);
            }
            if m.m == 514 {
                commit = p.armed.take() == Some(p.index);
            }
        } else if matches!(m.m, 256 | 260) {
            match m.w {
                27 | 115 => {
                    self.dismiss();
                    return true;
                }
                13 | 32 => commit = true,
                38 => p.index = p.index.saturating_sub(1),
                40 => p.index = (p.index + 1).min(p.n - 1),
                _ => {
                    self.dismiss();
                    return false;
                }
            }
        } else if matches!(m.m, 513 | 515 | 516 | 161 | 164) {
            let same = m.h == self.c[id];
            self.dismiss();
            return same;
        } else {
            return false;
        }
        if commit {
            let index = p.index;
            self.dismiss();
            let delta = index as i32 - self.idx(id) as i32;
            if delta != 0 {
                self.choose(id, delta);
                self.refresh();
            }
        } else {
            POPUP.with(|v| {
                if let Some(s) = v.borrow_mut().as_mut() {
                    if s.index != p.index {
                        s.index = p.index;
                        InvalidateRect(p.h, 0, 0);
                    }
                }
            });
        }
        true
    }
}

fn main() {
    unsafe {
        let mut token = 0;
        assert_eq!(GdiplusStartup(&mut token, [1usize, 0, 0].as_ptr(), 0), 0);
        let bytes = include_bytes!("logo.png");
        let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
        let mut logo = 0;
        assert_ne!(stream, 0);
        assert_eq!(GdipLoadImageFromStream(stream, &mut logo), 0);
        LOGO.with(|x| x.set(logo));
        let mut cfg = [30, 1, 0, 126, 0, 0, 0, 0];
        if let Ok(s) = read_config() {
            for ((v, max), n) in cfg
                .iter_mut()
                .zip([3600, 1, 1, 255, 2, 4, 2, 1])
                .zip(s.split_whitespace())
            {
                if let Ok(x) = n.parse::<u32>() {
                    if x <= max {
                        *v = x;
                    }
                }
            }
        }
        let inst = GetModuleHandleW(null());
        let name = wide("KeepAwakeRust");
        let brush = BG.map(|c| CreateSolidBrush(c));
        TASKBAR.with(|t| t.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr())));
        let popup_name = wide("AwakeChoices");
        let popup_class = Class {
            style: 0,
            proc: popup_proc,
            a: 0,
            b: 0,
            instance: inst,
            icon: 0,
            cursor: LoadCursorW(0, 32512 as S),
            brush: 0,
            menu: null(),
            name: popup_name.as_ptr(),
        };
        assert_ne!(RegisterClassW(&popup_class), 0);
        let class = Class {
            style: 3,
            proc: wnd,
            a: 0,
            b: 0,
            instance: inst,
            icon: LoadIconW(inst, 1 as S),
            cursor: LoadCursorW(0, 32512 as S),
            brush: brush[1],
            menu: null(),
            name: name.as_ptr(),
        };
        assert_ne!(RegisterClassW(&class), 0);
        #[link(name = "comctl32")]
        extern "system" {
            fn InitCommonControls();
        }
        InitCommonControls();
        let mut rect = [0, 0, 464, 480];
        AdjustWindowRect(&mut rect, 0x02ca0000, 0);
        let h = CreateWindowExW(
            0,
            name.as_ptr(),
            wide("KeepAwake  v1.1.0").as_ptr(),
            0x02ca0000,
            (GetSystemMetrics(0) - 460) / 2,
            (GetSystemMetrics(1) - 455) / 2,
            rect[2] - rect[0],
            rect[3] - rect[1],
            0,
            0,
            inst,
            0,
        );
        assert_ne!(h, 0);
        let mut a = App {
            h,
            c: [0; 26],
            popup: None,
            hidden: false,
            settings: false,
            selected: Default::default(),
            items: Default::default(),
            listen: false,
            due: None,
            last: String::new(),
            custom: 126,
            lang: cfg[5] as usize,
            brush,
        };
        let fonts = [
            font(14, 400),
            font(24, 700),
            font(12, 400),
            font(15, 700),
            font(14, 700),
            font(23, 400),
        ];
        let label = "STATIC";
        let button = "BUTTON";
        let action = (button, 0x1000b);
        for (j, (class, style, x, y, w, b, t)) in [
            (label, 0x200, 89, 18, 162, 44, "KeepAwake"),
            (label, 0x200, 136, 70, 322, 30, ""),
            (label, 0x200, 38, 136, 165, 32, ""),
            ("EDIT", 0x812001, 265, 149, 89, 24, ""),
            (button, action.1, 37, 204, 220, 44, ""),
            (button, action.1, 37, 246, 212, 44, ""),
            (button, action.1, 264, 246, 164, 44, ""),
            (button, action.1, 37, 302, 210, 40, ""),
            (button, action.1, 264, 324, 164, 44, ""),
            (button, action.1, 20, 410, 158, 48, ""),
            (button, action.1, 192, 410, 252, 48, ""),
            (button, action.1, 42, 171, 380, 42, ""),
            (button, action.1, 42, 255, 380, 42, ""),
            (button, action.1, 326, 17, 118, 44, ""),
            (button, action.1, 385, 131, 46, 38, "×"),
            (label, 0x200, 24, 70, 110, 30, ""),
            (label, 0x200, 253, 23, 66, 36, "v1.1.0"),
            (label, 0x200, 39, 166, 218, 24, ""),
            (label, 0x200, 384, 145, 54, 32, ""),
            (label, 0x200, 39, 341, 218, 26, ""),
            (label, 0x200, 46, 136, 316, 32, ""),
            (label, 0x200, 46, 219, 364, 32, ""),
            ("msctls_updown32", 0xa2, 354, 149, 16, 24, ""),
            (button, action.1, 46, 304, 370, 36, ""),
            (button, action.1, 46, 344, 370, 36, ""),
        ]
        .iter()
        .copied()
        .enumerate()
        {
            let i = j + 1;
            let c = CreateWindowExW(
                0,
                wide(class).as_ptr(),
                wide(t).as_ptr(),
                0x50000000 | style,
                x,
                y,
                w,
                b,
                h,
                i as H,
                inst,
                0,
            );
            assert_ne!(c, 0);
            a.c[i] = c;
            SendMessageW(
                c,
                48,
                fonts[match i {
                    1 => 1,
                    2 | 17 | 18 | 20 => 2,
                    3 | 21 | 22 => 3,
                    16 => 4,
                    15 => 5,
                    _ => 0,
                }] as usize,
                1,
            );
        }
        a.c[0] = font(22, 400);
        SendMessageW(a.c[23], 0x469, a.c[4] as usize, 0);
        SendMessageW(a.c[23], 0x46f, 5, 3600);
        SendMessageW(a.c[23], 0x46b, 1, [0u32, 5].as_ptr() as H);
        say(a.c[4], &cfg[0].max(5).to_string());
        SendMessageW(a.c[4], 0xc5, 4, 0);
        CHECK.with(|x| {
            x.set(
                ((cfg[1] << 5) | (cfg[2] << 8) | (cfg[7] << 25)) as usize
                    | ((startup_enabled() as usize) << 24),
            )
        });
        a.keys(cfg[3].max(1));
        a.list(
            12,
            &["繁體中文", "简体中文", "English", "日本語", "한국어"],
            a.lang,
        );
        a.localize(cfg[4] as usize, cfg[6] as usize);
        a.page();
        a.refresh();
        ShowWindow(h, 5);
        let mut m: Msg = zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            if a.menu_message(&m) {
                continue;
            }
            hover(&m);
            if m.h == h && m.m == 0x8001 {
                a.command(m.w);
                continue;
            }
            if m.h == h && m.m == 0x113 {
                KillTimer(h, 1);
                if let Some(d) = a.due {
                    if Instant::now() >= d {
                        a.fire()
                    } else {
                        SetTimer(
                            h,
                            1,
                            d.saturating_duration_since(Instant::now())
                                .as_millis()
                                .max(10) as u32,
                            0,
                        );
                    }
                }
                continue;
            }
            if a.listen && matches!(m.m, 256 | 260) {
                if m.w != 27 && m.w < 256 {
                    a.keys(m.w as u32)
                }
                a.listen = false;
                a.refresh();
                continue;
            }
            if m.m == 256 || m.m == 260 {
                let id = GetDlgCtrlID(m.h) as usize;
                if matches!(id, 6 | 9 | 12 | 13) && matches!(m.w, 38 | 40 | 115) {
                    a.choose(
                        id,
                        if m.w == 115 || m.m == 260 {
                            0
                        } else if m.w == 38 {
                            -1
                        } else {
                            1
                        },
                    );
                    a.refresh();
                    continue;
                }
            }
            if IsDialogMessageW(h, &mut m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        a.dismiss();
        if a.hidden {
            tray(h, 2);
        }
        if a.save().is_err() {
            extern "system" {
                fn MessageBoxW(h: H, t: S, c: S, f: u32) -> i32;
            }
            MessageBoxW(
                0,
                wide("無法儲存設定 / Cannot save settings").as_ptr(),
                name.as_ptr(),
                48,
            );
        }
        GdipDisposeImage(logo);
        let release: unsafe extern "system" fn(H) -> u32 =
            std::mem::transmute((*(stream as *const *const H)).add(2).read());
        release(stream);
        GdiplusShutdown(token);
    }
}
