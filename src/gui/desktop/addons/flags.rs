use super::*;

// Row-major order of the 48 x 36 tiles in assets/flags.png. A flag is only
// a visual cue. Keep the actual language code and full name alongside it.
const CODES: &[&str] = &[
    "en", "fr", "es", "pt", "pt-br", "de", "it", "ja", "ko", "zh", "zh-hant", "ru", "uk", "tr",
    "ar", "id", "hi", "ur", "pl", "nl", "el", "vi", "th", "fil", "he", "fa", "bn", "bg", "cs",
    "ro", "es-mx", "hu", "sv", "no", "da", "fi", "is", "hr", "sr", "sk", "sl", "et", "lv", "lt",
    "be", "ka", "hy", "az", "kk", "ky", "uz", "mn", "ms", "km", "lo", "ne", "si", "am", "ps", "af",
    "sq", "sw", "ga", "ca", "eu", "mk", "tg", "tk",
];

fn flag_index(code: &str) -> Option<usize> {
    let normalized = match code {
        "zh-hans" | "zh-cn" => "zh",
        "zh-tw" => "zh-hant",
        "tl" => "fil",
        "nb" => "no",
        "pt-pt" => "pt",
        "en-gb" => "en",
        other => other,
    };
    CODES.iter().position(|c| *c == normalized)
}

pub(super) fn atlas(ctx: &Context) -> egui::TextureHandle {
    let img = image::load_from_memory(include_bytes!("../../../../assets/flags.png"))
        .expect("embedded flags")
        .into_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    );
    ctx.load_texture("extension-flags", color, egui::TextureOptions::LINEAR)
}

fn language_codes(ext: &AvailableExtension, selected: &[String]) -> Vec<String> {
    let mut codes = Vec::new();
    for lang in ext.languages() {
        let code = lang.to_ascii_lowercase();
        if !code.is_empty() && !codes.contains(&code) {
            codes.push(code)
        }
    }
    if !selected.is_empty() && codes.iter().any(|lang| language_matches(selected, lang)) {
        codes.retain(|lang| language_matches(selected, lang));
    }
    codes
}

pub(super) fn language(
    ui: &Ui,
    p: &Palette,
    atlas: &egui::TextureHandle,
    center: egui::Pos2,
    ext: Option<&AvailableExtension>,
    selected: &[String],
    pkg: &str,
) {
    let codes = ext.map(|e| language_codes(e, selected)).unwrap_or_default();
    let single = match codes.as_slice() {
        [code] => Some(code.as_str()),
        _ => None,
    };
    let label = match single {
        Some(code) => language_badge(code),
        None if codes.is_empty() => "—".into(),
        None => format!("{} +{}", language_badge(&codes[0]), codes.len() - 1),
    };
    let flag = Rect::from_center_size(center - vec2(0., 9.), vec2(24., 18.));
    if let Some(index) = single.and_then(flag_index) {
        let first = egui::pos2((index % 10) as f32 * 48., (index / 10) as f32 * 36.);
        let size = atlas.size_vec2();
        let uv = Rect::from_min_max(
            ((first.to_vec2() + vec2(0.5, 0.5)) / size).to_pos2(),
            ((first.to_vec2() + vec2(47.5, 35.5)) / size).to_pos2(),
        );
        egui::Image::new(atlas)
            .uv(uv)
            .rounding(2.)
            .paint_at(ui, flag);
    } else {
        let c = flag.center();
        let pen = ui.painter();
        let stroke = Stroke::new(1.4, p.on_surface_variant);
        pen.circle_stroke(c, 9., stroke);
        pen.add(egui::Shape::ellipse_stroke(c, vec2(4., 9.), stroke));
        pen.line_segment([c - vec2(9., 0.), c + vec2(9., 0.)], stroke);
    }
    ui.painter().text(
        center + vec2(0., 11.),
        Align2::CENTER_CENTER,
        label,
        font_medium(11.),
        p.on_surface_variant,
    );
    if !codes.is_empty() {
        ui.interact(
            Rect::from_center_size(center, vec2(62., 44.)),
            ui.id().with(("languages", pkg)),
            Sense::hover(),
        )
        .on_hover_text_at_pointer(
            codes
                .iter()
                .map(|code| language_display_name(code))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atlas_matches_known_languages_and_uses_a_generic_marker_for_other_codes() {
        let img = image::load_from_memory(include_bytes!("../../../../assets/flags.png"))
            .unwrap()
            .into_rgba8();
        assert_eq!(
            img.dimensions(),
            (480, 36 * CODES.len().div_ceil(10) as u32)
        );
        for (i, code) in CODES.iter().enumerate() {
            assert_eq!(flag_index(code), Some(i));
            assert!(img.get_pixel((i % 10 * 48 + 24) as u32, (i / 10 * 36 + 18) as u32)[3] > 0);
        }
        assert_ne!(flag_index("pt-br"), flag_index("pt"));
        assert_eq!(flag_index("all"), None);
        assert_eq!(flag_index("es-419"), None);
    }
}
