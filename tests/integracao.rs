use ara1219::grafico::chart_svg;
use ara1219::json::parse_scenarios;
use ara1219::nucleo::{cost, demo_scenarios, simulate, summary_json, Scenario};
use ara1219::web::PAGE;

#[test]
fn demo_ranking_cheapest_first() {
    let s = simulate(&demo_scenarios()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.cheapest, "Regional Short Haul");
    assert_eq!(s.cheapest_per_kg, "Capital to Port");
    assert_eq!(s.ranking[0].total, 1286.39);
    assert_eq!(s.ranking[4].name, "Long Haul North");
    assert!(s.ranking.windows(2).all(|w| w[0].total <= w[1].total));
    assert_eq!(s.mean_total, 4068.90);
    assert_eq!(s.spread, 7009.44);
}

#[test]
fn cost_math() {
    let port = &demo_scenarios()[0]; // Capital to Port
    let c = cost(port).unwrap();
    assert_eq!(c.freight_cost, 1596.00); // 420 km * 3.80
    assert_eq!(c.fuel_liters, 131.25); // 420 / 3.2
    assert_eq!(c.fuel_cost, 800.63); // 131.25 * 6.10
    assert_eq!(c.total, 2821.63); // freight + fuel + 185 tolls + 240 other
    assert_eq!(c.cost_per_kg, 0.2351);
    assert_eq!(c.cost_per_km, 6.7182);
}

#[test]
fn sensitivity_fuel_plus_10() {
    let c = cost(&demo_scenarios()[0]).unwrap();
    assert_eq!(c.fuel_up10_delta, 80.06);
    assert_eq!(c.fuel_up10_total, 2901.69);
    assert!(c.fuel_up10_total > c.total);
}

#[test]
fn validation_errors() {
    assert!(simulate(&[]).is_err());
    let base = demo_scenarios()[0].clone();
    let mut bad = base.clone();
    bad.distance_km = 0.0;
    assert!(cost(&bad).is_err());
    let mut bad = base.clone();
    bad.consumption_km_per_liter = 0.0;
    assert!(cost(&bad).is_err());
    let mut bad = base.clone();
    bad.tolls = -1.0;
    assert!(cost(&bad).is_err());
    let mut bad = base;
    bad.name = String::new();
    assert!(cost(&bad).is_err());
    assert!(parse_scenarios("{}").is_err());
    assert!(parse_scenarios("{\"scenarios\":[{\"name\":\"x\"}]}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/cenarios.json").unwrap();
    let scenarios = parse_scenarios(&raw).unwrap();
    assert_eq!(scenarios.len(), 5);
    let s = simulate(&scenarios).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"cheapest\":\"Regional Short Haul\""));
    assert!(json.contains("\"fuelUp10Delta\":27.44"));
}

#[test]
fn parse_bare_array_and_optional_fields() {
    // Bare array, tolls/otherCosts omitted -> default 0.
    let raw = "[{\"name\":\"Solo\",\"distanceKm\":100,\"weightKg\":1000,\"ratePerKm\":2,\"fuelPricePerLiter\":5,\"consumptionKmPerLiter\":4}]";
    let scenarios = parse_scenarios(raw).unwrap();
    assert_eq!(scenarios.len(), 1);
    let c = cost(&scenarios[0]).unwrap();
    assert_eq!(c.tolls, 0.0);
    assert_eq!(c.total, 325.00); // 200 freight + 25 L * 5 fuel
    let _: Scenario = scenarios[0].clone();
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_scenarios()), chart_svg(&demo_scenarios()));
    let svg = chart_svg(&demo_scenarios());
    assert!(svg.contains("Regional Short Haul"));
    assert!(svg.contains("1286.39"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1219-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "/api/simulate", "/api/demo"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "ranking", "breakdown", "freight", "fuel",
                "liters", "tolls", "other", "total", "perkg", "perkm", "distance",
                "weight", "sensitivity", "besttotal", "bestperkg", "meantotal",
                "spread", "trytitle", "tryhint", "simulate", "ok", "err", "limits"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "assets/logo.svg"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
