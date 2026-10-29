"""Read-only project adapter; use context_gate.py --audit-script with this file.

Gate counters are per-thread deltas only after a verified fork. Raw cumulative
counters remain in raw_cumulative_usage. No thresholds or source logs are changed.
A terminal parent snapshot from codex.wait_threads, bound to its immutable session
hash, is required at .runtime/codex-fork-budget/<fork-id>-parent-terminal.json.
Archived/notLoaded completion also requires fresh read-only app archive metadata.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import uuid
from datetime import datetime, timezone
from pathlib import Path

COUNTERS = ("input_tokens", "cached_input_tokens", "output_tokens", "total_tokens")
TERMINAL = {"task_complete", "task_completed", "turn_aborted", "task_failed"}
PROOF_MAX_AGE_SECONDS = 600


def _original():
    path = Path.home() / ".codex/bin/codex_thread_token_audit.py"
    spec = importlib.util.spec_from_file_location("original_token_audit", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def iter_session_files(paths, latest=None):
    return _original().iter_session_files(paths, latest=latest)


def _time(value):
    try:
        result = datetime.fromisoformat(value.replace("Z", "+00:00"))
        if result.tzinfo is None:
            raise ValueError()
        return result.astimezone(timezone.utc)
    except (AttributeError, TypeError, ValueError) as error:
        raise ValueError("Invalid audit timestamp") from error


def _id(value):
    try:
        if str(uuid.UUID(value)) != value:
            raise ValueError()
        return value
    except (AttributeError, TypeError, ValueError) as error:
        raise ValueError("Invalid or ambiguous session identity") from error


def _usage(value):
    if not isinstance(value, dict) or any(type(value.get(k)) is not int for k in COUNTERS):
        raise ValueError("Missing or invalid token counter")
    result = {key: value[key] for key in COUNTERS}
    if (any(v < 0 for v in result.values()) or result["cached_input_tokens"] > result["input_tokens"]
            or result["total_tokens"] != result["input_tokens"] + result["output_tokens"]):
        raise ValueError("Inconsistent or negative token counters")
    return result


def _subtract(total, baseline):
    return _usage({key: total[key] - baseline[key] for key in COUNTERS})


def _effective(usage):
    return usage["input_tokens"] - usage["cached_input_tokens"] + usage["output_tokens"]


def _parent_inactive(proof, parent_id, observed):
    if proof.get('thread_status') == 'idle':
        return True
    if (proof.get('thread_status') != 'notLoaded'
            or proof.get('api_wake_reason') != 'inactiveStatus'
            or proof.get('latest_turn_status') != 'completed'):
        return False
    evidence = proof.get('archive_evidence')
    if not isinstance(evidence, dict):
        return False
    try:
        source = Path(proof.get('parent_session', '')).expanduser().resolve()
        archived_source = Path(evidence.get('rollout_path', '')).expanduser().resolve()
        return (evidence.get('source') == 'codex.sqlite.readonly'
            and evidence.get('id') == parent_id and evidence.get('archived') is True
            and source == archived_source and source.parent.name == 'archived_sessions'
            and _time(evidence.get('observed_at')) == observed)
    except (ValueError, TypeError, OSError):
        return False


def _scan(path):
    """Stream only metadata and numeric events; never retain chat/tool bodies."""
    result = {"metas": [], "tokens": [], "tasks": [], "contexts": [], "hash": None}
    digest = hashlib.sha256()
    try:
        with Path(path).open("rb") as stream:
            for line in stream:
                digest.update(line)
                if not any(tag in line for tag in (b'"session_meta"', b'"turn_context"', b'"token_count"',
                           b'"task_started"', b'"task_complete"', b'"task_completed"',
                           b'"turn_aborted"', b'"task_failed"')):
                    continue
                try:
                    row = json.loads(line)
                except (UnicodeDecodeError, json.JSONDecodeError) as error:
                    raise ValueError("Incomplete structured audit event") from error
                payload = row.get("payload") or {}
                if row.get("type") == "session_meta":
                    result["metas"].append({"id": payload.get("id"),
                        "parent": payload.get("forked_from_id"), "at": row.get("timestamp")})
                elif row.get("type") == "turn_context":
                    result["contexts"].append({"at": row.get("timestamp"),
                        "turn_id": payload.get("turn_id"), "model": payload.get("model"),
                        "effort": payload.get("effort")})
                elif row.get("type") == "event_msg":
                    kind = payload.get("type")
                    if kind == "token_count" and payload.get("info") is not None:
                        info = payload["info"]
                        result["tokens"].append({"at": row.get("timestamp"),
                            "total": info.get("total_token_usage"), "last": info.get("last_token_usage"),
                            "window": info.get("model_context_window")})
                    elif kind == "task_started" or kind in TERMINAL:
                        result["tasks"].append({"at": row.get("timestamp"), "kind": kind,
                            "turn_id": payload.get("turn_id")})
                if sum(len(result[k]) for k in ("metas", "tokens", "tasks", "contexts")) > 100_000:
                    raise ValueError("Audit metadata exceeds bounded scan limit")
    except OSError as error:
        raise ValueError("Required session source unavailable") from error
    result["hash"] = digest.hexdigest()
    return result


def audit_file(path, *, terminal_receipt=None, now=None, ordinary_module=None):
    path = Path(path).expanduser().resolve()
    # Ordinary sessions must retain the original auditor's partial-tail behavior.
    # Discover only session metadata before applying fork-specific strict checks.
    discovered = []
    with path.open("rb") as stream:
        for line in stream:
            if b'"session_meta"' not in line:
                continue
            row = json.loads(line)
            if row.get("type") == "session_meta":
                discovered.append(row.get("payload") or {})
    if not any(meta.get("forked_from_id") for meta in discovered):
        return (ordinary_module or _original()).audit_file(path)
    own = _scan(path)
    if len(own["metas"]) != 1:
        raise ValueError("Fork session identity is not unique")
    meta = own["metas"][0]
    fork_id, parent_id = _id(meta["id"]), _id(meta["parent"])
    if fork_id == parent_id:
        raise ValueError("Self-parent fork is invalid")
    fork_at = _time(meta["at"])
    receipt_path = (Path(terminal_receipt) if terminal_receipt is not None else
        Path(__file__).resolve().parent.parent / ".runtime/codex-fork-budget" / f"{fork_id}-parent-terminal.json")
    try:
        proof = json.loads(receipt_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError("Parent terminal proof unavailable") from error
    if not isinstance(proof, dict):
        raise ValueError("Parent terminal proof is not a structured object")
    now = now or datetime.now(timezone.utc)
    observed = _time(proof.get("observed_at"))
    age = (now - observed).total_seconds()
    if (proof.get("source") != "codex.wait_threads" or proof.get("fork_thread_id") != fork_id
            or proof.get("parent_thread_id") != parent_id or not _parent_inactive(proof, parent_id, observed)
            or proof.get("latest_turn_status") not in {"completed", "interrupted", "failed"}
            or age < 0 or age > PROOF_MAX_AGE_SECONDS or observed < fork_at):
        raise ValueError("Parent terminal proof is stale or inconsistent")
    parent_path = Path(proof.get("parent_session", "")).expanduser().resolve()
    if parent_path == path:
        raise ValueError("Parent source aliases the fork")
    parent = _scan(parent_path)
    if len(parent["metas"]) != 1 or parent["metas"][0]["id"] != parent_id:
        raise ValueError("Parent session identity is not unique or matched")
    if parent["hash"] != proof.get("parent_session_sha256"):
        raise ValueError("Parent session changed since its terminal snapshot")
    if not parent["tasks"] or not parent["tokens"]:
        raise ValueError("Parent lacks terminal or counter evidence")
    last_task = parent["tasks"][-1]
    starts = [t for t in parent["tasks"] if t["kind"] == "task_started"]
    if (not starts or last_task["kind"] not in TERMINAL
            or last_task["turn_id"] != starts[-1]["turn_id"]
            or last_task["turn_id"] != proof.get("latest_turn_id")
            or _time(last_task["at"]) > fork_at or _time(last_task["at"]) > observed):
        raise ValueError("Parent was not terminal before the fork")
    previous = None
    for record in parent["tokens"]:
        total = _usage(record["total"])
        # Historical last_token_usage may be a compaction context checkpoint,
        # not a billed request. Only the cumulative parent account is inherited.
        if _time(record["at"]) > fork_at:
            raise ValueError("Parent source counters postdate the fork")
        if previous is not None:
            _subtract(total, previous)
        previous = total
    parent_total = previous
    new_tokens = [t for t in own["tokens"] if _time(t["at"]) >= fork_at]
    if not new_tokens:
        raise ValueError("Fork lacks a new token event")
    first = new_tokens[0]
    new_starts = [t for t in own["tasks"] if t["kind"] == "task_started" and _time(t["at"]) >= fork_at]
    turn_ids = [_id(t["turn_id"]) for t in new_starts]
    if not turn_ids or len(turn_ids) != len(set(turn_ids)) or _time(new_starts[0]["at"]) > _time(first["at"]):
        raise ValueError("Fork new-turn evidence is missing or ambiguous")
    inherited_snapshots, counter_start_at = 0, fork_at
    if _usage(first['total']) == parent_total:
        # The app can emit an inherited checkpoint after starting a new turn.
        # Its cumulative account has not advanced; last is still the parent's
        # historical request, not a second billable child request.
        parent_last = _usage(parent['tokens'][-1]['last'])
        parent_contexts = [c for c in parent['contexts'] if c['turn_id'] == last_task['turn_id']
            and _time(starts[-1]['at']) <= _time(c['at']) <= _time(last_task['at'])]
        child_contexts = [c for c in own['contexts'] if c['turn_id'] == turn_ids[0]
            and _time(new_starts[0]['at']) <= _time(c['at']) <= _time(first['at'])]
        if not parent_contexts or not child_contexts:
            raise ValueError('Inherited snapshot lacks matching turn context')
        parent_context, child_context = parent_contexts[-1], child_contexts[-1]
        if any(not isinstance(parent_context[k], str) or not parent_context[k]
               or child_context[k] != parent_context[k] for k in ['model', 'effort']):
            raise ValueError('Inherited snapshot turn context is inconsistent')
        parent_window = parent['tokens'][-1]['window']
        if type(parent_window) not in (int, float) or not math.isfinite(parent_window) or parent_window <= 0:
            raise ValueError('Inherited snapshot model context window unavailable')
        for record in new_tokens:
            if _usage(record['total']) != parent_total:
                break
            at = _time(record['at'])
            if (at < counter_start_at or at > now or _usage(record['last']) != parent_last
                    or record['window'] != parent_window):
                raise ValueError('Inherited zero-delta snapshot is inconsistent')
            counter_start_at, inherited_snapshots = at, inherited_snapshots + 1
        new_tokens = new_tokens[inherited_snapshots:]
        if not new_tokens:
            raise ValueError('Fork lacks a new request counter')
    first = new_tokens[0]
    first_total, first_request = _usage(first["total"]), _usage(first["last"])
    baseline = _subtract(first_total, first_request)
    if baseline != parent_total or first_request['total_tokens'] <= 0:
        raise ValueError("Fork inherited counters do not exactly match parent source")
    for old in own["tokens"]:
        if _time(old["at"]) < fork_at:
            _subtract(parent_total, _usage(old["total"]))
    previous, last_at = baseline, counter_start_at
    previous_request, previous_window, duplicates = None, None, 0
    for record in new_tokens:
        total = _usage(record["total"])
        request = _usage(record["last"])
        at = _time(record["at"])
        if at < last_at or at > now:
            raise ValueError("Fork counter event order is inconsistent")
        step = _subtract(total, previous)
        if total == previous and previous_request is not None:
            if request != previous_request or record['window'] != previous_window:
                raise ValueError('Repeated counter snapshot changed usage or window')
            duplicates += 1
            last_at = at
            continue
        if any(step[k] < request[k] for k in COUNTERS):
            raise ValueError("Fork increment omits actual request usage")
        previous, last_at = total, at
        previous_request, previous_window = request, record['window']
    latest = new_tokens[-1]
    raw = _usage(latest["total"])
    thread = _subtract(raw, baseline)
    window = latest["window"]
    if type(window) not in (int, float) or not math.isfinite(window) or window <= 0:
        raise ValueError("Actual model context window unavailable")
    current = _usage(latest["last"])["total_tokens"]
    return {"path": str(path), "task_turns": len(new_starts), **thread,
        "context_ratio_pct": round(100 * current / window, 2),
        "cache_ratio_pct": round(100 * thread["cached_input_tokens"] / thread["input_tokens"], 2)
            if thread["input_tokens"] else 0.0,
        "last_seen": datetime.fromtimestamp(path.stat().st_mtime, tz=timezone.utc).isoformat(),
        "session_id": fork_id, "parent_thread_id": parent_id, "verified_fork_baseline": True,
        "raw_cumulative_usage": raw, "inherited_usage": baseline, "thread_usage": thread,
        "inherited_effective_tokens": _effective(baseline), "thread_effective_tokens": _effective(thread),
        "first_request_usage": first_request, "parent_terminal_turn_id": last_task["turn_id"],
        "exact_duplicate_snapshots": duplicates,
        "inherited_zero_delta_snapshots": inherited_snapshots,
        "current_context_includes_inherited_history": True}


def failure_report(error):
    message = str(error)
    refresh = message in {"Parent terminal proof unavailable", "Parent terminal proof is not a structured object", "Parent terminal proof is stale or inconsistent"}
    return {"ok": False, "failClosed": True, "error": message,
        "error_code": "PARENT_PROOF_REFRESH_REQUIRED" if refresh else "CONTEXT_AUDIT_FAILED",
        "requires_user_approval": False, "parent_proof_refresh_required": refresh,
        "error_domain": "local_context_evidence"}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("session", type=Path)
    parser.add_argument("--terminal-receipt", type=Path)
    parser.add_argument("--write-receipt", type=Path)
    args = parser.parse_args()
    try:
        result = audit_file(args.session, terminal_receipt=args.terminal_receipt)
        if args.write_receipt:
            with args.write_receipt.open("x", encoding="utf-8") as stream:
                json.dump(result, stream, indent=2)
        print(json.dumps(result, ensure_ascii=True))
        return 0
    except (ValueError, OSError) as error:
        print(json.dumps(failure_report(error)))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
