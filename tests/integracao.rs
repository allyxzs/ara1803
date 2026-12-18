use ara1803::grafico::grafico_svg;
use ara1803::json;
use ara1803::nucleo::{check_journey, demo_request};
use ara1803::web::PAGE;

#[test]
fn demo_journey_totals_and_tight_buffer() {
    let j = check_journey(&demo_request()).unwrap();
    assert_eq!(j.total_min, 355);
    assert_eq!(j.ride_min, 313);
    assert_eq!(j.wait_min, 42);
    assert_eq!(j.distance_km, 540.0);
    assert_eq!(j.min_buffer_min, Some(12));
    assert_eq!(j.tight_connections, 1);
    assert_eq!(j.legs[1].buffer_class, "comfortable");
    assert_eq!(j.legs[2].buffer_class, "tight");
}

#[test]
fn example_file_matches_demo() {
    let raw = std::fs::read_to_string("exemplo/viagem.json").unwrap();
    let j = check_journey(&json::parse(&raw).unwrap()).unwrap();
    assert_eq!(j.total_min, 355);
}

#[test]
fn broken_chain_and_negative_buffer_fail() {
    let bad = json::parse(r#"{"legs":[
      {"train":"A","from":"X","to":"Y","depart":"08:00","arrive":"09:00"},
      {"train":"B","from":"Z","to":"W","depart":"09:30","arrive":"10:00"}]}"#).unwrap();
    assert!(check_journey(&bad).is_err());
    let neg = json::parse(r#"{"legs":[
      {"train":"A","from":"X","to":"Y","depart":"08:00","arrive":"09:00"},
      {"train":"B","from":"Y","to":"W","depart":"08:50","arrive":"10:00"}]}"#).unwrap();
    assert!(check_journey(&neg).is_err());
}

#[test]
fn json_parser_roundtrip() {
    let v = json::parse(r#"{"a":[1,2.5,"x\u00e7",true,null]}"#).unwrap();
    assert!(v.to_json().contains("xç"));
    assert!(json::parse("{bad").is_err());
}

#[test]
fn grafico_deterministic() {
    let j = check_journey(&demo_request()).unwrap();
    assert_eq!(grafico_svg(&j), grafico_svg(&j));
}

#[test]
fn page_trilingual() {
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "ara1803-lang"] {
        assert!(PAGE.contains(frag), "missing {}", frag);
    }
    let seg = PAGE.split("const I18N=").nth(1).unwrap().split(";\nlet lang").next().unwrap();
    for key in ["title", "subtitle", "hero", "journey", "total", "minutes", "ride", "waiting", "buffer", "tight", "okbuffer", "comfortable", "arrival", "distance", "speed", "verdict", "platform", "warning", "safe", "try", "tryhint", "run", "ok", "err", "limits"] {
        assert_eq!(seg.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key);
    }
}

#[test]
fn readmes_linked() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
