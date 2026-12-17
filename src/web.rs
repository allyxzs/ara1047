use std::io::{Read, Write};
use std::net::TcpListener;

use crate::core::{parse_filter, result_json, Filter};
use crate::i18n::i18n_json;
use crate::PORT;

pub fn page_html() -> String {
    PAGE.replace("__I18N__", &i18n_json())
}

const PAGE: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1047 — Drinking Water Atlas</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(1000px 520px at 20% -10%,#3730a3,#0d1026 62%);color:#eef2ff;min-height:100vh}
.wrap{max-width:1080px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;justify-content:space-between;align-items:center}
h1{margin:0;font-size:clamp(26px,4vw,42px)}.sub{color:#a5b4fc;max-width:620px}
.lang{display:flex;gap:6px}.lang button,.pill{background:#ffffff14;border:1px solid #ffffff2b;color:#eef2ff;border-radius:999px;padding:8px 14px;cursor:pointer}
.lang button.on,.pill.on{background:#4f46e5;font-weight:700}
.pills{display:flex;gap:8px;flex-wrap:wrap;margin:16px 0}
.cols{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:16px}
.map{position:relative;min-height:420px;border:1px solid #ffffff24;border-radius:26px;overflow:hidden;
background:linear-gradient(160deg,#1e1b4b,#111827),repeating-linear-gradient(0deg,transparent,transparent 39px,#ffffff10 40px),repeating-linear-gradient(90deg,transparent,transparent 39px,#ffffff10 40px);background-blend-mode:screen}
.dot{position:absolute;transform:translate(-50%,-50%);width:34px;height:34px;border-radius:50%;border:2px solid #e0e7ff;cursor:pointer;font-weight:800;color:#0d1026}
.dot.good{background:#818cf8}.dot.fair{background:#fbbf24}.dot.poor{background:#fb7185}
.card{border:1px solid #ffffff24;border-radius:24px;background:linear-gradient(160deg,#ffffff17,#ffffff05);backdrop-filter:blur(14px);padding:20px}
.big{font-size:clamp(44px,7vw,72px);font-weight:800;color:#a5b4fc}
input[type=range]{width:100%;accent-color:#818cf8}
button.act{background:#4f46e5;color:white;border:0;border-radius:999px;padding:11px 20px;cursor:pointer;font-weight:700}
.note{color:#a5b4fc;font-size:14px}dl{display:grid;grid-template-columns:auto 1fr;gap:6px 16px}dt{color:#a5b4fc}dd{margin:0;font-weight:700}
</style></head><body><div class="wrap">
<header><div><h1 data-i="title"></h1><p class="sub" data-i="subtitle"></p></div>
<div class="lang"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></header>
<div class="pills" id="kinds"></div>
<label><span data-i="min_quality"></span>: <b id="mqVal">0</b></label>
<input type="range" id="mq" min="0" max="100" step="5" value="0">
<div class="cols" style="margin-top:14px">
<section class="map" id="map" aria-label="map"></section>
<section class="card"><div class="big"><span id="count">–</span> <small style="font-size:20px" data-i="sources"></small></div>
<p><span data-i="average"></span>: <b id="avg">–</b> · <span data-i="good"></span> <b id="good">–</b> · <span data-i="fair"></span> <b id="fair">–</b> · <span data-i="poor"></span> <b id="poor">–</b></p>
<div id="detail"><p data-i="pick"></p></div>
<button class="act" id="reset" data-i="demo"></button></section>
</div>
<p class="note" data-i="note"></p><p class="note" data-i="local"></p>
</div><script>
const I18N=__I18N__;
let lang=localStorage.getItem('ara1047-lang')||'en';if(!I18N[lang])lang='en';
let kind='all',last=null,selected=null;const $=id=>document.getElementById(id);
['all','spring','well','tap','reservoir','fountain'].forEach(k=>{
 const b=document.createElement('button');b.className='pill';b.dataset.kind=k;b.dataset.i=k;
 b.onclick=()=>{kind=k;run()};$('kinds').appendChild(b)});
function applyLang(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;
 document.querySelectorAll('[data-i]').forEach(e=>e.textContent=I18N[lang][e.dataset.i]);
 document.querySelectorAll('[data-lang]').forEach(b=>b.classList.toggle('on',b.dataset.lang===lang));
 localStorage.setItem('ara1047-lang',lang);if(last)render(last)}
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;applyLang()});
function detail(s){selected=s;const t=I18N[lang];
 $('detail').innerHTML='<h2>'+s.name+'</h2><p>'+t[s.kind]+' · '+t.quality+': <b>'+s.quality+'</b> ('+t[s.band]+')</p><dl>'+
 '<dt>'+t.chlorine+'</dt><dd>'+s.chlorine_mg_l+' mg/L</dd><dt>'+t.ph+'</dt><dd>'+s.ph+'</dd>'+
 '<dt>'+t.turbidity+'</dt><dd>'+s.turbidity_ntu+' NTU</dd><dt>'+t.sampled+'</dt><dd>'+s.sampled+'</dd></dl>'}
function render(r){last=r;$('count').textContent=r.count;$('avg').textContent=r.avg_quality;
 $('good').textContent=r.good;$('fair').textContent=r.fair;$('poor').textContent=r.poor;
 document.querySelectorAll('#kinds .pill').forEach(b=>b.classList.toggle('on',b.dataset.kind===kind));
 $('map').innerHTML=r.sources.map(s=>'<button class="dot '+s.band+'" style="left:'+s.x+'%;top:'+s.y+'%" title="'+s.name+'" data-id="'+s.id+'">'+s.quality+'</button>').join('');
 document.querySelectorAll('.dot').forEach(d=>d.onclick=()=>detail(r.sources.find(s=>s.id===d.dataset.id)));
 if(selected&&r.sources.some(s=>s.id===selected.id))detail(r.sources.find(s=>s.id===selected.id));
 else if(r.sources.length)detail(r.sources[0])}
let timer;function run(){$('mqVal').textContent=$('mq').value;clearTimeout(timer);
 timer=setTimeout(async()=>{const r=await fetch('/api/map',{method:'POST',headers:{'Content-Type':'application/json'},
  body:JSON.stringify({kind:kind,min_quality:+$('mq').value})});render(await r.json())},60)}
$('mq').addEventListener('input',run);
$('reset').onclick=()=>{kind='all';$('mq').value=0;selected=null;run()};
applyLang();run();
</script></body></html>"#;

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let msg = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        ctype,
        body.len(),
        body
    );
    let _ = stream.write_all(msg.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1047 Drinking Water Atlas at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/api/health") => respond(
                &mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1047\",\"porta\":{}}}", PORT),
            ),
            ("GET", "/api/demo") => respond(
                &mut stream, "200 OK", "application/json",
                &result_json(&Filter::default()),
            ),
            ("POST", "/api/map") => {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                match parse_filter(body) {
                    Ok(f) => respond(&mut stream, "200 OK", "application/json", &result_json(&f)),
                    Err(e) => respond(
                        &mut stream, "400 Bad Request", "application/json",
                        &format!("{{\"error\":\"{}\"}}", e),
                    ),
                }
            }
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page_html()),
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
