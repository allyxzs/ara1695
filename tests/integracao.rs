
use ara1695::{core,json};
#[test] fn demo_has_six_institutes(){let d=core::demo();
 assert_eq!(d.get("total").unwrap().f(),6.0);
 assert_eq!(d.get("top").unwrap().s(),"Fiocruz");
 assert_eq!(d.get("regions_covered").unwrap().f(),3.0);}
#[test] fn score_formula_and_cap(){let v=json::parse(r#"[{"name":"X","region":"South","field":"F","discoveries":10,"collaborations":10}]"#).unwrap();
 let d=core::analyze(&v).unwrap();
 assert_eq!(d.get("items").unwrap().arr()[0].get("score").unwrap().f(),27.0);
 let v=json::parse(r#"[{"name":"Y","discoveries":500,"collaborations":500}]"#).unwrap();
 assert_eq!(core::analyze(&v).unwrap().get("items").unwrap().arr()[0].get("score").unwrap().f(),100.0);}
#[test] fn rejects_empty_and_negative(){
 assert!(core::analyze(&json::parse("[]").unwrap()).is_err());
 assert!(core::analyze(&json::parse(r#"[{"name":"X","discoveries":-1}]"#).unwrap()).is_err());}
#[test] fn chart_is_deterministic(){assert_eq!(core::chart(),core::chart());assert!(core::chart().contains("Fiocruz"));}

#[test] fn trilingual_page_and_readmes(){
 let page=ara1695::page::PAGE;
 for k in ["title","subtitle","hero","demo","run","input","result","total","average","top","search","filter","all","privacy","language","score","category","detail","open","port","empty","limit"]{
  assert_eq!(page.matches(&format!("\"{}\":",k)).count(),3,"key {}",k);}
 assert!(page.contains("data-lang=\"en\"")&&page.contains("data-lang=\"pt\"")&&page.contains("data-lang=\"es\""));
 assert!(page.contains("localStorage"));
 let en=std::fs::read_to_string("README.md").unwrap();
 assert!(en.contains("README.pt-BR.md")&&en.contains("README.es.md"));
 assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("README.md"));
 assert!(std::fs::read_to_string("README.es.md").unwrap().contains("README.md"));}
#[test] fn health_and_demo_api(){
 let (c,_,b)=ara1695::web::handle("GET","/api/health","");
 assert_eq!(c,200);assert!(b.contains("\"ok\":true"));
 let (c,_,b)=ara1695::web::handle("GET","/api/demo","");
 assert_eq!(c,200);assert!(b.contains("\"total\""));
 let (c,_,_)=ara1695::web::handle("POST","/api/explore","{bad");
 assert_eq!(c,400);}
