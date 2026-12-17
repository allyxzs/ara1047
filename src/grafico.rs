use crate::core::{quality_band, SOURCES};

/// Deterministic bar chart of the demo sources' quality index.
pub fn grafico_svg() -> String {
    let mut rows = String::new();
    for (i, s) in SOURCES.iter().enumerate() {
        let y = 84 + i * 40;
        let width = s.quality as f64 * 4.2;
        let color = match quality_band(s.quality) {
            "good" => "#818cf8",
            "fair" => "#fbbf24",
            _ => "#fb7185",
        };
        rows.push_str(&format!(
            "<text x=\"56\" y=\"{}\" fill=\"#e0e7ff\" font-family=\"sans-serif\" font-size=\"15\">{}</text><rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"11\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#a5b4fc\" font-family=\"sans-serif\" font-size=\"14\">{}</text>\n",
            y + 5, s.name, y - 15, width, color, 312.0 + width, y + 5, s.quality
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"860\" height=\"520\" viewBox=\"0 0 860 520\">\n<rect width=\"100%\" height=\"100%\" fill=\"#0d1026\"/>\n<text x=\"56\" y=\"42\" fill=\"#eef2ff\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"bold\">ARA 1047 — Quality index by demo source</text>\n{}</svg>\n",
        rows
    )
}
