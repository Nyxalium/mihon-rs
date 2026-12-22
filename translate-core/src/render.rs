//! Translation rendering: word wrap, font-size fitting and outlined drawing.

use crate::ocr::is_no_space_lang;
use crate::types::{rect_h, rect_w, TextBlock};
use ab_glyph::Font;
use image::RgbImage;
use imageproc::drawing::{draw_text_mut, text_size};

pub struct RenderOptions {
    pub min_font: f32,
    pub max_font: f32,
    pub outline: bool,
    pub target_lang: String,
    pub align: Align,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            min_font: 9.0,
            max_font: 40.0,
            outline: true,
            target_lang: "en".into(),
            align: Align::Center,
        }
    }
}

fn line_size<F: Font>(font: &F, size: f32, text: &str) -> (i32, i32) {
    let (w, h) = text_size(size, font, text);
    (w as i32, h as i32)
}

fn wrap_text<F: Font>(font: &F, size: f32, text: &str, max_w: i32, no_space: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        if no_space {
            let mut line = String::new();
            for ch in paragraph.chars().filter(|c| *c != ' ') {
                let mut cand = line.clone();
                cand.push(ch);
                if line.is_empty() || line_size(font, size, &cand).0 <= max_w {
                    line = cand;
                } else {
                    lines.push(std::mem::take(&mut line));
                    line.push(ch);
                }
            }
            lines.push(line);
            continue;
        }
        let words: Vec<&str> = paragraph.split_whitespace().collect();
        let mut line = String::new();
        for word in words {
            let cand = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if line_size(font, size, &cand).0 <= max_w {
                line = cand;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            // A single word wider than the box (common in narrow webtoon
            // bubbles / agglutinative languages) must be broken by characters
            // instead of forcing the whole translation down to a tiny size.
            if line_size(font, size, word).0 > max_w {
                let mut chunk = String::new();
                for ch in word.chars() {
                    let mut c = chunk.clone();
                    c.push(ch);
                    if chunk.is_empty() || line_size(font, size, &c).0 <= max_w {
                        chunk = c;
                    } else {
                        lines.push(std::mem::take(&mut chunk));
                        chunk.push(ch);
                    }
                }
                line = chunk;
            } else {
                line = word.to_string();
            }
        }
        lines.push(line);
    }
    let keep_single = lines.len() == 1;
    lines.retain(|l| !l.is_empty() || keep_single);
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn block_size<F: Font>(font: &F, size: f32, lines: &[String], spacing: f32) -> (i32, i32) {
    let mut w = 0i32;
    let mut h = 0i32;
    for (i, l) in lines.iter().enumerate() {
        let (lw, lh) = line_size(font, size, l);
        w = w.max(lw);
        h += lh;
        if i + 1 < lines.len() {
            h += (size * spacing * 0.15) as i32;
        }
    }
    (w, h)
}

#[derive(Clone, Copy)]
pub struct Ellipse {
    pub cx: f32,
    pub cy: f32,
    pub rx: f32,
    pub ry: f32,
}

/// Does a wrapped block fit inside an ellipse (used for speech bubbles)?
fn fits_ellipse<F: Font>(font: &F, size: f32, lines: &[String], e: Ellipse) -> bool {
    let (_w, th) = block_size(font, size, lines, 1.0);
    if th as f32 > 2.0 * e.ry * 0.92 {
        return false;
    }
    let y0 = e.cy - th as f32 / 2.0;
    let mut cy = y0;
    for line in lines {
        let (lw, lh) = line_size(font, size, line);
        let dy = (cy + lh as f32 / 2.0) - e.cy;
        let ratio = (dy / e.ry.max(1.0)).abs().min(1.0);
        let allowed = 2.0 * e.rx * (1.0 - ratio * ratio).sqrt() * 0.92;
        if lw as f32 > allowed {
            return false;
        }
        cy += lh as f32 + size * 0.15;
    }
    true
}

/// Try to fit `text` at `size`, trying narrower wrap widths inside ellipses
/// so edge lines can stay inside the bubble instead of shrinking all text.
fn try_fit<F: Font>(
    font: &F,
    size: f32,
    text: &str,
    box_w: i32,
    box_h: i32,
    no_space: bool,
    ellipse: Option<Ellipse>,
) -> Option<Vec<String>> {
    let scales: &[f32] = if ellipse.is_some() {
        &[1.0, 0.9, 0.8, 0.7]
    } else {
        &[1.0]
    };
    for &scale in scales {
        let wrap_w = ((box_w as f32 * scale).round() as i32).max(1);
        let lines = wrap_text(font, size, text, wrap_w, no_space);
        let (w, h) = block_size(font, size, &lines, 1.0);
        if w <= box_w
            && h <= box_h
            && ellipse
                .map(|e| fits_ellipse(font, size, &lines, e))
                .unwrap_or(true)
        {
            return Some(lines);
        }
    }
    None
}

/// Find the largest font size whose wrapped text fits the box (and ellipse).
pub fn fit_text<F: Font>(
    font: &F,
    text: &str,
    box_w: i32,
    box_h: i32,
    opt: &RenderOptions,
    ellipse: Option<Ellipse>,
) -> (Vec<String>, f32) {
    let no_space = is_no_space_lang(&opt.target_lang);
    let min = opt.min_font.max(1.0);
    let max = opt.max_font.max(min);
    let mut best_lines = wrap_text(font, min, text, box_w, no_space);
    let mut best_size = min;
    let mut lo = min;
    let mut hi = max;
    let mut found = false;
    while lo <= hi {
        let mid = ((lo + hi) / 2.0).floor();
        if let Some(lines) = try_fit(font, mid, text, box_w, box_h, no_space, ellipse) {
            found = true;
            best_lines = lines;
            best_size = mid;
            lo = mid + 1.0;
        } else {
            hi = mid - 1.0;
        }
    }
    if !found {
        if let Some(lines) = try_fit(font, min, text, box_w, box_h, no_space, ellipse) {
            best_lines = lines;
        }
        best_size = min;
    }
    (best_lines, best_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_words_break_instead_of_shrinking_bubble_text() {
        let Ok((font, _)) = crate::fonts::load("en") else {
            return;
        };
        let opt = RenderOptions {
            min_font: 9.0,
            max_font: 40.0,
            target_lang: "en".into(),
            ..Default::default()
        };
        let ellipse = Ellipse {
            cx: 50.0,
            cy: 180.0,
            rx: 50.0,
            ry: 180.0,
        };
        let (_lines, size) = fit_text(&font, "UNDERSTAND", 100, 360, &opt, Some(ellipse));
        assert!(size > 14.0, "font should not collapse for one long word: {size}");
        let lines = wrap_text(&font, 20.0, "UNDERSTAND", 60, false);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|l| line_size(&font, 20.0, l).0 <= 60));
    }
}

fn draw_multiline<F: Font>(
    img: &mut RgbImage,
    lines: &[String],
    font: &F,
    size: f32,
    x: i32,
    y: i32,
    color: image::Rgb<u8>,
    align: Align,
    box_w: i32,
    spacing: f32,
    outline: bool,
) {
    let mut cy = y;
    let offsets: [(i32, i32); 8] = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];
    for line in lines {
        let (lw, lh) = line_size(font, size, line);
        let lx = match align {
            Align::Left => x,
            Align::Center => x + (box_w - lw) / 2,
            Align::Right => x + box_w - lw,
        };
        if outline {
            for (dx, dy) in offsets {
                draw_text_mut(img, image::Rgb([255, 255, 255]), lx + dx, cy + dy, size, font, line);
            }
        }
        draw_text_mut(img, color, lx, cy, size, font, line);
        // Advance by the same line height + gap that `block_size` measures.
        cy += lh + (size * spacing * 0.15) as i32;
    }
}

/// Draw every translated block onto `img`.
pub fn render_blocks<F: Font>(
    img: &mut RgbImage,
    blocks: &[TextBlock],
    font: &F,
    opt: &RenderOptions,
) {
    for blk in blocks {
        if blk.translation.trim().is_empty() || blk.translation.chars().count() < 2 {
            continue;
        }
        let mut rect = blk.rect;
        let mut ellipse = None;
        // For bubble text, stay inside the inscribed ellipse.
        if blk.class == crate::types::TextClass::TextBubble {
            if let Some(b) = blk.bubble {
                rect = crate::types::shrink_bbox(b, 0.1);
                ellipse = Some(Ellipse {
                    cx: (rect[0] + rect[2]) as f32 / 2.0,
                    cy: (rect[1] + rect[3]) as f32 / 2.0,
                    rx: (rect[2] - rect[0]) as f32 / 2.0,
                    ry: (rect[3] - rect[1]) as f32 / 2.0,
                });
            }
        }
        let bw = rect_w(rect).max(4);
        let bh = rect_h(rect).max(4);
        let (lines, size) = match blk.font_size {
            Some(s) => (wrap_text(font, s, &blk.translation, bw, is_no_space_lang(&opt.target_lang)), s),
            None => fit_text(font, &blk.translation, bw, bh, opt, ellipse),
        };
        let color = blk
            .font_color
            .map(|c| image::Rgb(c))
            .unwrap_or(image::Rgb([0, 0, 0]));
        // Vertically centre the rendered block inside the box.
        let (_tw, th) = block_size(font, size, &lines, 1.0);
        let y0 = if th < bh { rect[1] + (bh - th) / 2 } else { rect[1] };
        draw_multiline(
            img,
            &lines,
            font,
            size,
            rect[0],
            y0,
            color,
            blk.align.unwrap_or(opt.align),
            bw,
            1.0,
            opt.outline,
        );
    }
}
