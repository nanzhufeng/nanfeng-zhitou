#[path="../test-support/ai_workflow_fixture.rs"] mod fixture;
use fixture::*;
use nanfeng_core::ai_workflow::*;
use nanfeng_storage::{ai_provider_workflow,ai_workflow as store};
#[test]
fn unknown_frozen_prompt_or_schema_is_not_replaced_with_current_template() {
    for (prompt,schema,allowed) in [("provider-evidence-prompt-v1","provider-candidate-v1",true),
        ("unavailable-old-prompt","provider-candidate-v1",false),
        ("provider-evidence-prompt-v1","unavailable-old-schema",false)] {
        let (_dir,mut db)=database();
        // Identity send snapshots include valuation facts even for evidence-only tasks.
        use nanfeng_storage::vault::Migration;
        db.migrate(&[
            Migration {version:1,name:"identity",sql:nanfeng_storage::securities::SCHEMA},
            Migration {version:2,name:"research",sql:nanfeng_storage::research::FACT_SCHEMA},
            Migration {version:3,name:"workflow",sql:store::FACT_SCHEMA},
            Migration {version:4,name:"workflow reports",sql:store::CACHE_SCHEMA},
            Migration {version:5,name:"valuation facts",sql:nanfeng_storage::valuation::FACT_SCHEMA},
        ]).unwrap();
        let mut t=task();t.privacy.local_only=false;
        t.plan.prompt_version=prompt.into();t.plan.schema_version=schema.into();
        for binding in &mut t.bindings {binding.provider.verification=BindingVerification::Configured;
            binding.credential=Some(ProviderCredentialRef {owner:t.scope.owner.clone(),provider:binding.provider.provider.clone(),id:id(777),version:1});}
        t.source_fingerprint=source_fingerprint(&t,&research_fixture::facts(),&book()).unwrap();
        store::create_task(&mut db,&t).unwrap();let before=store::load_history(&db,&t.id).unwrap();
        let result=ai_provider_workflow::prepare(&db,&t.scope.owner,&t.id,60);
        if allowed {assert!(result.is_ok(),"supported version preparation: {:?}",result.err());} else {assert!(result.err().unwrap().contains("冻结提示或输出版本不受支持"));}
        assert_eq!(store::load_history(&db,&t.id).unwrap(),before);
    }
}
