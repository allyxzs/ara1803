//! Intercity train journey checker: legs, connection buffers, verdict.
use crate::json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Leg {
    pub train: String, pub from: String, pub to: String,
    pub depart: String, pub arrive: String,
    pub ride_min: i64, pub distance_km: f64, pub platform: String,
    pub buffer_before_min: Option<i64>, pub buffer_class: String,
}

#[derive(Debug, Clone)]
pub struct Journey {
    pub legs: Vec<Leg>, pub total_min: i64, pub ride_min: i64, pub wait_min: i64,
    pub distance_km: f64, pub avg_speed_kmh: f64,
    pub min_buffer_min: Option<i64>, pub tight_connections: usize,
    pub depart: String, pub arrive: String,
}

pub fn parse_time(s: &str) -> Result<i64, String> {
    let mut parts = s.split(':');
    let h: i64 = parts.next().and_then(|x| x.parse().ok()).ok_or("invalid time")?;
    let m: i64 = parts.next().and_then(|x| x.parse().ok()).ok_or("invalid time")?;
    if parts.next().is_some() || !(0..=29).contains(&h) || !(0..=59).contains(&m) {
        return Err(format!("invalid time: {}", s));
    }
    Ok(h * 60 + m)
}

fn req_str(v: &Value, key: &str) -> Result<String, String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
        .ok_or_else(|| format!("missing string field {}", key))
}

pub fn check_journey(req: &Value) -> Result<Journey, String> {
    let min_buffer = req.get("min_buffer_min").and_then(|v| v.as_f64()).unwrap_or(15.0) as i64;
    if min_buffer < 0 { return Err("min_buffer_min must be >= 0".into()); }
    let raw_legs = req.get("legs").and_then(|v| v.as_arr()).ok_or("missing legs array")?;
    if raw_legs.is_empty() { return Err("no legs provided".into()); }
    let mut legs: Vec<Leg> = Vec::new();
    let mut prev_arrive: Option<i64> = None;
    let mut prev_to = String::new();
    for raw in raw_legs {
        let from = req_str(raw, "from")?;
        let to = req_str(raw, "to")?;
        let depart = req_str(raw, "depart")?;
        let arrive = req_str(raw, "arrive")?;
        let dep = parse_time(&depart)?;
        let arr = parse_time(&arrive)?;
        if arr <= dep { return Err(format!("leg {}->{} arrives before departing", from, to)); }
        let (buffer, class) = match prev_arrive {
            None => (None, "start".to_string()),
            Some(pa) => {
                if from != prev_to {
                    return Err(format!("legs do not chain: {} then {}", prev_to, from));
                }
                let b = dep - pa;
                if b < 0 { return Err("connection departs before previous arrival".into()); }
                let class = if b < min_buffer { "tight" }
                    else if b < min_buffer * 2 { "ok" } else { "comfortable" };
                (Some(b), class.to_string())
            }
        };
        legs.push(Leg {
            train: req_str(raw, "train")?,
            from: from.clone(), to: to.clone(), depart, arrive,
            ride_min: arr - dep,
            distance_km: raw.get("distance_km").and_then(|v| v.as_f64()).unwrap_or(0.0),
            platform: raw.get("platform").and_then(|v| v.as_str()).unwrap_or("—").to_string(),
            buffer_before_min: buffer, buffer_class: class,
        });
        prev_arrive = Some(arr);
        prev_to = to;
    }
    let ride: i64 = legs.iter().map(|l| l.ride_min).sum();
    let wait: i64 = legs.iter().filter_map(|l| l.buffer_before_min).sum();
    let distance: f64 = legs.iter().map(|l| l.distance_km).sum();
    Ok(Journey {
        depart: legs.first().unwrap().depart.clone(),
        arrive: legs.last().unwrap().arrive.clone(),
        total_min: ride + wait, ride_min: ride, wait_min: wait,
        distance_km: (distance * 10.0).round() / 10.0,
        avg_speed_kmh: if ride > 0 { (distance / (ride as f64 / 60.0) * 10.0).round() / 10.0 } else { 0.0 },
        min_buffer_min: legs.iter().filter_map(|l| l.buffer_before_min).min(),
        tight_connections: legs.iter().filter(|l| l.buffer_class == "tight").count(),
        legs,
    })
}

pub fn journey_json(j: &Journey) -> Value {
    let mut root = BTreeMap::new();
    let legs: Vec<Value> = j.legs.iter().map(|l| {
        let mut m = BTreeMap::new();
        m.insert("train".into(), Value::Str(l.train.clone()));
        m.insert("from".into(), Value::Str(l.from.clone()));
        m.insert("to".into(), Value::Str(l.to.clone()));
        m.insert("depart".into(), Value::Str(l.depart.clone()));
        m.insert("arrive".into(), Value::Str(l.arrive.clone()));
        m.insert("ride_min".into(), Value::Num(l.ride_min as f64));
        m.insert("distance_km".into(), Value::Num(l.distance_km));
        m.insert("platform".into(), Value::Str(l.platform.clone()));
        m.insert("buffer_before_min".into(), l.buffer_before_min.map(|b| Value::Num(b as f64)).unwrap_or(Value::Null));
        m.insert("buffer_class".into(), Value::Str(l.buffer_class.clone()));
        Value::Obj(m)
    }).collect();
    root.insert("legs".into(), Value::Arr(legs));
    root.insert("total_min".into(), Value::Num(j.total_min as f64));
    root.insert("ride_min".into(), Value::Num(j.ride_min as f64));
    root.insert("wait_min".into(), Value::Num(j.wait_min as f64));
    root.insert("distance_km".into(), Value::Num(j.distance_km));
    root.insert("avg_speed_kmh".into(), Value::Num(j.avg_speed_kmh));
    root.insert("min_buffer_min".into(), j.min_buffer_min.map(|b| Value::Num(b as f64)).unwrap_or(Value::Null));
    root.insert("tight_connections".into(), Value::Num(j.tight_connections as f64));
    root.insert("depart".into(), Value::Str(j.depart.clone()));
    root.insert("arrive".into(), Value::Str(j.arrive.clone()));
    Value::Obj(root)
}

pub fn demo_request() -> Value {
    crate::json::parse(r#"{"min_buffer_min":15,"legs":[
      {"train":"IC 721","from":"Alvorada","to":"Vale Verde","depart":"07:10","arrive":"09:05","distance_km":210,"platform":"3"},
      {"train":"IC 845","from":"Vale Verde","to":"Porto Alto","depart":"09:35","arrive":"11:20","distance_km":180,"platform":"1"},
      {"train":"RE 112","from":"Porto Alto","to":"Serra Clara","depart":"11:32","arrive":"13:05","distance_km":150,"platform":"5"}]}"#)
        .expect("demo json")
}
