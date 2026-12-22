//! Small, dependency-light image helpers (Otsu, connected components, masks).

use image::{GrayImage, Rgb, RgbImage};
use std::collections::VecDeque;

pub fn to_gray(img: &RgbImage) -> GrayImage {
    let (w, h) = img.dimensions();
    let mut out = GrayImage::new(w, h);
    for (x, y, p) in img.enumerate_pixels() {
        let [r, g, b] = p.0;
        let v = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32).round() as u8;
        out.put_pixel(x, y, image::Luma([v]));
    }
    out
}

/// Otsu threshold for an 8-bit grayscale buffer.
pub fn otsu(gray: &[u8]) -> u8 {
    let mut hist = [0u64; 256];
    for &v in gray {
        hist[v as usize] += 1;
    }
    let total: u64 = gray.len() as u64;
    let sum_all: f64 = (0..256).map(|i| i as f64 * hist[i] as f64).sum();
    let mut sum_b = 0.0f64;
    let mut w_b = 0u64;
    let mut best = 0.0f64;
    let mut threshold = 0u8;
    for i in 0..256 {
        w_b += hist[i];
        if w_b == 0 {
            continue;
        }
        let w_f = total - w_b;
        if w_f == 0 {
            break;
        }
        sum_b += i as f64 * hist[i] as f64;
        let m_b = sum_b / w_b as f64;
        let m_f = (sum_all - sum_b) / w_f as f64;
        let var = w_b as f64 * w_f as f64 * (m_b - m_f).powi(2);
        if var > best {
            best = var;
            threshold = i as u8;
        }
    }
    threshold
}

#[derive(Clone, Copy, Debug)]
pub struct Component {
    pub label: i32,
    pub area: u32,
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
}

/// 8-connected component labelling of a binary mask.
/// Returns (labels per pixel, components). Background label is 0.
pub fn connected_components(mask: &[bool], w: usize, h: usize) -> (Vec<i32>, Vec<Component>) {
    let mut labels = vec![0i32; w * h];
    let mut comps: Vec<Component> = Vec::new();
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut next = 0i32;

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if !mask[idx] || labels[idx] != 0 {
                continue;
            }
            next += 1;
            let mut comp = Component {
                label: next,
                area: 0,
                min_x: x as i32,
                min_y: y as i32,
                max_x: x as i32,
                max_y: y as i32,
            };
            labels[idx] = next;
            queue.push_back((x, y));
            while let Some((cx, cy)) = queue.pop_front() {
                comp.area += 1;
                if (cx as i32) < comp.min_x {
                    comp.min_x = cx as i32;
                }
                if (cy as i32) < comp.min_y {
                    comp.min_y = cy as i32;
                }
                if (cx as i32) > comp.max_x {
                    comp.max_x = cx as i32;
                }
                if (cy as i32) > comp.max_y {
                    comp.max_y = cy as i32;
                }
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let nidx = ny as usize * w + nx as usize;
                        if mask[nidx] && labels[nidx] == 0 {
                            labels[nidx] = next;
                            queue.push_back((nx as usize, ny as usize));
                        }
                    }
                }
            }
            comps.push(comp);
        }
    }
    (labels, comps)
}

/// 3x3 binary dilation (iterations times).
pub fn dilate(mask: &mut [u8], w: usize, h: usize, iterations: usize) {
    for _ in 0..iterations {
        let src = mask.to_vec();
        for y in 0..h {
            for x in 0..w {
                let mut v = 0u8;
                'outer: for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        if src[ny as usize * w + nx as usize] > 0 {
                            v = 1;
                            break 'outer;
                        }
                    }
                }
                mask[y * w + x] = v;
            }
        }
    }
}

/// Content mask inside a crop, mirroring the app's `detect_content_mask_in_bbox`.
///
/// Both dark and bright components are kept, border-touching and very large
/// components are discarded, and tiny punctuation-sized blobs are preserved.
pub fn content_mask(crop: &RgbImage) -> Vec<bool> {
    let (w, h) = crop.dimensions();
    let (w, h) = (w as usize, h as usize);
    let gray = to_gray(crop);
    let thr = otsu(gray.as_raw());
    let mut out = vec![false; w * h];
    let margin = 1i32;
    let min_area = 10u32;

    for bright in [false, true] {
        let mut mask = vec![false; w * h];
        for (i, &g) in gray.as_raw().iter().enumerate() {
            let on = if bright { g > thr } else { g < thr };
            mask[i] = on;
        }
        let (labels, comps) = connected_components(&mask, w, h);
        let mut keep = vec![false; comps.len() + 1];
        for c in &comps {
            let small_punct = c.area >= 4
                && (c.max_x - c.min_x + 1) <= 6
                && (c.max_y - c.min_y + 1) <= 6;
            if c.area <= min_area && !small_punct {
                continue;
            }
            if c.min_x < margin || c.min_y < margin || c.max_x >= w as i32 - margin || c.max_y >= h as i32 - margin {
                continue;
            }
            if h * w > 150 && c.area as f32 >= 0.5 * (h * w) as f32 {
                continue;
            }
            keep[c.label as usize] = true;
        }
        for (i, &lab) in labels.iter().enumerate() {
            if lab > 0 && keep[lab as usize] {
                out[i] = true;
            }
        }
    }
    out
}

/// Estimate the foreground (text) colour of a text crop.
///
/// Port of `extract_foreground_color`: border pixels estimate the background,
/// an Otsu split on colour distance separates text, and a percentile biased by
/// background luminance picks the final colour.
pub fn extract_foreground_color(crop: &RgbImage) -> Option<[u8; 3]> {
    let (w, h) = crop.dimensions();
    let (w, h) = (w as usize, h as usize);
    if w < 6 || h < 6 {
        return None;
    }
    let bw = (2).max((w.min(h)) / 8);
    if w <= bw * 2 || h <= bw * 2 {
        return None;
    }

    let mut border: Vec<[f64; 3]> = Vec::new();
    for y in 0..bw {
        for x in bw..(w - bw) {
            border.push(px(crop, x, y));
        }
    }
    for y in (h - bw)..h {
        for x in bw..(w - bw) {
            border.push(px(crop, x, y));
        }
    }
    for y in bw..(h - bw) {
        for x in 0..bw {
            border.push(px(crop, x, y));
        }
        for x in (w - bw)..w {
            border.push(px(crop, x, y));
        }
    }
    if border.is_empty() {
        return None;
    }
    let bg = [median(border.iter().map(|p| p[0])), median(border.iter().map(|p| p[1])), median(border.iter().map(|p| p[2]))];

    let mut dist = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let p = px(crop, x, y);
            let d = ((p[0] - bg[0]).powi(2) + (p[1] - bg[1]).powi(2) + (p[2] - bg[2]).powi(2)).sqrt();
            dist[y * w + x] = d.clamp(0.0, 255.0).round() as u8;
        }
    }
    let otsu_thr = otsu(&dist) as f64;
    let threshold = otsu_thr.max(25.0);

    let mut text_pixels: Vec<[f64; 3]> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if dist[y * w + x] as f64 > threshold {
                text_pixels.push(px(crop, x, y));
            }
        }
    }
    let n_text = text_pixels.len();
    if n_text < 5 {
        return None;
    }
    let bg_luma = 0.299 * bg[0] + 0.587 * bg[1] + 0.114 * bg[2];
    let fg = if bg_luma >= 170.0 {
        [
            percentile(text_pixels.iter().map(|p| p[0]), 20.0),
            percentile(text_pixels.iter().map(|p| p[1]), 20.0),
            percentile(text_pixels.iter().map(|p| p[2]), 20.0),
        ]
    } else if bg_luma <= 85.0 {
        [
            percentile(text_pixels.iter().map(|p| p[0]), 80.0),
            percentile(text_pixels.iter().map(|p| p[1]), 80.0),
            percentile(text_pixels.iter().map(|p| p[2]), 80.0),
        ]
    } else {
        [
            median(text_pixels.iter().map(|p| p[0])),
            median(text_pixels.iter().map(|p| p[1])),
            median(text_pixels.iter().map(|p| p[2])),
        ]
    };
    Some(snap_extreme_neutrals([
        fg[0].round().clamp(0.0, 255.0) as u8,
        fg[1].round().clamp(0.0, 255.0) as u8,
        fg[2].round().clamp(0.0, 255.0) as u8,
    ]))
}

pub fn snap_extreme_neutrals(rgb: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = rgb;
    let luma = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
    let chroma = r.max(g).max(b) - r.min(g).min(b);
    if chroma < 40 {
        if luma < 128.0 {
            [0, 0, 0]
        } else {
            [255, 255, 255]
        }
    } else {
        rgb
    }
}

fn px(img: &RgbImage, x: usize, y: usize) -> [f64; 3] {
    let p = img.get_pixel(x as u32, y as u32).0;
    [p[0] as f64, p[1] as f64, p[2] as f64]
}

fn median(iter: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = iter.collect();
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn percentile(iter: impl Iterator<Item = f64>, pct: f64) -> f64 {
    let mut v: Vec<f64> = iter.collect();
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let rank = (pct / 100.0) * (v.len() as f64 - 1.0);
    let lo = rank.floor() as usize;
    let hi = rank.ceil() as usize;
    if lo == hi {
        v[lo]
    } else {
        v[lo] + (v[hi] - v[lo]) * (rank - lo as f64)
    }
}

/// Copy of a crop as an owned image.
pub fn crop(img: &RgbImage, r: [i32; 4]) -> RgbImage {
    let (w, h) = img.dimensions();
    let x1 = r[0].clamp(0, w as i32) as u32;
    let y1 = r[1].clamp(0, h as i32) as u32;
    let x2 = r[2].clamp(0, w as i32) as u32;
    let y2 = r[3].clamp(0, h as i32) as u32;
    if x2 <= x1 || y2 <= y1 {
        return RgbImage::new(1, 1);
    }
    image::imageops::crop_imm(img, x1, y1, x2 - x1, y2 - y1).to_image()
}

/// Median colour of a region, ignoring fully transparent pixels is not needed
/// here (comics are RGB).
pub fn median_color(img: &RgbImage, r: [i32; 4]) -> [u8; 3] {
    let c = crop(img, r);
    let mut rs = Vec::new();
    let mut gs = Vec::new();
    let mut bs = Vec::new();
    for p in c.pixels() {
        rs.push(p.0[0]);
        gs.push(p.0[1]);
        bs.push(p.0[2]);
    }
    if rs.is_empty() {
        return [255, 255, 255];
    }
    rs.sort_unstable();
    gs.sort_unstable();
    bs.sort_unstable();
    let n = rs.len();
    [rs[n / 2], gs[n / 2], bs[n / 2]]
}

/// Write `src` into `dst` at offset (x, y), clipped to dst bounds.
pub fn blit(dst: &mut RgbImage, src: &RgbImage, x0: i32, y0: i32) {
    let (dw, dh) = dst.dimensions();
    let (sw, sh) = src.dimensions();
    for y in 0..sh {
        let dy = y0 + y as i32;
        if dy < 0 || dy >= dh as i32 {
            continue;
        }
        for x in 0..sw {
            let dx = x0 + x as i32;
            if dx < 0 || dx >= dw as i32 {
                continue;
            }
            dst.put_pixel(dx as u32, dy as u32, *src.get_pixel(x, y));
        }
    }
}

/// Stack images vertically with no gap. Narrower images are centred on a
/// white canvas; the canvas width is the widest image's width.
pub fn stack_vertical(images: &[RgbImage]) -> RgbImage {
    let max_w = images.iter().map(|i| i.width()).max().unwrap_or(1).max(1);
    let total_h = images
        .iter()
        .map(|i| i.height() as u64)
        .sum::<u64>()
        .min(u32::MAX as u64) as u32;
    let mut out = RgbImage::from_pixel(max_w, total_h.max(1), Rgb([255, 255, 255]));
    let mut y = 0i32;
    for img in images {
        let x = ((max_w.saturating_sub(img.width())) / 2) as i32;
        blit(&mut out, img, x, y);
        y += img.height() as i32;
    }
    out
}

#[allow(dead_code)]
pub fn rgb(r: u8, g: u8, b: u8) -> Rgb<u8> {
    Rgb([r, g, b])
}
