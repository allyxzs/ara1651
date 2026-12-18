
//! ARA 1651 Polymers and Plastics Lab — stdlib only.
pub const PORT: u16 = 16510;
pub const DEMO_JSON: &str = r##"{"code": 5, "contaminated": 0}"##;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1651 — Polymers and Plastics Lab</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#f472b633,transparent),radial-gradient(800px 500px at 110% 110%,#f472b622,transparent),#07090f;color:#f4f6fb}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e8ecf5;font-weight:700;cursor:pointer}.pill button.on{background:#f472b6;color:#10131c}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 6px;line-height:1.05}.sub{color:#c3cad9;max-width:760px;line-height:1.55;font-size:18px}
.grid{display:grid;gap:18px;margin-top:18px}.layout-side{grid-template-columns:minmax(280px,5fr) 7fr}.layout-side2{grid-template-columns:7fr minmax(280px,5fr)}.layout-top,.layout-top2{grid-template-columns:1fr 1fr}.layout-top .heroCard,.layout-top2 .formCard{grid-column:1/-1}
@media(max-width:760px){.grid{grid-template-columns:1fr!important}}
.card{background:rgba(255,255,255,.065);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);min-width:0}
.hero{min-height:230px;display:flex;align-items:flex-end;gap:12px;flex-wrap:wrap;align-content:flex-end}.bar{flex:1;min-width:26px;border-radius:14px 14px 4px 4px;background:linear-gradient(180deg,#f472b6,#f472b655);box-shadow:0 0 24px #f472b644}
.tri{width:86px;height:78px;background:linear-gradient(180deg,#f472b6,#f472b666);clip-path:polygon(50% 0,100% 100%,0 100%);display:flex;align-items:flex-end;justify-content:center;color:#10131c;font-weight:900;font-size:26px}.tri span{padding-bottom:8px}
.cube{width:52px;height:52px;border:2px solid #f472b6;border-radius:10px;background:#f472b622;transform:rotate(8deg)}
.rung{height:30px;border-radius:999px;background:linear-gradient(90deg,#f472b6,#f472b644);color:#10131c;font-weight:800;display:flex;align-items:center;padding:0 14px;flex-basis:auto}
.gauge{width:128px;height:128px;border-radius:50%;background:conic-gradient(#f472b6 calc(var(--v)*1%),rgba(255,255,255,.12) 0);display:grid;place-items:center}.gauge b{background:#0b0e16;width:88px;height:88px;border-radius:50%;display:grid;place-items:center;font-size:24px}
.heroSvg{width:100%;height:220px}.heroSvg path{stroke:#f472b6}.heroSvg line{stroke:rgba(255,255,255,.35)}
.ped{width:100%;display:grid;gap:26px}.ped div{display:flex;gap:34px;justify-content:center}.ped i{width:44px;height:44px;border:3px solid #f472b6;background:#f472b633}.ped .ci{border-radius:50%}.ped .sq{border-radius:8px}
.plate{width:220px;height:220px;border-radius:50%;margin:auto;background:conic-gradient(#f472b6 0 42%,#38bdf8 42% 72%,#f472b6 72% 100%);display:grid;place-items:center;border:12px solid rgba(255,255,255,.18)}.plate span{background:#0b0e16;width:92px;height:92px;border-radius:50%;display:grid;place-items:center;font-size:40px}
label{display:block;margin:12px 0;color:#c3cad9;font-weight:650}input{width:100%;margin-top:6px;padding:12px 14px;border-radius:14px;border:1px solid rgba(255,255,255,.2);background:#0b0e16;color:#fff;font-size:16px}
.btn{border:0;border-radius:999px;padding:13px 24px;font-weight:900;background:#f472b6;color:#10131c;cursor:pointer;margin-top:10px}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}.metric{background:rgba(255,255,255,.06);border:1px solid #f472b655;border-radius:20px;padding:16px;overflow-wrap:anywhere}.metric b{display:block;font-size:30px;color:#f472b6}.metric span{color:#c3cad9;font-size:13px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0b0e16;border-radius:16px;padding:14px;color:#dbe4f5;max-height:340px;overflow:auto}
.note{color:#aeb8cb;line-height:1.55;font-size:14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1651 · 127.0.0.1:16510</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<main class="grid layout-top">
<section class="card heroCard"><h2 data-i18n="hero"></h2><div class="hero" id="hero"></div><p class="note" data-i18n="local"></p></section>
<section class="card formCard"><h2 data-i18n="run"></h2><label><span data-i18n="f_code"></span><input id="in_code" type="number" step="any" value="5"></label><label><span data-i18n="f_contaminated"></span><input id="in_contaminated" type="number" step="any" value="0"></label><button class="btn" id="run" data-i18n="run"></button><p class="note" id="msg"></p></section>
<section class="card"><h2 data-i18n="result"></h2><div class="metrics" id="metrics"></div><pre id="out"></pre></section>
</main><p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Polymers and Plastics Lab", "subtitle": "Read the resin code, sort with confidence.", "hero": "resin code triangles", "run": "Run analysis", "result": "Result", "local": "Local & private — runs only on 127.0.0.1, no external network.", "limits": "Recycling acceptance varies by city and facility; the code identifies resin, not guaranteed recyclability. Check local rules.", "ok": "Updated locally.", "err": "Check the values and try again.", "demo": "Demo data", "f_code": "Resin code (1–7)", "f_contaminated": "Contaminated? (0 no, 1 yes)"}, "pt": {"title": "Laboratório de Polímeros e Plásticos", "subtitle": "Leia o código da resina e separe com confiança.", "hero": "resin code triangles", "run": "Executar análise", "result": "Resultado", "local": "Local e privado — roda só em 127.0.0.1, sem rede externa.", "limits": "A aceitação para reciclagem varia por cidade e instalação; o código identifica a resina, não garante reciclabilidade. Confira as regras locais.", "ok": "Atualizado localmente.", "err": "Confira os valores e tente de novo.", "demo": "Dados da demo", "f_code": "Código da resina (1–7)", "f_contaminated": "Contaminado? (0 não, 1 sim)"}, "es": {"title": "Laboratorio de Polímeros y Plásticos", "subtitle": "Lee el código de resina y separa con confianza.", "hero": "resin code triangles", "run": "Ejecutar análisis", "result": "Resultado", "local": "Local y privado — funciona solo en 127.0.0.1, sin red externa.", "limits": "La aceptación para reciclaje varía por ciudad e instalación; el código identifica la resina, no garantiza reciclabilidad. Revisa las reglas locales.", "ok": "Actualizado localmente.", "err": "Revisa los valores e inténtalo de nuevo.", "demo": "Datos de demostración", "f_code": "Código de resina (1–7)", "f_contaminated": "¿Contaminado? (0 no, 1 sí)"}};
let lang=localStorage.getItem("ara1651-lang")||"en"; if(!I18N[lang])lang="en";
const KEYS=["code","contaminated"]; let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));}
function render(){if(!data)return; const flat=[];
 (function walk(o,p){for(const k in o){const v=o[k]; if(typeof v==="number")flat.push([p+k,v]); else if(v&&typeof v==="object"&&!Array.isArray(v))walk(v,p+k+".");}})(data,"");
 document.getElementById("metrics").innerHTML=flat.slice(0,8).map(x=>'<div class="metric"><b>'+(Math.round(x[1]*1000)/1000)+'</b><span>'+x[0]+'</span></div>').join("");
 document.getElementById("out").textContent=JSON.stringify(data,null,2);}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1651-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const body={};KEYS.forEach(k=>body[k]=parseFloat(document.getElementById("in_"+k).value));
 const r=await fetch("/api/classify",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
(function(){const h=document.getElementById("hero"); h.innerHTML=[1,2,3,4,5,6,7].map(v=>'<div class=tri><span>'+v+'</span></div>').join('')})();
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;render();});
apply();
</script></body></html>
"##;
pub const CHART: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="760" height="360" viewBox="0 0 760 360"><rect width="760" height="360" fill="#0b0e16"/><text x="36" y="42" fill="#f4f6fb" font-family="sans-serif" font-size="24" font-weight="bold">ARA 1651 — Polymers and Plastics Lab</text><rect x="60" y="60" width="64" height="240" rx="10" fill="#f472b6"/><text x="92" y="52" text-anchor="middle" fill="#e8ecf5" font-size="15">9</text><text x="92" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">PET</text><rect x="165" y="60" width="64" height="240" rx="10" fill="#f472b6"/><text x="197" y="52" text-anchor="middle" fill="#e8ecf5" font-size="15">9</text><text x="197" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">HDPE</text><rect x="270" y="220" width="64" height="80" rx="10" fill="#f472b6"/><text x="302" y="212" text-anchor="middle" fill="#e8ecf5" font-size="15">3</text><text x="302" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">PVC</text><rect x="375" y="140" width="64" height="160" rx="10" fill="#f472b6"/><text x="407" y="132" text-anchor="middle" fill="#e8ecf5" font-size="15">6</text><text x="407" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">LDPE</text><rect x="480" y="87" width="64" height="213" rx="10" fill="#f472b6"/><text x="512" y="79" text-anchor="middle" fill="#e8ecf5" font-size="15">8</text><text x="512" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">PP</text><rect x="585" y="247" width="64" height="53" rx="10" fill="#f472b6"/><text x="617" y="239" text-anchor="middle" fill="#e8ecf5" font-size="15">2</text><text x="617" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">PS</text><rect x="690" y="273" width="64" height="27" rx="10" fill="#f472b6"/><text x="722" y="265" text-anchor="middle" fill="#e8ecf5" font-size="15">1</text><text x="722" y="326" text-anchor="middle" fill="#aeb8cb" font-size="13">Other</text></svg>
"##;
pub fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}

pub fn compute(input: &str) -> Result<String, String> {
    let code = field_num(input, "code").unwrap_or(5.0) as i64;
    let contaminated = field_num(input, "contaminated").unwrap_or(0.0) > 0.5;
    let (name, full, score, uses) = match code {
        1 => ("PET", "Polyethylene terephthalate", 9, "bottles, fibers"),
        2 => ("HDPE", "High-density polyethylene", 9, "jugs, caps, pipes"),
        3 => ("PVC", "Polyvinyl chloride", 3, "pipes, frames"),
        4 => ("LDPE", "Low-density polyethylene", 6, "films, bags"),
        5 => ("PP", "Polypropylene", 8, "containers, caps"),
        6 => ("PS", "Polystyrene", 2, "foam, cutlery"),
        7 => ("Other", "Other / multilayer", 1, "mixed resins"),
        _ => return Err("resin code must be 1-7".into()),
    };
    let effective = if contaminated { (score as f64 * 0.3).round() } else { score as f64 };
    let verdict = if contaminated { "wash or reject: contamination lowers acceptance" }
        else if score >= 8 { "widely accepted where collected" }
        else if score >= 5 { "accepted in some programs" } else { "rarely accepted curbside" };
    Ok(format!("{{\"code\":{},\"resin\":\"{}\",\"full_name\":\"{}\",\"recyclability_score\":{},\"effective_score\":{},\"contaminated\":{},\"typical_uses\":\"{}\",\"verdict\":\"{}\"}}",
        code, name, full, score, effective, contaminated, uses, verdict))
}

