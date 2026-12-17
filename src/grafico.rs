use crate::nucleo::{simulate, Scenario};

/// Stacked total-cost bars per scenario (freight / fuel / tolls / other),
/// cheapest first, deterministic byte-for-byte.
pub fn chart_svg(scenarios: &[Scenario]) -> String {
    let s = simulate(scenarios).expect("demo scenarios are valid");
    let max_total = s.ranking.iter().map(|c| c.total).fold(0.0f64, f64::max);
    let height = 120 + s.ranking.len() * 64;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Total freight cost by scenario\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#0a0b24\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#eef2ff\">ARA 1219 — Total cost by scenario (cheapest first)</text>\n",
        height
    ));
    // Legend
    let legend = [("freight", "#818cf8"), ("fuel", "#6366f1"), ("tolls", "#a78bfa"), ("other", "#c7d2fe")];
    let mut lx = 40;
    for (label, color) in legend {
        out.push_str(&format!(
            "<rect x=\"{}\" y=\"60\" width=\"16\" height=\"16\" rx=\"4\" fill=\"{}\"/><text x=\"{}\" y=\"73\" font-family=\"monospace\" font-size=\"14\" fill=\"#c7d2fe\">{}</text>",
            lx, color, lx + 22, label
        ));
        lx += 130;
    }
    out.push('\n');
    for (i, c) in s.ranking.iter().enumerate() {
        let y = 96 + i * 64;
        let scale = 400.0 / max_total;
        let parts = [
            (c.freight_cost, "#818cf8"),
            (c.fuel_cost, "#6366f1"),
            (c.tolls, "#a78bfa"),
            (c.other_costs, "#c7d2fe"),
        ];
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#c7d2fe\">{}</text>",
            y + 22,
            crate::json::escape(&c.name)
        ));
        let mut x = 280.0f64;
        for (value, color) in parts {
            let w = value * scale;
            if w > 0.05 {
                out.push_str(&format!(
                    "<rect x=\"{:.1}\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"6\" fill=\"{}\"/>",
                    x, y, w, color
                ));
            }
            x += w;
        }
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2}</text>\n",
            x + 12.0,
            y + 22,
            c.total
        ));
    }
    out.push_str("</svg>\n");
    out
}
