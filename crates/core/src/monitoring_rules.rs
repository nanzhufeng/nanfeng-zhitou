//! Versioned declarations only. Saving a rule never evaluates sources or executes alerts.
use serde::{Deserialize,Serialize};
use crate::decimal::DecimalValue as D;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {pub id:String,pub enabled:bool,pub values:Vec<Option<String>>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {pub id:String,pub base_revision:u32,pub rules:Vec<Rule>,pub reason:String}
#[derive(Clone,Debug,Serialize)]
pub struct Parameter {pub label:&'static str,pub unit:&'static str,pub initial:Option<&'static str>}
#[derive(Clone,Debug,Serialize)]
pub struct Definition {pub id:&'static str,pub group:&'static str,pub title:&'static str,pub condition:&'static str,pub parameters:Vec<Parameter>}
pub const CATALOG_VERSION:&str="indicator-rule-drafts-20260921-v1";
fn p(label:&'static str,unit:&'static str,initial:Option<&'static str>)->Parameter{Parameter{label,unit,initial}}
fn d(id:&'static str,group:&'static str,title:&'static str,condition:&'static str,parameters:Vec<Parameter>)->Definition{Definition{id,group,title,condition,parameters}}
pub fn catalog()->Vec<Definition>{vec![
 d("ERM-01","盈利预期","短期预期下调","同财年 EPS 7自然日修正低于阈值",vec![p("EPS 修正低于","%",Some("-3"))]),
 d("ERM-02","盈利预期","投资逻辑复核","同财年 EPS 30自然日修正低于阈值",vec![p("EPS 修正低于","%",Some("-5"))]),
 d("ERM-03","盈利预期","共同下修","EPS 与收入30自然日修正均低于各自阈值，合并已有提醒",vec![p("EPS 修正低于","%",Some("-0.5")),p("收入修正低于","%",Some("-0.5"))]),
 d("ERM-04","盈利预期","广泛预期下修","EPS、收入、自由现金流同时满足配置的下修条件；窗口或任一来源缺失时不触发",vec![p("EPS 修正低于","%",None),p("收入修正低于","%",None),p("自由现金流修正低于","%",None)]),
 d("CF-01","现金质量","每股现金增长落后","TTM 自由现金流同比高于阈值，且每股自由现金流同比低于阈值",vec![p("自由现金流增长高于","%",Some("10")),p("每股自由现金流增长低于","%",Some("0"))]),
 d("CF-02","现金质量","稀释与激励压力复核","股权激励同比上升、同口径股数同比上升、每股自由现金流同比下降；不直接认定因果",vec![]),
 d("CF-03","现金质量","利润现金背离","TTM 净利润同比不低于阈值，且自由现金流同比不高于阈值",vec![p("净利润增长不低于","%",Some("15")),p("自由现金流增长不高于","%",Some("-8"))]),
 d("VIX-LEVEL","VIX","VIX 波动分区","五个递增边界划分低波动、常态、升温、高、很高、极高波动；非正读数不评级",["15","20","25","30","40"].iter().enumerate().map(|(i,v)|p(["常态起点","升温起点","高波动起点","很高波动起点","极高波动起点"][i],"点",Some(*v))).collect()),
 d("VXN-LEVEL","VXN","VXN 波动分区","独立于 VIX 的五个递增边界；不要求 VXN 高于 VIX",["18","23","28","35","45"].iter().enumerate().map(|(i,v)|p(["常态起点","升温起点","高波动起点","很高波动起点","极高波动起点"][i],"点",Some(*v))).collect()),
 d("VOL-01","波动提醒","波动跨区","有效收盘读数进入更高分区时提示",vec![]),
 d("VOL-02","波动提醒","高位快速升温","5交易日涨幅和历史分位同时达到阈值；必须有交易日历与合格历史覆盖",vec![p("5交易日涨幅不低于","%",Some("30")),p("历史分位不低于","分位%",Some("80"))]),
 d("VOL-03","波动提醒","两指数差异扩大","VXN 减 VIX 的差值历史分位及5交易日扩大同时达到阈值；要求同日同频",vec![p("差值历史分位不低于","分位%",Some("90")),p("5交易日扩大不低于","点",Some("2"))]),
 d("DATA-01","数据质量","数据异常提示","数据过期、口径变化、日期不一致或来源冲突；无论此提示开关如何，依赖异常数据的新投资告警都应被抑制",vec![])
]}
pub fn defaults()->Vec<Rule>{catalog().into_iter().map(|d|Rule{id:d.id.into(),enabled:false,values:d.parameters.iter().map(|p|p.initial.map(str::to_owned)).collect()}).collect()}
pub fn validate(draft:&Draft)->Result<(),String>{
 if draft.id.len()!=32||!draft.id.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase())||draft.reason.trim().is_empty()||draft.reason.len()>1024||draft.reason.chars().any(|c|c.is_control()&&c!='\n'){return Err("规则编号或修改理由无效".into())}
 let defs=catalog();if draft.rules.len()!=defs.len(){return Err("规则清单不完整".into())}
 for (rule,def) in draft.rules.iter().zip(defs){
  if rule.id!=def.id||rule.values.len()!=def.parameters.len(){return Err("规则或参数范围不一致".into())}
  let mut previous=None;
  for (value,param) in rule.values.iter().zip(def.parameters){
   let Some(text)=value else{if rule.enabled||param.initial.is_some(){return Err("启用前请补齐阈值".into())}continue};
   if text.is_empty()||text.len()>24||text.trim()!=text||text.split('.').nth(1).is_some_and(|s|s.len()>6){return Err("阈值须为最多六位小数的十进制文本".into())}
   let v:D=text.parse().map_err(|_|"阈值不是有效十进制数")?;let cap:D="1000000".parse().unwrap();
   if v.checked_sub_exact(cap).map_err(|_|"阈值超限")?.is_positive()||("-1000000".parse::<D>().unwrap()).checked_sub_exact(v).map_err(|_|"阈值超限")?.is_positive(){return Err("阈值超出允许范围".into())}
   if param.unit=="分位%"&&(("0".parse::<D>().unwrap()).checked_sub_exact(v).map_err(|_|"分位无效")?.is_positive()||v.checked_sub_exact("100".parse().unwrap()).map_err(|_|"分位无效")?.is_positive()){return Err("历史分位须在0至100之间".into())}
   if rule.id.starts_with("ERM-")&&v.is_positive(){return Err("下修阈值不能为正数".into())}
   if rule.id.ends_with("-LEVEL") {if !v.is_positive()||previous.is_some_and(|p|!v.checked_sub_exact(p).is_ok_and(D::is_positive)){return Err("波动分区边界须为严格递增的正数".into())}previous=Some(v)}
  }
 }
 Ok(())
}
