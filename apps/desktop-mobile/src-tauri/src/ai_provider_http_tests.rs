use super::*;
use std::{io::{Read, Write}, net::{TcpListener, TcpStream}, thread, time::Duration};
use serde_json::{json, Value};

fn call(endpoint: String) -> Call {
    Call {endpoint,model_id:"loopback-model".into(),request_id:"0123456789abcdef0123456789abcdef".into(),
        schema_version:"loopback-candidate-v1".into(),input:"Synthetic evidence only".into()}
}
#[test]
fn connection_probe_single_post_model_errors_and_bounded_synthetic_output() {
    let ack=json!({"model":"loopback-model","choices":[{"index":0,"message":{"role":"assistant","content":"{\"ok\":true}"},"finish_reason":"stop"}],"usage":{"prompt_tokens":11,"completion_tokens":7,"total_tokens":18}});
    for (http,change,expected) in [(200,"ok",Status::Candidate),(200,"missing",Status::ModelIdMissing),
        (200,"mismatch",Status::ModelMismatch),(200,"invalid",Status::InvalidOutput),(401,"ok",Status::Authentication),
        (403,"ok",Status::Authentication),(402,"ok",Status::Balance),(429,"ok",Status::RateLimited),(500,"ok",Status::ProviderFailure),(302,"ok",Status::RedirectRefused)] {
        let mut value=ack.clone();
        match change {"missing"=>{value.as_object_mut().unwrap().remove("model");},"mismatch"=>value["model"]="other-model".into(),
            "invalid"=>value["choices"][0]["message"]["content"]="{\"ok\":true,\"raw\":\"must reject\"}".into(),_=>{}}
        let (endpoint,worker)=serve(http,value.to_string().into_bytes(),"");
        let receipt=execute_connection_once(endpoint,"loopback-model".into(),"0123456789abcdef0123456789abcdef".into(),Zeroizing::new("synthetic-only-key".into()));
        assert_eq!(receipt.status,expected);assert_eq!(receipt.cost,CostStatus::Unknown);assert!(receipt.candidate.is_none());
        if http==200 {assert_eq!(receipt.usage.input_tokens,Some(11));}
        let request=worker.join().unwrap();let split=request.windows(4).position(|v|v==b"\r\n\r\n").unwrap();
        let body:Value=serde_json::from_slice(&request[split+4..]).unwrap();
        assert_eq!(body["max_completion_tokens"],32);assert_eq!(body["messages"][1]["content"],CONNECTION_INPUT);
        assert_eq!(body["messages"].as_array().unwrap().len(),2);assert_eq!(body["model"],"loopback-model");
    }
}
#[test]
fn connection_probe_timeout_and_stream_size_are_unknown_cost_without_retry() {
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();let endpoint=format!("http://{}/v1/chat/completions",listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let worker=thread::spawn(move || {let deadline=std::time::Instant::now()+Duration::from_secs(2);
        loop {match listener.accept(){Ok((mut stream,_))=>{stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();let mut bytes=[0;4096];let _=stream.read(&mut bytes);thread::sleep(Duration::from_millis(100));break},Err(e) if e.kind()==std::io::ErrorKind::WouldBlock&&std::time::Instant::now()<deadline=>thread::sleep(Duration::from_millis(2)),_=>break}}
    });
    let receipt=execute_request(Call {input:CONNECTION_INPUT.into(),schema_version:"connection-test-v1".into(),..call(endpoint)},Zeroizing::new("synthetic-only-key".into()),Duration::from_millis(40),true);
    worker.join().unwrap();assert_eq!(receipt.status,Status::TimeoutUnknown);assert_eq!(receipt.cost,CostStatus::Unknown);
    let (endpoint,worker)=serve(200,vec![b' ';MAX_RESPONSE+1],"__close_delimited");
    let receipt=execute_connection_once(endpoint,"loopback-model".into(),"0123456789abcdef0123456789abcdef".into(),Zeroizing::new("synthetic-only-key".into()));
    assert_eq!(receipt.status,Status::ResponseTooLarge);assert_eq!(receipt.cost,CostStatus::Unknown);assert!(!worker.join().unwrap().is_empty());
}
fn candidate() -> Value { json!({"schema_version":"loopback-candidate-v1","citations":[],
    "numeric_claims":[],"content":{"kind":"analysis","thesis":"synthetic candidate",
    "counter_arguments":["synthetic contrary fact"],"invalidation_conditions":["synthetic invalidation"]}}) }
fn envelope() -> Value {json!({"model":"loopback-model","choices":[{"index":0,
    "message":{"role":"assistant","content":candidate().to_string()},"finish_reason":"stop"}],
    "usage":{"prompt_tokens":11,"completion_tokens":7,"total_tokens":18}})}
// The fixture binds only our numeric loopback interface, reads one request, and closes on join.
// Test failures print statuses, never the captured authorization or body.
fn serve(status: u16, body: Vec<u8>, extra: &str) -> (String, thread::JoinHandle<Vec<u8>>) {
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint=format!("http://{}/v1/chat/completions",listener.local_addr().unwrap());
    let extra=extra.to_string();
    let worker=thread::spawn(move || {
        let deadline=std::time::Instant::now()+Duration::from_secs(4);
        let mut stream:TcpStream=loop {match listener.accept(){Ok((s,_))=>break s,
            Err(e) if e.kind()==std::io::ErrorKind::WouldBlock && std::time::Instant::now()<deadline=>thread::sleep(Duration::from_millis(5)),
            _=>return vec![]}};
        stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let mut request=vec![];let mut chunk=[0u8;4096];
        loop {let n=stream.read(&mut chunk).unwrap_or(0);if n==0{break}request.extend_from_slice(&chunk[..n]);
            if let Some(i)=request.windows(4).position(|v|v==b"\r\n\r\n"){
                let header=String::from_utf8_lossy(&request[..i]);
                let len=header.lines().find_map(|l|l.to_ascii_lowercase().strip_prefix("content-length: ").and_then(|s|s.parse::<usize>().ok())).unwrap_or(0);
                if request.len()>=i+4+len{break}
            }
            if request.len()>200_000{break}
        }
        let framing=if extra=="__close_delimited" {String::new()} else {format!("Content-Length: {}\r\n{extra}",body.len())};
        let header=format!("HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nConnection: close\r\n{framing}\r\n");
        let _=stream.write_all(header.as_bytes());let _=stream.write_all(&body);request
    });(endpoint,worker)
}
fn run(status:u16, value:Value)->Receipt{
    let(url,worker)=serve(status,serde_json::to_vec(&value).unwrap(),"");
    let result=execute_once(call(url),Zeroizing::new("loopback-disposable-auth".into()));
    let _=worker.join().unwrap();result
}
#[test]
fn actual_post_returns_only_candidate_and_reported_tokens_not_a_price(){
    let(url,worker)=serve(200,serde_json::to_vec(&envelope()).unwrap(),"");
    let result=execute_once(call(url),Zeroizing::new("loopback-disposable-auth".into()));
    let request=worker.join().unwrap();
    assert_eq!(result.status,Status::Candidate);
    assert!(result.candidate.is_some());assert_eq!(result.usage.input_tokens,Some(11));
    assert_eq!(result.usage.output_tokens,Some(7));assert_eq!(result.cost,CostStatus::Unknown);
    let split=request.windows(4).position(|v|v==b"\r\n\r\n").unwrap();
    let headers=String::from_utf8_lossy(&request[..split]).to_ascii_lowercase();
    assert!(headers.starts_with("post /v1/chat/completions http/1.1"));
    assert!(headers.contains("authorization: bearer loopback-disposable-auth"));
    let body:Value=serde_json::from_slice(&request[split+4..]).unwrap();
    assert_eq!(body["model"],"loopback-model");assert_eq!(body["stream"],false);
    assert_eq!(body["response_format"]["type"],"json_object");
    assert_eq!(body["messages"][1]["content"],"Synthetic evidence only");
}
#[test]
fn model_identity_is_mandatory_and_exact(){
    let mut v=envelope();v["model"]=json!("unexpected-model");
    assert_eq!(run(200,v).status,Status::ModelMismatch);
    let mut v=envelope();v.as_object_mut().unwrap().remove("model");
    assert_eq!(run(200,v).status,Status::ModelIdMissing);
    let mut v=envelope();v["model"]="".into();assert_eq!(run(200,v).status,Status::ModelIdMissing);
}
#[test]
fn http_errors_are_fixed_codes_without_provider_error_text(){
    for(code,wanted)in [(401,Status::Authentication),(403,Status::Authentication),
        (429,Status::RateLimited),(503,Status::ProviderFailure)]{
        let r=run(code,json!({"error":"sensitive raw diagnostic"}));
        assert_eq!(r.status,wanted);assert!(r.candidate.is_none());assert_eq!(r.cost,CostStatus::Unknown);
    }
}
#[test]
fn truncated_refused_tool_or_wrong_schema_outputs_never_become_candidates(){
    for kind in 0..5{
        let mut v=envelope();match kind{
            0=>v["choices"][0]["finish_reason"]=json!("length"),
            1=>v["choices"][0]["message"]["refusal"]=json!("refused"),
            2=>v["choices"][0]["message"]["tool_calls"]=json!([{}]),
            3=>v["choices"][0]["message"]["content"]=json!("not json"),
            _=>{let mut c=candidate();c["schema_version"]=json!("wrong-schema");v["choices"][0]["message"]["content"]=json!(c.to_string())}
        }
        let r=run(200,v);assert_eq!(r.status,Status::InvalidOutput);assert!(r.candidate.is_none());
    }
}
#[test]
fn redirects_and_large_bodies_fail_without_following_or_truncating(){
    let second=TcpListener::bind("127.0.0.1:0").unwrap();second.set_nonblocking(true).unwrap();
    let(url,worker)=serve(307,vec![],&format!("Location: http://{}/v1/chat/completions\r\n",second.local_addr().unwrap()));
    let r=execute_once(call(url),Zeroizing::new("loopback-disposable-auth".into()));
    let _=worker.join().unwrap();assert_eq!(r.status,Status::RedirectRefused);
    assert!(second.accept().is_err());
    let(url,worker)=serve(200,vec![b' ';1_048_577],"");
    let r=execute_once(call(url),Zeroizing::new("loopback-disposable-auth".into()));
    let _=worker.join().unwrap();assert_eq!(r.status,Status::ResponseTooLarge);assert!(r.candidate.is_none());
}
#[test]
fn undeclared_large_stream_is_capped_during_read(){
    let(url,worker)=serve(200,vec![b' ';1_048_577],"__close_delimited");
    let r=execute_once(call(url),Zeroizing::new("loopback-disposable-auth".into()));
    let _=worker.join().unwrap();assert_eq!(r.status,Status::ResponseTooLarge);assert!(r.candidate.is_none());
}
#[test]
fn invalid_configuration_sends_nothing(){
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();listener.set_nonblocking(true).unwrap();
    let url=format!("http://{}/v1/chat/completions",listener.local_addr().unwrap());
    for kind in 0..7 {
        let mut c=call(url.clone());let mut key="loopback-disposable-auth".to_string();
        match kind {0=>c.endpoint.push_str("?secret=forbidden"),1=>c.endpoint.push_str("#fragment"),
            2=>c.endpoint=c.endpoint.replacen("http://","http://user:password@",1),
            3=>c.model_id.clear(),4=>key.clear(),5=>key="bad\r\nAuthorization: injected".into(),
            _=>c.input="x".repeat(MAX_INPUT+1)}
        assert_eq!(execute_once(c,Zeroizing::new(key)).status,Status::InvalidConfiguration);
        assert!(listener.accept().is_err());
    }
    for unsafe_url in ["http://example.invalid/v1/chat/completions","http://localhost/v1/chat/completions",
        "ftp://127.0.0.1/v1/chat/completions","https://example.invalid/not-completions"]{
        assert!(endpoint(unsafe_url).is_none());
    }
}
#[test]
fn missing_or_invalid_usage_remains_unknown_even_with_structural_candidate(){
    for kind in 0..5 {
        let mut v=envelope();match kind {
            0=>{v.as_object_mut().unwrap().remove("usage");},
            1=>v["usage"]["prompt_tokens"]=json!(-1),
            2=>v["usage"]["prompt_tokens"]=json!(u64::MAX),
            3=>v["usage"]["total_tokens"]=json!(0),
            _=>v["usage"]["prompt_tokens_details"]=json!({"cached_tokens":12})
        }
        let r=run(200,v);assert_eq!(r.status,Status::Candidate);
        assert_eq!(r.usage.kind,UsageKind::Unknown);assert_eq!(r.usage.input_tokens,None);
        assert_eq!(r.cost,CostStatus::Unknown);
    }
}
#[test]
fn timeout_and_interrupted_response_are_unknown_with_no_second_request(){
    for delayed in [true,false] {
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let url=format!("http://{}/v1/chat/completions",listener.local_addr().unwrap());
        let worker=thread::spawn(move ||{
            let(mut stream,_)=listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
            let mut bytes=[0;8192];let _=stream.read(&mut bytes);
            if delayed {thread::sleep(Duration::from_millis(250))}
            else {let _=stream.write_all(b"HTTP/1.1 200 Test\r\nContent-Type: application/json\r\nContent-Length: 1000\r\nConnection: close\r\n\r\n{");}
            drop(stream);listener.set_nonblocking(true).unwrap();
            let deadline=std::time::Instant::now()+Duration::from_millis(100);let mut additional=0;
            while std::time::Instant::now()<deadline{if listener.accept().is_ok(){additional+=1;}thread::sleep(Duration::from_millis(5));}
            additional
        });
        let r=execute_with_timeout(call(url),Zeroizing::new("loopback-disposable-auth".into()),Duration::from_millis(100));
        assert_eq!(worker.join().unwrap(),0);assert_eq!(r.status,Status::ResultUnknown);
        assert_eq!(r.cost,CostStatus::Unknown);assert!(r.candidate.is_none());
    }
}

#[test]
fn current_model_requests_use_supported_parameters_without_tools_or_sampling_overrides() {
    for model in ["openai/gpt-6.1-sol","anthropic/claude-opus-5.5","anthropic/claude-fable-5.1"] {
        let mut request=call("https://openrouter.ai/api/v1/chat/completions".into());request.model_id=model.into();
        let raw=request_body(&request,"synthetic-not-a-real-key",true).unwrap();let body:Value=serde_json::from_str(&raw).unwrap();
        assert_eq!(body["model"],model);assert_eq!(body["stream"],false);assert_eq!(body["response_format"]["type"],"json_object");
        assert!(body.get("temperature").is_none());assert!(body.get("tools").is_none());assert!(body.get("tool_choice").is_none());assert_eq!(body["max_completion_tokens"],32);
    }
    for model in ["deepseek/deepseek-v4-pro-0813","deepseek-v4-pro","deepseek-flash","deepseek-v4-flash","x-ai/grok-4.7"] {
        let mut request=call("https://openrouter.ai/api/v1/chat/completions".into());request.model_id=model.into();
        let raw=request_body(&request,"synthetic-not-a-real-key",true).unwrap();let body:Value=serde_json::from_str(&raw).unwrap();assert_eq!(body["max_tokens"],32);assert!(body.get("max_completion_tokens").is_none());
    }
}
