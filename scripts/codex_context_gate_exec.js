// Invoke this function inside functions.exec, where supported tools are available.
// No desktop RPC, security configuration, fake timestamps, or user approval prompt.
async function codexContextGate(session, workdir) {
  const quote = value => "'" + value.replaceAll("'", "''") + "'";
  const base = "python scripts/codex_context_gate.py " + quote(session);
  let check = await tools.exec_command({cmd: base + " --inspect", workdir, max_output_tokens: 1200});
  const state = JSON.parse(check.output);
  if (check.exit_code !== 0) return state;
  let suffix = "";
  if (state.refresh_required) {
    const result = await tools.mcp__codex_app__wait_threads({targets:[{threadId:state.parent_thread_id,hostId:"local"}],timeoutMs:0});
    if (result.isError) return {ok:false,error_code:"OFFICIAL_PARENT_STATUS_UNAVAILABLE",requires_user_approval:false};
    let response;
    try { response = JSON.parse(result.content?.find(c => c.type === "text")?.text); }
    catch { return {ok:false,error_code:"OFFICIAL_PARENT_STATUS_INVALID",requires_user_approval:false}; }
    const poll = (Array.isArray(response.polls) ? response.polls : []).find(p => p?.thread?.id === state.parent_thread_id);
    if (!poll?.latestTurn) return {ok:false,error_code:"OFFICIAL_PARENT_TERMINAL_UNAVAILABLE",requires_user_approval:false};
    const time = await tools.clock__curr_time({});
    const observation = {source:"codex.wait_threads",fork_thread_id:state.session_id,parent_thread_id:poll.thread.id,
      thread_status:poll.thread.status.type,api_wake_reason:response.wake?.reason,latest_turn_id:poll.latestTurn.id,
      latest_turn_status:poll.latestTurn.status,api_cursor:poll.cursor,
      observed_at:time.current_time.replace(" UTC","+00:00").replace(" ","T")};
    suffix = " --observation-json " + quote(JSON.stringify(observation));
  }
  check = await tools.exec_command({cmd:base + suffix,workdir,max_output_tokens:1500});
  return JSON.parse(check.output);
}
