fn main(){
 let args=std::env::args().skip(1).collect::<Vec<_>>();let report=nanfeng_core::broker_flex_daily::inspect(&std::fs::read(&args[0]).unwrap(),&args[1]).unwrap();
 let twr=nanfeng_core::broker_daily::inspect(&std::fs::read(&args[2]).unwrap()).unwrap();let mwr=nanfeng_core::broker_daily::inspect(&std::fs::read(&args[3]).unwrap()).unwrap();
 let mut selected=nanfeng_core::broker_daily::analysis::project(&twr,Some(&mwr),None,None).unwrap();let dates=report.days.iter().map(|d|d.date.clone()).collect::<Vec<_>>();
 let all=nanfeng_core::broker_flex_daily::amounts::calculate(&report,&twr.currency,&dates).unwrap();nanfeng_core::broker_flex_daily::amounts::apply(&report,&mut selected.performance,&mut selected.calendar).unwrap();
 println!("{}",serde_json::json!({"all_source_days":all,"selected":selected}));
}
