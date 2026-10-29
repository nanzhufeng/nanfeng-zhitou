#!/usr/bin/env python3
"""Read-only Codex dispatch guard; never changes task settings or starts a turn."""

import argparse
import hashlib
import json
import sqlite3
import sys
from contextlib import closing
from pathlib import Path


class PolicyError(Exception):
    pass


def inspect(database, main_thread, task_thread=None, verify_permissions=False):
    uri = Path(database).resolve().as_uri() + "?mode=ro"
    with closing(sqlite3.connect(uri, uri=True)) as connection:
        connection.execute("PRAGMA query_only=ON")

        def settings(thread_id):
            row = connection.execute(
                "SELECT model, reasoning_effort FROM threads WHERE id = ?",
                (thread_id,),
            ).fetchone()
            if row is None:
                raise PolicyError("Task not found: " + thread_id)
            if any(not isinstance(value, str) or not value.strip() for value in row):
                raise PolicyError("Actual model/reasoning unavailable: " + thread_id)
            result = {"threadId": thread_id, "model": row[0], "thinking": row[1]}
            if verify_permissions:
                permissions = connection.execute(
                    "SELECT approval_mode, sandbox_policy FROM threads WHERE id = ?",
                    (thread_id,),
                ).fetchone()
                if not permissions or any(not isinstance(v, str) or not v.strip() for v in permissions):
                    raise PolicyError("Actual permissions unavailable: " + thread_id)
                try:
                    sandbox = json.loads(permissions[1])
                except (ValueError, TypeError) as error:
                    raise PolicyError("Invalid sandbox metadata: " + thread_id) from error
                if not isinstance(sandbox, dict) or not isinstance(sandbox.get("type"), str):
                    raise PolicyError("Sandbox type unavailable: " + thread_id)
                canonical = json.dumps(sandbox, sort_keys=True, separators=(",", ":"))
                result.update(approvalPolicy=permissions[0], sandboxType=sandbox["type"],
                              sandboxFingerprint=hashlib.sha256(canonical.encode()).hexdigest())
            return result

        main = settings(main_thread)
        task = settings(task_thread) if task_thread else None

    model_matched = task is None or all(main[key] == task[key] for key in ("model", "thinking"))
    permissions_matched = (None if not verify_permissions else
                           task is None or all(main[key] == task[key] for key in ("approvalPolicy", "sandboxFingerprint")))
    matched = model_matched and permissions_matched is not False
    return {
        "ok": matched,
        "phase": "verify-target" if task else "before-dispatch",
        "main": main,
        "task": task,
        "dispatchArguments": {key: main[key] for key in ("model", "thinking")},
        "targetVerified": task is not None and matched,
        "modelMatched": model_matched,
        "permissionsChecked": verify_permissions,
        "permissionsMatched": permissions_matched,
        "note": (
            "Permission mismatch: use the supported app permission control; this guard never changes security settings."
            if permissions_matched is False else
            "Both settings match; this does not prove an already-running turn switched."
            if task and matched else
            "Mismatch: repair through the supported task tool and verify again before new work."
            if task else
            "Pass both dispatchArguments explicitly; then verify the returned target ID."
        ),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, default=Path.home() / ".codex" / "state_5.sqlite")
    parser.add_argument("--main-thread", required=True, help="Original main thread, not its successor")
    parser.add_argument("--task-thread", help="Returned target ID; omit only before dispatch")
    parser.add_argument("--verify-permissions", action="store_true",
                        help="Also compare actual approval/sandbox metadata, read-only; does not grant access")
    args = parser.parse_args()
    try:
        result = inspect(args.database, args.main_thread, args.task_thread, args.verify_permissions)
    except (sqlite3.Error, OSError, PolicyError) as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=True))
        return 2
    print(json.dumps(result, ensure_ascii=True))
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
