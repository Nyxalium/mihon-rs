//! Text-line segmentation inside a detected block.
//!
//! The original project ships a very elaborate heuristic line finder. This is a
//! compact projection-profile reconstruction: the block crop is expanded by 10%,
//! a content mask (Otsu, both polarities, border components removed) is build,
//! and lines are cut on the projection profile. Orientation is decided from the
//! mask itself so narrow multi-line horizontal bubbles are not mistaken for
//! vertical text (and square-ish vertical CJK blocks are not mistaken for
//! horizontal text).

use crate::imageutil;
use crate::types::*;
use image::RgbImage;

/// Split a text block into line rectangles and report the detected direction.
pub fn split_lines(img: &RgbImage, block: &TextBlock, source_lang: &str) -> (Vec<Rect>, Direction) {
    let (iw, ih) = img.dimensions();
    let (iw, ih) = (iw as i32, ih as i32);
    let expanded = adjust_coords(block.rect, 10, 10, iw, ih);
    let crop = imageutil::crop(img, expanded);
    let (cw, ch) = crop.dimensions();
    let (cw, ch) = (cw as usize, ch as usize);
    if cw < 4 || ch < 4 {
        return (vec![block.rect], block.direction);
    }
    let mask = imageutil::content_mask(&crop);

    let vertical = if may_be_vertical(source_lang) {
        let horizontal_score = orientation_score(&mask, cw, ch, false);
        let vertical_score = orientation_score(&mask, cw, ch, true);
        let tolerance = 0.15 * horizontal_score.max(vertical_score).max(1.0);
        if (vertical_score - horizontal_score).abs() < tolerance {
            // Square-ish CJK blocks carry no strong projection signal; fall
            // back to their aspect ratio.
            let bw = (block.rect[2] - block.rect[0]).max(1) as f32;
            let bh = (block.rect[3] - block.rect[1]).max(1) as f32;
            bh > bw * 1.15
        } else {
            vertical_score > horizontal_score
        }
    } else {
        // Latin/Cyrillic/etc. comic text is horizontal; a narrow, tall block is
        // simply a multi-line stack of words.
        false
    };

    let mut out = build_line_rects(&mask, cw, ch, expanded, vertical);
    if out.is_empty() {
        out.push(block.rect);
    }
    if vertical {
        // Japanese vertical text reads right-to-left.
        out.sort_by(|a, b| b[0].cmp(&a[0]));
    } else {
        out.sort_by(|a, b| a[1].cmp(&b[1]));
    }
    let direction = if vertical { Direction::Vertical } else { Direction::Horizontal };
    (out, direction)
}

/// Only Japanese/Chinese comic lettering uses vertical columns.
fn may_be_vertical(lang_code: &str) -> bool {
    let c = lang_code.trim().to_ascii_lowercase();
    c.starts_with("ja") || c.starts_with("zh") || c.starts_with("ch")
}

fn build_line_rects(
    mask: &[bool],
    cw: usize,
    ch: usize,
    expanded: Rect,
    vertical: bool,
) -> Vec<Rect> {
    let runs = if vertical {
        runs_from_profile(&column_profile(mask, cw, ch), cw)
    } else {
        runs_from_profile(&row_profile(mask, cw, ch), ch)
    };

    let mut out: Vec<Rect> = Vec::new();
    for (a, b) in runs {
        if vertical {
            // tighten vertically inside the column band
            let mut min_y = ch as i32;
            let mut max_y = -1i32;
            for x in a..b {
                for y in 0..ch {
                    if mask[y * cw + x] {
                        if (y as i32) < min_y {
                            min_y = y as i32;
                        }
                        if (y as i32) > max_y {
                            max_y = y as i32;
                        }
                    }
                }
            }
            if max_y < 0 {
                continue;
            }
            let pad = (((b - a) as i32) / 10).max(1);
            out.push([
                expanded[0] + (a as i32 - 2).max(0),
                expanded[1] + (min_y - pad).max(0),
                expanded[0] + (b as i32 + 3).min(cw as i32),
                expanded[1] + (max_y + 1 + pad).min(ch as i32),
            ]);
        } else {
            let mut min_x = cw as i32;
            let mut max_x = -1i32;
            for y in a..b {
                for x in 0..cw {
                    if mask[y * cw + x] {
                        if (x as i32) < min_x {
                            min_x = x as i32;
                        }
                        if (x as i32) > max_x {
                            max_x = x as i32;
                        }
                    }
                }
            }
            if max_x < 0 {
                continue;
            }
            let pad = ((b - a) as i32 / 10).max(1);
            out.push([
                expanded[0] + (min_x - 2).max(0),
                expanded[1] + (a as i32 - pad).max(0),
                expanded[0] + (max_x + 3).min(cw as i32),
                expanded[1] + ((b as i32) + pad).min(ch as i32),
            ]);
        }
    }
    out
}

/// Score how well "lines along this axis" explains the ink mask: real text
/// lines are elongated along their reading axis, while cutting across the
/// glyphs in the wrong direction yields blobs or single glyphs.
fn orientation_score(mask: &[bool], w: usize, h: usize, vertical: bool) -> f32 {
    let (profile, length) = if vertical {
        (column_profile(mask, w, h), w)
    } else {
        (row_profile(mask, w, h), h)
    };
    let runs = runs_from_profile(&profile, length);
    let mut score = 0.0f32;
    for (a, b) in runs {
        let thickness = (b - a).max(1) as f32;
        let mut lo = usize::MAX;
        let mut hi = 0usize;
        if vertical {
            for x in a..b {
                for y in 0..h {
                    if mask[y * w + x] {
                        lo = lo.min(y);
                        hi = hi.max(y);
                    }
                }
            }
        } else {
            for y in a..b {
                for x in 0..w {
                    if mask[y * w + x] {
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                }
            }
        }
        if lo != usize::MAX {
            let aspect = (hi - lo + 1) as f32 / thickness;
            score += (aspect - 1.0).max(0.0);
        }

        // Inside one vertical candidate column, look at the individual glyph
        // bands along the column. Horizontal text read as one tall column has
        // row bands much wider than tall; true vertical CJK glyphs are roughly
        // square. Penalise that mismatch.
        if vertical {
            let mut sub_profile = vec![0f32; h];
            for y in 0..h {
                let mut count = 0usize;
                for x in a..b {
                    if mask[y * w + x] {
                        count += 1;
                    }
                }
                sub_profile[y] = count as f32;
            }
            for (sa, sb) in runs_from_profile(&sub_profile, h) {
                let mut min_x = usize::MAX;
                let mut max_x = 0usize;
                for y in sa..sb {
                    for x in a..b {
                        if mask[y * w + x] {
                            min_x = min_x.min(x);
                            max_x = max_x.max(x);
                        }
                    }
                }
                if min_x != usize::MAX {
                    let perp = (max_x - min_x + 1) as f32;
                    let thick = (sb - sa).max(1) as f32;
                    let ratio = perp / thick;
                    if ratio > 1.6 {
                        score -= (ratio - 1.6) * 1.5;
                    }
                }
            }
        }
    }
    score
}

fn row_profile(mask: &[bool], w: usize, h: usize) -> Vec<f32> {
    (0..h)
        .map(|y| (0..w).filter(|&x| mask[y * w + x]).count() as f32)
        .collect()
}

fn column_profile(mask: &[bool], w: usize, h: usize) -> Vec<f32> {
    (0..w)
        .map(|x| (0..h).filter(|&y| mask[y * w + x]).count() as f32)
        .collect()
}

/// Turn a projection profile into runs, merging micro-gaps, absorbing tiny
/// detached diacritic dots into the adjacent line, and dropping specks.
fn runs_from_profile(profile: &[f32], length: usize) -> Vec<(usize, usize)> {
    let max = profile.iter().cloned().fold(0.0f32, f32::max);
    if max <= 0.0 {
        return Vec::new();
    }
    let thr = (max * 0.05).max(1.0);
    let mut runs: Vec<[usize; 2]> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, v) in profile.iter().enumerate() {
        if *v > thr && start.is_none() {
            start = Some(i);
        }
        if *v <= thr {
            if let Some(s) = start.take() {
                runs.push([s, i]);
            }
        }
    }
    if let Some(s) = start {
        runs.push([s, length]);
    }
    let gap = (length / 50).max(1);
    let mut merged: Vec<[usize; 2]> = Vec::new();
    for r in runs {
        if let Some(last) = merged.last_mut() {
            if r[0] - last[1] <= gap {
                last[1] = r[1];
                continue;
            }
        }
        merged.push(r);
    }

    // Absorb thin fragments (for example the detached dots of Turkish İ/Ö/Ü
    // or other accents) into an adjacent full-height line instead of treating
    // the dots as their own text line.
    loop {
        let max_h = merged.iter().map(|r| r[1] - r[0]).max().unwrap_or(0);
        if merged.len() < 2 || max_h == 0 {
            break;
        }
        let mut changed = false;
        let mut i = 0;
        while i < merged.len() {
            let h_i = merged[i][1] - merged[i][0];
            if h_i * 3 < max_h {
                let mut target: Option<usize> = None;
                let mut best_gap = usize::MAX;
                if i > 0 {
                    let nh = merged[i - 1][1] - merged[i - 1][0];
                    let g = merged[i][0].saturating_sub(merged[i - 1][1]);
                    if nh > h_i && g <= (nh / 4).max(2) && g < best_gap {
                        best_gap = g;
                        target = Some(i - 1);
                    }
                }
                if i + 1 < merged.len() {
                    let nh = merged[i + 1][1] - merged[i + 1][0];
                    let g = merged[i + 1][0].saturating_sub(merged[i][1]);
                    if nh > h_i && g <= (nh / 4).max(2) && g < best_gap {
                        target = Some(i + 1);
                    }
                }
                if let Some(t) = target {
                    if t < i {
                        merged[t][1] = merged[i][1];
                    } else {
                        merged[t][0] = merged[i][0];
                    }
                    merged.remove(i);
                    changed = true;
                    continue;
                }
            }
            i += 1;
        }
        if !changed {
            break;
        }
    }

    // Recover tiny detached ink clusters (diacritic dots, accents) that sit
    // below the main projection threshold but belong to a nearby line.
    let thr_low = (max * 0.005).max(1.0);
    let max_h = merged.iter().map(|r| r[1] - r[0]).max().unwrap_or(0);
    if max_h > 0 && thr_low < thr {
        let mut low_runs: Vec<[usize; 2]> = Vec::new();
        let mut start_low: Option<usize> = None;
        for (i, v) in profile.iter().enumerate() {
            if *v > thr_low && start_low.is_none() {
                start_low = Some(i);
            }
            if *v <= thr_low {
                if let Some(s) = start_low.take() {
                    low_runs.push([s, i]);
                }
            }
        }
        if let Some(s) = start_low {
            low_runs.push([s, length]);
        }
        for lr in low_runs {
            if merged.iter().any(|r| lr[0] < r[1] && lr[1] > r[0]) {
                continue;
            }
            let lh = lr[1] - lr[0];
            if lh * 3 >= max_h {
                continue;
            }
            let mut prev: Option<(usize, usize)> = None;
            let mut next: Option<(usize, usize)> = None;
            for (idx, r) in merged.iter().enumerate() {
                if r[1] <= lr[0] {
                    prev = Some((idx, lr[0] - r[1]));
                } else if r[0] >= lr[1] && next.is_none() {
                    next = Some((idx, r[0] - lr[1]));
                }
            }
            let prev_ok = prev.and_then(|(idx, gap)| {
                let h = merged[idx][1] - merged[idx][0];
                (h > lh && gap <= (h / 4).max(2)).then_some((idx, gap))
            });
            let next_ok = next.and_then(|(idx, gap)| {
                let h = merged[idx][1] - merged[idx][0];
                (h > lh && gap <= (h / 4).max(2)).then_some((idx, gap))
            });
            // Prefer the nearest line; on a tie attach to the following line
            // (dots/accents usually sit above the glyph they belong to).
            match (prev_ok, next_ok) {
                (Some((pi, pg)), Some((ni, ng))) => {
                    if ng <= pg {
                        merged[ni][0] = lr[0];
                    } else {
                        merged[pi][1] = lr[1];
                    }
                }
                (None, Some((ni, _))) => merged[ni][0] = lr[0],
                (Some((pi, _)), None) => merged[pi][1] = lr[1],
                (None, None) => {}
            }
        }
    }

    let min_size = (length / 40).max(3);
    merged
        .into_iter()
        .filter(|r| r[1] - r[0] >= min_size)
        .map(|r| (r[0], r[1]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::runs_from_profile;

    #[test]
    fn thin_dot_run_sticks_to_neighbouring_line() {
        // 100px tall crop: a 4px "dot" row at y=26..30 followed by a 30px line
        // at y=33..63 (3px gap, too wide for the micro-gap merge).
        let mut profile = vec![0f32; 100];
        for v in &mut profile[26..30] {
            *v = 12.0;
        }
        for v in &mut profile[33..63] {
            *v = 100.0;
        }
        assert_eq!(runs_from_profile(&profile, 100), vec![(26, 63)]);
    }

    #[test]
    fn normal_lines_stay_separate() {
        let mut profile = vec![0f32; 100];
        for v in &mut profile[10..30] {
            *v = 100.0;
        }
        for v in &mut profile[40..60] {
            *v = 100.0;
        }
        assert_eq!(runs_from_profile(&profile, 100), vec![(10, 30), (40, 60)]);
    }
}
