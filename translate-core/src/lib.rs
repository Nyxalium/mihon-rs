//! Embedded comic / manga / webtoon translation core.
//!
//! Extracted from the standalone `comic-translate-rs` project as a reusable
//! library: RT-DETR-v2 text/bubble detection, PP-OCRv5/v6 recognition, Google /
//! OpenAI-compatible / DeepL-bridge translation, AOT-GAN inpainting and outlined
//! text rendering. Tauri/UI modules from the original app are intentionally not
//! included.

pub mod accel;
pub mod bridge;
pub mod detect;
pub mod fonts;
pub mod imageutil;
pub mod inpaint;
pub mod lines;
pub mod ocr;
pub mod pipeline;
pub mod render;
pub mod translate;
pub mod types;

pub use accel::Device;
pub use pipeline::{Config, PageOutput, Pipeline, Renderer};
pub use types::{Rect, TextBlock};
