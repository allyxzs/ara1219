//! Core of ARA 1219 Logistics Simulator: freight scenario costing.
//!
//! Each scenario is costed from the user's own assumptions:
//! freight = distanceKm * ratePerKm, fuel liters = distanceKm /
//! consumptionKmPerLiter, fuel cost = liters * fuelPricePerLiter,
//! total = freight + fuel + tolls + otherCosts. Money values are in
//! whatever currency unit the user supplies; nothing is fetched.

#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    pub name: String,
    pub distance_km: f64,
    pub weight_kg: f64,
    pub rate_per_km: f64,
    pub fuel_price_per_liter: f64,
    pub consumption_km_per_liter: f64,
    pub tolls: f64,
    pub other_costs: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Costed {
    pub name: String,
    pub distance_km: f64,
    pub weight_kg: f64,
    pub freight_cost: f64,
    pub fuel_liters: f64,
    pub fuel_cost: f64,
    pub tolls: f64,
    pub other_costs: f64,
    pub total: f64,
    pub cost_per_kg: f64,
    pub cost_per_km: f64,
    /// Total if the fuel price rises 10% (sensitivity).
    pub fuel_up10_total: f64,
    /// Extra cost of that +10% fuel shock.
    pub fuel_up10_delta: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub cheapest: String,
    pub cheapest_per_kg: String,
    pub mean_total: f64,
    /// Most expensive total minus cheapest total.
    pub spread: f64,
    /// Scenarios ranked cheapest first (by total).
    pub ranking: Vec<Costed>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub fn cost(s: &Scenario) -> Result<Costed, String> {
    if s.name.is_empty() {
        return Err("scenario without name".into());
    }
    let checks = [
        ("distanceKm", s.distance_km, true),
        ("weightKg", s.weight_kg, true),
        ("ratePerKm", s.rate_per_km, false),
        ("fuelPricePerLiter", s.fuel_price_per_liter, false),
        ("consumptionKmPerLiter", s.consumption_km_per_liter, true),
        ("tolls", s.tolls, false),
        ("otherCosts", s.other_costs, false),
    ];
    for (field, v, positive) in checks {
        if !v.is_finite() || v < 0.0 || (positive && v == 0.0) {
            return Err(format!("invalid {} in {}", field, s.name));
        }
    }
    let freight = s.distance_km * s.rate_per_km;
    let liters = s.distance_km / s.consumption_km_per_liter;
    let fuel = liters * s.fuel_price_per_liter;
    let total = freight + fuel + s.tolls + s.other_costs;
    Ok(Costed {
        name: s.name.clone(),
        distance_km: s.distance_km,
        weight_kg: s.weight_kg,
        freight_cost: round2(freight),
        fuel_liters: round2(liters),
        fuel_cost: round2(fuel),
        tolls: round2(s.tolls),
        other_costs: round2(s.other_costs),
        total: round2(total),
        cost_per_kg: round4(total / s.weight_kg),
        cost_per_km: round4(total / s.distance_km),
        fuel_up10_total: round2(total + fuel * 0.10),
        fuel_up10_delta: round2(fuel * 0.10),
    })
}

pub fn simulate(scenarios: &[Scenario]) -> Result<Summary, String> {
    if scenarios.is_empty() {
        return Err("no scenarios".into());
    }
    let mut ranking = Vec::new();
    for s in scenarios {
        ranking.push(cost(s)?);
    }
    ranking.sort_by(|a, b| a.total.partial_cmp(&b.total).unwrap());
    let cheapest_per_kg = ranking
        .iter()
        .min_by(|a, b| a.cost_per_kg.partial_cmp(&b.cost_per_kg).unwrap())
        .unwrap()
        .name
        .clone();
    let mean = round2(ranking.iter().map(|c| c.total).sum::<f64>() / ranking.len() as f64);
    let spread = round2(ranking[ranking.len() - 1].total - ranking[0].total);
    Ok(Summary {
        count: ranking.len(),
        cheapest: ranking[0].name.clone(),
        cheapest_per_kg,
        mean_total: mean,
        spread,
        ranking,
    })
}

/// Deterministic offline demo: fictional scenarios, fixed reference date.
pub fn demo_scenarios() -> Vec<Scenario> {
    let mk = |name: &str, d: f64, w: f64, rate: f64, fuel: f64, cons: f64, tolls: f64, other: f64| Scenario {
        name: name.into(),
        distance_km: d,
        weight_kg: w,
        rate_per_km: rate,
        fuel_price_per_liter: fuel,
        consumption_km_per_liter: cons,
        tolls,
        other_costs: other,
    };
    vec![
        mk("Capital to Port", 420.0, 12000.0, 3.80, 6.10, 3.2, 185.0, 240.0),
        mk("Capital to Inland Hub", 780.0, 15000.0, 3.40, 5.95, 3.5, 310.0, 380.0),
        mk("Regional Short Haul", 180.0, 4000.0, 4.60, 6.25, 4.1, 64.0, 120.0),
        mk("Long Haul North", 1450.0, 18000.0, 3.05, 5.80, 3.0, 420.0, 650.0),
        mk("Backhaul Opportunity", 640.0, 9000.0, 2.90, 6.00, 3.6, 150.0, 200.0),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|c| {
            format!(
                "{{\"name\":\"{}\",\"distanceKm\":{},\"weightKg\":{},\"freightCost\":{},\"fuelLiters\":{},\"fuelCost\":{},\"tolls\":{},\"otherCosts\":{},\"total\":{},\"costPerKg\":{},\"costPerKm\":{},\"fuelUp10Total\":{},\"fuelUp10Delta\":{}}}",
                crate::json::escape(&c.name), c.distance_km, c.weight_kg, c.freight_cost,
                c.fuel_liters, c.fuel_cost, c.tolls, c.other_costs, c.total, c.cost_per_kg,
                c.cost_per_km, c.fuel_up10_total, c.fuel_up10_delta
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1219\",\"date\":\"2026-12-17\",\"count\":{},\"cheapest\":\"{}\",\"cheapestPerKg\":\"{}\",\"meanTotal\":{},\"spread\":{},\"ranking\":[{}]}}",
        s.count,
        crate::json::escape(&s.cheapest),
        crate::json::escape(&s.cheapest_per_kg),
        s.mean_total,
        s.spread,
        items.join(",")
    )
}
