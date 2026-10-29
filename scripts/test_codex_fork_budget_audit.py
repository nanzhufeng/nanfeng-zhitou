import importlib.util
import json
import hashlib
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

spec = importlib.util.spec_from_file_location("fork_audit", Path(__file__).with_name("codex_fork_budget_audit.py"))
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)
PARENT = "11111111-1111-4111-8111-111111111111"
FORK = "22222222-2222-4222-8222-222222222222"
TURN = "33333333-3333-4333-8333-333333333333"
NOW = datetime(2026, 10, 7, 1, 0, tzinfo=timezone.utc)
OLD = dict(input_tokens=2_000_000, cached_input_tokens=1_000_000, output_tokens=60_000, total_tokens=2_060_000)
REQUEST = dict(input_tokens=200_000, cached_input_tokens=0, output_tokens=603, total_tokens=200_603)

def event(kind, payload, when="2026-10-07T00:59:00Z"):
    return dict(type=kind, timestamp=when, payload=payload)

def usage(total, last=None, when="2026-10-07T00:59:10Z"):
    return event("event_msg", {"type": "token_count", "info": {"total_token_usage": dict(total),
        "last_token_usage": dict(REQUEST if last is None else last), "model_context_window": 1_000_000}}, when)

def plus(a, b):
    return {key: a[key] + b[key] for key in a}

class ForkBudgetBehavior(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.parent = self.root / "parent.jsonl"
        self.fork = self.root / "fork.jsonl"
        self.proof = self.root / "terminal.json"
        self.parent_rows = [event("session_meta", {"id": PARENT}, "2026-10-07T00:00:00Z"),
            event("event_msg", {"type": "task_started", "turn_id": TURN}, "2026-10-07T00:01:00Z"),
            usage(OLD, when="2026-10-07T00:50:00Z"),
            event("event_msg", {"type": "task_complete", "turn_id": TURN}, "2026-10-07T00:51:00Z")]
        self.rows = [event("session_meta", {"id": FORK, "forked_from_id": PARENT}),
            event("event_msg", {"type": "task_started", "turn_id": FORK}, "2026-10-07T00:59:01Z"),
            usage(plus(OLD, REQUEST))]
        self.write()

    def write(self):
        for path, rows in [(self.parent, self.parent_rows), (self.fork, self.rows)]:
            path.write_text("".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8")
        own_meta = next(r["payload"] for r in self.rows if r["type"] == "session_meta")
        parent_meta = next(r["payload"] for r in self.parent_rows if r["type"] == "session_meta")
        self.proof.write_text(json.dumps({"source": "codex.wait_threads", "fork_thread_id": own_meta["id"],
            "parent_thread_id": parent_meta["id"], "parent_session": str(self.parent), "parent_session_sha256": hashlib.sha256(self.parent.read_bytes()).hexdigest(),
            "observed_at": getattr(self, "observed", NOW).isoformat(), "thread_status": "idle", "latest_turn_id": self.parent_rows[-1]["payload"].get("turn_id"),
            "latest_turn_status": "completed"}), encoding="utf-8")

    def run_audit(self):
        return audit.audit_file(self.fork, terminal_receipt=self.proof, now=NOW)

    def archived_proof(self):
        self.parent = self.root / 'archived_sessions' / 'parent.jsonl'
        self.parent.parent.mkdir()
        self.write()
        proof = json.loads(self.proof.read_text())
        proof.update(thread_status='notLoaded', api_wake_reason='inactiveStatus',
            archive_evidence={'source': 'codex.sqlite.readonly', 'id': PARENT,
                'archived': True, 'rollout_path': str(self.parent), 'observed_at': NOW.isoformat()})
        self.proof.write_text(json.dumps(proof))
        return proof

    def test_archived_completed_parent_retains_original_hash_and_full_first_request(self):
        self.archived_proof()
        row = self.run_audit()
        self.assertEqual(row['inherited_usage'], OLD)
        self.assertEqual(row['thread_usage'], REQUEST)
        self.assertEqual(row['first_request_usage'], REQUEST)

    def test_unverified_not_loaded_parent_fails_closed(self):
        proof = self.archived_proof()
        del proof['archive_evidence']
        self.proof.write_text(json.dumps(proof))
        with self.assertRaises(ValueError): self.run_audit()

    def test_archived_parent_metadata_identity_path_flag_and_api_state_are_required(self):
        for change in ['wrong_id', 'wrong_path', 'false_flag', 'active', 'in_progress', 'wrong_hash']:
            with self.subTest(change=change):
                proof = json.loads(self.proof.read_text()) if self.parent.parent.name == 'archived_sessions' else self.archived_proof()
                proof.update(thread_status='notLoaded', latest_turn_status='completed',
                    parent_session_sha256=hashlib.sha256(self.parent.read_bytes()).hexdigest(),
                    archive_evidence={'source':'codex.sqlite.readonly','id':PARENT,'archived':True,
                        'rollout_path':str(self.parent),'observed_at':NOW.isoformat()})
                if change=='wrong_id': proof['archive_evidence']['id']=FORK
                if change=='wrong_path': proof['archive_evidence']['rollout_path']=str(self.fork)
                if change=='false_flag': proof['archive_evidence']['archived']=False
                if change=='active': proof['thread_status']='active'
                if change=='in_progress': proof['latest_turn_status']='inProgress'
                if change=='wrong_hash': proof['parent_session_sha256']='0'*64
                self.proof.write_text(json.dumps(proof))
                with self.assertRaises(ValueError): self.run_audit()

    def test_verified_fork_retains_raw_totals_and_counts_entire_first_request(self):
        row = self.run_audit()
        self.assertEqual(row["raw_cumulative_usage"], plus(OLD, REQUEST))
        self.assertEqual(row["inherited_usage"], OLD)
        self.assertEqual(row["thread_usage"], REQUEST)
        self.assertEqual(row["total_tokens"], 200_603)
        self.assertEqual(row["task_turns"], 1)
        self.assertAlmostEqual(row["context_ratio_pct"], 20.0603, places=2)

    def inherited_snapshot(self):
        self.parent_rows.insert(2,event('turn_context',{'turn_id':TURN,'model':'gpt-6.1-sol','effort':'medium'},'2026-10-07T00:01:01Z'))
        self.rows.insert(2,event('turn_context',{'turn_id':FORK,'model':'gpt-6.1-sol','effort':'medium'},'2026-10-07T00:59:01.500Z'))
        self.rows.insert(3,usage(OLD,last=REQUEST,when='2026-10-07T00:59:02Z'))
        self.write()

    def test_zero_delta_inherited_snapshot_does_not_charge_historical_last_request(self):
        self.inherited_snapshot()
        row=self.run_audit()
        self.assertEqual(row['inherited_usage'],OLD)
        self.assertEqual(row['thread_usage'],REQUEST)
        self.assertEqual(row['first_request_usage'],REQUEST)
        self.assertEqual(row['inherited_zero_delta_snapshots'],1)
        self.assertEqual(row['task_turns'],1)
        self.assertAlmostEqual(row['context_ratio_pct'],20.0603,places=2)

    def test_zero_delta_without_actual_new_request_fails_closed(self):
        self.inherited_snapshot();self.rows.pop();self.write()
        with self.assertRaisesRegex(ValueError,'Fork lacks a new request counter'):self.run_audit()

    def test_repeated_inherited_snapshot_and_later_requests_keep_full_cost(self):
        self.inherited_snapshot()
        self.rows.insert(4,usage(OLD,last=REQUEST,when='2026-10-07T00:59:03Z'))
        later=dict(input_tokens=100,cached_input_tokens=50,output_tokens=10,total_tokens=110)
        self.rows.append(usage(plus(plus(OLD,REQUEST),later),last=later,when='2026-10-07T00:59:11Z'))
        self.write();row=self.run_audit()
        self.assertEqual(row['inherited_zero_delta_snapshots'],2)
        self.assertEqual(row['inherited_usage'],OLD)
        self.assertEqual(row['first_request_usage'],REQUEST)
        self.assertEqual(row['thread_usage'],plus(REQUEST,later))
        self.assertEqual(row['thread_effective_tokens'],200663)
        self.assertAlmostEqual(row['context_ratio_pct'],0.011,places=2)

    def test_zero_delta_snapshot_requires_exact_parent_last_and_turn_context(self):
        for change in ['last','missing_context','wrong_turn','before_start','model','effort']:
            with self.subTest(change=change):
                self.setUp();self.inherited_snapshot()
                if change=='last':
                    self.rows[3]['payload']['info']['last_token_usage']['output_tokens']+=1
                    self.rows[3]['payload']['info']['last_token_usage']['total_tokens']+=1
                if change=='missing_context':self.rows.pop(2)
                if change=='wrong_turn':self.rows[2]['payload']['turn_id']=TURN
                if change=='before_start':self.rows[2]['timestamp']='2026-10-07T00:59:00Z'
                if change=='model':self.rows[2]['payload']['model']='other-model'
                if change=='effort':self.rows[2]['payload']['effort']='low'
                self.write()
                with self.assertRaises(ValueError):self.run_audit()

    def test_zero_delta_path_keeps_counter_and_time_rejections(self):
        for change in ['below_parent','partial_increment','backwards','future','changed_repeat']:
            with self.subTest(change=change):
                self.setUp();self.inherited_snapshot()
                if change=='below_parent':
                    self.rows[3]['payload']['info']['total_token_usage']['input_tokens']-=1
                    self.rows[3]['payload']['info']['total_token_usage']['total_tokens']-=1
                if change=='partial_increment':
                    self.rows[-1]['payload']['info']['total_token_usage']['cached_input_tokens']+=1
                if change=='backwards':self.rows[-1]['timestamp']='2026-10-07T00:59:01.750Z'
                if change=='future':self.rows[-1]['timestamp']='2026-10-07T01:00:01Z'
                if change=='changed_repeat':
                    repeated=usage(OLD,last=REQUEST,when='2026-10-07T00:59:03Z')
                    repeated['payload']['info']['model_context_window']=2_000_000
                    self.rows.insert(4,repeated)
                self.write()
                with self.assertRaises(ValueError):self.run_audit()

    def test_ordinary_session_uses_original_auditor_unchanged(self):
        self.rows[0]["payload"].pop("forked_from_id")
        self.write()
        expected = {"ordinary": "unchanged", "context_ratio_pct": 75}
        class Original:
            def audit_file(self, path):
                return expected
        self.assertIs(audit.audit_file(self.fork, ordinary_module=Original()), expected)

    def test_ordinary_partial_token_tail_is_left_to_original_auditor(self):
        self.rows[0]["payload"].pop("forked_from_id")
        self.write()
        with self.fork.open("a") as stream:
            stream.write('{"type":"event_msg","payload":{"type":"token_count"')
        expected = {"ordinary": "partial-tail behavior preserved"}
        class Original:
            def audit_file(self, path):
                return expected
        self.assertIs(audit.audit_file(self.fork, ordinary_module=Original()), expected)

    def test_real_sanitized_metadata_keeps_actual_first_fork_request(self):
        fixture = json.loads((Path(__file__).parent / "fixtures/codex-fork-budget-real-metadata.json").read_text())
        self.parent_rows, self.rows = fixture["parent_events"], fixture["fork_events"]
        self.observed = datetime.fromisoformat(fixture["observed_at"])
        self.write()
        row = audit.audit_file(self.fork, terminal_receipt=self.proof, now=self.observed)
        self.assertEqual(row["inherited_effective_tokens"], 1_053_338)
        self.assertEqual(row["first_request_usage"]["total_tokens"], 200_603)
        self.assertEqual(row["first_request_usage"]["cached_input_tokens"], 0)
        self.assertEqual(row["task_turns"], 1)
        self.assertGreaterEqual(row["thread_effective_tokens"], 200_603)
        self.assertEqual(row['exact_duplicate_snapshots'],1)

    def test_missing_parent_source_fails_closed(self):
        self.parent.unlink()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_mismatched_parent_counter_fails_closed(self):
        self.rows[-1]["payload"]["info"]["total_token_usage"]["cached_input_tokens"] += 1
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_negative_increment_fails_closed(self):
        self.rows.append(usage(OLD, when="2026-10-07T00:59:11Z"))
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_missing_count_field_fails_closed(self):
        del self.rows[-1]["payload"]["info"]["last_token_usage"]["output_tokens"]
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_inherited_history_does_not_count_as_new_turns(self):
        old_turn = event("event_msg", {"type": "task_started", "turn_id": TURN}, "2026-10-07T00:01:00Z")
        self.rows = [old_turn, usage(OLD, when="2026-10-07T00:50:00Z")] + self.rows
        self.rows.insert(-1, event("event_msg", {"type": "task_started", "turn_id": PARENT}, "2026-10-07T00:59:02Z"))
        self.write()
        self.assertEqual(self.run_audit()["task_turns"], 2)

    def test_actual_context_is_not_reduced_and_handoff_threshold_is_unchanged(self):
        actual = dict(input_tokens=699_397, cached_input_tokens=0, output_tokens=603, total_tokens=700_000)
        self.rows[-1] = usage(plus(OLD, actual), last=actual)
        self.write()
        row = self.run_audit()
        self.assertEqual(row["context_ratio_pct"], 70)
        self.assertEqual(self.classify(row)["status"], "HANDOFF")

    def test_new_effective_million_still_handoffs(self):
        actual = dict(input_tokens=999_397, cached_input_tokens=0, output_tokens=603, total_tokens=1_000_000)
        self.rows[-1] = usage(plus(OLD, actual), last=actual)
        self.rows[-1]["payload"]["info"]["model_context_window"] = 4_000_000
        self.write()
        result = self.classify(self.run_audit())
        self.assertEqual(result["status"], "HANDOFF")
        self.assertIn("effective_tokens>=1000000", result["reasons"])

    def test_parent_running_or_unfinished_fails_closed(self):
        self.parent_rows.pop()
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_parent_context_checkpoint_does_not_reclassify_inherited_cost(self):
        checkpoint = dict(input_tokens=0, cached_input_tokens=0, output_tokens=0, total_tokens=31_397)
        self.parent_rows.insert(-1, usage(OLD, last=checkpoint, when="2026-10-07T00:50:01Z"))
        self.write()
        self.assertEqual(self.run_audit()["thread_usage"], REQUEST)

    def test_missing_parent_cumulative_field_fails_closed(self):
        del self.parent_rows[-2]["payload"]["info"]["total_token_usage"]["output_tokens"]
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_parent_tool_snapshot_running_fails_closed(self):
        proof = json.loads(self.proof.read_text())
        proof["thread_status"] = "inProgress"
        self.proof.write_text(json.dumps(proof))
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_ambiguous_session_id_fails_closed(self):
        self.rows.insert(1, self.rows[0])
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_expired_terminal_proof_fails_closed(self):
        proof = json.loads(self.proof.read_text())
        proof["observed_at"] = "2026-10-07T00:00:00Z"
        self.proof.write_text(json.dumps(proof))
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_malformed_terminal_proof_fails_closed(self):
        self.proof.write_text('[]')
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_new_fork_partial_tail_fails_closed(self):
        with self.fork.open('a') as stream:
            stream.write('{"type":"event_msg","payload":{"type":"token_count"')
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_new_fork_retained_usage_without_matching_increment_fails_closed(self):
        partial = plus(OLD, REQUEST)
        partial['output_tokens'] += 28;partial['total_tokens'] += 28
        self.rows.append(usage(partial, when="2026-10-07T00:59:11Z"))
        self.write()
        with self.assertRaises(ValueError):
            self.run_audit()

    def test_exact_repeated_snapshot_keeps_cost_and_current_context_once(self):
        self.rows.append(usage(plus(OLD, REQUEST), when="2026-10-07T00:59:11Z"))
        self.write()
        row=self.run_audit()
        self.assertEqual(row['thread_usage'],REQUEST)
        self.assertEqual(row['exact_duplicate_snapshots'],1)
        self.assertAlmostEqual(row['context_ratio_pct'],20.0603,places=2)

    def test_repeated_total_with_different_last_usage_fails_closed(self):
        changed=dict(REQUEST);changed['output_tokens']+=1;changed['total_tokens']+=1
        self.rows.append(usage(plus(OLD,REQUEST),last=changed,when="2026-10-07T00:59:11Z"))
        self.write()
        with self.assertRaises(ValueError):self.run_audit()

    def test_repeated_snapshot_with_different_window_fails_closed(self):
        repeated=usage(plus(OLD,REQUEST),when="2026-10-07T00:59:11Z")
        repeated['payload']['info']['model_context_window']=2_000_000
        self.rows.append(repeated);self.write()
        with self.assertRaises(ValueError):self.run_audit()

    @staticmethod
    def classify(row):
        import argparse
        path = Path.home() / ".codex/skills/maintain-codex-workflow/scripts/context_gate.py"
        spec = importlib.util.spec_from_file_location("unchanged_gate", path)
        gate = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(gate)
        args = argparse.Namespace(handoff_turns=25, warn_turns=20, handoff_context=70,
            warn_context=60, handoff_effective=1_000_000, warn_effective=500_000)
        return gate.classify(row, args)

if __name__ == "__main__":
    unittest.main()
