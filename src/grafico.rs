use crate::nucleo::Journey;

/// Deterministic SVG: ride minutes per leg plus connection buffers.
pub fn grafico_svg(j: &Journey) -> String {
    let mut rows: Vec<(String, f64, &str)> = Vec::new();
    for leg in &j.legs {
        if let Some(b) = leg.buffer_before_min {
            let color = if leg.buffer_class == "tight" { "#f87171" } else { "#2dd4bf" };
            rows.push((format!("buffer at {}", leg.from), b as f64, color));
        }
        rows.push((format!("{} {}→{}", leg.train, leg.from, leg.to), leg.ride_min as f64, "#4ade80"));
    }
    let max = rows.iter().map(|r| r.1).fold(1.0f64, f64::max);
    let h = 90 + rows.len() * 54;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\"><rect width=\"760\" height=\"{}\" fill=\"#0b1220\"/><text x=\"32\" y=\"44\" fill=\"#eef4fb\" font-size=\"24\" font-weight=\"bold\">ARA 1803 · leg and buffer minutes</text>",
        h, h);
    for (i, (label, val, color)) in rows.iter().enumerate() {
        let y = 72 + i * 54;
        let w = val / max * 340.0;
        out += &format!(
            "<text x=\"32\" y=\"{}\" fill=\"#c8d6e4\" font-size=\"16\">{}</text><rect x=\"340\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#eef4fb\" font-size=\"16\" font-weight=\"bold\">{:.0} min</text>",
            y + 20, label, y, w, color, 352.0 + w, y + 20, val);
    }
    out += "</svg>\n";
    out
}
