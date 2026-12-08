#!/usr/bin/env python3
"""Deterministically merge CRAYON planning batches into .brain/master_task.json.

Merges:
- .brain/batches/contract.json
- .brain/batches/batch_a.json .. batch_f.json
- repository_audit.json (from .brain/audit/, .brain/, or .brain/batches/)
- reference_ledger.json (from .brain/audit/, .brain/, or .brain/batches/)

Computes derived/symmetric fields, stamps UTC generated_at, writes
.brain/master_task.json, and runs validate_master_task.py with --write-validation.
"""

from __future__ import annotations

import argparse
import copy
import json
import sys
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from validate_master_task import (  # noqa: E402
    REPO_ROOT_DEFAULT,
    SCHEMA_DEFAULT,
    _extract_task_prefix_and_seq,
    load_strict_json,
    validate_file,
)


DEFAULT_BATCH_NAMES = [f"batch_{c}.json" for c in ("a", "b", "c", "d", "e", "f")]


def _find_optional_file(filename: str, search_dirs: list[Path]) -> Path | None:
    for d in search_dirs:
        candidate = d / filename
        if candidate.is_file():
            return candidate
    return None


def _collect_unique(
    target: list[dict[str, Any]],
    incoming: list[dict[str, Any]],
    source_label: str,
    seen_ids: dict[str, str],
    errors: list[str],
) -> None:
    for item in incoming:
        if not isinstance(item, dict):
            errors.append(f"Merge {source_label}: expected object item, got {type(item).__name__}")
            continue
        item_id = item.get("id")
        if isinstance(item_id, str):
            if item_id in seen_ids:
                errors.append(
                    f"Merge duplicate ID {item_id!r} in {source_label} (already defined in {seen_ids[item_id]})"
                )
                continue
            seen_ids[item_id] = source_label
        target.append(copy.deepcopy(item))


def _sort_by_id(items: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return sorted(items, key=lambda x: str(x.get("id", "")))


def _compute_evidence_summary(
    requirements: list[dict[str, Any]],
    tasks: list[dict[str, Any]],
    global_gates: list[dict[str, Any]],
    ref_ledger: dict[str, Any] | None,
    repo_audit: dict[str, Any] | None,
) -> dict[str, int]:
    counts: Counter[str] = Counter()

    for req in requirements:
        for ref in req.get("evidence_refs") or []:
            if isinstance(ref, dict) and isinstance(ref.get("evidence_status"), str):
                counts[ref["evidence_status"]] += 1

    for task in tasks:
        for field in ("evidence_refs", "context_refs"):
            for ref in task.get(field) or []:
                if isinstance(ref, dict) and isinstance(ref.get("evidence_status"), str):
                    counts[ref["evidence_status"]] += 1

    for gate in global_gates:
        for ref in gate.get("evidence_refs") or []:
            if isinstance(ref, dict) and isinstance(ref.get("evidence_status"), str):
                counts[ref["evidence_status"]] += 1

    if isinstance(ref_ledger, dict):
        for ref in ref_ledger.get("references") or []:
            if isinstance(ref, dict) and isinstance(ref.get("evidence_status"), str):
                counts[f"ref_ledger_{ref['evidence_status']}"] += 1

    if isinstance(repo_audit, dict):
        if isinstance(repo_audit.get("evidence_summary"), dict):
            for k, v in repo_audit["evidence_summary"].items():
                if isinstance(v, int) and not isinstance(v, bool) and v >= 0:
                    counts[f"repo_audit_{k}"] += v

    return {k: int(counts[k]) for k in sorted(counts)}


def merge_batches(
    repo_root: Path = REPO_ROOT_DEFAULT,
    batches_dir: Path | None = None,
    audit_dir: Path | None = None,
    output_path: Path | None = None,
    schema_path: Path = SCHEMA_DEFAULT,
    batch_files: list[Path] | None = None,
    repo_audit_path: Path | None = None,
    ref_ledger_path: Path | None = None,
    run_validation: bool = True,
    allow_implementation: bool = False,
) -> tuple[bool, list[str]]:
    brain_dir = repo_root / ".brain"
    batches_dir = batches_dir or (brain_dir / "batches")
    audit_dir = audit_dir or (brain_dir / "audit")
    output_path = output_path or (brain_dir / "master_task.json")

    contract_path = batches_dir / "contract.json"
    if not contract_path.is_file():
        return False, [f"Missing required contract file: {contract_path}"]

    try:
        contract = load_strict_json(contract_path)
    except Exception as exc:
        return False, [f"Failed to parse {contract_path}: {exc}"]

    if not isinstance(contract, dict):
        return False, [f"contract.json root must be an object"]

    if batch_files is None:
        batch_files = [batches_dir / name for name in DEFAULT_BATCH_NAMES]

    missing_batches = [str(p) for p in batch_files if not p.is_file()]
    if missing_batches:
        return False, [f"Missing required batch file(s): {', '.join(missing_batches)}"]

    search_dirs = [audit_dir, brain_dir, batches_dir]
    if repo_audit_path is None:
        repo_audit_path = _find_optional_file("repository_audit.json", search_dirs)
    if ref_ledger_path is None:
        ref_ledger_path = _find_optional_file("reference_ledger.json", search_dirs)

    repo_audit: dict[str, Any] | None = None
    if repo_audit_path and repo_audit_path.is_file():
        try:
            parsed = load_strict_json(repo_audit_path)
            if isinstance(parsed, dict):
                repo_audit = parsed
        except Exception as exc:
            return False, [f"Failed to parse {repo_audit_path}: {exc}"]

    ref_ledger: dict[str, Any] | None = None
    if ref_ledger_path and ref_ledger_path.is_file():
        try:
            parsed = load_strict_json(ref_ledger_path)
            if isinstance(parsed, dict):
                ref_ledger = parsed
        except Exception as exc:
            return False, [f"Failed to parse {ref_ledger_path}: {exc}"]

    # Collect arrays deterministically
    milestones: list[dict[str, Any]] = []
    requirements: list[dict[str, Any]] = []
    epics: list[dict[str, Any]] = []
    tasks: list[dict[str, Any]] = []
    global_gates: list[dict[str, Any]] = []
    decisions_required: list[dict[str, Any]] = []
    deferred_items: list[dict[str, Any]] = []
    assumptions: list[dict[str, Any]] = []
    unresolved_questions: list[dict[str, Any]] = []

    seen_ids: dict[str, str] = {}
    merge_errors: list[str] = []

    contract_gen = contract.get("generation") if isinstance(contract.get("generation"), dict) else {}

    def ingest_source(src: dict[str, Any], label: str) -> None:
        _collect_unique(milestones, src.get("milestones") or [], f"{label}.milestones", seen_ids, merge_errors)
        _collect_unique(requirements, src.get("requirements") or [], f"{label}.requirements", seen_ids, merge_errors)
        _collect_unique(epics, src.get("epics") or [], f"{label}.epics", seen_ids, merge_errors)
        _collect_unique(tasks, src.get("tasks") or [], f"{label}.tasks", seen_ids, merge_errors)
        _collect_unique(global_gates, src.get("global_gates") or [], f"{label}.global_gates", seen_ids, merge_errors)
        _collect_unique(
            decisions_required,
            src.get("decisions_required") or [],
            f"{label}.decisions_required",
            seen_ids,
            merge_errors,
        )
        _collect_unique(
            deferred_items,
            src.get("deferred_items") or [],
            f"{label}.deferred_items",
            seen_ids,
            merge_errors,
        )
        _collect_unique(assumptions, src.get("assumptions") or [], f"{label}.assumptions", seen_ids, merge_errors)
        _collect_unique(
            unresolved_questions,
            src.get("unresolved_questions") or [],
            f"{label}.unresolved_questions",
            seen_ids,
            merge_errors,
        )

    ingest_source(contract, "contract.json")
    _collect_unique(
        assumptions,
        contract_gen.get("assumptions") or [],
        "contract.json.generation.assumptions",
        seen_ids,
        merge_errors,
    )
    _collect_unique(
        unresolved_questions,
        contract_gen.get("unresolved_questions") or [],
        "contract.json.generation.unresolved_questions",
        seen_ids,
        merge_errors,
    )

    for bf in batch_files:
        try:
            bdata = load_strict_json(bf)
        except Exception as exc:
            return False, [f"Failed to parse {bf}: {exc}"]
        if not isinstance(bdata, dict):
            return False, [f"Batch file {bf} root must be a JSON object"]
        ingest_source(bdata, bf.name)

    if repo_audit:
        _collect_unique(
            assumptions,
            repo_audit.get("assumptions") or [],
            "repository_audit.json.assumptions",
            seen_ids,
            merge_errors,
        )
        _collect_unique(
            unresolved_questions,
            repo_audit.get("unresolved_questions") or [],
            "repository_audit.json.unresolved_questions",
            seen_ids,
            merge_errors,
        )

    if merge_errors:
        return False, merge_errors

    # Sort deterministically
    milestones = _sort_by_id(milestones)
    requirements = _sort_by_id(requirements)
    epics = _sort_by_id(epics)
    tasks = _sort_by_id(tasks)
    global_gates = _sort_by_id(global_gates)
    decisions_required = _sort_by_id(decisions_required)
    deferred_items = _sort_by_id(deferred_items)
    assumptions = _sort_by_id(assumptions)
    unresolved_questions = _sort_by_id(unresolved_questions)

    # Index maps for symmetric / derived computations
    ms_map = {m["id"]: m for m in milestones if isinstance(m.get("id"), str)}
    req_map = {r["id"]: r for r in requirements if isinstance(r.get("id"), str)}
    epic_map = {e["id"]: e for e in epics if isinstance(e.get("id"), str)}
    task_map = {t["id"]: t for t in tasks if isinstance(t.get("id"), str)}

    # 1. Symmetric task.blocks and task.child_ids
    blocks_by_task: dict[str, set[str]] = {t_id: set() for t_id in task_map}
    children_by_task: dict[str, set[str]] = {t_id: set() for t_id in task_map}

    for t_id, task in task_map.items():
        for dep_id in task.get("depends_on") or []:
            if dep_id in blocks_by_task:
                blocks_by_task[dep_id].add(t_id)
        p_id = task.get("parent_id")
        if isinstance(p_id, str) and p_id in children_by_task:
            children_by_task[p_id].add(t_id)

    for t_id, task in task_map.items():
        task["blocks"] = sorted(blocks_by_task[t_id])
        if children_by_task[t_id] or "child_ids" in task:
            task["child_ids"] = sorted(children_by_task[t_id])

    # 2. Derived milestone.task_ids and milestone.requirement_ids
    ms_tasks: dict[str, set[str]] = {m_id: set() for m_id in ms_map}
    ms_reqs: dict[str, set[str]] = {m_id: set() for m_id in ms_map}

    for t_id, task in task_map.items():
        m_id = task.get("milestone_id")
        if m_id in ms_tasks:
            ms_tasks[m_id].add(t_id)

    for r_id, req in req_map.items():
        m_id = req.get("milestone_id")
        if m_id in ms_reqs:
            ms_reqs[m_id].add(r_id)

    for m_id, m in ms_map.items():
        m["task_ids"] = sorted(ms_tasks[m_id])
        m["requirement_ids"] = sorted(ms_reqs[m_id])

    # 3. Derived requirement.task_ids (bidirectional with task.requirement_ids)
    req_tasks: dict[str, set[str]] = {r_id: set() for r_id in req_map}
    for t_id, task in task_map.items():
        for r_id in task.get("requirement_ids") or []:
            if r_id in req_tasks:
                req_tasks[r_id].add(t_id)
    for r_id, req in req_map.items():
        for t_id in req.get("task_ids") or []:
            if t_id in task_map:
                req_tasks[r_id].add(t_id)
                if r_id not in (task_map[t_id].get("requirement_ids") or []):
                    task_map[t_id]["requirement_ids"] = sorted(
                        set(task_map[t_id].get("requirement_ids") or []) | {r_id}
                    )
        req["task_ids"] = sorted(req_tasks[r_id])

    # 4. Sync epic.task_ids with task.epic_id
    epic_tasks: dict[str, set[str]] = {e_id: set() for e_id in epic_map}
    for t_id, task in task_map.items():
        e_id = task.get("epic_id")
        if isinstance(e_id, str) and e_id in epic_tasks:
            epic_tasks[e_id].add(t_id)
    for e_id, epic in epic_map.items():
        for t_id in epic.get("task_ids") or []:
            if t_id in task_map:
                epic_tasks[e_id].add(t_id)
                if task_map[t_id].get("epic_id") is None:
                    task_map[t_id]["epic_id"] = e_id
        epic["task_ids"] = sorted(epic_tasks[e_id])

    # 5. Build id_registry
    contract_reg = contract.get("id_registry") if isinstance(contract.get("id_registry"), dict) else {}
    prefixes: set[str] = set(contract_reg.get("task_id_prefixes") or [])
    reserved_ids: set[str] = set(contract_reg.get("reserved_ids") or [])
    next_counters: dict[str, int] = {}
    for k, v in (contract_reg.get("next_counters") or {}).items():
        if isinstance(v, int) and not isinstance(v, bool) and v >= 1:
            next_counters[k] = v

    for t_id in task_map:
        reserved_ids.add(t_id)
        parsed = _extract_task_prefix_and_seq(t_id)
        if parsed is not None:
            prefix, seq = parsed
            prefixes.add(prefix)
            next_counters[prefix] = max(next_counters.get(prefix, 1), seq + 1)

    id_registry: dict[str, Any] = {
        "task_id_prefixes": sorted(prefixes),
        "reserved_ids": sorted(reserved_ids),
        "next_counters": {k: next_counters[k] for k in sorted(next_counters)},
    }
    if isinstance(contract_reg.get("deprecated_ids"), dict):
        id_registry["deprecated_ids"] = dict(sorted(contract_reg["deprecated_ids"].items()))

    # 6. Build generation metadata
    repo_commit = contract_gen.get("repository_commit")
    branch = contract_gen.get("branch")
    if repo_audit:
        if "repository_commit" in repo_audit:
            repo_commit = repo_audit["repository_commit"]
        if "branch" in repo_audit:
            branch = repo_audit["branch"]
    if not (repo_root / ".git").exists():
        repo_commit = None
        branch = None

    evidence_summary = _compute_evidence_summary(
        requirements=requirements,
        tasks=tasks,
        global_gates=global_gates,
        ref_ledger=ref_ledger,
        repo_audit=repo_audit,
    )

    generated_at = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    generation = {
        "mode": contract_gen.get("mode", "plan_only"),
        "repository_commit": repo_commit,
        "branch": branch,
        "generated_at": generated_at,
        "planner_version": contract_gen.get("planner_version", "crayon-merger-1.0.0"),
        "assumptions": assumptions,
        "unresolved_questions": unresolved_questions,
        "evidence_summary": evidence_summary,
    }

    master: dict[str, Any] = {
        "schema_version": contract.get("schema_version", "1.0.0"),
        "project": copy.deepcopy(
            contract.get(
                "project",
                {
                    "id": "crayon",
                    "name": "CRAYON — COLORING UNIVERSE",
                    "repository": None,
                    "primary_stack": ["Rust", "Loco.rs"],
                },
            )
        ),
        "blueprint": copy.deepcopy(
            contract.get(
                "blueprint",
                {
                    "document_id": "CRY-BP-001",
                    "document": ".brain/BLUEPRINT.md",
                    "version": "2.0.0",
                    "status": "planning_baseline",
                },
            )
        ),
        "generation": generation,
        "milestones": milestones,
        "requirements": requirements,
        "epics": epics,
        "tasks": tasks,
        "global_gates": global_gates,
        "decisions_required": decisions_required,
        "deferred_items": deferred_items,
        "id_registry": id_registry,
        "validation": {
            "schema_valid": False,
            "unique_ids": False,
            "dependency_dag_valid": False,
            "requirement_coverage_valid": False,
            "duplicate_check_passed": False,
            "task_count": len(tasks),
            "requirement_count": len(requirements),
            "unresolved_reference_count": 0,
            "duplicate_candidate_count": 0,
            "validation_errors": [],
        },
    }

    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(json.dumps(master, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    if not run_validation:
        return True, []

    ok, result = validate_file(
        output_path,
        schema_path=schema_path,
        repo_root=repo_root,
        write_validation=True,
        allow_implementation=allow_implementation,
    )
    return ok, result.get("validation_errors", [])


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Merge CRAYON planning batches into master_task.json.")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT_DEFAULT)
    parser.add_argument("--batches-dir", type=Path, default=None)
    parser.add_argument("--audit-dir", type=Path, default=None)
    parser.add_argument("--output", type=Path, default=None)
    parser.add_argument("--schema", type=Path, default=SCHEMA_DEFAULT)
    parser.add_argument("--repo-audit", type=Path, default=None)
    parser.add_argument("--ref-ledger", type=Path, default=None)
    parser.add_argument("--batches", type=Path, nargs="*", default=None, help="Explicit list of batch JSON files")
    parser.add_argument("--no-validate", action="store_true", help="Skip post-merge validation")
    parser.add_argument(
        "--allow-implementation",
        action="store_true",
        help="Pass --allow-implementation through to validate_master_task.py",
    )
    args = parser.parse_args(argv)

    ok, errors = merge_batches(
        repo_root=args.repo_root,
        batches_dir=args.batches_dir,
        audit_dir=args.audit_dir,
        output_path=args.output,
        schema_path=args.schema,
        batch_files=args.batches,
        repo_audit_path=args.repo_audit,
        ref_ledger_path=args.ref_ledger,
        run_validation=not args.no_validate,
        allow_implementation=args.allow_implementation,
    )
    out = args.output or (args.repo_root / ".brain" / "master_task.json")
    if ok:
        print(f"PASS: merged and validated {out}")
        return 0
    print(f"FAIL: merge/validation of {out} failed with {len(errors)} error(s):", file=sys.stderr)
    for err in errors:
        print(f"  - {err}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
