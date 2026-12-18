use crate::json;
use crate::nucleo::{check_journey, demo_request, journey_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 18030;
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1803 — Train Journey Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#4ade8033,transparent),radial-gradient(820px 520px at 112% 112%,#2dd4bf2b,transparent),#070b14;color:#eef4fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#4ade80,#2dd4bf);color:#0a0e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:32px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #4ade80}
.row.warn{border-left-color:#f87171}.row.best{border-left-color:#2dd4bf;background:rgba(255,255,255,.1)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050a12;color:#eef4fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#4ade80,#2dd4bf);color:#0a0e16;cursor:pointer;margin-top:12px}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:18px}
.big{font-size:clamp(44px,7vw,72px);font-weight:800;line-height:1}
.rail-card{margin-top:20px}
.track{position:relative;margin:10px 0 4px 34px;padding-left:54px}
.track:before{content:"";position:absolute;left:14px;top:8px;bottom:8px;width:26px;background:repeating-linear-gradient(180deg,#2dd4bf 0 8px,transparent 8px 30px);border-left:5px solid #4ade80;border-right:5px solid #4ade80;border-radius:6px}
.station{position:relative;padding:14px 0}
.station .dot{position:absolute;left:-54px;top:16px;width:30px;height:30px;margin-left:12px;border-radius:50%;background:#fff;border:6px solid #2dd4bf;z-index:1}
.station b{font-size:22px}.station span{color:#a9bccd}
.buffer{display:inline-block;margin:2px 0 2px 6px;padding:5px 14px;border-radius:999px;font-weight:800;background:rgba(255,255,255,.1);border:1px solid #4ade80}
.buffer.tight{background:#f87171;color:#1a0505;border-color:#f87171}
.buffer.comfortable{background:#4ade80;color:#06130a}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1803</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card rail-card"><h2 data-i18n="hero"></h2>
<div class="track" id="track"></div>
<h2 data-i18n="journey"></h2><div id="legs"></div></section>
<div class="kpis"><div class="kpi"><span data-i18n="total"></span><b id="k-total">–</b></div><div class="kpi"><span data-i18n="ride"></span><b id="k-ride">–</b></div><div class="kpi"><span data-i18n="waiting"></span><b id="k-wait">–</b></div><div class="kpi"><span data-i18n="distance"></span><b id="k-dist">–</b></div><div class="kpi"><span data-i18n="speed"></span><b id="k-speed">–</b></div><div class="kpi"><span data-i18n="arrival"></span><b id="k-arr">–</b></div></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en":{"title":"Train Journey Planner","subtitle":"Intercity legs with connection buffers judged honestly — private and offline.","hero":"Rail timeline","journey":"Journey legs","total":"Total","minutes":"min","ride":"ride","waiting":"waiting","buffer":"buffer","tight":"tight","okbuffer":"ok","comfortable":"comfortable","arrival":"Arrival","distance":"Distance","speed":"Avg speed","verdict":"Verdict","platform":"platform","warning":"Tight connection below your minimum buffer.","safe":"All connections meet your minimum buffer.","try":"Check your journey","tryhint":"Paste JSON like the example (min_buffer_min, legs) and check locally.","run":"Check journey","ok":"Journey updated.","err":"Invalid JSON or legs do not chain.","limits":"Honest limits: trains and times you provide, no live delays or ticket sales. Check the railway operator."},"pt":{"title":"Planejador de Viagens de Trem","subtitle":"Trechos intermunicipais com margens de conexão julgadas com honestidade — privado e offline.","hero":"Linha do tempo nos trilhos","journey":"Trechos da viagem","total":"Total","minutes":"min","ride":"viagem","waiting":"espera","buffer":"margem","tight":"apertada","okbuffer":"ok","comfortable":"confortável","arrival":"Chegada","distance":"Distância","speed":"Velocidade média","verdict":"Veredito","platform":"plataforma","warning":"Conexão apertada abaixo da sua margem mínima.","safe":"Todas as conexões atendem sua margem mínima.","try":"Confira sua viagem","tryhint":"Cole JSON como o exemplo (min_buffer_min, legs) e confira localmente.","run":"Conferir viagem","ok":"Viagem atualizada.","err":"JSON inválido ou trechos não encadeiam.","limits":"Limites honestos: trens e horários que você fornece, sem atrasos ao vivo nem venda de passagens. Confira a operadora ferroviária."},"es":{"title":"Planificador de Viajes en Tren","subtitle":"Tramos interurbanos con márgenes de conexión juzgados con honestidad — privado y sin conexión.","hero":"Línea de tiempo en raíles","journey":"Tramos del viaje","total":"Total","minutes":"min","ride":"viaje","waiting":"espera","buffer":"margen","tight":"ajustada","okbuffer":"ok","comfortable":"cómoda","arrival":"Llegada","distance":"Distancia","speed":"Velocidad media","verdict":"Veredicto","platform":"andén","warning":"Conexión ajustada por debajo de tu margen mínimo.","safe":"Todas las conexiones cumplen tu margen mínimo.","try":"Revisa tu viaje","tryhint":"Pega JSON como el ejemplo (min_buffer_min, legs) y revisa localmente.","run":"Revisar viaje","ok":"Viaje actualizado.","err":"JSON no válido o los tramos no encadenan.","limits":"Límites honestos: trenes y horarios que tú aportas, sin retrasos en vivo ni venta de billetes. Consulta el operador ferroviario."}};
let lang=localStorage.getItem("ara1803-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||"");
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function el(id){return document.getElementById(id);}
function render(){const d=data,t=I18N[lang];
 el("k-total").textContent=d.total_min+" "+t.minutes; el("k-ride").textContent=d.ride_min+" "+t.minutes;
 el("k-wait").textContent=d.wait_min+" "+t.minutes; el("k-dist").textContent=d.distance_km+" km";
 el("k-speed").textContent=d.avg_speed_kmh+" km/h"; el("k-arr").textContent=d.arrive;
 let h="";
 d.legs.forEach((l,i)=>{
  if(i>0)h+='<div><span class="buffer '+l.buffer_class+'">'+t.buffer+" "+l.buffer_before_min+" "+t.minutes+" · "+t[l.buffer_class==="ok"?"okbuffer":l.buffer_class]+'</span></div>';
  h+='<div class="station"><span class="dot"></span><b>'+l.from+'</b> <span>'+l.depart+" · "+l.train+" · "+t.platform+" "+l.platform+'</span><br><span>↓ '+l.ride_min+" "+t.minutes+" · "+l.distance_km+' km</span></div>';
  if(i===d.legs.length-1)h+='<div class="station"><span class="dot"></span><b>'+l.to+'</b> <span>'+l.arrive+'</span></div>';});
 el("track").innerHTML=h;
 el("legs").innerHTML=d.legs.map(l=>'<div class="row'+(l.buffer_class==="tight"?" warn":"")+'"><strong>'+l.train+'</strong><span>'+l.from+" "+l.depart+" → "+l.to+" "+l.arrive+'</span><strong>'+l.ride_min+" "+t.minutes+'</strong></div>').join("")
  +'<div class="row'+(d.tight_connections?" warn":" best")+'"><strong>'+t.verdict+'</strong><span>'+(d.tight_connections?t.warning:t.safe)+'</span><strong>'+d.min_buffer_min+" "+t.minutes+'</strong></div>';}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1803-lang",lang);apply();});
el("run").onclick=async()=>{try{const r=await fetch("/api/journey",{method:"POST",headers:{"Content-Type":"application/json"},body:el("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
el("input").value=JSON.stringify({"min_buffer_min":15,"legs":[{"train":"IC 721","from":"Alvorada","to":"Vale Verde","depart":"07:10","arrive":"09:05","distance_km":210,"platform":"3"},{"train":"IC 845","from":"Vale Verde","to":"Porto Alto","depart":"09:35","arrive":"11:20","distance_km":180,"platform":"1"},{"train":"RE 112","from":"Porto Alto","to":"Serra Clara","depart":"11:32","arrive":"13:05","distance_km":150,"platform":"5"}]},null,2);
apply();
</script></body></html>
"#;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1803 Train Journey Planner at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1803\",\"porta\":{}}}", PORT)),
            ("GET", "/api/demo") => {
                let j = check_journey(&demo_request()).expect("demo");
                respond(&mut stream, 200, "application/json", &journey_json(&j).to_json())
            }
            ("POST", "/api/journey") => match json::parse(body).and_then(|v| check_journey(&v)) {
                Ok(j) => respond(&mut stream, 200, "application/json", &journey_json(&j).to_json()),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
