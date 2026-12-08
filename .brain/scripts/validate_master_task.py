#!/usr/bin/env python3
"""CRAYON Master Task Plan validator (Python 3.12 stdlib only).

Implements:
- Strict JSON parsing (rejects comments, trailing commas, NaN, Infinity).
- JSON Schema Draft 2020-12 subset validator tailored to CRAYON_MASTER_TASK_SCHEMA_v1.json.
- Batch validation mode (`--batch <batch.json>`).
- Full BLUEPRINT.md Section 36 semantic validation mode (`<master_task.json>`).
- Optional `--write-validation` to update the `validation` object in-place.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import defaultdict, deque
from datetime import datetime
from pathlib import Path
from typing import Any


REPO_ROOT_DEFAULT = Path(__file__).resolve().parents[2]
SCHEMA_DEFAULT = REPO_ROOT_DEFAULT / ".brain" / "CRAYON_MASTER_TASK_SCHEMA_v1.json"

FORBIDDEN_FILLERS = (
    "bagus",
    "rapi",
    "optimal",
    "modern",
    "bersih",
    "elegan",
    "mulus",
    "user-friendly",
    "best practice",
    "state of the art",
    "proper",
    "better",
    "scalable",
    "efficient",
    "seamless",
    "nice",
    "improved",
    "robust",
)
FILLER_RE = re.compile(
    r"\b(?:" + "|".join(re.escape(w) for w in FORBIDDEN_FILLERS) + r")\b",
    re.IGNORECASE,
)

RFC3339_RE = re.compile(
    r"^\d{4}-\d{2}-\d{2}[Tt]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:[Zz]|[+-]\d{2}:\d{2})$"
)

MILESTONE_ID_RE = re.compile(r"^M[0-9]{2}$")
REQ_ID_RE = re.compile(r"^CRY-REQ-[A-Z0-9-]+-[0-9]{4}$")
EPIC_ID_RE = re.compile(r"^CRY-EPIC-[A-Z0-9-]+-[0-9]{4}$")
TASK_ID_RE = re.compile(r"^CRY-M[0-9]{2}-[A-Z0-9-]+-[0-9]{4}$")
ADR_ID_RE = re.compile(r"^ADR-[0-9]{3,}$")

EXPECTED_MILESTONES = [f"M{i:02d}" for i in range(22)]
EXPECTED_ADRS = [f"ADR-{i:03d}" for i in range(1, 36)]
PROHIBITED_TASK_TYPES = {"implementation", "migration"}
ALLOWED_ADR_STATUSES = {"proposed", "open"}

BATCH_ARRAY_TO_DEF = {
    "milestones": "milestone",
    "requirements": "requirement",
    "epics": "epic",
    "tasks": "task",
    "decisions_required": "decision",
    "deferred_items": "deferredItem",
    "assumptions": "assumption",
    "unresolved_questions": "question",
    "global_gates": "gate",
}


def _reject_constant(token: str) -> Any:
    raise ValueError(f"Non-standard JSON constant not allowed: {token}")


def load_strict_json(path: Path) -> Any:
    """Parse JSON strictly, rejecting comments, trailing commas, NaN, Infinity."""
    raw = path.read_text(encoding="utf-8")
    return json.loads(raw, parse_constant=_reject_constant)


def is_valid_rfc3339(value: Any) -> bool:
    """Check strict RFC-3339 date-time format."""
    if not isinstance(value, str):
        return False
    if not RFC3339_RE.match(value):
        return False
    try:
        dt = datetime.fromisoformat(value)
    except ValueError:
        return False
    return dt.tzinfo is not None


def _json_equal(a: Any, b: Any) -> bool:
    """JSON-aware structural equality (bool != int)."""
    if isinstance(a, bool) or isinstance(b, bool):
        return type(a) is type(b) and a == b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b
    if type(a) is not type(b):
        return False
    if isinstance(a, list):
        return len(a) == len(b) and all(_json_equal(x, y) for x, y in zip(a, b))
    if isinstance(a, dict):
        if a.keys() != b.keys():
            return False
        return all(_json_equal(a[k], b[k]) for k in a)
    return a == b


def _check_type(value: Any, expected: str) -> bool:
    if expected == "null":
        return value is None
    if expected == "boolean":
        return isinstance(value, bool)
    if expected == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if expected == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    if expected == "string":
        return isinstance(value, str)
    if expected == "array":
        return isinstance(value, list)
    if expected == "object":
        return isinstance(value, dict)
    return False


class Draft202012Validator:
    """Stdlib JSON Schema Draft 2020-12 validator for CRAYON master task schema."""

    def __init__(self, root_schema: dict[str, Any]) -> None:
        self.root_schema = root_schema

    def resolve_ref(self, ref: str) -> dict[str, Any]:
        if not ref.startswith("#/"):
            raise ValueError(f"Unsupported external $ref: {ref}")
        target: Any = self.root_schema
        for part in ref[2:].split("/"):
            part = part.replace("~1", "/").replace("~0", "~")
            if not isinstance(target, dict) or part not in target:
                raise ValueError(f"Unresolvable $ref: {ref}")
            target = target[part]
        if not isinstance(target, dict):
            raise ValueError(f"$ref target is not an object schema: {ref}")
        return target

    def validate(self, instance: Any, schema: dict[str, Any] | None = None, path: str = "$") -> list[str]:
        errors: list[str] = []
        self._validate(instance, schema if schema is not None else self.root_schema, path, errors)
        return errors

    def _validate(self, instance: Any, schema: dict[str, Any], path: str, errors: list[str]) -> None:
        if "$ref" in schema:
            resolved = self.resolve_ref(schema["$ref"])
            self._validate(instance, resolved, path, errors)
            # Draft 2020-12 allows sibling keywords alongside $ref
            if len(schema) == 1:
                return

        if "type" in schema:
            expected_types = schema["type"]
            if isinstance(expected_types, str):
                expected_types = [expected_types]
            if not any(_check_type(instance, t) for t in expected_types):
                errors.append(
                    f"Schema {path}: expected type {schema['type']}, got {type(instance).__name__}"
                )
                return

        if "const" in schema:
            if not _json_equal(instance, schema["const"]):
                errors.append(
                    f"Schema {path}: expected const {schema['const']!r}, got {instance!r}"
                )

        if "enum" in schema:
            if not any(_json_equal(instance, opt) for opt in schema["enum"]):
                errors.append(
                    f"Schema {path}: value {instance!r} not in enum {schema['enum']!r}"
                )

        if isinstance(instance, str):
            if "minLength" in schema and len(instance) < schema["minLength"]:
                errors.append(
                    f"Schema {path}: string length {len(instance)} < minLength {schema['minLength']}"
                )
            if "pattern" in schema and re.search(schema["pattern"], instance) is None:
                errors.append(
                    f"Schema {path}: string {instance!r} does not match pattern {schema['pattern']!r}"
                )
            if schema.get("format") == "date-time" and not is_valid_rfc3339(instance):
                errors.append(
                    f"Schema {path}: invalid RFC-3339 date-time {instance!r}"
                )

        if isinstance(instance, (int, float)) and not isinstance(instance, bool):
            if "minimum" in schema and instance < schema["minimum"]:
                errors.append(
                    f"Schema {path}: value {instance} < minimum {schema['minimum']}"
                )

        if isinstance(instance, list):
            if "minItems" in schema and len(instance) < schema["minItems"]:
                errors.append(
                    f"Schema {path}: array length {len(instance)} < minItems {schema['minItems']}"
                )
            if schema.get("uniqueItems"):
                for i in range(len(instance)):
                    for j in range(i + 1, len(instance)):
                        if _json_equal(instance[i], instance[j]):
                            errors.append(
                                f"Schema {path}: duplicate item {instance[i]!r} at indices {i} and {j} violates uniqueItems"
                            )
                            break
            if "items" in schema and isinstance(schema["items"], dict):
                item_schema = schema["items"]
                for idx, item in enumerate(instance):
                    self._validate(item, item_schema, f"{path}[{idx}]", errors)

        if isinstance(instance, dict):
            props = schema.get("properties", {})
            if "required" in schema:
                for req_key in schema["required"]:
                    if req_key not in instance:
                        errors.append(f"Schema {path}: missing required property {req_key!r}")

            addl = schema.get("additionalProperties", True)
            for key, val in instance.items():
                child_path = f"{path}.{key}"
                if key in props:
                    self._validate(val, props[key], child_path, errors)
                else:
                    if addl is False:
                        errors.append(f"Schema {path}: additional property {key!r} is not allowed")
                    elif isinstance(addl, dict):
                        self._validate(val, addl, child_path, errors)


def find_filler_words(text: str) -> list[str]:
    if not isinstance(text, str):
        return []
    return sorted({m.group(0).lower() for m in FILLER_RE.finditer(text)})


def _check_fillers_in_item(item: dict[str, Any], label: str, errors: list[str]) -> None:
    title = item.get("title")
    if isinstance(title, str):
        found = find_filler_words(title)
        if found:
            errors.append(f"Quality {label}.title: forbidden filler word(s) {found} in {title!r}")
    for field in ("acceptance_criteria", "exit_criteria"):
        criteria = item.get(field)
        if isinstance(criteria, list):
            for idx, crit in enumerate(criteria):
                if isinstance(crit, dict):
                    stmt = crit.get("statement", "")
                    found = find_filler_words(stmt)
                    if found:
                        errors.append(
                            f"Quality {label}.{field}[{idx}].statement: forbidden filler word(s) {found}"
                        )


def _kahn_cycle_nodes(nodes: list[str], deps: dict[str, list[str]]) -> list[str]:
    """Return nodes involved in or blocked by a cycle using Kahn's algorithm.

    Edge direction: dependency -> dependent (B -> A when A depends_on B).
    """
    node_set = set(nodes)
    in_degree: dict[str, int] = {n: 0 for n in node_set}
    adj: dict[str, list[str]] = defaultdict(list)

    for node in node_set:
        for dep in set(deps.get(node, [])):
            if dep in node_set and dep != node:
                adj[dep].append(node)
                in_degree[node] += 1

    queue = deque(sorted(n for n, deg in in_degree.items() if deg == 0))
    visited = 0
    while queue:
        cur = queue.popleft()
        visited += 1
        for nxt in adj[cur]:
            in_degree[nxt] -= 1
            if in_degree[nxt] == 0:
                queue.append(nxt)

    if visited == len(node_set):
        return []
    return sorted(n for n, deg in in_degree.items() if deg > 0)


def _compute_ancestors(nodes: list[str], deps: dict[str, list[str]]) -> dict[str, set[str]]:
    """Compute transitive dependency ancestors for each node."""
    node_set = set(nodes)
    ancestors: dict[str, set[str]] = {}
    for n in node_set:
        seen: set[str] = set()
        stack = [d for d in deps.get(n, []) if d in node_set]
        while stack:
            cur = stack.pop()
            if cur in seen:
                continue
            seen.add(cur)
            for nxt in deps.get(cur, []):
                if nxt in node_set and nxt not in seen:
                    stack.append(nxt)
        ancestors[n] = seen
    return ancestors


def _outcome_tokens(text: str) -> set[str]:
    return set(re.findall(r"[a-z0-9]+", text.lower()))


def _jaccard(a: set[str], b: set[str]) -> float:
    if not a or not b:
        return 0.0
    union = a | b
    return len(a & b) / len(union)


def _extract_task_prefix_and_seq(task_id: str) -> tuple[str, int] | None:
    if not TASK_ID_RE.match(task_id):
        return None
    prefix, seq_str = task_id.rsplit("-", 1)
    return prefix, int(seq_str)


def _is_git_repo(repo_root: Path) -> bool:
    return (repo_root / ".git").exists()


def validate_batch(
    batch_path: Path,
    schema_path: Path = SCHEMA_DEFAULT,
    repo_root: Path = REPO_ROOT_DEFAULT,
    allow_implementation: bool = False,
) -> tuple[bool, list[str]]:
    """Validate a partial batch JSON file before merging."""
    errors: list[str] = []
    try:
        schema = load_strict_json(schema_path)
    except Exception as exc:
        return False, [f"Failed to load schema {schema_path}: {exc}"]

    try:
        data = load_strict_json(batch_path)
    except Exception as exc:
        return False, [f"Strict JSON parse failed for {batch_path}: {exc}"]

    if not isinstance(data, dict):
        return False, [f"Batch root must be a JSON object, got {type(data).__name__}"]

    validator = Draft202012Validator(schema)
    seen_ids: dict[str, str] = {}

    for key, def_name in BATCH_ARRAY_TO_DEF.items():
        if key not in data:
            continue
        arr = data[key]
        if not isinstance(arr, list):
            errors.append(f"Batch $.{key}: expected array, got {type(arr).__name__}")
            continue
        item_schema = {"$ref": f"#/$defs/{def_name}"}
        for idx, item in enumerate(arr):
            item_path = f"$.{key}[{idx}]"
            errors.extend(validator.validate(item, item_schema, item_path))
            if not isinstance(item, dict):
                continue

            item_id = item.get("id")
            if isinstance(item_id, str):
                if item_id in seen_ids:
                    errors.append(
                        f"UniqueID {item_path}: duplicate ID {item_id!r} (already seen at {seen_ids[item_id]})"
                    )
                else:
                    seen_ids[item_id] = item_path

                # Explicit grammar checks
                if key == "milestones" and not MILESTONE_ID_RE.match(item_id):
                    errors.append(f"Grammar {item_path}: invalid milestone ID {item_id!r}")
                elif key == "requirements" and not REQ_ID_RE.match(item_id):
                    errors.append(f"Grammar {item_path}: invalid requirement ID {item_id!r}")
                elif key == "epics" and not EPIC_ID_RE.match(item_id):
                    errors.append(f"Grammar {item_path}: invalid epic ID {item_id!r}")
                elif key == "tasks" and not TASK_ID_RE.match(item_id):
                    errors.append(f"Grammar {item_path}: invalid task ID {item_id!r}")
                elif key == "decisions_required" and not ADR_ID_RE.match(item_id):
                    errors.append(f"Grammar {item_path}: invalid ADR ID {item_id!r}")

            _check_fillers_in_item(item, item_path, errors)

            if key == "tasks":
                t_type = item.get("type")
                if not allow_implementation and t_type in PROHIBITED_TASK_TYPES:
                    errors.append(
                        f"Policy {item_path} ({item_id}): task type {t_type!r} is prohibited until Section 38 & ADRs are approved"
                    )
                if item.get("risk") in ("high", "critical"):
                    sec = item.get("security_considerations") or []
                    rb = item.get("rollback_or_recovery") or ""
                    if not any(isinstance(s, str) and s.strip() for s in sec):
                        errors.append(
                            f"Quality {item_path} ({item_id}): {item.get('risk')} risk task must have non-empty security_considerations"
                        )
                    if not isinstance(rb, str) or not rb.strip():
                        errors.append(
                            f"Quality {item_path} ({item_id}): {item.get('risk')} risk task must have non-empty rollback_or_recovery"
                        )
                est_min = item.get("estimate_minutes_min")
                est_max = item.get("estimate_minutes_max")
                if (
                    isinstance(est_min, int)
                    and not isinstance(est_min, bool)
                    and isinstance(est_max, int)
                    and not isinstance(est_max, bool)
                    and est_min > est_max
                ):
                    errors.append(
                        f"Quality {item_path} ({item_id}): estimate_minutes_min ({est_min}) > estimate_minutes_max ({est_max})"
                    )
                for tp_idx, tp in enumerate(item.get("target_paths") or []):
                    if isinstance(tp, dict) and tp.get("evidence_status") == "verified_existing":
                        p = tp.get("path", "")
                        if not isinstance(p, str) or not (repo_root / p).exists():
                            errors.append(
                                f"Evidence {item_path}.target_paths[{tp_idx}]: verified_existing path {p!r} does not exist on disk"
                            )
                ver = item.get("verification")
                if isinstance(ver, dict):
                    for c_idx, cmd in enumerate(ver.get("commands") or []):
                        if isinstance(cmd, dict) and cmd.get("status") == "verified":
                            c_str = cmd.get("command")
                            if not isinstance(c_str, str) or not c_str.strip():
                                errors.append(
                                    f"Quality {item_path}.verification.commands[{c_idx}]: verified command must be non-empty"
                                )
            elif key == "decisions_required":
                status = item.get("status")
                if status not in ALLOWED_ADR_STATUSES:
                    errors.append(
                        f"Policy {item_path} ({item_id}): ADR status {status!r} not allowed (must be in {sorted(ALLOWED_ADR_STATUSES)})"
                    )

    return len(errors) == 0, errors


def validate_master_task(
    data: Any,
    schema: dict[str, Any],
    repo_root: Path = REPO_ROOT_DEFAULT,
    allow_implementation: bool = False,
) -> dict[str, Any]:
    """Run full Draft 2020-12 + BLUEPRINT Section 36 validation on parsed master_task data."""
    validator = Draft202012Validator(schema)
    schema_errors = validator.validate(data)
    schema_valid = len(schema_errors) == 0

    all_errors: list[str] = list(schema_errors)
    unique_id_errors: list[str] = []
    dag_errors: list[str] = []
    coverage_errors: list[str] = []
    duplicate_errors: list[str] = []
    unresolved_ref_errors: list[str] = []

    if not isinstance(data, dict):
        return {
            "schema_valid": False,
            "unique_ids": False,
            "dependency_dag_valid": False,
            "requirement_coverage_valid": False,
            "duplicate_check_passed": False,
            "task_count": 0,
            "requirement_count": 0,
            "unresolved_reference_count": 0,
            "duplicate_candidate_count": 0,
            "validation_errors": all_errors,
        }

    # 1. Project & Blueprint identity
    proj = data.get("project") if isinstance(data.get("project"), dict) else {}
    if proj.get("id") != "crayon":
        all_errors.append(f"Identity: project.id must be 'crayon', got {proj.get('id')!r}")
    if proj.get("name") != "CRAYON — COLORING UNIVERSE":
        all_errors.append(
            f"Identity: project.name must be 'CRAYON — COLORING UNIVERSE', got {proj.get('name')!r}"
        )

    bp = data.get("blueprint") if isinstance(data.get("blueprint"), dict) else {}
    if bp.get("document_id") != "CRY-BP-001":
        all_errors.append(f"Identity: blueprint.document_id must be 'CRY-BP-001', got {bp.get('document_id')!r}")
    if bp.get("version") not in ("2.0.0", "2.1.0"):
        all_errors.append(f"Identity: blueprint.version must be '2.0.0' or '2.1.0', got {bp.get('version')!r}")

    # 2. Generation metadata
    gen = data.get("generation") if isinstance(data.get("generation"), dict) else {}
    gen_at = gen.get("generated_at")
    if not is_valid_rfc3339(gen_at):
        all_errors.append(f"Generation: generation.generated_at must be non-null valid RFC-3339, got {gen_at!r}")

    if not _is_git_repo(repo_root):
        if gen.get("repository_commit") is not None:
            all_errors.append(
                f"Generation: non-git workspace requires repository_commit=null, got {gen.get('repository_commit')!r}"
            )
        if gen.get("branch") is not None:
            all_errors.append(
                f"Generation: non-git workspace requires branch=null, got {gen.get('branch')!r}"
            )

    # Extract normalized arrays safely
    milestones = [m for m in (data.get("milestones") or []) if isinstance(m, dict)]
    requirements = [r for r in (data.get("requirements") or []) if isinstance(r, dict)]
    epics = [e for e in (data.get("epics") or []) if isinstance(e, dict)]
    tasks = [t for t in (data.get("tasks") or []) if isinstance(t, dict)]
    global_gates = [g for g in (data.get("global_gates") or []) if isinstance(g, dict)]
    decisions = [d for d in (data.get("decisions_required") or []) if isinstance(d, dict)]
    deferred_items = [d for d in (data.get("deferred_items") or []) if isinstance(d, dict)]
    assumptions = [a for a in (gen.get("assumptions") or []) if isinstance(a, dict)]
    questions = [q for q in (gen.get("unresolved_questions") or []) if isinstance(q, dict)]

    # 3. Global ID uniqueness & grammar
    global_ids: dict[str, str] = {}
    collections: list[tuple[str, list[dict[str, Any]], re.Pattern[str] | None]] = [
        ("milestones", milestones, MILESTONE_ID_RE),
        ("requirements", requirements, REQ_ID_RE),
        ("epics", epics, EPIC_ID_RE),
        ("tasks", tasks, TASK_ID_RE),
        ("global_gates", global_gates, None),
        ("decisions_required", decisions, ADR_ID_RE),
        ("deferred_items", deferred_items, None),
        ("generation.assumptions", assumptions, None),
        ("generation.unresolved_questions", questions, None),
    ]

    for col_name, items, pattern in collections:
        for idx, item in enumerate(items):
            item_id = item.get("id")
            loc = f"{col_name}[{idx}]"
            if isinstance(item_id, str):
                if item_id in global_ids:
                    unique_id_errors.append(
                        f"UniqueID: duplicate global ID {item_id!r} in {loc} (first seen in {global_ids[item_id]})"
                    )
                else:
                    global_ids[item_id] = loc
                if pattern is not None and not pattern.match(item_id):
                    all_errors.append(f"Grammar {loc}: ID {item_id!r} fails pattern {pattern.pattern}")

    all_errors.extend(unique_id_errors)

    # Index maps
    milestone_map = {m["id"]: m for m in milestones if isinstance(m.get("id"), str)}
    req_map = {r["id"]: r for r in requirements if isinstance(r.get("id"), str)}
    epic_map = {e["id"]: e for e in epics if isinstance(e.get("id"), str)}
    task_map = {t["id"]: t for t in tasks if isinstance(t.get("id"), str)}
    adr_map = {d["id"]: d for d in decisions if isinstance(d.get("id"), str)}

    # 4. All 22 milestones M00..M21, exit_criteria >= 1, verification_gates >= 1, DAG acyclic
    missing_ms = [m_id for m_id in EXPECTED_MILESTONES if m_id not in milestone_map]
    if missing_ms:
        all_errors.append(f"Milestones: missing required milestones {missing_ms}")

    ms_deps: dict[str, list[str]] = {}
    for m_id, m in milestone_map.items():
        _check_fillers_in_item(m, f"milestone({m_id})", all_errors)
        if len(m.get("exit_criteria") or []) < 1:
            all_errors.append(f"Milestone {m_id}: must have >= 1 exit_criteria")
        if len(m.get("verification_gates") or []) < 1:
            all_errors.append(f"Milestone {m_id}: must have >= 1 verification_gates")
        deps = m.get("depends_on") or []
        ms_deps[m_id] = [d for d in deps if isinstance(d, str)]
        for dep in ms_deps[m_id]:
            if dep == m_id:
                dag_errors.append(f"MilestoneDAG {m_id}: self-dependency not allowed")
            elif dep not in milestone_map:
                unresolved_ref_errors.append(f"Ref milestone({m_id}).depends_on: unknown milestone {dep!r}")
        for r_id in m.get("requirement_ids") or []:
            if r_id not in req_map:
                unresolved_ref_errors.append(f"Ref milestone({m_id}).requirement_ids: unknown requirement {r_id!r}")
        for t_id in m.get("task_ids") or []:
            if t_id not in task_map:
                unresolved_ref_errors.append(f"Ref milestone({m_id}).task_ids: unknown task {t_id!r}")

    ms_cycle = _kahn_cycle_nodes(list(milestone_map.keys()), ms_deps)
    if ms_cycle:
        dag_errors.append(f"MilestoneDAG: cycle detected involving milestones {ms_cycle}")
    ms_ancestors = _compute_ancestors(list(milestone_map.keys()), ms_deps)

    # 5. All 35 ADRs (ADR-001..ADR-035), status in ["proposed", "open"], decision_record_path exists
    missing_adrs = [a_id for a_id in EXPECTED_ADRS if a_id not in adr_map]
    if missing_adrs:
        all_errors.append(f"ADRs: missing required ADRs {missing_adrs}")

    for a_id, adr in adr_map.items():
        _check_fillers_in_item(adr, f"decision({a_id})", all_errors)
        status = adr.get("status")
        if status not in ALLOWED_ADR_STATUSES:
            all_errors.append(
                f"ADR {a_id}: status {status!r} is not allowed (must be in {sorted(ALLOWED_ADR_STATUSES)})"
            )
        rec_path = adr.get("decision_record_path")
        if rec_path is None or not isinstance(rec_path, str) or not rec_path.strip():
            all_errors.append(f"ADR {a_id}: decision_record_path must be a non-empty path on disk")
        else:
            full_path = repo_root / rec_path
            if not full_path.exists():
                all_errors.append(f"ADR {a_id}: decision_record_path {rec_path!r} does not exist on disk")

        for r_id in adr.get("related_requirement_ids") or []:
            if r_id not in req_map:
                unresolved_ref_errors.append(f"Ref decision({a_id}).related_requirement_ids: unknown requirement {r_id!r}")
        for t_id in adr.get("related_task_ids") or []:
            if t_id not in task_map:
                unresolved_ref_errors.append(f"Ref decision({a_id}).related_task_ids: unknown task {t_id!r}")

    # 6. Requirements referential integrity & bidirectional consistency
    for r_id, req in req_map.items():
        _check_fillers_in_item(req, f"requirement({r_id})", all_errors)
        m_id = req.get("milestone_id")
        if m_id not in milestone_map:
            unresolved_ref_errors.append(f"Ref requirement({r_id}).milestone_id: unknown milestone {m_id!r}")
        else:
            if r_id not in (milestone_map[m_id].get("requirement_ids") or []):
                all_errors.append(
                    f"Bidirectional: requirement({r_id}).milestone_id={m_id} not mirrored in milestone({m_id}).requirement_ids"
                )
        for a_id in req.get("related_adr_ids") or []:
            if a_id not in adr_map:
                unresolved_ref_errors.append(f"Ref requirement({r_id}).related_adr_ids: unknown ADR {a_id!r}")
        for t_id in req.get("task_ids") or []:
            if t_id not in task_map:
                unresolved_ref_errors.append(f"Ref requirement({r_id}).task_ids: unknown task {t_id!r}")
            else:
                if r_id not in (task_map[t_id].get("requirement_ids") or []):
                    all_errors.append(
                        f"Bidirectional: requirement({r_id}).task_ids contains {t_id}, but task({t_id}).requirement_ids omits {r_id}"
                    )

    for m_id, m in milestone_map.items():
        for r_id in m.get("requirement_ids") or []:
            if r_id in req_map and req_map[r_id].get("milestone_id") != m_id:
                all_errors.append(
                    f"Bidirectional: milestone({m_id}).requirement_ids contains {r_id}, but requirement({r_id}).milestone_id={req_map[r_id].get('milestone_id')!r}"
                )

    # 7. Epics referential integrity & bidirectional consistency
    for e_id, epic in epic_map.items():
        _check_fillers_in_item(epic, f"epic({e_id})", all_errors)
        if epic.get("milestone_id") not in milestone_map:
            unresolved_ref_errors.append(f"Ref epic({e_id}).milestone_id: unknown milestone {epic.get('milestone_id')!r}")
        for r_id in epic.get("requirement_ids") or []:
            if r_id not in req_map:
                unresolved_ref_errors.append(f"Ref epic({e_id}).requirement_ids: unknown requirement {r_id!r}")
        for dep_e in epic.get("depends_on") or []:
            if dep_e == e_id:
                all_errors.append(f"Epic {e_id}: self-dependency not allowed")
            elif dep_e not in epic_map:
                unresolved_ref_errors.append(f"Ref epic({e_id}).depends_on: unknown epic {dep_e!r}")
        for t_id in epic.get("task_ids") or []:
            if t_id not in task_map:
                unresolved_ref_errors.append(f"Ref epic({e_id}).task_ids: unknown task {t_id!r}")
            else:
                if task_map[t_id].get("epic_id") != e_id:
                    all_errors.append(
                        f"Bidirectional: epic({e_id}).task_ids contains {t_id}, but task({t_id}).epic_id={task_map[t_id].get('epic_id')!r}"
                    )

    # 8. Tasks: referential integrity, bidirectional, DAG, milestone agreement, quality
    task_deps: dict[str, list[str]] = {}
    for t_id, task in task_map.items():
        _check_fillers_in_item(task, f"task({t_id})", all_errors)

        m_id = task.get("milestone_id")
        if m_id not in milestone_map:
            unresolved_ref_errors.append(f"Ref task({t_id}).milestone_id: unknown milestone {m_id!r}")
        else:
            if t_id not in (milestone_map[m_id].get("task_ids") or []):
                all_errors.append(
                    f"Bidirectional: task({t_id}).milestone_id={m_id} not mirrored in milestone({m_id}).task_ids"
                )
            # Check milestone prefix in task ID matches milestone_id
            if TASK_ID_RE.match(t_id):
                id_ms = t_id.split("-")[1]
                if id_ms != m_id:
                    all_errors.append(
                        f"Grammar task({t_id}): milestone segment {id_ms!r} does not match milestone_id {m_id!r}"
                    )

        e_id = task.get("epic_id")
        if e_id is not None:
            if e_id not in epic_map:
                unresolved_ref_errors.append(f"Ref task({t_id}).epic_id: unknown epic {e_id!r}")
            elif t_id not in (epic_map[e_id].get("task_ids") or []):
                all_errors.append(
                    f"Bidirectional: task({t_id}).epic_id={e_id} not mirrored in epic({e_id}).task_ids"
                )

        parent_id = task.get("parent_id")
        if parent_id is not None:
            if parent_id == t_id:
                all_errors.append(f"Ref task({t_id}).parent_id: cannot be self")
            elif parent_id not in task_map:
                unresolved_ref_errors.append(f"Ref task({t_id}).parent_id: unknown task {parent_id!r}")
            elif t_id not in (task_map[parent_id].get("child_ids") or []):
                all_errors.append(
                    f"Bidirectional: task({t_id}).parent_id={parent_id} not mirrored in task({parent_id}).child_ids"
                )

        for c_id in task.get("child_ids") or []:
            if c_id == t_id:
                all_errors.append(f"Ref task({t_id}).child_ids: cannot contain self")
            elif c_id not in task_map:
                unresolved_ref_errors.append(f"Ref task({t_id}).child_ids: unknown task {c_id!r}")
            elif task_map[c_id].get("parent_id") != t_id:
                all_errors.append(
                    f"Bidirectional: task({t_id}).child_ids contains {c_id}, but task({c_id}).parent_id={task_map[c_id].get('parent_id')!r}"
                )

        for r_id in task.get("requirement_ids") or []:
            if r_id not in req_map:
                unresolved_ref_errors.append(f"Ref task({t_id}).requirement_ids: unknown requirement {r_id!r}")
            elif t_id not in (req_map[r_id].get("task_ids") or []):
                all_errors.append(
                    f"Bidirectional: task({t_id}).requirement_ids contains {r_id}, but requirement({r_id}).task_ids omits {t_id}"
                )

        deps = [d for d in (task.get("depends_on") or []) if isinstance(d, str)]
        task_deps[t_id] = deps
        for dep_id in deps:
            if dep_id == t_id:
                dag_errors.append(f"TaskDAG task({t_id}): self-dependency not allowed")
            elif dep_id not in task_map:
                unresolved_ref_errors.append(f"Ref task({t_id}).depends_on: unknown task {dep_id!r}")
            else:
                if t_id not in (task_map[dep_id].get("blocks") or []):
                    all_errors.append(
                        f"Bidirectional: task({t_id}).depends_on contains {dep_id}, but task({dep_id}).blocks omits {t_id}"
                    )
                dep_ms = task_map[dep_id].get("milestone_id")
                if m_id in milestone_map and dep_ms in milestone_map and m_id != dep_ms:
                    if dep_ms not in ms_ancestors.get(m_id, set()):
                        dag_errors.append(
                            f"MilestoneInversion: task({t_id}) in {m_id} depends on task({dep_id}) in {dep_ms}, "
                            f"but {dep_ms} is not an ancestor of {m_id} in milestone DAG"
                        )

        for blk_id in task.get("blocks") or []:
            if blk_id == t_id:
                dag_errors.append(f"TaskDAG task({t_id}).blocks: self-reference not allowed")
            elif blk_id not in task_map:
                unresolved_ref_errors.append(f"Ref task({t_id}).blocks: unknown task {blk_id!r}")
            elif t_id not in (task_map[blk_id].get("depends_on") or []):
                all_errors.append(
                    f"Bidirectional: task({t_id}).blocks contains {blk_id}, but task({blk_id}).depends_on omits {t_id}"
                )

        # Quality checks on task
        t_type = task.get("type")
        if not allow_implementation and t_type in PROHIBITED_TASK_TYPES:
            all_errors.append(
                f"Policy task({t_id}): task type {t_type!r} is prohibited until Section 38 & ADRs are approved"
            )
        if len(task.get("acceptance_criteria") or []) < 1:
            all_errors.append(f"Quality task({t_id}): acceptance_criteria must be non-empty")

        if task.get("risk") in ("high", "critical"):
            sec = task.get("security_considerations") or []
            rb = task.get("rollback_or_recovery") or ""
            if not any(isinstance(s, str) and s.strip() for s in sec):
                all_errors.append(
                    f"Quality task({t_id}): {task.get('risk')} risk task requires non-empty security_considerations"
                )
            if not isinstance(rb, str) or not rb.strip():
                all_errors.append(
                    f"Quality task({t_id}): {task.get('risk')} risk task requires non-empty rollback_or_recovery"
                )

        est_min = task.get("estimate_minutes_min")
        est_max = task.get("estimate_minutes_max")
        if (
            isinstance(est_min, int)
            and not isinstance(est_min, bool)
            and isinstance(est_max, int)
            and not isinstance(est_max, bool)
            and est_min > est_max
        ):
            all_errors.append(
                f"Quality task({t_id}): estimate_minutes_min ({est_min}) > estimate_minutes_max ({est_max})"
            )

        for tp_idx, tp in enumerate(task.get("target_paths") or []):
            if isinstance(tp, dict) and tp.get("evidence_status") == "verified_existing":
                p = tp.get("path", "")
                if not isinstance(p, str) or not (repo_root / p).exists():
                    all_errors.append(
                        f"Evidence task({t_id}).target_paths[{tp_idx}]: verified_existing path {p!r} does not exist on disk"
                    )

        ver = task.get("verification")
        if isinstance(ver, dict):
            for c_idx, cmd in enumerate(ver.get("commands") or []):
                if isinstance(cmd, dict) and cmd.get("status") == "verified":
                    c_str = cmd.get("command")
                    if not isinstance(c_str, str) or not c_str.strip():
                        all_errors.append(
                            f"Quality task({t_id}).verification.commands[{c_idx}]: verified command must be non-empty"
                        )

    # Milestone -> task bidirectional check
    for m_id, m in milestone_map.items():
        for t_id in m.get("task_ids") or []:
            if t_id in task_map and task_map[t_id].get("milestone_id") != m_id:
                all_errors.append(
                    f"Bidirectional: milestone({m_id}).task_ids contains {t_id}, but task({t_id}).milestone_id={task_map[t_id].get('milestone_id')!r}"
                )

    # Deferred items, assumptions, questions, global_gates refs & fillers
    deferred_req_ids: set[str] = set()
    for d in deferred_items:
        d_id = d.get("id", "?")
        _check_fillers_in_item(d, f"deferred_item({d_id})", all_errors)
        for r_id in d.get("related_requirement_ids") or []:
            if r_id not in req_map:
                unresolved_ref_errors.append(f"Ref deferred_item({d_id}).related_requirement_ids: unknown requirement {r_id!r}")
            else:
                deferred_req_ids.add(r_id)

    for a in assumptions:
        a_id = a.get("id", "?")
        for r_id in a.get("related_requirement_ids") or []:
            if r_id not in req_map:
                unresolved_ref_errors.append(f"Ref assumption({a_id}).related_requirement_ids: unknown requirement {r_id!r}")

    for q in questions:
        q_id = q.get("id", "?")
        for rel_id in q.get("related_ids") or []:
            if rel_id not in global_ids:
                unresolved_ref_errors.append(f"Ref unresolved_question({q_id}).related_ids: unknown ID {rel_id!r}")

    for g in global_gates:
        _check_fillers_in_item(g, f"global_gate({g.get('id', '?')})", all_errors)

    # 9. Task DAG acyclicity (Kahn's algorithm)
    task_cycle = _kahn_cycle_nodes(list(task_map.keys()), task_deps)
    if task_cycle:
        dag_errors.append(f"TaskDAG: cycle detected involving tasks {task_cycle}")

    all_errors.extend(unresolved_ref_errors)
    all_errors.extend(dag_errors)

    # 10. Duplicate task outcome detection (Jaccard >= 0.80 within same domain + milestone)
    by_dom_ms: dict[tuple[str, str], list[dict[str, Any]]] = defaultdict(list)
    for t in tasks:
        by_dom_ms[(str(t.get("domain_id", "")), str(t.get("milestone_id", "")))].append(t)

    for (dom, ms), group in sorted(by_dom_ms.items()):
        tokenized = [
            (t.get("id", "?"), _outcome_tokens(str(t.get("desired_outcome", ""))))
            for t in group
        ]
        for i in range(len(tokenized)):
            id_a, tok_a = tokenized[i]
            for j in range(i + 1, len(tokenized)):
                id_b, tok_b = tokenized[j]
                sim = _jaccard(tok_a, tok_b)
                if sim >= 0.80:
                    duplicate_errors.append(
                        f"DuplicateOutcome ({dom}/{ms}): {id_a} and {id_b} desired_outcome Jaccard={sim:.2f} >= 0.80"
                    )

    all_errors.extend(duplicate_errors)

    # 11. Requirement coverage
    for r_id, req in req_map.items():
        has_tasks = len(req.get("task_ids") or []) >= 1
        is_verified = req.get("current_state") == "verified_done"
        is_deferred = r_id in deferred_req_ids
        is_na = (
            req.get("current_state") == "not_applicable"
            and isinstance(req.get("not_applicable_reason"), str)
            and bool(req["not_applicable_reason"].strip())
        )
        if not (has_tasks or is_verified or is_deferred or is_na):
            coverage_errors.append(
                f"Coverage: requirement {r_id} has no tasks, is not verified_done, not deferred, and not not_applicable with reason"
            )

    all_errors.extend(coverage_errors)

    # 12. id_registry consistency
    reg = data.get("id_registry") if isinstance(data.get("id_registry"), dict) else {}
    reg_prefixes = set(reg.get("task_id_prefixes") or [])
    reg_reserved = set(reg.get("reserved_ids") or [])
    reg_counters = reg.get("next_counters") if isinstance(reg.get("next_counters"), dict) else {}

    max_seq_by_prefix: dict[str, int] = {}
    for t_id in task_map:
        if t_id not in reg_reserved:
            all_errors.append(f"IDRegistry: task ID {t_id!r} missing from id_registry.reserved_ids")
        parsed = _extract_task_prefix_and_seq(t_id)
        if parsed is not None:
            prefix, seq = parsed
            if prefix not in reg_prefixes:
                all_errors.append(f"IDRegistry: task prefix {prefix!r} missing from id_registry.task_id_prefixes")
            if seq > max_seq_by_prefix.get(prefix, 0):
                max_seq_by_prefix[prefix] = seq

    for prefix, max_seq in sorted(max_seq_by_prefix.items()):
        nxt = reg_counters.get(prefix)
        if not isinstance(nxt, int) or isinstance(nxt, bool) or nxt <= max_seq:
            all_errors.append(
                f"IDRegistry: next_counters[{prefix!r}]={nxt!r} must be integer > max used sequence {max_seq}"
            )

    return {
        "schema_valid": schema_valid,
        "unique_ids": len(unique_id_errors) == 0,
        "dependency_dag_valid": len(dag_errors) == 0,
        "requirement_coverage_valid": len(coverage_errors) == 0,
        "duplicate_check_passed": len(duplicate_errors) == 0,
        "task_count": len(tasks),
        "requirement_count": len(requirements),
        "unresolved_reference_count": len(unresolved_ref_errors),
        "duplicate_candidate_count": len(duplicate_errors),
        "validation_errors": all_errors,
    }


def validate_file(
    master_path: Path,
    schema_path: Path = SCHEMA_DEFAULT,
    repo_root: Path = REPO_ROOT_DEFAULT,
    write_validation: bool = False,
    allow_implementation: bool = False,
) -> tuple[bool, dict[str, Any]]:
    """Load, validate, and optionally write validation results into master_task.json."""
    try:
        schema = load_strict_json(schema_path)
    except Exception as exc:
        return False, {
            "schema_valid": False,
            "unique_ids": False,
            "dependency_dag_valid": False,
            "requirement_coverage_valid": False,
            "duplicate_check_passed": False,
            "task_count": 0,
            "requirement_count": 0,
            "unresolved_reference_count": 0,
            "duplicate_candidate_count": 0,
            "validation_errors": [f"Failed to load schema {schema_path}: {exc}"],
        }

    try:
        data = load_strict_json(master_path)
    except Exception as exc:
        return False, {
            "schema_valid": False,
            "unique_ids": False,
            "dependency_dag_valid": False,
            "requirement_coverage_valid": False,
            "duplicate_check_passed": False,
            "task_count": 0,
            "requirement_count": 0,
            "unresolved_reference_count": 0,
            "duplicate_candidate_count": 0,
            "validation_errors": [f"Strict JSON parse failed for {master_path}: {exc}"],
        }

    result = validate_master_task(
        data,
        schema,
        repo_root=repo_root,
        allow_implementation=allow_implementation,
    )

    if write_validation and isinstance(data, dict):
        data["validation"] = result
        master_path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    ok = len(result["validation_errors"]) == 0
    return ok, result


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate CRAYON master_task.json or batch JSON.")
    parser.add_argument("target", nargs="?", help="Path to master_task.json (full validation mode)")
    parser.add_argument("--batch", type=Path, help="Path to a batch JSON file (batch validation mode)")
    parser.add_argument("--schema", type=Path, default=SCHEMA_DEFAULT, help="Path to JSON Schema file")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT_DEFAULT, help="Repository root for path checks")
    parser.add_argument(
        "--write-validation",
        action="store_true",
        help="Write computed validation object back to master_task.json",
    )
    parser.add_argument(
        "--allow-implementation",
        action="store_true",
        help="Allow implementation and migration task types (after Section 38 & ADR approval)",
    )
    args = parser.parse_args(argv)

    if args.batch:
        ok, errors = validate_batch(
            args.batch,
            schema_path=args.schema,
            repo_root=args.repo_root,
            allow_implementation=args.allow_implementation,
        )
        if ok:
            print(f"PASS: batch {args.batch} validated with 0 errors.")
            return 0
        print(f"FAIL: batch {args.batch} has {len(errors)} error(s):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    if not args.target:
        parser.error("Either <master_task.json> or --batch <batch.json> is required.")

    master_path = Path(args.target)
    ok, result = validate_file(
        master_path,
        schema_path=args.schema,
        repo_root=args.repo_root,
        write_validation=args.write_validation,
        allow_implementation=args.allow_implementation,
    )
    if ok:
        print(
            f"PASS: {master_path} valid "
            f"(tasks={result['task_count']}, requirements={result['requirement_count']}, errors=0)."
        )
        return 0

    print(
        f"FAIL: {master_path} failed validation with {len(result['validation_errors'])} error(s):",
        file=sys.stderr,
    )
    for err in result["validation_errors"]:
        print(f"  - {err}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
