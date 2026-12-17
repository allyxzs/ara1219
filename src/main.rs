use ara1219::grafico::chart_svg;
use ara1219::json::parse_scenarios;
use ara1219::nucleo::{demo_scenarios, simulate, summary_json, Summary};
use ara1219::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1219 — Simulador de Logística (demo, 2026-12-17)",
        "es" => "ARA 1219 — Simulador de Logística (demo, 2026-12-17)",
        _ => "ARA 1219 — Logistics Simulator (demo, 2026-12-17)",
    };
    println!("{}", title);
    for (i, c) in s.ranking.iter().enumerate() {
        println!(
            "{}. {:<22} total {:>9.2} | freight {:>8.2} fuel {:>8.2} ({:.2} L) tolls {:>7.2} other {:>7.2} | per kg {:.4} per km {:.4} | fuel +10% -> {:.2} (+{:.2})",
            i + 1, c.name, c.total, c.freight_cost, c.fuel_cost, c.fuel_liters, c.tolls,
            c.other_costs, c.cost_per_kg, c.cost_per_km, c.fuel_up10_total, c.fuel_up10_delta
        );
    }
    println!(
        "{} scenarios · cheapest {} · cheapest per kg {} · mean total {:.2} · spread {:.2}",
        s.count, s.cheapest, s.cheapest_per_kg, s.mean_total, s.spread
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12190").expect("bind 127.0.0.1:12190");
    println!("ARA 1219 Logistics Simulator at http://127.0.0.1:12190");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1219\",\"porta\":12190}");
        } else if first.starts_with("GET /api/demo") {
            let s = simulate(&demo_scenarios()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/simulate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_scenarios(body).and_then(|sc| simulate(&sc)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1219::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1219 1.0.0"),
        "demo" => show(&simulate(&demo_scenarios()).unwrap(), lang),
        "simulate" | "simular" => {
            let path = args.get(1).expect("usage: ara1219 simulate exemplo/cenarios.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let scenarios = parse_scenarios(&raw).expect("parse scenarios");
            show(&simulate(&scenarios).expect("simulate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_scenarios())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | simulate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
