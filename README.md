# KeonMD

Windows용 초경량 네이티브 마크다운 뷰어 (**Rust + Edge WebView2**, 단일 ~1MB `.exe`).

## 주요 기능
- **초고속 실행**: 별도 Electron 런타임 없이 Windows 기본 내장 WebView2 사용
- **깔끔한 타이포그래피**: Pretendard 본문 + D2Coding 코드 블록(언어 라벨 · 복사 버튼)
- **목차(TOC) 사이드바**: 현재 읽는 섹션 자동 하이라이트 (`Ctrl + B`)
- **파일 메뉴 & 최근 연 파일**: 파일 열기(`Ctrl + O`), 최근 8개 파일, 탐색기 폴더 열기, 인쇄/PDF(`Ctrl + P`)
- **설정 영구 저장 (`%APPDATA%\KeonMD\config.json`)**: 테마(시스템/라이트/다크), 폰트, 글자 크기, 본문 폭, 줄 간격, 자동 새로고침
- **드래그 앤 드롭 & 실시간 자동 새로고침**

## 설치

### winget
```powershell
winget install stardino2lab.KeonMD
```

### 직접 다운로드
[Releases](https://github.com/stardino2lab/KeonMD/releases)에서 `keonmd.exe`를 내려받아 바로 실행할 수 있습니다.

## 단축키
| 단축키 | 동작 |
|---|---|
| `Ctrl + O` | 마크다운 파일 열기 |
| `Ctrl + B` | 목차 사이드바 토글 |
| `Ctrl + ,` | 설정 패널 열기 |
| `Ctrl + F` | 문서 내 검색 |
| `Ctrl + P` | 인쇄 / PDF 저장 |
| `F5` | 새로고침 |

## 직접 빌드
```powershell
cargo build --release
```

## 라이선스
[MIT License](LICENSE) © 2026 stardino2lab
