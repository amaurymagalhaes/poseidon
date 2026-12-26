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
    background: #F6F5F1;
    color: #163643;
    font-family: "Segoe UI Variable Text", "Segoe UI", -apple-system, system-ui, sans-serif;
    display: flex; align-items: center; justify-content: center;
    overflow: hidden;
  }
  .wrap { text-align: center; }
  .crest { width: 68px; height: 68px; margin: 0 auto; }
  h1 {
    margin: 16px 0 4px;
    font-size: 1.5rem;
    font-weight: 650;
    letter-spacing: -0.03em;
    color: #163643;
  }
  p { margin: 0; color: #556B73; font-size: 0.88rem; }
  .bar {
    width: 180px; height: 3px; margin: 18px auto 0; border-radius: 999px;
    background: #E4E1D9; overflow: hidden;
  }
  .bar-in {
    height: 100%; width: 42%;
    background: #163643;
    border-radius: 999px;
    animation: slide 1s ease-in-out infinite alternate;
  }
  @keyframes slide { from { transform: translateX(-10%); } to { transform: translateX(140%); } }
</style>
</head>
<body>
  <div class="wrap">
    <svg class="crest" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="60" height="60" rx="14" fill="#EFECE6" stroke="#163643" stroke-width="2.2"/>
      <g fill="#163643" transform="translate(15, 9)">
        <path d="M12 7 19 0v46h-5V7ZM0 15l7-7v29L2 26V15Zm27 0 7-7v18l-5 11V15Z"/>
      </g>
    </svg>
    <h1>Poseidon</h1>
    <p>Iniciando motor local…</p>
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

/// Generates a crisp 64x64 RGBA Cycladic Alabaster & Aegean Petrol geometric Trident icon.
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

    // 1. Rounded warm alabaster medallion (#F4F3EF) with Aegean petrol border (#163643)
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
                    set_px(&mut rgba, x, y, 22, 54, 67, 255);
                } else {
                    set_px(&mut rgba, x, y, 244, 243, 239, 255);
                }
            }
        }
    }

    // 2. Razor-sharp geometric Aegean petrol (#163643) angular trident (matching Fresco Cicládico)
    // Center shaft (x=30..34, y=10..53) with angled spearhead
    for y in 16..=53 {
        for x in 30..=34 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    for y in 9..=16 {
        let start_x = 34 - (y - 9);
        for x in start_x.max(27)..=34 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    // Left angular prong (x=17..22, y=17..42, chamfered top & bottom)
    for y in 23..=36 {
        for x in 17..=22 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    for y in 17..=23 {
        let start_x = 22 - (y - 17);
        for x in start_x.max(15)..=22 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    for y in 37..=44 {
        let inset = (y - 36) / 2;
        for x in (17 + inset)..=22 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    // Right angular prong (x=42..47, y=17..42)
    for y in 23..=36 {
        for x in 42..=47 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    for y in 17..=23 {
        let start_x = 47 - (y - 17);
        for x in start_x.max(41)..=47 {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
        }
    }
    for y in 37..=44 {
        let inset = (y - 36) / 2;
        for x in 42..=(47 - inset) {
            set_px(&mut rgba, x, y, 22, 54, 67, 255);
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
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20 (0 = crisp Light Fresco mode)
        let dark: i32 = 0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            20,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        // DWMWA_BORDER_COLOR = 34 (BGR for #E0DDD5 Hairline Limestone)
        let border_bgr: u32 = 0x00D5_DDE0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            34,
            &border_bgr as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        // DWMWA_CAPTION_COLOR = 35 (BGR for #EFECE6 Warm Limestone matching sidebar)
        let caption_bgr: u32 = 0x00E6_ECEF;
        let _ = DwmSetWindowAttribute(
            hwnd,
            35,
            &caption_bgr as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        // DWMWA_TEXT_COLOR = 36 (BGR for #163643 Deep Aegean Petrol ink)
        let text_bgr: u32 = 0x0043_3616;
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
        .with_title("Poseidon")
        .with_inner_size(LogicalSize::new(1360.0, 860.0))
        .with_min_inner_size(LogicalSize::new(980.0, 640.0))
        .with_theme(Some(Theme::Light));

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
        .with_background_color((246, 245, 241, 255))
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
