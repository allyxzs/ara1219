//! Trilingual page for ARA 1219 (EN default, PT, ES): indigo freight simulator board.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1219 — Logistics Simulator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#312e81,transparent),radial-gradient(820px 520px at 112% 112%,#1e1b4b,transparent),#07081a;color:#eef2ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(129,140,248,.10);border:1px solid rgba(165,180,252,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#c7d2fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#6366f1,#8b5cf6);color:#fff;box-shadow:0 0 18px rgba(99,102,241,.65)}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#a5b4fc;max-width:760px;line-height:1.55}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin-top:18px}
.stat{flex:1 1 200px;background:rgba(99,102,241,.12);border:1px solid rgba(165,180,252,.30);border-radius:22px;padding:16px 20px;backdrop-filter:blur(14px)}
.stat small{display:block;color:#a5b4fc;font-weight:700;text-transform:uppercase;letter-spacing:.08em;font-size:12px}
.stat b{font-size:clamp(24px,3.4vw,36px);display:block;margin-top:6px}
.board{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,380px),1fr));gap:18px;margin-top:18px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(165,180,252,.22);border-radius:26px;padding:22px;backdrop-filter:blur(14px)}
.scn{display:flex;flex-wrap:wrap;gap:8px;align-items:center;justify-content:space-between;padding:14px 16px;border-radius:18px;background:rgba(99,102,241,.10);margin-top:10px;cursor:pointer;border:1px solid transparent}
.scn.sel{border-color:#818cf8;box-shadow:0 0 16px rgba(99,102,241,.45)}
.scn .tot{font-size:26px;font-weight:800}
.badge{background:linear-gradient(90deg,#6366f1,#8b5cf6);color:#fff;border-radius:999px;padding:3px 10px;font-size:12px;font-weight:800}
.mut{color:#a5b4fc;font-size:14px}
.stack{display:flex;height:34px;border-radius:12px;overflow:hidden;margin:14px 0 8px;background:rgba(255,255,255,.08)}
.stack i{display:block;height:100%}
.legend{display:flex;flex-wrap:wrap;gap:14px;font-size:14px;color:#c7d2fe}
.legend i{width:14px;height:14px;border-radius:4px;display:inline-block;vertical-align:-2px;margin-right:6px}
.big{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,150px),1fr));gap:12px;margin-top:16px}
.big div{background:rgba(99,102,241,.12);border-radius:18px;padding:14px}
.big small{display:block;color:#a5b4fc;font-weight:700;font-size:12px;text-transform:uppercase;letter-spacing:.06em}
.big b{font-size:28px;display:block;margin-top:4px}
.sens{margin-top:16px;border:1px dashed rgba(167,139,250,.6);border-radius:16px;padding:14px 16px;color:#ddd6fe}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(165,180,252,.35);background:#0a0b24;color:#eef2ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#6366f1,#8b5cf6);color:#fff;cursor:pointer;margin-top:12px;box-shadow:0 0 18px rgba(99,102,241,.5)}
.note{color:#a5b4fc;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1219</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats">
<div class="stat"><small data-i18n="besttotal"></small><b id="st-cheapest">–</b><span class="mut" id="st-cheapest-name"></span></div>
<div class="stat"><small data-i18n="bestperkg"></small><b id="st-perkg">–</b></div>
<div class="stat"><small data-i18n="meantotal"></small><b id="st-mean">–</b></div>
<div class="stat"><small data-i18n="spread"></small><b id="st-spread">–</b></div>
</section>
<div class="board">
<section class="card"><h2 data-i18n="ranking"></h2><div id="rows"></div></section>
<section class="card"><h2><span data-i18n="breakdown"></span> — <span id="scnname">–</span></h2>
<div class="stack" id="stack"></div><div class="legend" id="legend"></div>
<div class="big" id="big"></div><p class="sens" id="sens"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="trytitle"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="simulate"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Logistics Simulator",subtitle:"A freight simulator board: cost each route scenario from your own assumptions — freight, fuel, tolls and extras — then rank them cheapest first, private and offline.",ranking:"Scenario ranking (cheapest first)",breakdown:"Cost breakdown",freight:"Freight",fuel:"Fuel",liters:"Fuel liters",tolls:"Tolls",other:"Other costs",total:"Total",perkg:"Cost / kg",perkm:"Cost / km",distance:"Distance (km)",weight:"Weight (kg)",sensitivity:"Sensitivity: fuel +10%",besttotal:"Cheapest total",bestperkg:"Cheapest per kg",meantotal:"Mean total",spread:"Spread (max − min)",trytitle:"Simulate your scenarios",tryhint:"Paste JSON like the example ({\"scenarios\":[...]}) with distanceKm, weightKg, ratePerKm, fuelPricePerLiter and consumptionKmPerLiter (tolls and otherCosts optional) and simulate locally.",simulate:"Simulate",ok:"Simulation updated.",err:"Invalid JSON or scenario values.",limits:"Honest limits: a simulation from assumptions you provide, in your own currency units. It is not a real carrier quote and not financial advice; confirm prices, taxes and rules with carriers before shipping."},
pt:{title:"Simulador de Logística",subtitle:"Painel simulador de frete: custeie cada cenário de rota com suas premissas — frete, combustível, pedágios e extras — e ordene do mais barato, privado e offline.",ranking:"Ranking de cenários (mais barato primeiro)",breakdown:"Composição do custo",freight:"Frete",fuel:"Combustível",liters:"Litros de combustível",tolls:"Pedágios",other:"Outros custos",total:"Total",perkg:"Custo / kg",perkm:"Custo / km",distance:"Distância (km)",weight:"Peso (kg)",sensitivity:"Sensibilidade: combustível +10%",besttotal:"Menor total",bestperkg:"Menor custo por kg",meantotal:"Total médio",spread:"Diferença (máx − mín)",trytitle:"Simule seus cenários",tryhint:"Cole JSON como o exemplo ({\"scenarios\":[...]}) com distanceKm, weightKg, ratePerKm, fuelPricePerLiter e consumptionKmPerLiter (tolls e otherCosts opcionais) e simule localmente.",simulate:"Simular",ok:"Simulação atualizada.",err:"JSON ou valores de cenário inválidos.",limits:"Limites honestos: simulação a partir de premissas que você fornece, na sua moeda. Não é cotação real de transportadora nem aconselhamento financeiro; confirme preços, impostos e regras com as transportadoras antes de embarcar."},
es:{title:"Simulador de Logística",subtitle:"Panel simulador de fletes: costea cada escenario de ruta con tus supuestos — flete, combustible, peajes y extras — y ordénalos del más barato, privado y sin conexión.",ranking:"Ranking de escenarios (más barato primero)",breakdown:"Composición del costo",freight:"Flete",fuel:"Combustible",liters:"Litros de combustible",tolls:"Peajes",other:"Otros costos",total:"Total",perkg:"Costo / kg",perkm:"Costo / km",distance:"Distancia (km)",weight:"Peso (kg)",sensitivity:"Sensibilidad: combustible +10%",besttotal:"Menor total",bestperkg:"Menor costo por kg",meantotal:"Total medio",spread:"Diferencia (máx − mín)",trytitle:"Simula tus escenarios",tryhint:"Pega JSON como el ejemplo ({\"scenarios\":[...]}) con distanceKm, weightKg, ratePerKm, fuelPricePerLiter y consumptionKmPerLiter (tolls y otherCosts opcionales) y simula localmente.",simulate:"Simular",ok:"Simulación actualizada.",err:"JSON o valores de escenario no válidos.",limits:"Límites honestos: una simulación a partir de supuestos que aportas, en tu moneda. No es una cotización real de transportista ni asesoramiento financiero; confirma precios, impuestos y reglas con los transportistas antes de enviar."}};
let lang=localStorage.getItem("ara1219-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const COLORS=["#818cf8","#6366f1","#a78bfa","#c7d2fe"];
function fmt(v){return v.toFixed(2);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],c=data.ranking[sel];
 document.getElementById("st-cheapest").textContent=fmt(data.ranking[0].total);
 document.getElementById("st-cheapest-name").textContent=data.cheapest;
 document.getElementById("st-perkg").textContent=data.cheapestPerKg;
 document.getElementById("st-mean").textContent=fmt(data.meanTotal);
 document.getElementById("st-spread").textContent=fmt(data.spread);
 document.getElementById("rows").innerHTML=data.ranking.map((r,i)=>'<div class="scn'+(i===sel?" sel":"")+'" data-i="'+i+'"><span><strong>'+r.name+'</strong>'+(i===0?' <span class="badge">#1</span>':"")+'<br><span class="mut">'+t.distance+" "+r.distanceKm+" · "+t.weight+" "+r.weightKg+" · "+t.perkg+" "+r.costPerKg.toFixed(4)+'</span></span><span class="tot">'+fmt(r.total)+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("scnname").textContent=c.name;
 const parts=[["freight",c.freightCost,0],["fuel",c.fuelCost,1],["tolls",c.tolls,2],["other",c.otherCosts,3]];
 document.getElementById("stack").innerHTML=parts.map(p=>'<i style="width:'+(c.total?p[1]/c.total*100:0)+'%;background:'+COLORS[p[2]]+'"></i>').join("");
 document.getElementById("legend").innerHTML=parts.map(p=>'<span><i style="background:'+COLORS[p[2]]+'"></i>'+t[p[0]]+" "+fmt(p[1])+'</span>').join("");
 const big=[[t.total,fmt(c.total)],[t.perkg,c.costPerKg.toFixed(4)],[t.perkm,c.costPerKm.toFixed(4)],[t.liters,fmt(c.fuelLiters)]];
 document.getElementById("big").innerHTML=big.map(b=>'<div><small>'+b[0]+'</small><b>'+b[1]+'</b></div>').join("");
 document.getElementById("sens").textContent=t.sensitivity+" → "+fmt(c.fuelUp10Total)+" (+"+fmt(c.fuelUp10Delta)+")";}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1219-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/simulate",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({scenarios:[{name:"Capital to Port",distanceKm:420,weightKg:12000,ratePerKm:3.8,fuelPricePerLiter:6.1,consumptionKmPerLiter:3.2,tolls:185,otherCosts:240}]},null,2);
apply();
</script></body></html>
"##;
