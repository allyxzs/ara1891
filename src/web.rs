//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r##"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1891 — Sports Away Trip Planner</title><style>
:root{--accent:#4ade80;--accent2:#38bdf8}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,sans-serif;color:#f4f7fb;background:radial-gradient(900px 500px at 12% -10%,#4ade8044,transparent),radial-gradient(800px 480px at 95% 110%,#38bdf833,transparent),linear-gradient(160deg,#070b14,#0d1424 60%,#070b14);min-height:100vh}
.wrap{margin:0 auto;padding:26px 18px 40px}
.top{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{background:#ffffff14;border:1px solid #ffffff2a;border-radius:999px;padding:9px 16px;backdrop-filter:blur(10px);font-weight:700}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button{border:1px solid #ffffff33;background:#ffffff12;color:#e8eef7;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:800}
.langs button.on{background:var(--accent);color:#10131c;border-color:var(--accent)}
h1{font-size:clamp(30px,5vw,52px);margin:20px 0 6px;line-height:1.05}.sub{color:#c3cede;font-size:17px;max-width:760px}
.glass{background:#ffffff10;border:1px solid #ffffff24;border-radius:26px;backdrop-filter:blur(14px);box-shadow:0 18px 50px #0008}
.hero{margin:20px 0;padding:16px}.hero svg{width:100%;height:auto;display:block}
.controls{display:flex;flex-wrap:wrap;gap:18px;align-items:end;padding:18px;margin-bottom:18px}
label{display:grid;gap:7px;color:#c3cede;font-weight:700;font-size:14px}input{accent-color:var(--accent)}
input[type=number]{width:90px;padding:9px;border-radius:12px;border:1px solid #ffffff33;background:#0b1120;color:#fff;font-size:16px}
.big{font-size:clamp(30px,4vw,44px);font-weight:900}.ok{color:#4ade80}.bad{color:#fb7185}
.card{text-align:left;width:100%;color:inherit;cursor:pointer;padding:18px;font:inherit}
.card:hover{border-color:var(--accent)}.card.sel{outline:3px solid var(--accent)}
.card h3{margin:0 0 4px;font-size:20px}.muted{color:#aebdd2}.row{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;align-items:baseline;margin-top:12px}
.badge{background:linear-gradient(90deg,var(--accent),var(--accent2));color:#10131c;border-radius:999px;padding:4px 11px;font-weight:900;font-size:13px}
button.act{background:var(--accent);color:#10131c;border:0;border-radius:999px;padding:11px 18px;font-weight:900;cursor:pointer}
footer{color:#8fa1ba;margin-top:26px;font-size:14px}h2{margin:22px 0 12px}
.wrap{max-width:1180px}.cols{display:grid;grid-template-columns:.9fr 1.1fr;gap:18px}@media(max-width:760px){.cols{grid-template-columns:1fr}}.grid{display:grid;gap:12px}.card{border-left:8px solid var(--accent)}
</style></head><body><main class="wrap">
<div class="top"><span class="pill">ARA 1891 · 127.0.0.1:18910</span>
<nav class="langs" aria-label="EN PT ES"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></div>
<h1 id="title"></h1><p class="sub" data-i="subtitle"></p><p class="muted" data-i="demoNote"></p>
<section class="glass hero"><svg viewBox="0 0 640 210" role="img" aria-label="stadium"><ellipse cx="320" cy="118" rx="300" ry="86" fill="#0b2e1a" stroke="#4ade80" stroke-width="4"/><ellipse cx="320" cy="118" rx="220" ry="58" fill="none" stroke="#ffffff55" stroke-width="3"/><ellipse cx="320" cy="118" rx="110" ry="30" fill="none" stroke="#ffffff88" stroke-width="3"/><line x1="320" y1="60" x2="320" y2="176" stroke="#ffffff88" stroke-width="3"/><path d="M60 70 A300 86 0 0 1 580 70" fill="none" stroke="#38bdf8" stroke-width="10" stroke-dasharray="14 10"/><path d="M470 52 A300 86 0 0 1 596 104 L540 118 A220 58 0 0 0 452 76 Z" fill="#4ade80" opacity=".85"/><text x="492" y="92" fill="#04150a" font-size="17" font-weight="bold">AWAY</text></svg></section>
<section class="glass controls">
<label><span data-i="budget"></span><input id="budget" type="range" min="100" max="3000" step="50" value="1200"><b id="budgetVal"></b></label>
<label><span data-i="travelers"></span><input id="people" type="number" min="1" max="20" value="2"></label>
<div><div class="muted" data-i="total"></div><div class="big" id="total">—</div><div id="status"></div></div>
<button class="act" id="refresh" data-i="refresh"></button></section>
<h2><span data-i="items"></span> · <span data-i="choose"></span></h2>
<section class="grid" id="cards"></section>
<footer data-i="footer"></footer></main>
<script>
const I18N={"en": {"subtitle": "Away end logistics: departure, fan zone, tickets and the trip home — from your machine.", "choose": "Choose an option", "budget": "Budget", "travelers": "People", "total": "Total for the group", "perPerson": "per fan", "within": "Within budget", "over": "Over budget", "best": "Best value", "cost": "Cost", "metric": "km each way", "items": "Away matches", "refresh": "Reload demo", "footer": "Local only · 127.0.0.1 · no account, no tracking, fictional demo data", "selected": "Selected", "demoNote": "Deterministic offline demo · reference date 2026-12-18", "lang": "Language"}, "pt": {"subtitle": "Logística do setor visitante: saída, fan zone, ingressos e a volta — da sua máquina.", "choose": "Escolha uma opção", "budget": "Orçamento", "travelers": "Pessoas", "total": "Total do grupo", "perPerson": "por torcedor", "within": "Dentro do orçamento", "over": "Acima do orçamento", "best": "Melhor custo", "cost": "Custo", "metric": "km por trecho", "items": "Jogos fora", "refresh": "Recarregar demo", "footer": "Só local · 127.0.0.1 · sem conta, sem rastreio, dados fictícios da demo", "selected": "Selecionado", "demoNote": "Demo offline determinística · data de referência 2026-12-18", "lang": "Idioma"}, "es": {"subtitle": "Logística del sector visitante: salida, fan zone, entradas y la vuelta — desde tu máquina.", "choose": "Elige una opción", "budget": "Presupuesto", "travelers": "Personas", "total": "Total del grupo", "perPerson": "por aficionado", "within": "Dentro del presupuesto", "over": "Sobre el presupuesto", "best": "Mejor coste", "cost": "Coste", "metric": "km por trayecto", "items": "Partidos fuera", "refresh": "Recargar demo", "footer": "Solo local · 127.0.0.1 · sin cuenta, sin rastreo, datos ficticios de la demo", "selected": "Seleccionado", "demoNote": "Demo offline determinista · fecha de referencia 2026-12-18", "lang": "Idioma"}};
const TITLES={en:"ARA 1891 — Sports Away Trip Planner",pt:"ARA 1891 — Planejador de Viagem de Torcida Visitante",es:"ARA 1891 — Planificador de Viaje de Afición Visitante"};
let lang=localStorage.getItem("ara1891-lang")||"en"; if(!I18N[lang]) lang="en";
let items=[],sel=0;
const $=id=>document.getElementById(id);
function money(v){return v.toLocaleString(lang==="en"?"en-US":lang==="pt"?"pt-BR":"es-ES",{style:"currency",currency:"USD"})}
function render(){
 const t=I18N[lang]; document.documentElement.lang=lang==="pt"?"pt-BR":lang; document.title=TITLES[lang]; $("title").textContent=TITLES[lang];
 document.querySelectorAll("[data-i]").forEach(el=>el.textContent=t[el.dataset.i]);
 document.querySelectorAll(".langs button").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 const best=items.reduce((m,x,i)=>x.cost<items[m].cost?i:m,0);
 $("cards").innerHTML=items.map((x,i)=>'<button class="glass card'+(i===sel?" sel":"")+'" data-i="'+i+'"><h3>'+x.name+'</h3><div class="muted">'+x.sub+'</div><div class="row"><span class="big">'+money(x.cost)+'</span><span class="muted">'+t.perPerson+'</span></div><div class="row"><span>'+t.metric+": <b>"+x.metric+'</b></span>'+(x.badge?'<span class="badge">'+x.badge+'</span>':"")+(i===best?'<span class="badge">'+t.best+'</span>':"")+(i===sel?'<span class="badge">'+t.selected+'</span>':"")+'</div></button>').join("");
 document.querySelectorAll(".card").forEach(c=>c.onclick=()=>{sel=+c.dataset.i;render()});
 const people=Math.max(1,+$("people").value||1),budget=+$("budget").value;
 $("budgetVal").textContent=money(budget);
 const total=items.length?items[sel].cost*people:0; $("total").textContent=money(total);
 const st=$("status"); st.textContent=total<=budget?t.within:t.over; st.className=total<=budget?"ok":"bad";
}
document.querySelectorAll(".langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1891-lang",lang);render()});
$("budget").oninput=render;$("people").oninput=render;$("refresh").onclick=load;
async function load(){const r=await fetch("/api/demo");const d=await r.json();items=d.items;sel=0;render()}
load();
</script></body></html>"##;
