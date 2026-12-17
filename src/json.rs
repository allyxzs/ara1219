//! Minimal JSON helpers (no external crates): parse scenario objects, escape strings.
use crate::nucleo::Scenario;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"scenarios":[{...}, ...]} (also accepts a bare array).
/// Required per scenario: name, distanceKm, weightKg, ratePerKm,
/// fuelPricePerLiter, consumptionKmPerLiter. tolls and otherCosts
/// default to 0 when omitted.
pub fn parse_scenarios(input: &str) -> Result<Vec<Scenario>, String> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if let Some(rel) = input[i..].find('}') {
                let obj = &input[i..=i + rel];
                // Flat objects only: skip the wrapper that nests scenarios.
                if !obj[1..].contains('{') {
                    if let Some(name) = field_str(obj, "name") {
                        let req = |key: &str| {
                            field_num(obj, key).ok_or_else(|| format!("missing {} in {}", key, name))
                        };
                        out.push(Scenario {
                            name: name.clone(),
                            distance_km: req("distanceKm")?,
                            weight_kg: req("weightKg")?,
                            rate_per_km: req("ratePerKm")?,
                            fuel_price_per_liter: req("fuelPricePerLiter")?,
                            consumption_km_per_liter: req("consumptionKmPerLiter")?,
                            tolls: field_num(obj, "tolls").unwrap_or(0.0),
                            other_costs: field_num(obj, "otherCosts").unwrap_or(0.0),
                        });
                    }
                    i += rel + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    if out.is_empty() {
        return Err("no scenarios found".into());
    }
    Ok(out)
}
