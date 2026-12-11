use std::fs;
use std::path::Path;

/// 선분 (x1,y1)-(x2,y2)와 점 (px,py) 사이의 거리
fn dist_seg(px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let vx = x2 - x1;
    let vy = y2 - y1;
    let wx = px - x1;
    let wy = py - y1;
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 0.0 {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let proj_x = x1 + t * vx;
    let proj_y = y1 + t * vy;
    (px - proj_x).hypot(py - proj_y)
}

/// 4x 슈퍼샘플링 안티앨리어싱 기반 32x32 RGBA 아이콘
/// 컨셉: 매트 차콜(#1C1E21) 스퀘어 + 공식 Markdown(M↓) 모던 모노그램 (오프화이트 M + 테라코타 ↓)
fn sample_pixel(u: f32, v: f32) -> (f32, f32, f32, f32) {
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

    // 좌측 기하학적 'M' (선 두께 반경 1.25)
    let m_rad = 1.28_f32;
    let in_m = dist_seg(u, v, 6.8, 22.0, 6.8, 10.0) <= m_rad
        || dist_seg(u, v, 6.8, 10.0, 12.0, 16.4) <= m_rad
        || dist_seg(u, v, 12.0, 16.4, 17.2, 10.0) <= m_rad
        || dist_seg(u, v, 17.2, 10.0, 17.2, 22.0) <= m_rad;
    if in_m {
        return (244.0, 244.0, 245.0, 255.0); // 오프화이트 #F4F4F5
    }

    // 우측 '↓' 화살표 (테라코타 오렌지 #F97316)
    let a_rad = 1.22_f32;
    let in_arrow = dist_seg(u, v, 23.6, 10.0, 23.6, 21.0) <= a_rad
        || dist_seg(u, v, 20.6, 18.0, 23.6, 21.6) <= a_rad
        || dist_seg(u, v, 26.6, 18.0, 23.6, 21.6) <= a_rad;
    if in_arrow {
        return (249.0, 115.0, 22.0, 255.0); // 테라코타 오렌지 #F97316
    }

    // 매트 다크 차콜 (#1C1E21)
    (28.0, 30.0, 33.0, 255.0)
}

fn generate_ico(path: &Path) {
    let size: usize = 32;
    let ss = 4usize;
    let mut pixels = vec![0u8; size * size * 4];

    for y in 0..size {
        for x in 0..size {
            let (mut sr, mut sg, mut sb, mut sa) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..ss {
                for sx in 0..ss {
                    let u = x as f32 + (sx as f32 + 0.5) / ss as f32;
                    let v = y as f32 + (sy as f32 + 0.5) / ss as f32;
                    let (r, g, b, a) = sample_pixel(u, v);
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
            let row = size - 1 - y;
            let idx = (row * size + x) * 4;
            pixels[idx] = b.clamp(0.0, 255.0) as u8;
            pixels[idx + 1] = g.clamp(0.0, 255.0) as u8;
            pixels[idx + 2] = r.clamp(0.0, 255.0) as u8;
            pixels[idx + 3] = a.clamp(0.0, 255.0) as u8;
        }
    }

    let xor_size = size * size * 4;
    let and_size = size * 4;
    let image_size = 40 + xor_size + and_size;

    let mut ico = Vec::with_capacity(22 + image_size);
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.push(size as u8);
    ico.push(size as u8);
    ico.push(0);
    ico.push(0);
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&(image_size as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(size as i32).to_le_bytes());
    ico.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&(xor_size as u32).to_le_bytes());
    ico.extend_from_slice(&[0u8; 16]);
    ico.extend_from_slice(&pixels);
    ico.extend_from_slice(&vec![0u8; and_size]);

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, ico).expect("Failed to write assets/icon.ico");
}

fn main() {
    println!("cargo:rustc-link-lib=advapi32");

    let ico_path = Path::new("assets/icon.ico");
    generate_ico(ico_path);

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "KeonMD");
    res.set("FileDescription", "KeonMD - Lightweight Markdown Viewer by stardino");
    res.set("CompanyName", "stardino");
    res.compile().expect("Failed to compile Windows resources");
}
