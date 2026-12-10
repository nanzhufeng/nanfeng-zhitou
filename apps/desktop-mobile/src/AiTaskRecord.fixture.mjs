export const owner='1'.repeat(32);
const taskId='2'.repeat(32),stageId='3'.repeat(32),attemptId='4'.repeat(32),fingerprint='a'.repeat(64);
const provider={provider:'fixture',endpoint:null,model_id:null,verification:'unconfigured'};
const completed={
 id:'5'.repeat(32),task_id:taskId,stage_index:0,attempt_id:attemptId,completion_id:'6'.repeat(32),
 candidate_only:true,input_fingerprint:fingerprint,validated_ms:2000,
 candidate:{schema_version:'provider-candidate-v1',citations:[],numeric_claims:[],content:{
  kind:'analysis',thesis:'合成分析候选',counter_arguments:[],invalidation_conditions:[]
 }}
};
export const original={tasks:[{
 version:'local-ai-judgment-chain-v1',input_fingerprint:fingerprint,state:'reviewed_candidate',
 known_cost:'0',unknown_cost_attempts:[],
 task:{id:taskId,purpose:'合成任务',created_ms:1000,scope:{owner,catalog:'7'.repeat(32),entity:'8'.repeat(32)},
  privacy:{local_only:true,allow_private:true},bindings:[{stage_id:stageId,provider}],inputs:[]},
 stages:[{index:0,stage_id:stageId,role:'preliminary',provider,completed:structuredClone(completed),
  attempts:[{id:attemptId,task_id:taskId,stage_id:stageId,stage_index:0,input_fingerprint:fingerprint,provider}]}],
 completed_stages:[completed]
}],facts:[]};
