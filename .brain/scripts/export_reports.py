#!/usr/bin/env python3
"""Export CRAYON planning reports from .brain/master_task.json (Python 3.12 stdlib).

Outputs:
1. .brain/master_task_generation_report.md (BLUEPRINT §31.4 metrics + §38 checklist + P0 blockers + ADR table + validation summary)
2. .brain/requirement_coverage.csv (requirement traceability matrix)
3. .brain/audit/capability_tree.md (BLUEPRINT §43 capability tree)
"""

from __future__ import annotations

import argparse
import csv
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from validate_master_task import REPO_ROOT_DEFAULT, load_strict_json  # noqa: E402


def _md_escape(text: Any) -> str:
    return str(text if text is not None else "").replace("|", "\\|").replace("\n", " ").strip()


def _parse_section_38_checklist(blueprint_path: Path) -> list[tuple[str, bool, str]]:
    """Parse Section 38 checklist items from BLUEPRINT.md -> [(section, checked, text), ...]."""
    if not blueprint_path.is_file():
        return []
    lines = blueprint_path.read_text(encoding="utf-8").splitlines()
    in_sec38 = False
    current_group = "General"
    items: list[tuple[str, bool, str]] = []
    for line in lines:
        if line.startswith("# 38."):
            in_sec38 = True
            continue
        if in_sec38 and line.startswith("# ") and not line.startswith("# 38."):
            break
        if not in_sec38:
            continue
        if line.startswith("## "):
            current_group = line[3:].strip()
            continue
        m = re.match(r"^\s*-\s+\[([ xX])\]\s+(.+)$", line)
        if m:
            items.append((current_group, m.group(1).lower() == "x", m.group(2).strip()))
    return items


def _build_generation_report(data: dict[str, Any], blueprint_path: Path) -> str:
    proj = data.get("project") or {}
    bp = data.get("blueprint") or {}
    gen = data.get("generation") or {}
    val = data.get("validation") or {}

    milestones = data.get("milestones") or []
    requirements = data.get("requirements") or []
    epics = data.get("epics") or []
    tasks = data.get("tasks") or []
    global_gates = data.get("global_gates") or []
    decisions = data.get("decisions_required") or []
    deferred_items = data.get("deferred_items") or []
    assumptions = gen.get("assumptions") or []
    questions = gen.get("unresolved_questions") or []
    evidence_summary = gen.get("evidence_summary") or {}

    lines: list[str] = []
    lines.append("# CRAYON Master Task Generation Report")
    lines.append("")
    lines.append("## 1. Snapshot Metadata")
    lines.append("")
    lines.append("| Field | Value |")
    lines.append("| --- | --- |")
    lines.append(f"| Project | `{_md_escape(proj.get('id'))}` — {_md_escape(proj.get('name'))} |")
    lines.append(f"| Blueprint | `{_md_escape(bp.get('document_id'))}` v`{_md_escape(bp.get('version'))}` (`{_md_escape(bp.get('status'))}`) |")
    lines.append(f"| Schema Version | `{_md_escape(data.get('schema_version'))}` |")
    lines.append(f"| Generation Mode | `{_md_escape(gen.get('mode'))}` |")
    lines.append(f"| Generated At (UTC) | `{_md_escape(gen.get('generated_at'))}` |")
    lines.append(f"| Repository Commit | `{_md_escape(gen.get('repository_commit'))}` |")
    lines.append(f"| Branch | `{_md_escape(gen.get('branch'))}` |")
    lines.append(f"| Counts | Milestones: {len(milestones)} · Epics: {len(epics)} · Requirements: {len(requirements)} · Tasks: {len(tasks)} · ADRs: {len(decisions)} · Global Gates: {len(global_gates)} |")
    lines.append("")

    # Validation Summary
    lines.append("## 2. Validation Summary (§31.4 & §36)")
    lines.append("")
    lines.append("| Check | Result |")
    lines.append("| --- | --- |")
    lines.append(f"| JSON Schema Valid | `{val.get('schema_valid')}` |")
    lines.append(f"| Global ID Uniqueness | `{val.get('unique_ids')}` |")
    lines.append(f"| Dependency DAG Valid | `{val.get('dependency_dag_valid')}` |")
    lines.append(f"| Requirement Coverage Valid | `{val.get('requirement_coverage_valid')}` |")
    lines.append(f"| Duplicate Outcome Check Passed | `{val.get('duplicate_check_passed')}` |")
    lines.append(f"| Task Count | `{val.get('task_count', len(tasks))}` |")
    lines.append(f"| Requirement Count | `{val.get('requirement_count', len(requirements))}` |")
    lines.append(f"| Unresolved Reference Count | `{val.get('unresolved_reference_count', 0)}` |")
    lines.append(f"| Duplicate Candidate Count | `{val.get('duplicate_candidate_count', 0)}` |")
    val_errors = val.get("validation_errors") or []
    lines.append(f"| Validation Errors | `{len(val_errors)}` |")
    lines.append("")
    if val_errors:
        lines.append("### Validation Errors")
        lines.append("")
        for err in val_errors:
            lines.append(f"- {_md_escape(err)}")
        lines.append("")

    # Tasks per Milestone
    lines.append("## 3. Tasks per Milestone")
    lines.append("")
    lines.append("| Milestone | Title | Priority | Status | Requirements | Tasks | Exit Criteria | Gates |")
    lines.append("| --- | --- | --- | --- | ---: | ---: | ---: | ---: |")
    for m in milestones:
        lines.append(
            f"| `{m.get('id')}` | {_md_escape(m.get('title'))} | `{m.get('priority')}` | `{m.get('status')}` | "
            f"{len(m.get('requirement_ids') or [])} | {len(m.get('task_ids') or [])} | "
            f"{len(m.get('exit_criteria') or [])} | {len(m.get('verification_gates') or [])} |"
        )
    lines.append("")

    # Tasks per Domain
    dom_counts = Counter(str(t.get("domain_id", "unknown")) for t in tasks)
    lines.append("## 4. Tasks per Domain")
    lines.append("")
    lines.append("| Domain | Tasks |")
    lines.append("| --- | ---: |")
    for dom, cnt in sorted(dom_counts.items()):
        lines.append(f"| `{_md_escape(dom)}` | {cnt} |")
    lines.append("")

    # Counts by Type / Priority / Risk / Size
    lines.append("## 5. Task Breakdown by Type, Priority, Risk, and Size")
    lines.append("")
    for label, field in (("Type", "type"), ("Priority", "priority"), ("Risk", "risk"), ("Size", "size")):
        counts = Counter(str(t.get(field, "unknown")) for t in tasks)
        lines.append(f"### By {label}")
        lines.append("")
        lines.append(f"| {label} | Count |")
        lines.append("| --- | ---: |")
        for k, cnt in sorted(counts.items()):
            lines.append(f"| `{_md_escape(k)}` | {cnt} |")
        lines.append("")

    # Requirement State Summary
    req_states = Counter(str(r.get("current_state", "unknown")) for r in requirements)
    lines.append("## 6. Requirement State Summary")
    lines.append("")
    lines.append("| Current State | Count |")
    lines.append("| --- | ---: |")
    for state in ("verified_done", "partial", "missing", "unknown", "blocked_by_decision", "not_applicable"):
        lines.append(f"| `{state}` | {req_states.get(state, 0)} |")
    lines.append("")

    # Evidence Summary
    lines.append("## 7. Evidence Summary")
    lines.append("")
    if evidence_summary:
        lines.append("| Evidence Category | Count |")
        lines.append("| --- | ---: |")
        for k, v in sorted(evidence_summary.items()):
            lines.append(f"| `{_md_escape(k)}` | {v} |")
    else:
        lines.append("_No evidence summary counters recorded._")
    lines.append("")

    # P0 Blockers
    p0_tasks = [t for t in tasks if t.get("priority") == "P0"]
    blocking_gates = [g for g in global_gates if g.get("blocking") and g.get("status") != "passed"]
    blocking_questions = [q for q in questions if q.get("blocking_scope") in ("global", "milestone")]

    lines.append("## 8. P0 Blockers")
    lines.append("")
    lines.append(f"- P0 tasks: **{len(p0_tasks)}**")
    lines.append(f"- Unpassed blocking global gates: **{len(blocking_gates)}**")
    lines.append(f"- Global/milestone blocking questions: **{len(blocking_questions)}**")
    lines.append("")
    if p0_tasks:
        lines.append("| Task ID | Milestone | Type | Status | Risk | Title |")
        lines.append("| --- | --- | --- | --- | --- | --- |")
        for t in p0_tasks:
            lines.append(
                f"| `{t.get('id')}` | `{t.get('milestone_id')}` | `{t.get('type')}` | "
                f"`{t.get('status')}` | `{t.get('risk')}` | {_md_escape(t.get('title'))} |"
            )
        lines.append("")
    if blocking_gates:
        lines.append("### Unpassed Blocking Global Gates")
        lines.append("")
        lines.append("| Gate ID | Scope | Status | Title |")
        lines.append("| --- | --- | --- | --- |")
        for g in blocking_gates:
            lines.append(
                f"| `{g.get('id')}` | `{g.get('scope')}` | `{g.get('status')}` | {_md_escape(g.get('title'))} |"
            )
        lines.append("")

    # Blocked Tasks & Reasons
    blocked_tasks = [t for t in tasks if t.get("status") == "blocked"]
    lines.append("## 9. Blocked Tasks and Reasons")
    lines.append("")
    if blocked_tasks:
        lines.append("| Task ID | Milestone | Priority | Dependencies / Reason |")
        lines.append("| --- | --- | --- | --- |")
        for t in blocked_tasks:
            reason_parts: list[str] = []
            if t.get("deferred_reason"):
                reason_parts.append(str(t["deferred_reason"]))
            if t.get("depends_on"):
                reason_parts.append("depends_on: " + ", ".join(t["depends_on"]))
            if t.get("notes"):
                reason_parts.append(str(t["notes"]))
            reason = "; ".join(reason_parts) or "blocked (no explicit reason recorded)"
            lines.append(
                f"| `{t.get('id')}` | `{t.get('milestone_id')}` | `{t.get('priority')}` | {_md_escape(reason)} |"
            )
    else:
        lines.append("_0 tasks currently in `blocked` status._")
    lines.append("")

    # Tasks with Unresolved Commands / Paths
    unresolved_cmd_tasks: list[tuple[str, int]] = []
    unresolved_path_tasks: list[tuple[str, int]] = []
    for t in tasks:
        t_id = str(t.get("id", ""))
        ver = t.get("verification") or {}
        u_cmds = sum(1 for c in (ver.get("commands") or []) if isinstance(c, dict) and c.get("status") == "unresolved")
        u_paths = sum(
            1
            for p in (t.get("target_paths") or [])
            if isinstance(p, dict) and p.get("evidence_status") in ("unknown", "candidate_target")
        )
        if u_cmds:
            unresolved_cmd_tasks.append((t_id, u_cmds))
        if u_paths:
            unresolved_path_tasks.append((t_id, u_paths))

    lines.append("## 10. Tasks with Unresolved Commands or Candidate/Unknown Target Paths")
    lines.append("")
    lines.append(f"- Tasks with `unresolved` verification commands: **{len(unresolved_cmd_tasks)}**")
    lines.append(f"- Tasks with `candidate_target`/`unknown` target paths: **{len(unresolved_path_tasks)}**")
    lines.append("")

    # ADR Table
    lines.append("## 11. Architecture Decisions Required (ADR Table)")
    lines.append("")
    lines.append("| ADR ID | Title | Status | Impact | Record Path | Linked Reqs | Linked Tasks |")
    lines.append("| --- | --- | --- | --- | --- | ---: | ---: |")
    for adr in decisions:
        lines.append(
            f"| `{adr.get('id')}` | {_md_escape(adr.get('title'))} | `{adr.get('status')}` | "
            f"`{adr.get('impact')}` | `{_md_escape(adr.get('decision_record_path'))}` | "
            f"{len(adr.get('related_requirement_ids') or [])} | {len(adr.get('related_task_ids') or [])} |"
        )
    lines.append("")

    # Assumptions & Unresolved Questions & Deferred Items
    lines.append("## 12. Assumptions, Unresolved Questions, and Deferred Items")
    lines.append("")
    lines.append(f"- Assumptions: **{len(assumptions)}**")
    lines.append(f"- Unresolved questions: **{len(questions)}**")
    lines.append(f"- Deferred items: **{len(deferred_items)}**")
    lines.append("")
    if questions:
        lines.append("### Unresolved Questions")
        lines.append("")
        lines.append("| ID | Scope | Question | Why Blocking | Owner |")
        lines.append("| --- | --- | --- | --- | --- |")
        for q in questions:
            lines.append(
                f"| `{q.get('id')}` | `{q.get('blocking_scope')}` | {_md_escape(q.get('question'))} | "
                f"{_md_escape(q.get('why_blocking'))} | {_md_escape(q.get('suggested_owner'))} |"
            )
        lines.append("")

    # Section 38 Blueprint Acceptance Checklist Status
    sec38 = _parse_section_38_checklist(blueprint_path)
    lines.append("## 13. Section 38 Blueprint Acceptance Checklist Status")
    lines.append("")
    checked_count = sum(1 for _, chk, _ in sec38 if chk)
    lines.append(
        f"Approved items: **{checked_count} / {len(sec38)}**. "
        "Implementation and migration tasks remain prohibited until Section 38 and ADRs are approved."
    )
    lines.append("")
    if sec38:
        current_grp = None
        for grp, chk, text in sec38:
            if grp != current_grp:
                current_grp = grp
                lines.append(f"### {grp}")
                lines.append("")
            mark = "x" if chk else " "
            lines.append(f"- [{mark}] {text}")
        lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def _write_requirement_coverage_csv(data: dict[str, Any], csv_path: Path) -> None:
    requirements = data.get("requirements") or []
    deferred_req_ids: set[str] = set()
    for d in data.get("deferred_items") or []:
        for r_id in d.get("related_requirement_ids") or []:
            deferred_req_ids.add(r_id)

    csv_path.parent.mkdir(parents=True, exist_ok=True)
    with csv_path.open("w", encoding="utf-8", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            [
                "requirement_id",
                "title",
                "universe_id",
                "domain_id",
                "capability_id",
                "milestone_id",
                "normative_level",
                "lifecycle",
                "current_state",
                "task_count",
                "task_ids",
                "related_adr_ids",
                "evidence_count",
                "deferred",
                "not_applicable_reason",
                "coverage_status",
            ]
        )
        for req in sorted(requirements, key=lambda r: str(r.get("id", ""))):
            r_id = str(req.get("id", ""))
            t_ids = req.get("task_ids") or []
            is_deferred = r_id in deferred_req_ids
            state = str(req.get("current_state", ""))
            na_reason = req.get("not_applicable_reason") or ""

            if len(t_ids) >= 1:
                cov = "covered_by_task"
            elif state == "verified_done":
                cov = "verified_done"
            elif is_deferred:
                cov = "deferred"
            elif state == "not_applicable" and str(na_reason).strip():
                cov = "not_applicable"
            else:
                cov = "UNCOVERED"

            writer.writerow(
                [
                    r_id,
                    req.get("title", ""),
                    req.get("universe_id", ""),
                    req.get("domain_id", ""),
                    req.get("capability_id", ""),
                    req.get("milestone_id", ""),
                    req.get("normative_level", ""),
                    req.get("lifecycle", ""),
                    state,
                    len(t_ids),
                    ";".join(t_ids),
                    ";".join(req.get("related_adr_ids") or []),
                    len(req.get("evidence_refs") or []),
                    "true" if is_deferred else "false",
                    na_reason,
                    cov,
                ]
            )


def _build_capability_tree(data: dict[str, Any]) -> str:
    """Build BLUEPRINT.md Section 43 capability tree markdown."""
    requirements = data.get("requirements") or []
    tasks = data.get("tasks") or []
    task_map = {t["id"]: t for t in tasks if isinstance(t, dict) and "id" in t}

    tree: dict[str, dict[str, dict[str, list[dict[str, Any]]]]] = defaultdict(
        lambda: defaultdict(lambda: defaultdict(list))
    )
    for req in requirements:
        u = str(req.get("universe_id", "unknown_universe"))
        d = str(req.get("domain_id", "unknown_domain"))
        c = str(req.get("capability_id", "unknown_capability"))
        tree[u][d][c].append(req)

    total_universes = len(tree)
    total_domains = sum(len(doms) for doms in tree.values())
    total_caps = sum(len(caps) for doms in tree.values() for caps in doms.values())

    lines: list[str] = []
    lines.append("# CRAYON Section 43 Capability Tree")
    lines.append("")
    lines.append(
        "Hierarchy: `Universe -> Domain -> Capability -> Requirement -> Acceptance scenario -> Test evidence -> Task(s)`"
    )
    lines.append("")
    lines.append(
        f"- Universes: **{total_universes}** · Domains: **{total_domains}** · "
        f"Capabilities: **{total_caps}** · Requirements: **{len(requirements)}** · Tasks: **{len(tasks)}**"
    )
    lines.append("")

    for u_id in sorted(tree):
        lines.append(f"## Universe: `{u_id}`")
        lines.append("")
        for d_id in sorted(tree[u_id]):
            lines.append(f"### Domain: `{d_id}`")
            lines.append("")
            for c_id in sorted(tree[u_id][d_id]):
                lines.append(f"#### Capability: `{c_id}`")
                lines.append("")
                for req in sorted(tree[u_id][d_id][c_id], key=lambda r: str(r.get("id", ""))):
                    r_id = req.get("id", "")
                    lines.append(
                        f"- **Requirement `{r_id}`** ({req.get('normative_level')}, "
                        f"state=`{req.get('current_state')}`, milestone=`{req.get('milestone_id')}`): "
                        f"{_md_escape(req.get('title'))}"
                    )
                    # Acceptance scenarios
                    acs = req.get("acceptance_criteria") or []
                    if acs:
                        lines.append("  - Acceptance scenarios:")
                        for ac in acs:
                            lines.append(
                                f"    - `{ac.get('id')}` [{ac.get('verification_method')}]: {_md_escape(ac.get('statement'))}"
                            )
                    else:
                        lines.append("  - Acceptance scenarios: _none recorded_")

                    # Test evidence (from requirement evidence_refs + linked tasks verification.tests)
                    ev_items: list[str] = []
                    for ev in req.get("evidence_refs") or []:
                        ev_items.append(
                            f"evidence `{ev.get('id')}` ({ev.get('kind')}, `{ev.get('evidence_status')}`): {_md_escape(ev.get('label'))}"
                        )
                    linked_tasks = [task_map[tid] for tid in (req.get("task_ids") or []) if tid in task_map]
                    for t in linked_tasks:
                        ver = t.get("verification") or {}
                        for tst in ver.get("tests") or []:
                            ev_items.append(
                                f"test `{tst.get('name')}` ({tst.get('kind')}, `{tst.get('status')}`) via `{t.get('id')}`"
                            )
                    if ev_items:
                        lines.append("  - Test / audit evidence:")
                        for item in ev_items:
                            lines.append(f"    - {item}")
                    else:
                        lines.append("  - Test / audit evidence: _none recorded_")

                    # Linked tasks
                    if linked_tasks:
                        lines.append("  - Linked tasks:")
                        for t in sorted(linked_tasks, key=lambda x: str(x.get("id", ""))):
                            lines.append(
                                f"    - `{t.get('id')}` (`{t.get('type')}`, `{t.get('priority')}`, "
                                f"`{t.get('milestone_id')}`, `{t.get('status')}`): {_md_escape(t.get('title'))}"
                            )
                    else:
                        lines.append("  - Linked tasks: _none_")
                lines.append("")

    return "\n".join(lines).rstrip() + "\n"


def export_reports(
    master_path: Path,
    report_path: Path,
    csv_path: Path,
    capability_tree_path: Path,
    blueprint_path: Path,
) -> None:
    data = load_strict_json(master_path)
    if not isinstance(data, dict):
        raise ValueError(f"Expected JSON object in {master_path}")

    report_md = _build_generation_report(data, blueprint_path=blueprint_path)
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(report_md, encoding="utf-8")

    _write_requirement_coverage_csv(data, csv_path)

    cap_md = _build_capability_tree(data)
    capability_tree_path.parent.mkdir(parents=True, exist_ok=True)
    capability_tree_path.write_text(cap_md, encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Export CRAYON planning reports from master_task.json.")
    parser.add_argument("--repo-root", type=Path, default=REPO_ROOT_DEFAULT)
    parser.add_argument("--master", type=Path, default=None)
    parser.add_argument("--report", type=Path, default=None)
    parser.add_argument("--csv", type=Path, default=None)
    parser.add_argument("--capability-tree", type=Path, default=None)
    parser.add_argument("--blueprint", type=Path, default=None)
    args = parser.parse_args(argv)

    brain = args.repo_root / ".brain"
    master_path = args.master or (brain / "master_task.json")
    report_path = args.report or (brain / "master_task_generation_report.md")
    csv_path = args.csv or (brain / "requirement_coverage.csv")
    cap_path = args.capability_tree or (brain / "audit" / "capability_tree.md")
    blueprint_path = args.blueprint or (brain / "BLUEPRINT.md")

    export_reports(
        master_path=master_path,
        report_path=report_path,
        csv_path=csv_path,
        capability_tree_path=cap_path,
        blueprint_path=blueprint_path,
    )
    print(f"EXPORTED: {report_path}, {csv_path}, {cap_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
