"""Project phase audit; fresh official parent observation is evidence, never approval.
Use the companion functions.exec orchestration to obtain live wait_threads when needed.
This CLI cannot call desktop tools and never invents an official observation.
"""
from pathlib import Path
from datetime import datetime,timezone
import argparse,json,sqlite3,subprocess,sys,uuid,os
from contextlib import closing
import codex_fork_budget_audit as budget
ROOT=Path(__file__).resolve().parent.parent
FOLDER=ROOT/'.runtime/codex-fork-budget'

def identity(session):
    with Path(session).open('rb') as stream:
        for line in stream:
            if b'"session_meta"' not in line:continue
            row=json.loads(line)
            if row.get('type')=='session_meta':
                payload=row['payload'];return budget._id(payload['id']),payload.get('forked_from_id')
    raise ValueError('Session identity unavailable')

def plan(session,now=None,folder=FOLDER):
    own,parent=identity(session);now=now or datetime.now(timezone.utc)
    result={'session_id':own,'parent_thread_id':parent,'refresh_required':False,'requires_user_approval':False,'security_settings_changed':False}
    if not parent:return result
    budget._id(parent)
    try:
        proof=json.loads((folder/(own+'-parent-terminal.json')).read_text(encoding='utf-8'))
        age=(now-budget._time(proof['observed_at'])).total_seconds()
        valid=proof['fork_thread_id']==own and proof['parent_thread_id']==parent and proof['source']=='codex.wait_threads'
        valid=valid and 0<=age<=budget.PROOF_MAX_AGE_SECONDS and budget._parent_inactive(proof,parent,budget._time(proof['observed_at']))
    except (OSError,ValueError,TypeError,KeyError):valid=False
    result['refresh_required']=not valid
    if not valid:result['error_code']='PARENT_PROOF_REFRESH_REQUIRED'
    return result

def refresh(session,observation,folder=FOLDER,state_database=None,now=None):
    own,parent=identity(session);now=now or datetime.now(timezone.utc)
    observed=budget._time(observation.get('observed_at'))
    if not 0<=(now-observed).total_seconds()<=60:raise ValueError('Official observation expired; obtain a new actual wait_threads snapshot')
    if observation.get('source')!='codex.wait_threads' or observation.get('fork_thread_id')!=own or observation.get('parent_thread_id')!=parent:raise ValueError('Official observation identity mismatch')
    if observation.get('thread_status') not in {'idle','notLoaded'} or observation.get('latest_turn_status') not in {'completed','failed','interrupted'}:raise ValueError('Parent not actually terminal')
    if observation.get('thread_status')=='notLoaded' and observation.get('api_wake_reason')!='inactiveStatus':raise ValueError('Official inactive-status observation unavailable')
    database=state_database or Path.home()/'.codex/state_5.sqlite'
    with closing(sqlite3.connect(database.resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('PRAGMA query_only=ON')
        row=db.execute('SELECT rollout_path,archived FROM threads WHERE id=?',(parent,)).fetchone()
    if not row or row[1]!=1 or Path(row[0]).parent.name!='archived_sessions':raise ValueError('Readonly archived parent binding unavailable')
    parent_path=Path(row[0]).resolve();scanned=budget._scan(parent_path)
    if len(scanned['metas'])!=1 or scanned['metas'][0]['id']!=parent:raise ValueError('Archived parent identity mismatch')
    last=scanned['tasks'][-1] if scanned['tasks'] else {}
    if last.get('kind') not in budget.TERMINAL or last.get('turn_id')!=observation.get('latest_turn_id'):raise ValueError('Official terminal and archived terminal differ')
    folder.mkdir(parents=True,exist_ok=True);active=folder/(own+'-parent-terminal.json')
    prior=json.loads(active.read_text(encoding='utf-8')) if active.exists() else None
    if prior and (prior.get('parent_session_sha256')!=scanned['hash'] or Path(prior['parent_session']).resolve()!=parent_path):raise ValueError('Parent integrity changed; do not auto replace baseline')
    tag=uuid.uuid4().hex
    if active.exists():
        with (folder/(own+'-parent-terminal-'+tag+'-prior.json')).open('xb') as stream:stream.write(active.read_bytes())
    proof={**observation,'parent_session':str(parent_path),'parent_session_sha256':scanned['hash'],
        'archive_evidence':{'source':'codex.sqlite.readonly','id':parent,'archived':True,'rollout_path':str(parent_path),'observed_at':observation['observed_at']},
        'archive_checked_at':datetime.now(timezone.utc).isoformat()}
    immutable=folder/(own+'-parent-terminal-'+tag+'-verified.json')
    with immutable.open('x',encoding='utf-8') as stream:json.dump(proof,stream,indent=2)
    temporary=folder/(own+'-parent-terminal-'+tag+'.tmp')
    with temporary.open('x',encoding='utf-8') as stream:json.dump(proof,stream,indent=2)
    os.replace(temporary,active)
    return {'fresh_official_observation_verified':True,'readonly_archive_and_full_stream_hash_verified':True,'old_proof_preserved':prior is not None,'security_settings_changed':False}

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('session',type=Path);parser.add_argument('--inspect',action='store_true');parser.add_argument('--observation-json')
    args=parser.parse_args()
    try:
        state=plan(args.session)
        if args.inspect:print(json.dumps(state));return 0
        renewal=None
        if state['refresh_required']:
            if not args.observation_json:print(json.dumps({**state,'ok':False,'next_action':'official_wait_threads_then_readonly_archive_hash_refresh'}));return 3
            if len(args.observation_json)>16384:raise ValueError('Official observation exceeds metadata limit')
            renewal=refresh(args.session,json.loads(args.observation_json))
        gate_script=Path.home()/'.codex/skills/maintain-codex-workflow/scripts/context_gate.py'
        result=subprocess.run([sys.executable,str(gate_script),str(args.session),'--audit-script',str(ROOT/'scripts/codex_fork_budget_audit.py'),'--json','--no-auto-card'],capture_output=True,text=True)
        if result.returncode:
            error='Parent terminal proof is stale or inconsistent' if 'Parent terminal proof' in result.stderr else 'Context audit execution failed'
            print(json.dumps(budget.failure_report(ValueError(error))));return 1
        body=json.loads(result.stdout);body.update({'requires_user_approval':False,'security_settings_changed':False,'proof_refresh':renewal})
        print(json.dumps(body));return 0
    except (ValueError,OSError,KeyError,TypeError,sqlite3.Error) as error:
        print(json.dumps(budget.failure_report(error)));return 1
if __name__=='__main__':raise SystemExit(main())
