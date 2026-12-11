#![windows_subsystem = "windows"]

mod config;
mod render;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use serde::Deserialize;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::WebViewBuilder;

use crate::config::AppConfig;

enum UserEvent {
    ReloadFile,
    OpenFileDialog,
    OpenPath(PathBuf),
    OpenInExplorer,
    SaveConfig(AppConfig),
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    OpenFile,
    OpenRecent { path: String },
    Reload,
    OpenFolder,
    SaveConfig { config: AppConfig },
}

const WELCOME_MD: &str = r#"# KeonMD

**`📁 파일 → 파일 열기 (Ctrl+O)`** 또는 **`.md` 파일을 창에 드래그 앤 드롭**하면 바로 열립니다.

- 초경량 네이티브 마크다운 뷰어 *(by stardino)*
- **`⚙ 설정 (Ctrl+,)`** 에서 테마, 폰트(Pretendard / D2Coding), 글자 크기, 본문 폭, 줄 간격을 영구 저장할 수 있습니다
- **`☰ 목차 (Ctrl+B)`** 로 문서 목차를 빠르게 탐색할 수 있습니다
"#;

fn load_file_html(path: Option<&PathBuf>, cfg: &AppConfig) -> (String, String) {
    match path {
        Some(p) => {
            let title = p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| format!("{n} - KeonMD"))
                .unwrap_or_else(|| "KeonMD".to_string());
            let md = fs::read_to_string(p).unwrap_or_else(|e| {
                format!("# 파일을 열 수 없습니다\n\n`{}`\n\n오류: `{e}`", p.display())
            });
            (title, render::render_markdown_to_html(Some(p), &md, cfg))
        }
        None => (
            "KeonMD".to_string(),
            render::render_markdown_to_html(None, WELCOME_MD, cfg),
        ),
    }
}

fn dist_seg(px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let (vx, vy) = (x2 - x1, y2 - y1);
    let (wx, wy) = (px - x1, py - y1);
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 0.0 {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (px - (x1 + t * vx)).hypot(py - (y1 + t * vy))
}

fn sample_icon_px(u: f32, v: f32) -> (f32, f32, f32, f32) {
    let (left, right, top, bottom, r) = (2.0_f32, 30.0_f32, 2.0_f32, 30.0_f32, 6.5_f32);
    if u < left || u > right || v < top || v > bottom {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let dx = if u < left + r {
        (left + r) - u
    } else if u > right - r {
        u - (right - r)
    } else {
        0.0
    };
    let dy = if v < top + r {
        (top + r) - v
    } else if v > bottom - r {
        v - (bottom - r)
    } else {
        0.0
    };
    if dx.hypot(dy) > r {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let m_rad = 1.28_f32;
    let in_m = dist_seg(u, v, 6.8, 22.0, 6.8, 10.0) <= m_rad
        || dist_seg(u, v, 6.8, 10.0, 12.0, 16.4) <= m_rad
        || dist_seg(u, v, 12.0, 16.4, 17.2, 10.0) <= m_rad
        || dist_seg(u, v, 17.2, 10.0, 17.2, 22.0) <= m_rad;
    if in_m {
        return (244.0, 244.0, 245.0, 255.0);
    }
    let a_rad = 1.22_f32;
    let in_arrow = dist_seg(u, v, 23.6, 10.0, 23.6, 21.0) <= a_rad
        || dist_seg(u, v, 20.6, 18.0, 23.6, 21.6) <= a_rad
        || dist_seg(u, v, 26.6, 18.0, 23.6, 21.6) <= a_rad;
    if in_arrow {
        return (249.0, 115.0, 22.0, 255.0);
    }
    (28.0, 30.0, 33.0, 255.0)
}

fn build_window_icon() -> Option<Icon> {
    let size: usize = 32;
    let ss = 4usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let (mut sr, mut sg, mut sb, mut sa) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..ss {
                for sx in 0..ss {
                    let u = x as f32 + (sx as f32 + 0.5) / ss as f32;
                    let v = y as f32 + (sy as f32 + 0.5) / ss as f32;
                    let (r, g, b, a) = sample_icon_px(u, v);
                    sr += r * (a / 255.0);
                    sg += g * (a / 255.0);
                    sb += b * (a / 255.0);
                    sa += a;
                }
            }
            let n = (ss * ss) as f32;
            let a = sa / n;
            let (r, g, b) = if a > 0.5 {
                let scale = 255.0 / (sa / n);
                ((sr / n) * scale, (sg / n) * scale, (sb / n) * scale)
            } else {
                (0.0, 0.0, 0.0)
            };
            let idx = (y * size + x) * 4;
            rgba[idx] = r.clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = a.clamp(0.0, 255.0) as u8;
        }
    }
    Icon::from_rgba(rgba, size as u32, size as u32).ok()
}

fn main() {
    let initial_path: Option<PathBuf> = std::env::args_os().nth(1).map(PathBuf::from);
    let mut initial_cfg = AppConfig::load();
    if let Some(ref p) = initial_path {
        initial_cfg.push_recent(p);
        initial_cfg.save();
    }

    let current_path: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(initial_path.clone()));
    let current_cfg: Arc<Mutex<AppConfig>> = Arc::new(Mutex::new(initial_cfg.clone()));

    let (init_title, init_html) = load_file_html(initial_path.as_ref(), &initial_cfg);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // 백그라운드 파일 변경 감지 (500ms 간격, auto_reload가 켜져 있을 때만 동작)
    let watch_path = Arc::clone(&current_path);
    let watch_cfg = Arc::clone(&current_cfg);
    let watch_proxy = proxy.clone();
    thread::spawn(move || {
        let mut last_seen: Option<(PathBuf, SystemTime)> = None;
        loop {
            thread::sleep(Duration::from_millis(500));
            let auto_reload = watch_cfg.lock().map(|g| g.auto_reload).unwrap_or(true);
            let path_opt = watch_path.lock().ok().and_then(|g| g.clone());
            if let Some(p) = path_opt {
                if let Ok(meta) = fs::metadata(&p)
                    && let Ok(mtime) = meta.modified()
                {
                    match &last_seen {
                        Some((lp, lm)) if lp == &p && lm == &mtime => {}
                        Some((lp, _)) if lp == &p => {
                            last_seen = Some((p, mtime));
                            if auto_reload {
                                let _ = watch_proxy.send_event(UserEvent::ReloadFile);
                            }
                        }
                        _ => {
                            last_seen = Some((p, mtime));
                        }
                    }
                }
            }
        }
    });

    let window = WindowBuilder::new()
        .with_title(&init_title)
        .with_inner_size(LogicalSize::new(1160.0, 840.0))
        .with_window_icon(build_window_icon())
        .build(&event_loop)
        .expect("Failed to create window");

    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::new()
        .with_html(&init_html)
        .with_ipc_handler(move |req| {
            let body = req.body();
            if let Ok(msg) = serde_json::from_str::<IpcMessage>(body) {
                match msg {
                    IpcMessage::OpenFile => {
                        let _ = ipc_proxy.send_event(UserEvent::OpenFileDialog);
                    }
                    IpcMessage::OpenRecent { path } => {
                        let _ = ipc_proxy.send_event(UserEvent::OpenPath(PathBuf::from(path)));
                    }
                    IpcMessage::Reload => {
                        let _ = ipc_proxy.send_event(UserEvent::ReloadFile);
                    }
                    IpcMessage::OpenFolder => {
                        let _ = ipc_proxy.send_event(UserEvent::OpenInExplorer);
                    }
                    IpcMessage::SaveConfig { config } => {
                        let _ = ipc_proxy.send_event(UserEvent::SaveConfig(config));
                    }
                }
            }
        })
        .build(&window)
        .expect("Failed to create WebView2");

    let dialog_proxy = proxy.clone();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,

            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                let _ = dialog_proxy.send_event(UserEvent::OpenPath(path));
            }

            Event::UserEvent(UserEvent::OpenFileDialog) => {
                let p = dialog_proxy.clone();
                thread::spawn(move || {
                    if let Some(picked) = rfd::FileDialog::new()
                        .add_filter("Markdown", &["md", "markdown", "txt"])
                        .add_filter("모든 파일", &["*"])
                        .pick_file()
                    {
                        let _ = p.send_event(UserEvent::OpenPath(picked));
                    }
                });
            }

            Event::UserEvent(UserEvent::OpenPath(path)) => {
                if let Ok(mut guard) = current_path.lock() {
                    *guard = Some(path.clone());
                }
                let cfg_snapshot = if let Ok(mut cfg) = current_cfg.lock() {
                    cfg.push_recent(&path);
                    cfg.save();
                    cfg.clone()
                } else {
                    AppConfig::default()
                };
                let (title, html) = load_file_html(Some(&path), &cfg_snapshot);
                window.set_title(&title);
                let _ = webview.load_html(&html);
            }

            Event::UserEvent(UserEvent::ReloadFile) => {
                let path_opt = current_path.lock().ok().and_then(|g| g.clone());
                let cfg_snapshot = current_cfg
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                let (title, html) = load_file_html(path_opt.as_ref(), &cfg_snapshot);
                window.set_title(&title);
                let _ = webview.load_html(&html);
            }

            Event::UserEvent(UserEvent::OpenInExplorer) => {
                if let Some(p) = current_path.lock().ok().and_then(|g| g.clone()) {
                    let arg = format!("/select,{}", p.display());
                    let _ = Command::new("explorer.exe").arg(arg).spawn();
                }
            }

            Event::UserEvent(UserEvent::SaveConfig(mut new_cfg)) => {
                if let Ok(mut cfg) = current_cfg.lock() {
                    // 최근 파일 목록은 백엔드 기준 유지
                    new_cfg.recent_files = cfg.recent_files.clone();
                    *cfg = new_cfg;
                    cfg.save();
                }
            }

            _ => {}
        }
    });
}
