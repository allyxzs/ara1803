use ara1803::grafico::grafico_svg;
use ara1803::json;
use ara1803::nucleo::{check_journey, demo_request, Journey};
use ara1803::web;
use std::process::exit;

fn print_journey(j: &Journey) {
    println!("{} -> {} · {} legs", j.depart, j.arrive, j.legs.len());
    for leg in &j.legs {
        if let Some(b) = leg.buffer_before_min {
            println!("  connection at {}: buffer {} min ({})", leg.from, b, leg.buffer_class);
        }
        println!("{:<8} {} {} -> {} {} · {} min · {:.0} km · platform {}",
            leg.train, leg.from, leg.depart, leg.to, leg.arrive, leg.ride_min, leg.distance_km, leg.platform);
    }
    println!("total {} min (ride {} + waiting {}) · {:.0} km · avg {:.1} km/h · min buffer {} min · {} tight",
        j.total_min, j.ride_min, j.wait_min, j.distance_km, j.avg_speed_kmh,
        j.min_buffer_min.map(|b| b.to_string()).unwrap_or_else(|| "-".into()), j.tight_connections);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1803 1.0.0"),
            "demo" => {
                println!("ARA 1803 — Train Journey Planner (demo, 2026-12-18)");
                print_journey(&check_journey(&demo_request())?);
            }
            "journey" => {
                let file = args.get(1).ok_or("usage: ara1803 journey exemplo/viagem.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                print_journey(&check_journey(&json::parse(&raw)?)?);
            }
            "grafico" => {
                let svg = grafico_svg(&check_journey(&demo_request())?);
                if let Some(path) = args.get(1) {
                    std::fs::write(path, &svg).map_err(|e| e.to_string())?;
                    println!("grafico written to {}", path);
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1803 [demo|journey <file>|grafico [path]|serve|--version]".into()),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
