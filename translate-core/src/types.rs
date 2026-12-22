//! Core data types shared across the pipeline.

/// Axis-aligned bounding box in absolute image coordinates: [x1, y1, x2, y2].
pub type Rect = [i32; 4];

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextClass {
    Bubble,
    TextBubble,
    TextFree,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug)]
pub struct TextBlock {
    /// Text region (absolute coords).
    pub rect: Rect,
    /// Owning speech bubble, when detected.
    pub bubble: Option<Rect>,
    pub class: TextClass,
    /// Individual text lines (absolute coords), filled by the line segmenter.
    pub lines: Vec<Rect>,
    /// Per-line OCR results.
    pub texts: Vec<String>,
    /// Joined source text.
    pub text: String,
    /// Machine translation of `text`.
    pub translation: String,
    /// Estimated foreground (text) colour.
    pub font_color: Option<[u8; 3]>,
    pub direction: Direction,
    /// Kullanıcının elle seçtiği yazı boyutu (None = otomatik sığdırma).
    pub font_size: Option<f32>,
    /// Kullanıcının seçtiği hizalama (None = render ayarı).
    pub align: Option<crate::render::Align>,
}

impl TextBlock {
    pub fn new(rect: Rect, class: TextClass, bubble: Option<Rect>) -> Self {
        let w = (rect[2] - rect[0]).max(1);
        let h = (rect[3] - rect[1]).max(1);
        let direction = if h as f32 > w as f32 * 1.4 {
            Direction::Vertical
        } else {
            Direction::Horizontal
        };
        Self {
            rect,
            bubble,
            class,
            lines: Vec::new(),
            texts: Vec::new(),
            text: String::new(),
            translation: String::new(),
            font_color: None,
            direction,
            font_size: None,
            align: None,
        }
    }

    pub fn center(&self) -> (f32, f32) {
        (
            (self.rect[0] + self.rect[2]) as f32 / 2.0,
            (self.rect[1] + self.rect[3]) as f32 / 2.0,
        )
    }
}

pub fn rect_w(r: Rect) -> i32 {
    r[2] - r[0]
}
pub fn rect_h(r: Rect) -> i32 {
    r[3] - r[1]
}
pub fn rect_area(r: Rect) -> f32 {
    (rect_w(r).max(0) as f32) * (rect_h(r).max(0) as f32)
}

/// Intersection over union of two rectangles.
pub fn iou(a: Rect, b: Rect) -> f32 {
    let x1 = a[0].max(b[0]);
    let y1 = a[1].max(b[1]);
    let x2 = a[2].min(b[2]);
    let y2 = a[3].min(b[3]);
    let inter = (x2 - x1).max(0) as f32 * (y2 - y1).max(0) as f32;
    let uni = rect_area(a) + rect_area(b) - inter;
    if uni <= 0.0 {
        0.0
    } else {
        inter / uni
    }
}

pub fn overlap(a: Rect, b: Rect, threshold: f32) -> bool {
    iou(a, b) >= threshold
}

/// True when `inner` lies entirely within `outer`.
pub fn fits(outer: Rect, inner: Rect) -> bool {
    outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3]
}

/// True when `inner` is at least `threshold` covered by `outer`.
pub fn mostly_contained(outer: Rect, inner: Rect, threshold: f32) -> bool {
    let ia = rect_area(inner);
    if ia <= 0.0 || rect_area(outer) < ia {
        return false;
    }
    let ix1 = inner[0].max(outer[0]);
    let iy1 = inner[1].max(outer[1]);
    let ix2 = inner[2].min(outer[2]);
    let iy2 = inner[3].min(outer[3]);
    let inter = (ix2 - ix1).max(0) as f32 * (iy2 - iy1).max(0) as f32;
    inter / ia >= threshold
}

pub fn merge_boxes(a: Rect, b: Rect) -> Rect {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// Shrink a rectangle uniformly toward its centre.
pub fn shrink_bbox(r: Rect, percent: f32) -> Rect {
    let cx = (r[0] + r[2]) as f32 / 2.0;
    let cy = (r[1] + r[3]) as f32 / 2.0;
    let w = (r[2] - r[0]) as f32 * (1.0 - percent);
    let h = (r[3] - r[1]) as f32 * (1.0 - percent);
    let out = [
        (cx - w / 2.0) as i32,
        (cy - h / 2.0) as i32,
        (cx + w / 2.0) as i32,
        (cy + h / 2.0) as i32,
    ];
    if out[2] <= out[0] || out[3] <= out[1] {
        r
    } else {
        out
    }
}

/// Expand a rectangle by a percentage of its own size, clamped to the image.
pub fn adjust_coords(r: Rect, w_pct: i32, h_pct: i32, img_w: i32, img_h: i32) -> Rect {
    let w = r[2] - r[0];
    let h = r[3] - r[1];
    let ox = ((w * w_pct) / 100) / 2;
    let oy = ((h * h_pct) / 100) / 2;
    [
        (r[0] - ox).max(0),
        (r[1] - oy).max(0),
        (r[2] + ox).min(img_w),
        (r[3] + oy).min(img_h),
    ]
}

pub fn clamp_rect(r: Rect, img_w: i32, img_h: i32) -> Rect {
    [
        r[0].clamp(0, img_w),
        r[1].clamp(0, img_h),
        r[2].clamp(0, img_w),
        r[3].clamp(0, img_h),
    ]
}
