#[path = "support/ai_workflow_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::ai_workflow::*;
fn external() -> FrozenTask {
    let mut t = task();
    t.privacy.local_only = false;
    for binding in &mut t.bindings {
        binding.provider.verification = BindingVerification::Configured;
        binding.credential = Some(ProviderCredentialRef { owner: t.scope.owner.clone(),
            provider: binding.provider.provider.clone(), id: id(9990), version: 1 });
    }
    t
}

#[test]
fn configured_external_task_must_be_supported_without_turning_old_tasks_online() {
    let t = external();
    assert!(validate_task(&t, &inputs(), &book()).is_ok(),
        "new external task needs an explicit credential-bound configuration path");
    let mut old = task(); old.privacy.local_only = false;
    assert!(validate_task(&old, &inputs(), &book()).is_err());
    let mut wrong = t.clone(); wrong.bindings[0].credential.as_mut().unwrap().owner = id(9999);
    assert!(validate_task(&wrong, &inputs(), &book()).is_err());
    let mut wrong = t.clone(); wrong.bindings[0].credential.as_mut().unwrap().version = 0;
    assert!(validate_task(&wrong, &inputs(), &book()).is_err());
    let mut old = task(); old.bindings[0].credential = t.bindings[0].credential.clone();
    assert!(validate_task(&old, &inputs(), &book()).is_err());
}

#[test]
fn provider_response_body_must_never_be_persisted_even_when_invalid() {
    let t = external();
    let mut h = vec![WorkflowFact::Task(Box::new(t))];
    let a = begin_attempt(&h, &inputs(), &book(), &start_command(0)).unwrap();
    h.push(WorkflowFact::Attempt(a.clone()));
    let mut cmd = finish_command(&a);
    cmd.raw_response = b"secret-provider-error-body".to_vec();
    assert!(finish_attempt(&h, &inputs(), &book(), &cmd).is_err());
    cmd.raw_response.clear(); cmd.candidate = Some(result(0));
    let out = finish_attempt(&h, &inputs(), &book(), &cmd).unwrap();
    h.extend(out);
    validate_history(&h, &inputs(), &book()).unwrap();
    assert!(!serde_json::to_string(&h).unwrap().contains("secret-provider-error-body"));
    assert!(matches!(&h[2], WorkflowFact::Finished(f) if f.command.raw_response.is_empty()));
    assert!(matches!(&h[3], WorkflowFact::Stage(s) if s.candidate == result(0)));
}
