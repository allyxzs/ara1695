pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1695 · Brazilian Science Notebook</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:#070b14;color:#e5eefc}
:root{--accent:#f87171} header,.wrap{max-width:1180px;margin:auto;padding:20px}
.hero{position:relative;overflow:hidden;border:1px solid #ffffff2a;border-radius:28px;padding:34px;backdrop-filter:blur(14px);box-shadow:0 24px 70px #0009}
h1{font-size:clamp(30px,6vw,58px);margin:.1em 0} .sub{font-size:clamp(16px,2.4vw,22px);color:#cbd5e1;max-width:760px}
.pill{display:inline-block;padding:7px 14px;border:1px solid var(--accent);border-radius:999px;color:var(--accent);font-weight:700}
.langs{display:flex;gap:8px;flex-wrap:wrap;margin:16px 0} button,select,input{font:inherit}
button,.langs button{background:#ffffff14;color:#fff;border:1px solid #ffffff33;border-radius:999px;padding:10px 18px;cursor:pointer}
button.primary{background:var(--accent);color:#111827;font-weight:800;border:0} button[aria-pressed=true]{background:var(--accent);color:#111827;font-weight:800}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:16px;margin:18px 0}
.metric,.card,.panel{background:#ffffff10;border:1px solid #ffffff24;border-radius:22px;padding:20px;backdrop-filter:blur(12px)}
.metric b{font-size:44px;display:block;color:var(--accent)} .cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:16px}
.card h3{margin:.2em 0} .card a{color:var(--accent);font-weight:700} textarea{width:100%;min-height:150px;background:#020617;color:#e2e8f0;border:1px solid #ffffff33;border-radius:16px;padding:14px}
.controls{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin:16px 0} .controls input,.controls select{flex:1 1 200px;padding:12px;border-radius:999px;border:1px solid #ffffff33;background:#0f172a;color:#fff}
small,.muted{color:#94a3b8} @media(max-width:640px){header,.wrap{padding:12px}.hero{padding:22px}}
.hero{background:radial-gradient(circle at 22% 30%,#f8717155,transparent 18%),radial-gradient(circle at 72% 62%,#4ade8055,transparent 20%),linear-gradient(135deg,#14532d88,#0b1220)} .pin{position:absolute;width:14px;height:14px;border-radius:50% 50% 50% 0;transform:rotate(-45deg);background:var(--accent)}
</style></head><body>
<header><section class="hero"><span class="pin" style="left:18%;top:26%"></span><span class="pin" style="left:66%;top:58%"></span><span class="pin" style="left:82%;top:22%"></span>
<span class="pill" data-i18n="hero"></span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="langs" role="group" aria-label="Language"><span data-i18n="language"></span>
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div>
<p class="muted" data-i18n="privacy"></p></section></header>
<main class="wrap">
<section class="grid"><div class="metric"><span data-i18n="total"></span><b id="m-total">–</b></div>
<div class="metric"><span data-i18n="average"></span><b id="m-avg">–</b></div>
<div class="metric"><span data-i18n="top"></span><b id="m-top" style="font-size:26px">–</b></div></section>
<div class="controls"><input id="q" type="search"><label><span data-i18n="filter"></span>
<select id="filter"><option value="" data-i18n="all"></option></select></label></div>
<section id="cards" class="cards"></section><p id="empty" class="muted" hidden data-i18n="empty"></p>
<section class="panel" style="margin-top:20px"><h2 data-i18n="input"></h2>
<textarea id="input" aria-label="JSON"></textarea>
<div class="controls"><button class="primary" id="run" data-i18n="run"></button><button id="demo" data-i18n="demo"></button></div>
<h2 data-i18n="result"></h2><pre id="result" style="white-space:pre-wrap"></pre>
<p class="muted" data-i18n="limit"></p></section></main>
<script>
const I18N={"en": {"title": "ARA 1695 · Brazilian Science Notebook", "subtitle": "Map institutes, fields and discoveries across Brazil — offline.", "hero": "Green lab map", "demo": "Load demo", "run": "Run analysis", "input": "Your JSON input", "result": "Result", "total": "Records", "average": "Average score", "top": "Top record", "search": "Search cards…", "filter": "Filter", "all": "All", "privacy": "Local & private — runs only on 127.0.0.1, no cloud, no telemetry.", "language": "Language", "score": "Score", "category": "Category", "detail": "Detail", "open": "Open repository", "port": "Port", "empty": "No records match.", "limit": "Scores are a notebook aid from the numbers you enter, not an official ranking of institutes."}, "pt": {"title": "ARA 1695 · Caderno da Ciência Brasileira", "subtitle": "Mapeie institutos, áreas e descobertas pelo Brasil — offline.", "hero": "Mapa verde de laboratórios", "demo": "Carregar demo", "run": "Executar análise", "input": "Seu JSON de entrada", "result": "Resultado", "total": "Registros", "average": "Pontuação média", "top": "Registro destaque", "search": "Buscar cartões…", "filter": "Filtrar", "all": "Todos", "privacy": "Local e privado — roda só em 127.0.0.1, sem nuvem, sem telemetria.", "language": "Idioma", "score": "Pontuação", "category": "Categoria", "detail": "Detalhe", "open": "Abrir repositório", "port": "Porta", "empty": "Nenhum registro corresponde.", "limit": "As pontuações são um auxílio de caderno a partir dos números informados, não um ranking oficial de institutos."}, "es": {"title": "ARA 1695 · Cuaderno de la Ciencia Brasileña", "subtitle": "Mapea institutos, áreas y descubrimientos en Brasil — sin conexión.", "hero": "Mapa verde de laboratorios", "demo": "Cargar demo", "run": "Ejecutar análisis", "input": "Tu JSON de entrada", "result": "Resultado", "total": "Registros", "average": "Puntuación media", "top": "Registro destacado", "search": "Buscar tarjetas…", "filter": "Filtrar", "all": "Todos", "privacy": "Local y privado — corre solo en 127.0.0.1, sin nube, sin telemetría.", "language": "Idioma", "score": "Puntuación", "category": "Categoría", "detail": "Detalle", "open": "Abrir repositorio", "port": "Puerto", "empty": "Ningún registro coincide.", "limit": "Las puntuaciones son una ayuda de cuaderno según los números ingresados, no una clasificación oficial de institutos."}};
const EXAMPLE=[{"name": "INPE", "region": "Southeast", "field": "Space & Earth observation", "discoveries": 42, "collaborations": 18}, {"name": "Fiocruz", "region": "Southeast", "field": "Public health", "discoveries": 55, "collaborations": 24}, {"name": "Embrapa", "region": "Central-West", "field": "Agriculture", "discoveries": 48, "collaborations": 20}, {"name": "CNPEM / LNLS", "region": "Southeast", "field": "Synchrotron light", "discoveries": 31, "collaborations": 16}, {"name": "Instituto Butantan", "region": "Southeast", "field": "Biomedicine", "discoveries": 38, "collaborations": 14}, {"name": "INPA", "region": "North", "field": "Amazon research", "discoveries": 27, "collaborations": 11}];
let lang=localStorage.getItem('ara1695-lang')||'en'; if(!I18N[lang])lang='en';
let data=null;
const $=id=>document.getElementById(id);
function t(k){return I18N[lang][k]||k}
function applyLang(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;
 document.querySelectorAll('[data-i18n]').forEach(e=>e.textContent=t(e.dataset.i18n));
 document.querySelectorAll('[data-lang]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.lang===lang));
 $('q').placeholder=t('search'); render();}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function render(){if(!data)return; $('m-total').textContent=data.total; $('m-avg').textContent=data.average_score;
 $('m-top').textContent=data.top||'–'; $('result').textContent=JSON.stringify(data,null,2);
 const q=$('q').value.toLowerCase(), f=$('filter').value;
 const items=(data.items||[]).filter(x=>(!f||x.category===f)&&JSON.stringify(x).toLowerCase().includes(q));
 $('empty').hidden=items.length>0;
 $('cards').innerHTML=items.map(x=>`<article class="card"><small>${esc(x.category)}</small><h3>${esc(x.name)}</h3>
 <p>${esc(x.detail)}</p><p><b>${t('score')}:</b> ${esc(x.score)}${x.port?` · <b>${t('port')}:</b> ${esc(x.port)}`:''}</p>
 ${x.url?`<a href="${esc(x.url)}" target="_blank" rel="noopener">${t('open')}</a>`:''}</article>`).join('');}
function setData(d){data=d; const cats=[...new Set((d.items||[]).map(x=>x.category))].sort();
 $('filter').innerHTML=`<option value="">${t('all')}</option>`+cats.map(c=>`<option>${esc(c)}</option>`).join(''); render();}
async function loadDemo(){const r=await fetch('/api/demo'); setData(await r.json());}
$('demo').onclick=loadDemo;
$('run').onclick=async()=>{try{const body=JSON.parse($('input').value);
 const r=await fetch('/api/explore',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
 setData(await r.json());}catch(e){$('result').textContent=String(e)}};
$('q').oninput=render; $('filter').onchange=render;
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem('ara1695-lang',lang);applyLang();});
$('input').value=JSON.stringify(EXAMPLE,null,2); applyLang(); loadDemo();
</script></body></html>
"##;
