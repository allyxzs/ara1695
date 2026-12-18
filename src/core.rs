
use crate::chart::chart_svg;use crate::json::{obj,parse,Json};

pub fn summarize(items:Vec<Json>,extra:Vec<(&str,Json)>)->Json{
 let total=items.len() as f64;
 let avg=if total>0.0{(items.iter().map(|x|x.get("score").map(|v|v.f()).unwrap_or(0.0)).sum::<f64>()/total*10.0).round()/10.0}else{0.0};
 let top=items.iter().fold(None::<&Json>,|best,x|match best{None=>Some(x),Some(b) if x.get("score").map(|v|v.f()).unwrap_or(0.0)>b.get("score").map(|v|v.f()).unwrap_or(0.0)=>Some(x),Some(b)=>Some(b)})
   .map(|x|x.get("name").map(|v|v.s()).unwrap_or_default()).unwrap_or_default();
 let mut cats:std::collections::BTreeMap<String,f64>=Default::default();
 for x in &items{*cats.entry(x.get("category").map(|v|v.s()).unwrap_or_default()).or_default()+=1.0;}
 let mut pairs=vec![("total",Json::Num(total)),("average_score",Json::Num(avg)),("top",Json::Str(top)),
  ("categories",obj(cats.into_iter().map(|(k,v)|(Box::leak(k.into_boxed_str()) as &str,Json::Num(v))).collect())),
  ("items",Json::Arr(items))];
 pairs.extend(extra);obj(pairs)}

pub fn analyze(input:&Json)->Result<Json,String>{
 let raw=if let Json::Arr(v)=input{v.clone()}else{input.get("items").map(|v|v.arr()).unwrap_or_default()};
 if raw.is_empty(){return Err("expected a non-empty JSON array of institutes (or {\"items\":[...]})".into())}
 let mut items=vec![];
 for r in &raw{
  let name=r.get("name").map(|v|v.s()).unwrap_or_default();
  if name.is_empty(){return Err("each institute needs a name".into())}
  let disc=r.get("discoveries").map(|v|v.f()).unwrap_or(0.0);
  let coll=r.get("collaborations").map(|v|v.f()).unwrap_or(0.0);
  if disc<0.0||coll<0.0{return Err("discoveries/collaborations cannot be negative".into())}
  // Notebook impact index: discoveries weigh slightly less than sustained collaboration.
  let score=((disc*1.1+coll*1.6).round()).min(100.0);
  let region=r.get("region").map(|v|v.s()).filter(|s|!s.is_empty()).unwrap_or_else(||"Unspecified".into());
  let field=r.get("field").map(|v|v.s()).unwrap_or_default();
  items.push(obj(vec![("name",Json::Str(name)),("category",Json::Str(region)),
   ("detail",Json::Str(format!("{} · {:.0} discoveries · {:.0} collaborations",field,disc,coll))),
   ("field",Json::Str(field)),("discoveries",Json::Num(disc)),("collaborations",Json::Num(coll)),
   ("score",Json::Num(score))]))}
 items.sort_by(|x,y|y.get("score").unwrap().f().partial_cmp(&x.get("score").unwrap().f()).unwrap());
 let regions={let mut s:Vec<String>=items.iter().map(|x|x.get("category").unwrap().s()).collect();s.sort();s.dedup();s.len()};
 Ok(summarize(items,vec![("regions_covered",Json::Num(regions as f64)),
  ("note",Json::Str("Impact index = min(100, discoveries*1.1 + collaborations*1.6); notebook aid, not an official ranking.".into()))]))}
pub fn demo()->Json{analyze(&parse(r#"[{"name": "INPE", "region": "Southeast", "field": "Space & Earth observation", "discoveries": 42, "collaborations": 18}, {"name": "Fiocruz", "region": "Southeast", "field": "Public health", "discoveries": 55, "collaborations": 24}, {"name": "Embrapa", "region": "Central-West", "field": "Agriculture", "discoveries": 48, "collaborations": 20}, {"name": "CNPEM / LNLS", "region": "Southeast", "field": "Synchrotron light", "discoveries": 31, "collaborations": 16}, {"name": "Instituto Butantan", "region": "Southeast", "field": "Biomedicine", "discoveries": 38, "collaborations": 14}, {"name": "INPA", "region": "North", "field": "Amazon research", "discoveries": 27, "collaborations": 11}]"#).unwrap()).unwrap()}
pub fn chart()->String{let d=demo();let bars=d.get("items").unwrap().arr().iter()
 .map(|x|(x.get("name").unwrap().s(),x.get("score").unwrap().f())).collect::<Vec<_>>();
 chart_svg("ARA 1695 · notebook impact index",&bars,"#f87171")}
