#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, Theme, WindowBuilder};
use wry::{WebContext, WebViewBuilder};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug)]
enum UserEvent {
    BackendReady(String),
    BackendFailed(String),
    BackendExited,
}

const SPLASH_HTML: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<style>
  html, body {
    margin: 0; padding: 0; height: 100%; width: 100%;
    background: radial-gradient(ellipse 80% 60% at 50% 20%, #0E344E 0%, #050E17 70%);
    color: #F4EFE6;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif;
    display: flex; align-items: center; justify-content: center;
    overflow: hidden;
  }
  .wrap { text-align: center; }
  .crest { width: 88px; height: 88px; filter: drop-shadow(0 8px 24px rgba(34,211,238,0.35)); animation: pulse 1.8s ease-in-out infinite; }
  h1 {
    margin: 18px 0 6px;
    font-family: Georgia, serif;
    letter-spacing: 0.16em;
    font-size: 1.8rem;
    background: linear-gradient(90deg, #F4EFE6, #F3D98B, #D4AF37);
    -webkit-background-clip: text; background-clip: text; color: transparent;
  }
  p { margin: 0; color: #7E97B0; font-size: 0.9rem; letter-spacing: 0.05em; }
  .bar {
    width: 220px; height: 4px; margin: 22px auto 0; border-radius: 999px;
    background: rgba(255,255,255,0.08); overflow: hidden;
  }
  .bar-in {
    height: 100%; width: 45%;
    background: linear-gradient(90deg, #14B8A6, #22D3EE, #D4AF37);
    border-radius: 999px;
    animation: slide 1.1s ease-in-out infinite alternate;
  }
  @keyframes slide { from { transform: translateX(-10%); } to { transform: translateX(135%); } }
  @keyframes pulse { 0%,100% { transform: scale(1); } 50% { transform: scale(1.04); } }
</style>
</head>
<body>
  <div class="wrap">
    <svg class="crest" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="gBg" x1="8" y1="4" x2="56" y2="60" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#050E17"/><stop offset="100%" stop-color="#0E4D64"/>
        </linearGradient>
        <linearGradient id="gGold" x1="8" y1="6" x2="56" y2="58" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#F3D98B"/><stop offset="50%" stop-color="#D4AF37"/><stop offset="100%" stop-color="#9A7218"/>
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="60" height="60" rx="14" fill="url(#gBg)" stroke="url(#gGold)" stroke-width="1.8"/>
      <path d="M30.2 19 L33.8 19 L33.5 52.5 L30.5 52.5 Z" fill="url(#gGold)"/>
      <path d="M32 9.5 L35.8 18.2 L33.4 17.1 L32 20.4 L30.6 17.1 L28.2 18.2 Z" fill="url(#gGold)"/>
      <path d="M18.2 13.8 L22.1 19.8 L19.6 19.6 C19.4 26.8 23.1 32.5 31.2 33.4 L31.2 36.8 C20.8 36 16.1 28.8 16.5 19.3 L14.4 20.1 Z" fill="url(#gGold)"/>
      <path d="M45.8 13.8 L49.6 20.1 L47.5 19.3 C47.9 28.8 43.2 36 32.8 36.8 L32.8 33.4 C40.9 32.5 44.6 26.8 44.4 19.6 L41.9 19.8 Z" fill="url(#gGold)"/>
      <rect x="26.2" y="34.2" width="11.6" height="3.2" rx="1.4" fill="url(#gGold)"/>
      <polygon points="32,33.6 34.1,35.8 32,38 29.9,35.8" fill="#22D3EE"/>
      <path d="M6 48.2 C15.5 44.7 23.8 45.4 32 49.2 C40.4 53.1 48.8 52.1 55.4 46.9" fill="none" stroke="#22D3EE" stroke-width="2.2" stroke-linecap="round"/>
    </svg>
    <h1>POSEIDON</h1>
    <p>Acordando o motor Blood no Olimpo…</p>
    <div class="bar"><div class="bar-in"></div></div>
  </div>
</body>
</html>"##;

fn pick_free_port(preferred: Option<u16>) -> u16 {
    if let Some(p) = preferred {
        if let Ok(l) = TcpListener::bind(("127.0.0.1", p)) {
            drop(l);
            return p;
        }
    }
    if let Ok(l) = TcpListener::bind(("127.0.0.1", 0)) {
        if let Ok(addr) = l.local_addr() {
            let p = addr.port();
            drop(l);
            return p;
        }
    }
    19090
}

fn find_poseidon_binary() -> Option<PathBuf> {
    let exe_name = if cfg!(windows) { "poseidon.exe" } else { "poseidon" };

    if let Ok(current_exe) = env::current_exe() {
        if let Some(dir) = current_exe.parent() {
            // 1. Sibling binary (installed %LOCALAPPDATA%\Poseidon\poseidon.exe or dist/)
            let sibling = dir.join(exe_name);
            if sibling.is_file() {
                return Some(sibling);
            }
            // 2. Repo layout: desktop/target/release/PoseidonDesktop.exe -> target/poseidon.exe
            if let Some(repo_root) = dir.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
                let repo_bin = repo_root.join("target").join(exe_name);
                if repo_bin.is_file() {
                    return Some(repo_bin);
                }
            }
        }
    }

    if let Ok(cwd) = env::current_dir() {
        let local_bin = cwd.join("target").join(exe_name);
        if local_bin.is_file() {
            return Some(local_bin);
        }
    }

    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        let installed = PathBuf::from(local_app).join("Poseidon").join(exe_name);
        if installed.is_file() {
            return Some(installed);
        }
    }

    if let Ok(path_var) = env::var("PATH") {
        for entry in env::split_paths(&path_var) {
            let cand = entry.join(exe_name);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }

    None
}

fn probe_health(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(250),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(350)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(350)));
    if stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 512];
    match stream.read(&mut buf) {
        Ok(n) if n > 0 => {
            let text = String::from_utf8_lossy(&buf[..n]);
            text.contains("200 OK") && text.contains("\"ok\":true")
        }
        _ => false,
    }
}

fn webview_data_dir() -> PathBuf {
    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        return PathBuf::from(local_app).join("Poseidon").join("webview2-data");
    }
    if let Ok(home) = env::var("USERPROFILE").or_else(|_| env::var("HOME")) {
        return PathBuf::from(home).join(".poseidon").join("webview2-data");
    }
    env::temp_dir().join("poseidon-webview2-data")
}

/// Generates a crisp 64x64 RGBA Aquatic-Olympian Trident icon for the native window & taskbar.
fn build_trident_icon() -> Option<Icon> {
    let w: i32 = 64;
    let h: i32 = 64;
    let mut rgba = vec![0u8; (w * h * 4) as usize];

    let set_px = |buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: u8| {
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        let idx = ((y * w + x) * 4) as usize;
        buf[idx] = r;
        buf[idx + 1] = g;
        buf[idx + 2] = b;
        buf[idx + 3] = a;
    };

    // 1. Rounded abyssal-ocean medallion with gilded gold rim
    let r_corner: f32 = 13.0;
    for y in 0..h {
        for x in 0..w {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let dx = (fx - 32.0).abs() - (30.0 - r_corner);
            let dy = (fy - 32.0).abs() - (30.0 - r_corner);
            let dist = (dx.max(0.0).hypot(dy.max(0.0))) + dx.max(dy).min(0.0) - r_corner;
            if dist <= 0.0 {
                if dist >= -2.4 {
                    // Gilded gold border
                    set_px(&mut rgba, x, y, 224, 187, 74, 255);
                } else {
                    // Deep ocean gradient
                    let t = (fx + fy) / 128.0;
                    let cr = (6.0 + t * 8.0) as u8;
                    let cg = (19.0 + t * 58.0) as u8;
                    let cb = (31.0 + t * 69.0) as u8;
                    set_px(&mut rgba, x, y, cr, cg, cb, 255);
                }
            }
        }
    }

    // 2. Central golden shaft & spearhead
    for y in 16..=51 {
        for x in 30..=33 {
            set_px(&mut rgba, x, y, 240, 206, 98, 255);
        }
    }
    for y in 9..=18 {
        let half = ((y - 9) as f32 * 0.55) as i32;
        for x in (32 - half)..=(32 + half) {
            set_px(&mut rgba, x, y, 246, 220, 132, 255);
        }
    }

    // 3. Left & right Olympian curved prongs
    for y in 14..=35 {
        let t = (y - 14) as f32 / 21.0;
        let curve = (t * t) * 14.0;
        let lx = (17.5 + curve) as i32;
        let rx = (46.5 - curve) as i32;
        for dx in -1..=1 {
            set_px(&mut rgba, lx + dx, y, 232, 194, 82, 255);
            set_px(&mut rgba, rx + dx, y, 232, 194, 82, 255);
        }
    }
    // Prong tips
    for y in 12..=18 {
        let half = ((y - 12) / 2) as i32;
        for dx in -half..=half {
            set_px(&mut rgba, 18 + dx, y, 246, 220, 132, 255);
            set_px(&mut rgba, 46 + dx, y, 246, 220, 132, 255);
        }
    }
    // Crossbar & Aegean cyan gem
    for y in 33..=36 {
        for x in 24..=39 {
            set_px(&mut rgba, x, y, 212, 175, 55, 255);
        }
    }
    for dy in -2i32..=2i32 {
        let span = 2 - dy.abs();
        for dx in -span..=span {
            set_px(&mut rgba, 32 + dx, 35 + dy, 34, 211, 238, 255);
        }
    }

    // 4. Aegean wave crest across lower medallion
    for x in 7..=56 {
        let phase = (x as f32 - 7.0) / 49.0 * std::f32::consts::TAU;
        let wy = (48.5 - phase.sin() * 2.8) as i32;
        for dy in -1..=1 {
            set_px(&mut rgba, x, wy + dy, 34, 211, 238, 255);
        }
    }

    Icon::from_rgba(rgba, w as u32, h as u32).ok()
}

#[cfg(windows)]
fn apply_olympian_win32_titlebar(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

    let hwnd = window.hwnd() as HWND;
    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            20,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        // DWMWA_BORDER_COLOR = 34 (BGR for #D4AF37 Olympian Gold)
        let border_bgr: u32 = 0x0037_AFD4;
        let _ = DwmSetWindowAttribute(
            hwnd,
            34,
            &border_bgr as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        // DWMWA_CAPTION_COLOR = 35 (BGR for #050E17 Abyssal Ocean)
        let caption_bgr: u32 = 0x0017_0E05;
        let _ = DwmSetWindowAttribute(
            hwnd,
            35,
            &caption_bgr as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        // DWMWA_TEXT_COLOR = 36 (BGR for #F3D98B Gilded Marble)
        let text_bgr: u32 = 0x008B_D9F3;
        let _ = DwmSetWindowAttribute(
            hwnd,
            36,
            &text_bgr as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(windows))]
fn apply_olympian_win32_titlebar(_window: &tao::window::Window) {}

fn parse_cli_args() -> (Option<u16>, Option<String>) {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut port: Option<u16> = None;
    let mut provider: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--port" && i + 1 < args.len() {
            port = args[i + 1].parse::<u16>().ok();
            i += 2;
            continue;
        }
        if args[i] == "--provider" && i + 1 < args.len() {
            provider = Some(args[i + 1].clone());
            i += 2;
            continue;
        }
        i += 1;
    }
    (port, provider)
}

fn kill_sidecar(child_slot: &Arc<Mutex<Option<Child>>>) {
    if let Ok(mut guard) = child_slot.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn error_html(detail: &str) -> String {
    let escaped = detail
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r##"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8"><style>
        body {{ margin:0; height:100vh; display:flex; align-items:center; justify-content:center;
        background:#050E17; color:#F4EFE6; font-family:Segoe UI,system-ui,sans-serif; padding:24px; }}
        .card {{ max-width:560px; background:#091929; border:1px solid #FB7185; border-radius:16px; padding:24px; }}
        h2 {{ margin:0 0 10px; color:#FDA4AF; font-family:Georgia,serif; }}
        code {{ display:block; margin-top:12px; padding:10px; border-radius:8px; background:#050E17; color:#67E8F9; font-size:13px; white-space:pre-wrap; }}
        </style></head><body><div class="card"><h2>Ψ Falha ao iniciar o Poseidon</h2><p>Não foi possível iniciar o motor local <code>poseidon.exe</code>:</p><code>{escaped}</code></div></body></html>"##
    )
}

fn main() {
    let (preferred_port, provider_opt) = parse_cli_args();
    let port = pick_free_port(preferred_port);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("Ψ Poseidon · Olympus Fleet Console")
        .with_inner_size(LogicalSize::new(1380.0, 880.0))
        .with_min_inner_size(LogicalSize::new(960.0, 620.0))
        .with_theme(Some(Theme::Dark));

    if let Some(icon) = build_trident_icon() {
        wb = wb.with_window_icon(Some(icon));
    }

    let window = wb.build(&event_loop).expect("failed to create native Poseidon window");
    apply_olympian_win32_titlebar(&window);

    let data_dir = webview_data_dir();
    let _ = std::fs::create_dir_all(&data_dir);
    let mut web_context = WebContext::new(Some(data_dir));

    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_html(SPLASH_HTML)
        .with_background_color((5, 14, 23, 255))
        .with_new_window_req_handler(|url| {
            // Allow only http/https external previews to open in user's browser
            if url.starts_with("http://") || url.starts_with("https://") {
                #[cfg(windows)]
                {
                    let _ = Command::new("cmd.exe")
                        .args(["/d", "/c", "start", "", &url])
                        .creation_flags(CREATE_NO_WINDOW)
                        .spawn();
                }
            }
            false
        })
        .build(&window)
        .expect("failed to initialize native WebView2 inside Poseidon window");

    let sidecar: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
    let sidecar_bg = Arc::clone(&sidecar);

    thread::spawn(move || {
        let Some(bin) = find_poseidon_binary() else {
            let _ = proxy.send_event(UserEvent::BackendFailed(
                "Executável poseidon.exe não encontrado. Compile com: pwsh -File scripts/build.ps1 -SkipLint".to_string(),
            ));
            return;
        };

        let mut cmd = Command::new(&bin);
        cmd.arg("app")
            .arg("--no-window")
            .arg("--port")
            .arg(port.to_string());
        if let Some(prov) = provider_opt {
            cmd.arg("--provider").arg(prov);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let _ = proxy.send_event(UserEvent::BackendFailed(format!(
                    "Erro ao executar {}: {e}",
                    bin.display()
                )));
                return;
            }
        };

        if let Ok(mut guard) = sidecar_bg.lock() {
            *guard = Some(child);
        }

        // Wait up to 8s for Blood control plane to bind 127.0.0.1:<port>
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut ready = false;
        while Instant::now() < deadline {
            if probe_health(port) {
                ready = true;
                break;
            }
            thread::sleep(Duration::from_millis(80));
        }

        if !ready {
            let _ = proxy.send_event(UserEvent::BackendFailed(format!(
                "O motor Blood ({}) não respondeu em http://127.0.0.1:{port}/health dentro de 8s.",
                bin.display()
            )));
            return;
        }

        let _ = proxy.send_event(UserEvent::BackendReady(format!("http://127.0.0.1:{port}/")));

        // Watch sidecar process so clicking "Encerrar App" in UI closes the native window cleanly!
        loop {
            thread::sleep(Duration::from_millis(450));
            let exited = if let Ok(mut guard) = sidecar_bg.lock() {
                if let Some(ref mut c) = *guard {
                    matches!(c.try_wait(), Ok(Some(_)))
                } else {
                    true
                }
            } else {
                true
            };
            if exited {
                let _ = proxy.send_event(UserEvent::BackendExited);
                break;
            }
        }
    });

    let sidecar_exit = Arc::clone(&sidecar);
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::BackendReady(url)) => {
                let _ = webview.load_url(&url);
            }
            Event::UserEvent(UserEvent::BackendFailed(msg)) => {
                let _ = webview.load_html(&error_html(&msg));
            }
            Event::UserEvent(UserEvent::BackendExited) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                kill_sidecar(&sidecar_exit);
                *control_flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => {
                kill_sidecar(&sidecar_exit);
            }
            _ => {}
        }
    });
}
