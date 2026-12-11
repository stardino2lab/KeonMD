use std::path::Path;
use pulldown_cmark::{Options, Parser, html};

use crate::config::AppConfig;

pub fn render_markdown_to_html(path: Option<&Path>, markdown: &str, config: &AppConfig) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    opts.insert(Options::ENABLE_GFM);

    let parser = Parser::new_ext(markdown, opts);
    let mut body_html = String::with_capacity(markdown.len() * 2);
    html::push_html(&mut body_html, parser);

    let file_name = path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("KeonMD");
    let escaped_name = escape_html(file_name);
    let has_file = path.is_some();

    let cfg_json = serde_json::to_string(config)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");

    format!(
        r#"<!DOCTYPE html>
<html lang="ko">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{escaped_name}</title>
<link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect x='2' y='2' width='28' height='28' rx='6.5' fill='%231c1e21'/%3E%3Cpath d='M6.8 22V10l5.2 6.4L17.2 10v12' fill='none' stroke='%23f4f4f5' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'/%3E%3Cpath d='M23.6 10v11.2M20.6 18l3 3.6 3-3.6' fill='none' stroke='%23f97316' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E" />
<link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/orioncactus/pretendard@v1.3.9/dist/web/variable/pretendardvariable-dynamic-subset.min.css" />
<link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/wan2land/d2coding/d2coding-full.css" />
<style>
  :root {{
    --bg: #ffffff;
    --bg-canvas: #f8f9fb;
    --bg-topbar: rgba(255, 255, 255, 0.85);
    --bg-panel: #ffffff;
    --bg-code: #f4f6f9;
    --bg-code-head: #ebeef3;
    --bg-hover: rgba(15, 23, 42, 0.055);
    --text: #18181b;
    --text-sub: #3f3f46;
    --text-muted: #71717a;
    --border: #e4e4e7;
    --border-soft: #f0f0f3;
    --accent: #2563eb;
    --accent-soft: rgba(37, 99, 235, 0.10);
    --quote-bar: #cbd5e1;
    --important-bar: #7c3aed;
    --important-bg: rgba(124, 58, 237, 0.06);
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.04);
    --shadow-lg: 0 12px 32px rgba(0, 0, 0, 0.12), 0 2px 6px rgba(0, 0, 0, 0.06);
    --font-size: 15.5px;
    --max-width: 840px;
    --line-height: 1.78;
    --font-sans: "Pretendard Variable", "Pretendard", -apple-system, BlinkMacSystemFont, "Segoe UI", "Malgun Gothic", sans-serif;
    --font-mono: "D2Coding", "D2Coding ligature", "Cascadia Code", "Consolas", monospace;
  }}
  [data-theme="dark"] {{
    --bg: #111318;
    --bg-canvas: #0c0e12;
    --bg-topbar: rgba(17, 19, 24, 0.85);
    --bg-panel: #161920;
    --bg-code: #171a21;
    --bg-code-head: #1e222b;
    --bg-hover: rgba(255, 255, 255, 0.065);
    --text: #eceef2;
    --text-sub: #c9ced8;
    --text-muted: #868e9c;
    --border: #252a34;
    --border-soft: #1d212a;
    --accent: #60a5fa;
    --accent-soft: rgba(96, 165, 250, 0.14);
    --quote-bar: #374151;
    --important-bar: #a78bfa;
    --important-bg: rgba(167, 139, 250, 0.10);
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.35);
    --shadow-lg: 0 16px 40px rgba(0, 0, 0, 0.55);
  }}

  * {{ box-sizing: border-box; }}
  html {{ scroll-behavior: smooth; }}
  html, body {{
    margin: 0;
    padding: 0;
    background: var(--bg);
    color: var(--text);
    font-family: var(--font-sans);
    font-size: var(--font-size);
    line-height: var(--line-height);
    letter-spacing: -0.014em;
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
  }}

  ::-webkit-scrollbar {{ width: 8px; height: 8px; }}
  ::-webkit-scrollbar-track {{ background: transparent; }}
  ::-webkit-scrollbar-thumb {{ background: var(--border); border-radius: 99px; }}
  ::-webkit-scrollbar-thumb:hover {{ background: var(--text-muted); }}

  /* 읽기 진행률 바 */
  .progress-bar {{
    position: fixed;
    top: 0;
    left: 0;
    height: 2px;
    width: 0%;
    background: linear-gradient(90deg, var(--accent), #8b5cf6);
    z-index: 120;
    transition: width 0.08s linear;
  }}

  /* 상단바 */
  .topbar {{
    position: sticky;
    top: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 48px;
    padding: 0 14px;
    background: var(--bg-topbar);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    border-bottom: 1px solid var(--border);
    user-select: none;
  }}
  .topbar-left, .topbar-actions {{
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
  }}
  .file-pill {{
    display: inline-flex;
    align-items: center;
    gap: 7px;
    margin-left: 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .file-dot {{
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    flex-shrink: 0;
  }}
  .btn {{
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 30px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 7px;
    background: transparent;
    color: var(--text-muted);
    font-family: var(--font-sans);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.14s, color 0.14s;
  }}
  .btn:hover {{ background: var(--bg-hover); color: var(--text); }}
  .btn.active {{ background: var(--accent-soft); color: var(--accent); }}
  .divider-v {{
    width: 1px;
    height: 16px;
    background: var(--border);
    margin: 0 4px;
  }}

  /* 파일 드롭다운 메뉴 */
  .menu-wrap {{ position: relative; }}
  .dropdown {{
    position: absolute;
    top: 38px;
    left: 0;
    width: 264px;
    background: var(--bg-panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: var(--shadow-lg);
    padding: 6px;
    z-index: 90;
    display: none;
  }}
  .dropdown.open {{ display: block; }}
  .menu-item {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    border: none;
    background: transparent;
    color: var(--text);
    font-family: var(--font-sans);
    font-size: 13px;
    padding: 7px 10px;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
  }}
  .menu-item:hover:not(:disabled) {{ background: var(--bg-hover); }}
  .menu-item:disabled {{ opacity: 0.42; cursor: default; }}
  .menu-shortcut {{
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
  }}
  .menu-sep {{
    height: 1px;
    background: var(--border-soft);
    margin: 5px 4px;
  }}
  .menu-section-label {{
    font-size: 11px;
    font-weight: 700;
    color: var(--text-muted);
    padding: 4px 10px 3px;
    letter-spacing: 0.04em;
  }}
  .recent-item {{
    display: block;
    width: 100%;
    border: none;
    background: transparent;
    color: var(--text-sub);
    font-family: var(--font-sans);
    font-size: 12.5px;
    padding: 6px 10px;
    border-radius: 6px;
    cursor: pointer;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }}
  .recent-item:hover {{ background: var(--bg-hover); color: var(--accent); }}
  .recent-empty {{
    font-size: 12px;
    color: var(--text-muted);
    padding: 6px 10px;
  }}

  /* 설정 슬라이드 드로어 */
  .drawer-backdrop {{
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.35);
    z-index: 95;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.18s;
  }}
  .drawer-backdrop.open {{ opacity: 1; pointer-events: auto; }}
  .drawer {{
    position: fixed;
    top: 0;
    right: 0;
    width: 340px;
    max-width: 92vw;
    height: 100vh;
    background: var(--bg-panel);
    border-left: 1px solid var(--border);
    box-shadow: var(--shadow-lg);
    z-index: 100;
    transform: translateX(100%);
    transition: transform 0.2s cubic-bezier(0.22, 1, 0.36, 1);
    display: flex;
    flex-direction: column;
  }}
  .drawer.open {{ transform: translateX(0); }}
  .drawer-head {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 18px;
    border-bottom: 1px solid var(--border);
    user-select: none;
  }}
  .drawer-title {{ font-size: 15px; font-weight: 700; color: var(--text); }}
  .drawer-body {{
    flex: 1;
    overflow-y: auto;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }}
  .field {{
    display: flex;
    flex-direction: column;
    gap: 7px;
  }}
  .field-row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }}
  .field-label {{
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
  }}
  .field-hint {{
    font-size: 11.5px;
    color: var(--text-muted);
  }}
  .seg {{
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: 1fr;
    background: var(--bg-canvas);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 3px;
    gap: 2px;
  }}
  .seg button {{
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-family: var(--font-sans);
    font-size: 12px;
    font-weight: 500;
    padding: 6px 4px;
    border-radius: 6px;
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
  }}
  .seg button.active {{
    background: var(--bg-panel);
    color: var(--accent);
    font-weight: 650;
    box-shadow: var(--shadow-sm);
  }}
  select.ctrl-select {{
    width: 100%;
    height: 34px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg-canvas);
    color: var(--text);
    font-family: var(--font-sans);
    font-size: 13px;
    outline: none;
  }}
  select.ctrl-select:focus {{ border-color: var(--accent); }}
  input[type="range"].ctrl-range {{
    width: 100%;
    accent-color: var(--accent);
    cursor: pointer;
  }}
  .switch {{
    position: relative;
    width: 40px;
    height: 22px;
    flex-shrink: 0;
  }}
  .switch input {{ opacity: 0; width: 0; height: 0; }}
  .slider {{
    position: absolute;
    inset: 0;
    background: var(--border);
    border-radius: 99px;
    cursor: pointer;
    transition: background 0.16s;
  }}
  .slider::before {{
    content: "";
    position: absolute;
    width: 16px;
    height: 16px;
    left: 3px;
    top: 3px;
    border-radius: 50%;
    background: #ffffff;
    transition: transform 0.16s;
  }}
  .switch input:checked + .slider {{ background: var(--accent); }}
  .switch input:checked + .slider::before {{ transform: translateX(18px); }}

  /* 메인 레이아웃 */
  .layout {{
    display: flex;
    min-height: calc(100vh - 48px);
  }}
  .toc {{
    width: 268px;
    flex-shrink: 0;
    position: sticky;
    top: 48px;
    height: calc(100vh - 48px);
    overflow-y: auto;
    padding: 22px 14px 32px;
    border-right: 1px solid var(--border);
    background: var(--bg-canvas);
    font-size: 13px;
  }}
  .toc.hidden {{ display: none; }}
  .toc-title {{
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    margin: 0 0 12px 10px;
  }}
  .toc a {{
    display: block;
    padding: 5px 10px;
    border-radius: 6px;
    color: var(--text-muted);
    text-decoration: none;
    line-height: 1.45;
    margin-bottom: 2px;
    border-left: 2px solid transparent;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
  }}
  .toc a:hover {{ color: var(--text); background: var(--bg-hover); }}
  .toc a.active {{
    color: var(--accent);
    background: var(--accent-soft);
    border-left-color: var(--accent);
    font-weight: 600;
  }}
  .toc a.lv1 {{ font-weight: 700; color: var(--text); }}
  .toc a.lv2 {{ padding-left: 14px; font-weight: 600; }}
  .toc a.lv3 {{ padding-left: 26px; font-size: 12.5px; }}

  .content-wrap {{
    flex: 1;
    min-width: 0;
    padding: 44px 56px 96px;
  }}
  article.markdown-body {{
    max-width: var(--max-width);
    margin: 0 auto;
    word-break: keep-all;
    overflow-wrap: break-word;
  }}

  /* 타이포그래피 */
  h1, h2, h3, h4 {{
    color: var(--text);
    font-weight: 700;
    letter-spacing: -0.025em;
    line-height: 1.32;
    scroll-margin-top: 68px;
  }}
  h1 {{ font-size: 2em; margin: 0 0 0.8em; padding-bottom: 0.45em; border-bottom: 1px solid var(--border); }}
  h2 {{ font-size: 1.42em; margin: 2.1em 0 0.7em; padding-bottom: 0.32em; border-bottom: 1px solid var(--border-soft); }}
  h3 {{ font-size: 1.15em; margin: 1.5em 0 0.5em; }}
  p {{ margin: 0.72em 0; color: var(--text-sub); }}
  strong {{ color: var(--text); font-weight: 650; }}
  a {{ color: var(--accent); text-decoration: none; border-bottom: 1px solid transparent; }}
  a:hover {{ border-bottom-color: var(--accent); }}
  hr {{ border: none; border-top: 1px solid var(--border); margin: 2.2em 0; }}
  ul, ol {{ padding-left: 1.55em; margin: 0.65em 0; color: var(--text-sub); }}
  li {{ margin: 0.32em 0; }}
  li::marker {{ color: var(--text-muted); }}

  /* 코드 (D2Coding) */
  code {{
    font-family: var(--font-mono);
    font-size: 0.88em;
    background: var(--bg-code);
    color: var(--text);
    padding: 0.16em 0.44em;
    border-radius: 5px;
    border: 1px solid var(--border-soft);
  }}
  .code-card {{
    margin: 1.15em 0;
    border: 1px solid var(--border);
    border-radius: 10px;
    overflow: hidden;
    background: var(--bg-code);
    box-shadow: var(--shadow-sm);
  }}
  .code-header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 34px;
    padding: 0 12px 0 14px;
    background: var(--bg-code-head);
    border-bottom: 1px solid var(--border);
    user-select: none;
  }}
  .code-lang {{
    font-family: var(--font-mono);
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-muted);
    text-transform: lowercase;
  }}
  .copy-btn {{
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-family: var(--font-sans);
    font-size: 11.5px;
    font-weight: 500;
    padding: 3px 8px;
    border-radius: 5px;
    cursor: pointer;
  }}
  .copy-btn:hover {{ background: var(--bg-hover); color: var(--text); }}
  .code-card pre {{
    margin: 0;
    padding: 14px 16px;
    overflow-x: auto;
    line-height: 1.6;
    background: transparent;
    border: none;
  }}
  .code-card pre code {{
    background: transparent;
    border: none;
    padding: 0;
    font-size: 0.89em;
    font-family: var(--font-mono);
  }}

  /* 인용문 & Alert */
  blockquote {{
    margin: 1.1em 0;
    padding: 0.85em 1.15em;
    border-left: 3.5px solid var(--quote-bar);
    background: var(--bg-canvas);
    border-radius: 0 8px 8px 0;
    color: var(--text-muted);
  }}
  blockquote.markdown-alert-important {{
    border-left-color: var(--important-bar);
    background: var(--important-bg);
    color: var(--text);
  }}
  blockquote p {{ color: inherit; }}
  blockquote p:first-child {{ margin-top: 0; }}
  blockquote p:last-child {{ margin-bottom: 0; }}

  /* 테이블 */
  .table-wrap {{
    margin: 1.2em 0;
    border: 1px solid var(--border);
    border-radius: 10px;
    overflow-x: auto;
    box-shadow: var(--shadow-sm);
  }}
  table {{ width: 100%; border-collapse: collapse; font-size: 0.93em; }}
  th, td {{ padding: 10px 14px; text-align: left; border-bottom: 1px solid var(--border-soft); }}
  th {{ background: var(--bg-canvas); font-weight: 650; color: var(--text); border-bottom: 1px solid var(--border); white-space: nowrap; }}
  tr:last-child td {{ border-bottom: none; }}
  tbody tr:hover td {{ background: var(--bg-hover); }}
  img {{ max-width: 100%; border-radius: 8px; }}

  @media (max-width: 920px) {{
    .toc {{ display: none; }}
    .content-wrap {{ padding: 28px 22px 64px; }}
  }}
  @media print {{
    .topbar, .toc, .progress-bar, .drawer, .drawer-backdrop, .copy-btn {{ display: none !important; }}
    .content-wrap {{ padding: 0 !important; }}
    article.markdown-body {{ max-width: 100% !important; }}
  }}
</style>
</head>
<body>
  <div class="progress-bar" id="progressBar"></div>

  <header class="topbar">
    <div class="topbar-left">
      <div class="menu-wrap">
        <button class="btn" id="btnFileMenu" title="파일 메뉴">📁 파일 ▾</button>
        <div class="dropdown" id="fileDropdown">
          <button class="menu-item" id="miOpen"><span>파일 열기...</span><span class="menu-shortcut">Ctrl+O</span></button>
          <button class="menu-item" id="miReload"><span>새로고침</span><span class="menu-shortcut">F5</span></button>
          <button class="menu-item" id="miFolder" {folder_disabled}><span>탐색기에서 폴더 열기</span></button>
          <button class="menu-item" id="miPrint"><span>인쇄 / PDF 저장</span><span class="menu-shortcut">Ctrl+P</span></button>
          <div class="menu-sep"></div>
          <div class="menu-section-label">최근 연 파일</div>
          <div id="recentList"></div>
        </div>
      </div>
      <button class="btn" id="btnToc" title="목차 토글 (Ctrl+B)">☰ 목차</button>
      <span class="divider-v"></span>
      <span class="file-pill"><span class="file-dot"></span>{escaped_name}</span>
    </div>
    <div class="topbar-actions">
      <button class="btn" id="btnDec" title="글자 작게">A−</button>
      <button class="btn" id="btnReset" title="기본 크기">100%</button>
      <button class="btn" id="btnInc" title="글자 크게">A+</button>
      <span class="divider-v"></span>
      <button class="btn" id="btnTheme" title="다크/라이트 전환">🌙 다크</button>
      <button class="btn" id="btnSettings" title="설정 (Ctrl+,)">⚙ 설정</button>
    </div>
  </header>

  <div class="drawer-backdrop" id="drawerBackdrop"></div>
  <aside class="drawer" id="settingsDrawer">
    <div class="drawer-head">
      <span class="drawer-title">⚙ 설정</span>
      <button class="btn" id="btnCloseSettings">✕</button>
    </div>
    <div class="drawer-body">
      <div class="field">
        <span class="field-label">테마</span>
        <div class="seg" id="segTheme">
          <button data-val="auto">시스템</button>
          <button data-val="light">라이트</button>
          <button data-val="dark">다크</button>
        </div>
      </div>

      <div class="field">
        <span class="field-label">본문 폰트</span>
        <select class="ctrl-select" id="selBodyFont">
          <option value="pretendard">Pretendard (기본)</option>
          <option value="malgun">맑은 고딕</option>
          <option value="system">시스템 기본</option>
        </select>
      </div>

      <div class="field">
        <span class="field-label">코드 폰트</span>
        <select class="ctrl-select" id="selCodeFont">
          <option value="d2coding">D2Coding (기본)</option>
          <option value="cascadia">Cascadia Code</option>
          <option value="consolas">Consolas</option>
        </select>
      </div>

      <div class="field">
        <div class="field-row">
          <span class="field-label">글자 크기</span>
          <span class="field-hint" id="lblFontSize">15.5px</span>
        </div>
        <input class="ctrl-range" type="range" id="rngFontSize" min="12" max="24" step="0.5" />
      </div>

      <div class="field">
        <span class="field-label">본문 폭</span>
        <div class="seg" id="segWidth">
          <button data-val="720px">좁게</button>
          <button data-val="840px">보통</button>
          <button data-val="1080px">넓게</button>
          <button data-val="100%">전체</button>
        </div>
      </div>

      <div class="field">
        <span class="field-label">줄 간격</span>
        <div class="seg" id="segLine">
          <button data-val="1.55">좁게</button>
          <button data-val="1.78">보통</button>
          <button data-val="2.0">넓게</button>
        </div>
      </div>

      <div class="field-row">
        <div>
          <div class="field-label">목차 기본 표시</div>
          <div class="field-hint">문서를 열 때 왼쪽 목차 표시</div>
        </div>
        <label class="switch">
          <input type="checkbox" id="chkShowToc" />
          <span class="slider"></span>
        </label>
      </div>

      <div class="field-row">
        <div>
          <div class="field-label">자동 새로고침</div>
          <div class="field-hint">파일이 저장되면 즉시 반영</div>
        </div>
        <label class="switch">
          <input type="checkbox" id="chkAutoReload" />
          <span class="slider"></span>
        </label>
      </div>
    </div>
  </aside>

  <div class="layout">
    <aside class="toc" id="toc">
      <div class="toc-title">CONTENTS</div>
      <nav id="tocList"></nav>
    </aside>
    <main class="content-wrap">
      <article class="markdown-body" id="content">
        {body_html}
      </article>
    </main>
  </div>

<script>
(function() {{
  const cfg = {cfg_json};
  const sendIpc = (payload) => {{
    try {{
      if (window.ipc && typeof window.ipc.postMessage === 'function') {{
        window.ipc.postMessage(JSON.stringify(payload));
      }}
    }} catch {{}}
  }};
  const saveConfig = () => sendIpc({{ type: 'save_config', config: cfg }});

  const BODY_FONTS = {{
    pretendard: '"Pretendard Variable", "Pretendard", -apple-system, BlinkMacSystemFont, "Segoe UI", "Malgun Gothic", sans-serif',
    malgun: '"Malgun Gothic", "Segoe UI", sans-serif',
    system: '-apple-system, BlinkMacSystemFont, "Segoe UI", "Malgun Gothic", sans-serif'
  }};
  const CODE_FONTS = {{
    d2coding: '"D2Coding", "D2Coding ligature", "Cascadia Code", "Consolas", monospace',
    cascadia: '"Cascadia Code", "D2Coding", "Consolas", monospace',
    consolas: '"Consolas", "D2Coding", monospace'
  }};

  const DEFAULT_FONT = 15.5;
  const resolveTheme = (mode) => {{
    if (mode === 'dark' || mode === 'light') return mode;
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }};

  const btnTheme = document.getElementById('btnTheme');
  const toc = document.getElementById('toc');
  const btnToc = document.getElementById('btnToc');

  function applyConfig() {{
    const resolved = resolveTheme(cfg.theme);
    document.documentElement.setAttribute('data-theme', resolved);
    btnTheme.textContent = resolved === 'dark' ? '☀ 라이트' : '🌙 다크';

    document.documentElement.style.setProperty('--font-sans', BODY_FONTS[cfg.body_font] || BODY_FONTS.pretendard);
    document.documentElement.style.setProperty('--font-mono', CODE_FONTS[cfg.code_font] || CODE_FONTS.d2coding);
    document.documentElement.style.setProperty('--font-size', cfg.font_size + 'px');
    document.documentElement.style.setProperty('--max-width', cfg.max_width || '840px');
    document.documentElement.style.setProperty('--line-height', cfg.line_height || '1.78');

    const pct = Math.round((cfg.font_size / DEFAULT_FONT) * 100);
    document.getElementById('btnReset').textContent = pct + '%';
    document.getElementById('lblFontSize').textContent = cfg.font_size + 'px';
    document.getElementById('rngFontSize').value = String(cfg.font_size);

    document.getElementById('selBodyFont').value = cfg.body_font;
    document.getElementById('selCodeFont').value = cfg.code_font;
    document.getElementById('chkShowToc').checked = Boolean(cfg.show_toc);
    document.getElementById('chkAutoReload').checked = Boolean(cfg.auto_reload);

    document.querySelectorAll('#segTheme button').forEach(b => b.classList.toggle('active', b.dataset.val === cfg.theme));
    document.querySelectorAll('#segWidth button').forEach(b => b.classList.toggle('active', b.dataset.val === cfg.max_width));
    document.querySelectorAll('#segLine button').forEach(b => b.classList.toggle('active', b.dataset.val === cfg.line_height));
  }}

  // 파일 드롭다운 메뉴
  const btnFileMenu = document.getElementById('btnFileMenu');
  const fileDropdown = document.getElementById('fileDropdown');
  const closeMenu = () => {{
    fileDropdown.classList.remove('open');
    btnFileMenu.classList.remove('active');
  }};
  btnFileMenu.onclick = (e) => {{
    e.stopPropagation();
    const isOpen = fileDropdown.classList.toggle('open');
    btnFileMenu.classList.toggle('active', isOpen);
  }};
  document.addEventListener('click', (e) => {{
    if (!fileDropdown.contains(e.target) && e.target !== btnFileMenu) closeMenu();
  }});

  document.getElementById('miOpen').onclick = () => {{ closeMenu(); sendIpc({{ type: 'open_file' }}); }};
  document.getElementById('miReload').onclick = () => {{ closeMenu(); sendIpc({{ type: 'reload' }}); }};
  document.getElementById('miFolder').onclick = () => {{ closeMenu(); sendIpc({{ type: 'open_folder' }}); }};
  document.getElementById('miPrint').onclick = () => {{ closeMenu(); window.print(); }};

  // 최근 연 파일 목록 렌더링
  const recentList = document.getElementById('recentList');
  if (Array.isArray(cfg.recent_files) && cfg.recent_files.length > 0) {{
    cfg.recent_files.forEach(p => {{
      const btn = document.createElement('button');
      btn.className = 'recent-item';
      const parts = p.split(/[\\/]/);
      btn.textContent = parts[parts.length - 1] || p;
      btn.title = p;
      btn.onclick = () => {{ closeMenu(); sendIpc({{ type: 'open_recent', path: p }}); }};
      recentList.appendChild(btn);
    }});
  }} else {{
    const div = document.createElement('div');
    div.className = 'recent-empty';
    div.textContent = '최근 연 파일 없음';
    recentList.appendChild(div);
  }}

  // 설정 드로어 열기/닫기
  const drawer = document.getElementById('settingsDrawer');
  const backdrop = document.getElementById('drawerBackdrop');
  const btnSettings = document.getElementById('btnSettings');
  const openSettings = () => {{
    closeMenu();
    drawer.classList.add('open');
    backdrop.classList.add('open');
    btnSettings.classList.add('active');
  }};
  const closeSettings = () => {{
    drawer.classList.remove('open');
    backdrop.classList.remove('open');
    btnSettings.classList.remove('active');
  }};
  btnSettings.onclick = () => (drawer.classList.contains('open') ? closeSettings() : openSettings());
  document.getElementById('btnCloseSettings').onclick = closeSettings;
  backdrop.onclick = closeSettings;

  // 상단 빠른 버튼
  btnTheme.onclick = () => {{
    const resolved = resolveTheme(cfg.theme);
    cfg.theme = resolved === 'dark' ? 'light' : 'dark';
    applyConfig();
    saveConfig();
  }};
  document.getElementById('btnInc').onclick = () => {{ cfg.font_size = Math.min(24, cfg.font_size + 1); applyConfig(); saveConfig(); }};
  document.getElementById('btnDec').onclick = () => {{ cfg.font_size = Math.max(12, cfg.font_size - 1); applyConfig(); saveConfig(); }};
  document.getElementById('btnReset').onclick = () => {{ cfg.font_size = DEFAULT_FONT; applyConfig(); saveConfig(); }};

  // 설정 패널 컨트롤 바인딩
  document.querySelectorAll('#segTheme button').forEach(b => b.onclick = () => {{ cfg.theme = b.dataset.val; applyConfig(); saveConfig(); }});
  document.querySelectorAll('#segWidth button').forEach(b => b.onclick = () => {{ cfg.max_width = b.dataset.val; applyConfig(); saveConfig(); }});
  document.querySelectorAll('#segLine button').forEach(b => b.onclick = () => {{ cfg.line_height = b.dataset.val; applyConfig(); saveConfig(); }});
  document.getElementById('selBodyFont').onchange = (e) => {{ cfg.body_font = e.target.value; applyConfig(); saveConfig(); }};
  document.getElementById('selCodeFont').onchange = (e) => {{ cfg.code_font = e.target.value; applyConfig(); saveConfig(); }};
  document.getElementById('rngFontSize').oninput = (e) => {{ cfg.font_size = Number(e.target.value); applyConfig(); }};
  document.getElementById('rngFontSize').onchange = () => saveConfig();
  document.getElementById('chkShowToc').onchange = (e) => {{
    cfg.show_toc = e.target.checked;
    toc.classList.toggle('hidden', !cfg.show_toc);
    btnToc.classList.toggle('active', cfg.show_toc);
    saveConfig();
  }};
  document.getElementById('chkAutoReload').onchange = (e) => {{ cfg.auto_reload = e.target.checked; saveConfig(); }};

  // 테이블 둥근 래퍼
  document.querySelectorAll('#content table').forEach(table => {{
    const wrap = document.createElement('div');
    wrap.className = 'table-wrap';
    table.parentNode.insertBefore(wrap, table);
    wrap.appendChild(table);
  }});

  // 코드 블록 카드 + 언어 라벨 + 복사 버튼
  document.querySelectorAll('#content pre').forEach(pre => {{
    const codeEl = pre.querySelector('code');
    let lang = 'code';
    if (codeEl && codeEl.className) {{
      const m = codeEl.className.match(/language-([\w+-]+)/);
      if (m) lang = m[1];
    }}
    const card = document.createElement('div');
    card.className = 'code-card';
    const header = document.createElement('div');
    header.className = 'code-header';
    const langSpan = document.createElement('span');
    langSpan.className = 'code-lang';
    langSpan.textContent = lang;
    const btn = document.createElement('button');
    btn.className = 'copy-btn';
    btn.textContent = '복사';
    btn.onclick = () => {{
      const txt = codeEl ? codeEl.innerText : pre.innerText;
      navigator.clipboard.writeText(txt).then(() => {{
        btn.textContent = '✓ 복사됨';
        setTimeout(() => btn.textContent = '복사', 1200);
      }});
    }};
    header.appendChild(langSpan);
    header.appendChild(btn);
    pre.parentNode.insertBefore(card, pre);
    card.appendChild(header);
    card.appendChild(pre);
  }});

  // 목차 생성
  const tocList = document.getElementById('tocList');
  const headings = Array.from(document.querySelectorAll('#content h1, #content h2, #content h3'));
  const tocLinks = [];
  if (headings.length < 2 || !cfg.show_toc) {{
    toc.classList.add('hidden');
  }}
  if (headings.length >= 2) {{
    headings.forEach((h, idx) => {{
      if (!h.id) h.id = 'sec-' + idx;
      const a = document.createElement('a');
      a.href = '#' + h.id;
      a.textContent = h.textContent;
      a.className = 'lv' + h.tagName.substring(1);
      tocList.appendChild(a);
      tocLinks.push({{ el: h, link: a }});
    }});
    btnToc.classList.toggle('active', !toc.classList.contains('hidden'));
  }}
  const toggleToc = () => {{
    toc.classList.toggle('hidden');
    btnToc.classList.toggle('active', !toc.classList.contains('hidden'));
  }};
  btnToc.onclick = toggleToc;

  // 단축키
  window.addEventListener('keydown', e => {{
    if (e.key === 'Escape') {{ closeMenu(); closeSettings(); return; }}
    if (e.key === 'F5') {{ e.preventDefault(); sendIpc({{ type: 'reload' }}); return; }}
    if (e.ctrlKey && e.key.toLowerCase() === 'b') {{ e.preventDefault(); toggleToc(); return; }}
    if (e.ctrlKey && e.key.toLowerCase() === 'o') {{ e.preventDefault(); sendIpc({{ type: 'open_file' }}); return; }}
    if (e.ctrlKey && e.key === ',') {{ e.preventDefault(); openSettings(); return; }}
  }});

  // 스크롤 진행률 + 활성 목차
  const progressBar = document.getElementById('progressBar');
  const onScroll = () => {{
    const scrollTop = window.scrollY;
    const maxScroll = document.documentElement.scrollHeight - window.innerHeight;
    progressBar.style.width = (maxScroll > 0 ? Math.min(100, (scrollTop / maxScroll) * 100) : 0) + '%';
    if (tocLinks.length) {{
      let activeIdx = 0;
      for (let i = 0; i < tocLinks.length; i++) {{
        if (tocLinks[i].el.getBoundingClientRect().top <= 90) activeIdx = i;
      }}
      tocLinks.forEach((item, i) => item.link.classList.toggle('active', i === activeIdx));
    }}
  }};
  window.addEventListener('scroll', onScroll, {{ passive: true }});

  applyConfig();
  onScroll();
}})();
</script>
</body>
</html>"#,
        folder_disabled = if has_file { "" } else { "disabled" }
    )
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
