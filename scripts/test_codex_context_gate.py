import unittest,json,tempfile,subprocess,sys,sqlite3,hashlib
from datetime import datetime,timezone,timedelta
from pathlib import Path
from contextlib import closing
import codex_context_gate as gate

ROOT=Path(__file__).resolve().parent.parent
class ContextFailureClassification(unittest.TestCase):
 def fixture(self,directory):
  root=Path(directory);folder=root/'proofs';folder.mkdir();archive=root/'archived_sessions';archive.mkdir()
  own='00000000-0000-4000-8000-000000000001';parent='00000000-0000-4000-8000-000000000002';turn='00000000-0000-4000-8000-000000000003';now=datetime.now(timezone.utc)
  session=root/'fork.jsonl';session.write_text(json.dumps({'type':'session_meta','timestamp':now.isoformat(),'payload':{'id':own,'forked_from_id':parent}})+'\n',encoding='utf-8')
  source=archive/'parent.jsonl';source.write_text(json.dumps({'type':'session_meta','timestamp':now.isoformat(),'payload':{'id':parent}})+'\n'+json.dumps({'type':'event_msg','timestamp':now.isoformat(),'payload':{'type':'task_complete','turn_id':turn}})+'\n',encoding='utf-8')
  database=root/'fixture.sqlite'
  with closing(sqlite3.connect(database)) as db:db.execute('CREATE TABLE threads(id TEXT,rollout_path TEXT,archived INTEGER)');db.execute('INSERT INTO threads VALUES(?,?,1)',(parent,str(source)));db.commit()
  observation={'source':'codex.wait_threads','fork_thread_id':own,'parent_thread_id':parent,'thread_status':'notLoaded','api_wake_reason':'inactiveStatus','latest_turn_status':'completed','latest_turn_id':turn,'observed_at':now.isoformat()}
  return session,folder,database,observation,now,source
 def test_missing_parent_proof_is_refresh_request_not_platform_approval(self):
  with tempfile.TemporaryDirectory() as directory:
   session=Path(directory)/'fork.jsonl'
   session.write_text(json.dumps({'type':'session_meta','timestamp':'2026-10-07T00:00:00Z','payload':{'id':'00000000-0000-4000-8000-000000000001','forked_from_id':'00000000-0000-4000-8000-000000000002'}})+'\n',encoding='utf-8')
   result=subprocess.run([sys.executable,str(ROOT/'scripts/codex_fork_budget_audit.py'),str(session),'--terminal-receipt',str(Path(directory)/'missing.json')],capture_output=True,text=True)
   self.assertEqual(result.returncode,1);body=json.loads(result.stdout)
   self.assertEqual(body.get('error_code'),'PARENT_PROOF_REFRESH_REQUIRED')
   self.assertIs(body.get('requires_user_approval'),False)
   self.assertIs(body.get('failClosed'),True)
 def test_stale_proof_requests_automatic_refresh_without_changing_threshold(self):
  with tempfile.TemporaryDirectory() as d:
   session,folder,database,observation,now,_=self.fixture(d)
   gate.refresh(session,observation,folder,database,now)
   self.assertFalse(gate.plan(session,now+timedelta(seconds=600),folder)['refresh_required'])
   state=gate.plan(session,now+timedelta(seconds=601),folder);self.assertTrue(state['refresh_required']);self.assertFalse(state['requires_user_approval'])
 def test_active_or_expired_observations_never_write_a_proof(self):
  with tempfile.TemporaryDirectory() as d:
   session,folder,database,observation,now,_=self.fixture(d)
   for change in [{'thread_status':'running'},{'observed_at':(now-timedelta(seconds=61)).isoformat()},{'api_wake_reason':None}]:
    with self.assertRaises(ValueError):gate.refresh(session,{**observation,**change},folder,database,now)
   self.assertEqual(list(folder.iterdir()),[])
 def test_refresh_keeps_old_proof_and_reads_security_database_only(self):
  with tempfile.TemporaryDirectory() as d:
   session,folder,database,observation,now,_=self.fixture(d);before=database.read_bytes()
   gate.refresh(session,observation,folder,database,now);active=folder/(observation['fork_thread_id']+'-parent-terminal.json');old=active.read_bytes()
   gate.refresh(session,{**observation,'observed_at':(now+timedelta(seconds=1)).isoformat()},folder,database,now+timedelta(seconds=1))
   self.assertTrue(any(p.read_bytes()==old for p in folder.glob('*-prior.json')));self.assertEqual(database.read_bytes(),before)
 def test_changed_archive_hash_fails_closed_and_preserves_active_proof(self):
  with tempfile.TemporaryDirectory() as d:
   session,folder,database,observation,now,source=self.fixture(d);gate.refresh(session,observation,folder,database,now)
   active=folder/(observation['fork_thread_id']+'-parent-terminal.json');before=active.read_bytes();source.write_bytes(source.read_bytes()+b'\n')
   with self.assertRaisesRegex(ValueError,'integrity changed'):gate.refresh(session,observation,folder,database,now)
   self.assertEqual(active.read_bytes(),before)
if __name__=='__main__':unittest.main()
