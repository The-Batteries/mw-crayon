#!/usr/bin/env python3
"""Unit test suite for validate_master_task.py, merge_batches.py, and export_reports.py."""

from __future__ import annotations

import copy
import csv
import json
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from export_reports import export_reports  # noqa: E402
from merge_batches import merge_batches  # noqa: E402
from validate_master_task import (  # noqa: E402
    SCHEMA_DEFAULT,
    load_strict_json,
    validate_batch,
    validate_file,
    validate_master_task,
)


def _make_criterion(cid: str, stmt: str, method: str = "inspection") -> dict[str, Any]:
    return {
        "id": cid,
        "statement": stmt,
        "verification_method": method,
        "test_refs": [],
    }


def _make_evidence_ref(eid: str, status: str = "verified_source") -> dict[str, Any]:
    return {
        "id": eid,
        "kind": "source_file",
        "label": "Blueprint contract",
        "uri": ".brain/BLUEPRINT.md",
        "commit": None,
        "line_or_location": "L1-L50",
        "evidence_status": status,
    }


def _make_task(
    task_id: str,
    milestone_id: str,
    req_ids: list[str],
    *,
    epic_id: str | None = None,
    domain_id: str = "CORE",
    capability_id: str = "AUDIT",
    task_type: str = "audit",
    depends_on: list[str] | None = None,
    blocks: list[str] | None = None,
    desired_outcome: str | None = None,
    target_paths: list[dict[str, Any]] | None = None,
    risk: str = "medium",
    title: str | None = None,
) -> dict[str, Any]:
    return {
        "id": task_id,
        "title": title or f"Audit baseline contract for {task_id}",
        "type": task_type,
        "status": "not_started",
        "priority": "P0",
        "risk": risk,
        "size": "S",
        "milestone_id": milestone_id,
        "universe_id": "CORE_UNIVERSE",
        "domain_id": domain_id,
        "capability_id": capability_id,
        "requirement_ids": list(req_ids),
        "epic_id": epic_id,
        "parent_id": None,
        "child_ids": [],
        "depends_on": list(depends_on or []),
        "blocks": list(blocks or []),
        "summary": f"Bounded verification summary for {task_id}",
        "problem_statement": f"Need verified baseline artifact for {task_id}",
        "desired_outcome": desired_outcome or f"Verified contract record published for {task_id}",
        "scope": {"in": [f"scope_in_{task_id}"], "out": [f"scope_out_{task_id}"]},
        "preconditions": ["Blueprint v2.0.0 present"],
        "implementation_notes": ["Audit only; no production code"],
        "constraints": ["Must not modify BLUEPRINT.md"],
        "acceptance_criteria": [
            _make_criterion(
                f"AC-{task_id}",
                f"Given workspace files, when {task_id} audit runs, then report JSON parses with zero errors.",
            )
        ],
        "checklist": ["Verify artifact exists"],
        "verification": {
            "commands": [
                {
                    "command": "python --version",
                    "status": "verified",
                    "purpose": "Confirm Python 3.12 runtime",
                    "expected_exit_code": 0,
                    "environment": "windows-powershell-5.1",
                }
            ],
            "tests": [
                {
                    "test_id": f"TST-{task_id}",
                    "kind": "contract",
                    "name": f"contract_check_{task_id}",
                    "status": "planned",
                    "expected_result": "Schema check exits 0",
                    "requirement_ids": list(req_ids),
                }
            ],
            "manual_checks": ["Inspect output artifact"],
        },
        "expected_artifacts": [f".brain/audit/{task_id}.json"],
        "target_paths": list(target_paths or []),
        "security_considerations": ["Read-only inspection; no secrets persisted"],
        "data_migration_impact": "None",
        "observability_requirements": ["Record deterministic validation output"],
        "rollback_or_recovery": "Delete generated audit JSON artifact",
        "context_refs": [_make_evidence_ref(f"CTX-{task_id}")],
        "evidence_refs": [_make_evidence_ref(f"EV-{task_id}")],
        "created_by_generation": "test-fixture-1.0.0",
        "updated_at": "2026-12-08T16:10:12Z",
        "estimate_minutes_min": 30,
        "estimate_minutes_max": 60,
        "assignee_role": "auditor",
        "agent_profile": "scout",
        "reviewer_role": "architect",
        "parallel_group": "pg-audit",
        "labels": ["audit", milestone_id.lower()],
        "notes": "",
        "supersedes": [],
        "deferred_reason": None,
    }


def _build_valid_fixture(repo_root: Path) -> dict[str, Any]:
    # Create an existing file on disk and 35 ADR files on disk
    existing_file = repo_root / "docs" / "existing_contract.md"
    existing_file.parent.mkdir(parents=True, exist_ok=True)
    existing_file.write_text("# Existing Contract\n", encoding="utf-8")

    adr_dir = repo_root / "docs" / "adr"
    adr_dir.mkdir(parents=True, exist_ok=True)
    decisions: list[dict[str, Any]] = []
    for i in range(1, 36):
        adr_id = f"ADR-{i:03d}"
        rel_path = f"docs/adr/{adr_id}.md"
        (repo_root / rel_path).write_text(f"# {adr_id}\n", encoding="utf-8")
        decisions.append(
            {
                "id": adr_id,
                "title": f"Architecture decision {adr_id} baseline",
                "question": f"Which option governs {adr_id}?",
                "status": "proposed" if i % 2 == 1 else "open",
                "alternatives": ["Option A", "Option B"],
                "impact": "high",
                "related_requirement_ids": ["CRY-REQ-CORE-AUDIT-0001"] if i == 1 else [],
                "related_task_ids": ["CRY-M00-CORE-AUDIT-0001"] if i == 1 else [],
                "decision_record_path": rel_path,
            }
        )

    milestones: list[dict[str, Any]] = []
    for i in range(22):
        m_id = f"M{i:02d}"
        deps = [f"M{i - 1:02d}"] if i > 0 else []
        milestones.append(
            {
                "id": m_id,
                "title": f"Milestone {m_id} foundation scope",
                "goal": f"Complete audited planning gates for {m_id}",
                "depends_on": deps,
                "status": "not_started",
                "priority": "P0" if i < 5 else "P1",
                "requirement_ids": [],
                "task_ids": [],
                "exit_criteria": [_make_criterion(f"EC-{m_id}-1", f"All {m_id} gates pass inspection.")],
                "verification_gates": [
                    {
                        "id": f"GATE-{m_id}-1",
                        "description": f"Verify {m_id} exit criteria",
                        "status": "not_started",
                    }
                ],
                "known_risks": [],
            }
        )

    req1 = {
        "id": "CRY-REQ-CORE-AUDIT-0001",
        "title": "Repository audit baseline",
        "universe_id": "CORE_UNIVERSE",
        "domain_id": "CORE",
        "capability_id": "AUDIT",
        "normative_level": "MUST",
        "lifecycle": "proposed",
        "current_state": "missing",
        "description": "Audit workspace structure and contracts.",
        "rationale": "Prevent assumptions before implementation.",
        "scope_in": ["workspace inventory"],
        "scope_out": ["code changes"],
        "acceptance_criteria": [_make_criterion("AC-REQ-1", "Workspace audit report lists all files.")],
        "evidence_refs": [_make_evidence_ref("EV-REQ-1")],
        "related_adr_ids": ["ADR-001"],
        "task_ids": ["CRY-M00-CORE-AUDIT-0001"],
        "milestone_id": "M00",
        "not_applicable_reason": None,
    }
    req2 = {
        "id": "CRY-REQ-CORE-ARCH-0002",
        "title": "Architecture contract baseline",
        "universe_id": "CORE_UNIVERSE",
        "domain_id": "CORE",
        "capability_id": "ARCH",
        "normative_level": "MUST",
        "lifecycle": "proposed",
        "current_state": "blocked_by_decision",
        "description": "Define crate boundary specification.",
        "rationale": "Establish module isolation boundaries.",
        "scope_in": ["crate boundary spec"],
        "scope_out": ["crate implementation"],
        "acceptance_criteria": [_make_criterion("AC-REQ-2", "Crate boundary spec passes schema check.")],
        "evidence_refs": [_make_evidence_ref("EV-REQ-2")],
        "related_adr_ids": ["ADR-005"],
        "task_ids": ["CRY-M01-CORE-ARCH-0001"],
        "milestone_id": "M01",
        "not_applicable_reason": None,
    }

    epic1 = {
        "id": "CRY-EPIC-CORE-0001",
        "milestone_id": "M00",
        "domain_id": "CORE",
        "title": "Core Audit Epic",
        "outcome": "Verified repository audit baseline",
        "requirement_ids": ["CRY-REQ-CORE-AUDIT-0001"],
        "task_ids": ["CRY-M00-CORE-AUDIT-0001"],
        "depends_on": [],
        "acceptance_criteria": [_make_criterion("AC-EPIC-1", "M00 audit tasks pass validation.")],
    }

    t1 = _make_task(
        "CRY-M00-CORE-AUDIT-0001",
        "M00",
        ["CRY-REQ-CORE-AUDIT-0001"],
        epic_id="CRY-EPIC-CORE-0001",
        domain_id="CORE",
        capability_id="AUDIT",
        task_type="audit",
        depends_on=[],
        blocks=["CRY-M01-CORE-ARCH-0001"],
        desired_outcome="Repository file inventory JSON verified against disk",
        target_paths=[
            {
                "path": "docs/existing_contract.md",
                "evidence_status": "verified_existing",
                "purpose": "Verify existing contract file",
            }
        ],
    )
    t2 = _make_task(
        "CRY-M01-CORE-ARCH-0001",
        "M01",
        ["CRY-REQ-CORE-ARCH-0002"],
        epic_id=None,
        domain_id="CORE",
        capability_id="ARCH",
        task_type="architecture",
        depends_on=["CRY-M00-CORE-AUDIT-0001"],
        blocks=[],
        desired_outcome="Crate boundary contract matrix documented with interface ownership",
    )

    milestones[0]["requirement_ids"] = ["CRY-REQ-CORE-AUDIT-0001"]
    milestones[0]["task_ids"] = ["CRY-M00-CORE-AUDIT-0001"]
    milestones[1]["requirement_ids"] = ["CRY-REQ-CORE-ARCH-0002"]
    milestones[1]["task_ids"] = ["CRY-M01-CORE-ARCH-0001"]

    return {
        "schema_version": "1.0.0",
        "project": {
            "id": "crayon",
            "name": "CRAYON — COLORING UNIVERSE",
            "repository": None,
            "primary_stack": ["Rust", "Loco.rs"],
        },
        "blueprint": {
            "document_id": "CRY-BP-001",
            "document": ".brain/BLUEPRINT.md",
            "version": "2.0.0",
            "status": "planning_baseline",
        },
        "generation": {
            "mode": "plan_only",
            "repository_commit": None,
            "branch": None,
            "generated_at": "2026-12-08T16:10:12Z",
            "planner_version": "test-1.0.0",
            "assumptions": [
                {
                    "id": "ASM-001",
                    "statement": "Workspace is not initialized as a git repository.",
                    "evidence_status": "inferred",
                    "impact": "low",
                    "owner": "coordinator",
                    "related_requirement_ids": ["CRY-REQ-CORE-AUDIT-0001"],
                }
            ],
            "unresolved_questions": [
                {
                    "id": "Q-001",
                    "question": "Which embedded database is selected for local mode?",
                    "why_blocking": "Blocks ADR-004 persistence choice.",
                    "blocking_scope": "global",
                    "suggested_owner": "architect",
                    "related_ids": ["ADR-004"],
                }
            ],
            "evidence_summary": {"verified_source": 6},
        },
        "milestones": milestones,
        "requirements": [req1, req2],
        "epics": [epic1],
        "tasks": [t1, t2],
        "global_gates": [
            {
                "id": "GG-001",
                "title": "Section 38 Blueprint Approval",
                "description": "Owner approves all Section 38 checklist items before implementation.",
                "scope": "global",
                "verification_method": "manual_check",
                "status": "not_started",
                "blocking": True,
                "evidence_refs": [_make_evidence_ref("EV-GG-1")],
            }
        ],
        "decisions_required": decisions,
        "deferred_items": [],
        "id_registry": {
            "task_id_prefixes": ["CRY-M00-CORE-AUDIT", "CRY-M01-CORE-ARCH"],
            "reserved_ids": ["CRY-M00-CORE-AUDIT-0001", "CRY-M01-CORE-ARCH-0001"],
            "next_counters": {
                "CRY-M00-CORE-AUDIT": 2,
                "CRY-M01-CORE-ARCH": 2,
            },
        },
        "validation": {
            "schema_valid": True,
            "unique_ids": True,
            "dependency_dag_valid": True,
            "requirement_coverage_valid": True,
            "duplicate_check_passed": True,
            "task_count": 2,
            "requirement_count": 2,
            "unresolved_reference_count": 0,
            "duplicate_candidate_count": 0,
            "validation_errors": [],
        },
    }


class TestMasterTaskValidator(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.schema = load_strict_json(SCHEMA_DEFAULT)

    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.repo_root = Path(self._tmp.name)
        self.valid = _build_valid_fixture(self.repo_root)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def test_positive_valid_fixture(self) -> None:
        res = validate_master_task(self.valid, self.schema, repo_root=self.repo_root)
        self.assertEqual(res["validation_errors"], [], f"Unexpected errors: {res['validation_errors']}")
        self.assertTrue(res["schema_valid"])
        self.assertTrue(res["unique_ids"])
        self.assertTrue(res["dependency_dag_valid"])
        self.assertTrue(res["requirement_coverage_valid"])
        self.assertTrue(res["duplicate_check_passed"])

    def test_negative_additional_properties(self) -> None:
        data = copy.deepcopy(self.valid)
        data["unexpected_root_field"] = 123
        data["tasks"][0]["bogus_key"] = "nope"
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["schema_valid"])
        joined = "\n".join(res["validation_errors"])
        self.assertIn("unexpected_root_field", joined)
        self.assertIn("bogus_key", joined)

    def test_negative_wrong_enum_verified_source_hyphen(self) -> None:
        data = copy.deepcopy(self.valid)
        data["tasks"][0]["evidence_refs"][0]["evidence_status"] = "verified-source"
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["schema_valid"])
        self.assertTrue(any("verified-source" in e for e in res["validation_errors"]))

    def test_negative_duplicate_id(self) -> None:
        data = copy.deepcopy(self.valid)
        dup_task = copy.deepcopy(data["tasks"][0])
        data["tasks"].append(dup_task)
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["unique_ids"])
        self.assertTrue(any("duplicate global ID" in e for e in res["validation_errors"]))

    def test_negative_dangling_depends_on(self) -> None:
        data = copy.deepcopy(self.valid)
        data["tasks"][1]["depends_on"].append("CRY-M00-CORE-GHOST-9999")
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertGreater(res["unresolved_reference_count"], 0)
        self.assertTrue(any("CRY-M00-CORE-GHOST-9999" in e for e in res["validation_errors"]))

    def test_negative_dependency_cycle(self) -> None:
        data = copy.deepcopy(self.valid)
        t3 = _make_task(
            "CRY-M00-CORE-AUDIT-0002",
            "M00",
            ["CRY-REQ-CORE-AUDIT-0001"],
            depends_on=["CRY-M00-CORE-AUDIT-0001"],
            blocks=["CRY-M00-CORE-AUDIT-0001"],
            desired_outcome="Second audit artifact verifying toolchain lockfiles",
        )
        data["tasks"][0]["depends_on"] = ["CRY-M00-CORE-AUDIT-0002"]
        data["tasks"][0]["blocks"].append("CRY-M00-CORE-AUDIT-0002")
        data["tasks"].append(t3)
        data["milestones"][0]["task_ids"].append(t3["id"])
        data["requirements"][0]["task_ids"].append(t3["id"])
        data["id_registry"]["reserved_ids"].append(t3["id"])
        data["id_registry"]["next_counters"]["CRY-M00-CORE-AUDIT"] = 3
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["dependency_dag_valid"])
        self.assertTrue(any("cycle detected" in e for e in res["validation_errors"]))

    def test_negative_self_dependency(self) -> None:
        data = copy.deepcopy(self.valid)
        data["tasks"][0]["depends_on"] = [data["tasks"][0]["id"]]
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["dependency_dag_valid"])
        self.assertTrue(any("self-dependency" in e for e in res["validation_errors"]))

    def test_negative_milestone_inversion(self) -> None:
        data = copy.deepcopy(self.valid)
        # Task in M00 depends on task in M01 (M01 is NOT an ancestor of M00)
        data["tasks"][0]["depends_on"] = ["CRY-M01-CORE-ARCH-0001"]
        data["tasks"][1]["blocks"] = ["CRY-M00-CORE-AUDIT-0001"]
        data["tasks"][1]["depends_on"] = []
        data["tasks"][0]["blocks"] = []
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["dependency_dag_valid"])
        self.assertTrue(any("MilestoneInversion" in e for e in res["validation_errors"]))

    def test_negative_duplicate_outcome(self) -> None:
        data = copy.deepcopy(self.valid)
        t_dup = _make_task(
            "CRY-M00-CORE-AUDIT-0002",
            "M00",
            ["CRY-REQ-CORE-AUDIT-0001"],
            desired_outcome="Repository file inventory JSON verified against disk",
        )
        data["tasks"].append(t_dup)
        data["milestones"][0]["task_ids"].append(t_dup["id"])
        data["requirements"][0]["task_ids"].append(t_dup["id"])
        data["id_registry"]["reserved_ids"].append(t_dup["id"])
        data["id_registry"]["next_counters"]["CRY-M00-CORE-AUDIT"] = 3
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["duplicate_check_passed"])
        self.assertGreaterEqual(res["duplicate_candidate_count"], 1)
        self.assertTrue(any("DuplicateOutcome" in e for e in res["validation_errors"]))

    def test_negative_premature_implementation_and_migration_task(self) -> None:
        for bad_type in ("implementation", "migration"):
            data = copy.deepcopy(self.valid)
            data["tasks"][0]["type"] = bad_type
            res = validate_master_task(data, self.schema, repo_root=self.repo_root)
            self.assertTrue(
                any(bad_type in e and "prohibited" in e for e in res["validation_errors"]),
                f"Expected prohibition error for {bad_type}",
            )
            res_allowed = validate_master_task(
                data, self.schema, repo_root=self.repo_root, allow_implementation=True
            )
            self.assertEqual(
                res_allowed["validation_errors"],
                [],
                f"Expected {bad_type} allowed with allow_implementation=True, got {res_allowed['validation_errors']}",
            )

    def test_negative_missing_verified_existing_path(self) -> None:
        data = copy.deepcopy(self.valid)
        data["tasks"][0]["target_paths"] = [
            {
                "path": "does/not/exist/file.rs",
                "evidence_status": "verified_existing",
                "purpose": "Nonexistent path",
            }
        ]
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertTrue(any("does/not/exist/file.rs" in e for e in res["validation_errors"]))

    def test_negative_accepted_adr(self) -> None:
        data = copy.deepcopy(self.valid)
        data["decisions_required"][0]["status"] = "accepted"
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertTrue(any("ADR-001" in e and "accepted" in e for e in res["validation_errors"]))

    def test_negative_non_unique_string_array(self) -> None:
        data = copy.deepcopy(self.valid)
        data["tasks"][0]["labels"] = ["audit", "audit"]
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertFalse(res["schema_valid"])
        self.assertTrue(any("uniqueItems" in e for e in res["validation_errors"]))

    def test_negative_forbidden_filler_words(self) -> None:
        data = copy.deepcopy(self.valid)
        data["tasks"][0]["title"] = "Build a robust and seamless audit"
        res = validate_master_task(data, self.schema, repo_root=self.repo_root)
        self.assertTrue(any("forbidden filler word" in e for e in res["validation_errors"]))

    def test_negative_strict_json_rejects_nan(self) -> None:
        bad_json = self.repo_root / "bad.json"
        bad_json.write_text('{"x": NaN}\n', encoding="utf-8")
        ok, res = validate_file(bad_json, schema_path=SCHEMA_DEFAULT, repo_root=self.repo_root)
        self.assertFalse(ok)
        self.assertTrue(any("NaN" in e for e in res["validation_errors"]))

    def test_batch_mode_valid_and_invalid(self) -> None:
        batch_ok = self.repo_root / "batch_ok.json"
        batch_ok.write_text(
            json.dumps({"tasks": [self.valid["tasks"][0]], "requirements": [self.valid["requirements"][0]]}),
            encoding="utf-8",
        )
        ok, errs = validate_batch(batch_ok, schema_path=SCHEMA_DEFAULT, repo_root=self.repo_root)
        self.assertTrue(ok, f"Unexpected batch errors: {errs}")

        bad_task = copy.deepcopy(self.valid["tasks"][0])
        bad_task["type"] = "implementation"
        bad_task["title"] = "Create modern elegant module"
        batch_bad = self.repo_root / "batch_bad.json"
        batch_bad.write_text(json.dumps({"tasks": [bad_task]}), encoding="utf-8")
        ok2, errs2 = validate_batch(batch_bad, schema_path=SCHEMA_DEFAULT, repo_root=self.repo_root)
        self.assertFalse(ok2)
        self.assertTrue(any("prohibited" in e for e in errs2))
        self.assertTrue(any("forbidden filler word" in e for e in errs2))

    def test_write_validation_flag(self) -> None:
        master_path = self.repo_root / "master_task.json"
        data = copy.deepcopy(self.valid)
        data["validation"]["schema_valid"] = False
        master_path.write_text(json.dumps(data), encoding="utf-8")
        ok, _ = validate_file(
            master_path, schema_path=SCHEMA_DEFAULT, repo_root=self.repo_root, write_validation=True
        )
        self.assertTrue(ok)
        reloaded = load_strict_json(master_path)
        self.assertTrue(reloaded["validation"]["schema_valid"])
        self.assertEqual(reloaded["validation"]["validation_errors"], [])

    def test_merge_batches_and_export_reports_end_to_end(self) -> None:
        batches_dir = self.repo_root / ".brain" / "batches"
        audit_dir = self.repo_root / ".brain" / "audit"
        batches_dir.mkdir(parents=True, exist_ok=True)
        audit_dir.mkdir(parents=True, exist_ok=True)

        # Contract holds project, blueprint, generation, milestones, global_gates, decisions_required
        ms_clean = copy.deepcopy(self.valid["milestones"])
        for m in ms_clean:
            m["task_ids"] = []
            m["requirement_ids"] = []

        contract = {
            "schema_version": self.valid["schema_version"],
            "project": self.valid["project"],
            "blueprint": self.valid["blueprint"],
            "generation": self.valid["generation"],
            "milestones": ms_clean,
            "global_gates": self.valid["global_gates"],
            "decisions_required": self.valid["decisions_required"],
            "deferred_items": [],
        }
        (batches_dir / "contract.json").write_text(json.dumps(contract, indent=2), encoding="utf-8")

        # Split tasks/reqs/epics across batch_a .. batch_f (stripping derived blocks & req.task_ids to prove merger computes them)
        t1 = copy.deepcopy(self.valid["tasks"][0])
        t1["blocks"] = []
        r1 = copy.deepcopy(self.valid["requirements"][0])
        r1["task_ids"] = []

        t2 = copy.deepcopy(self.valid["tasks"][1])
        r2 = copy.deepcopy(self.valid["requirements"][1])
        r2["task_ids"] = []

        (batches_dir / "batch_a.json").write_text(
            json.dumps({"requirements": [r1], "epics": self.valid["epics"], "tasks": [t1]}),
            encoding="utf-8",
        )
        (batches_dir / "batch_b.json").write_text(
            json.dumps({"requirements": [r2], "tasks": [t2]}),
            encoding="utf-8",
        )
        for c in ("c", "d", "e", "f"):
            (batches_dir / f"batch_{c}.json").write_text(json.dumps({}), encoding="utf-8")

        (audit_dir / "repository_audit.json").write_text(
            json.dumps({"repository_commit": None, "branch": None, "evidence_summary": {"files_scanned": 2}}),
            encoding="utf-8",
        )
        (audit_dir / "reference_ledger.json").write_text(
            json.dumps({"references": [{"id": "REF-01", "evidence_status": "verified_docs"}]}),
            encoding="utf-8",
        )

        out_master = self.repo_root / ".brain" / "master_task.json"
        ok, errs = merge_batches(
            repo_root=self.repo_root,
            batches_dir=batches_dir,
            audit_dir=audit_dir,
            output_path=out_master,
            schema_path=SCHEMA_DEFAULT,
        )
        self.assertTrue(ok, f"Merge failed with errors: {errs}")
        merged = load_strict_json(out_master)
        # Verify derived symmetric fields
        t1_merged = next(t for t in merged["tasks"] if t["id"] == "CRY-M00-CORE-AUDIT-0001")
        self.assertEqual(t1_merged["blocks"], ["CRY-M01-CORE-ARCH-0001"])
        self.assertEqual(merged["milestones"][0]["task_ids"], ["CRY-M00-CORE-AUDIT-0001"])
        r1_merged = next(r for r in merged["requirements"] if r["id"] == "CRY-REQ-CORE-AUDIT-0001")
        self.assertEqual(r1_merged["task_ids"], ["CRY-M00-CORE-AUDIT-0001"])
        self.assertEqual(merged["id_registry"]["next_counters"]["CRY-M00-CORE-AUDIT"], 2)

        # Export reports
        report_md = self.repo_root / ".brain" / "master_task_generation_report.md"
        cov_csv = self.repo_root / ".brain" / "requirement_coverage.csv"
        cap_md = self.repo_root / ".brain" / "audit" / "capability_tree.md"
        export_reports(
            master_path=out_master,
            report_path=report_md,
            csv_path=cov_csv,
            capability_tree_path=cap_md,
            blueprint_path=Path(__file__).resolve().parents[1] / "BLUEPRINT.md",
        )
        self.assertTrue(report_md.is_file())
        self.assertTrue(cov_csv.is_file())
        self.assertTrue(cap_md.is_file())

        report_text = report_md.read_text(encoding="utf-8")
        self.assertIn("Section 38 Blueprint Acceptance Checklist Status", report_text)
        self.assertIn("ADR-001", report_text)
        self.assertIn("P0 Blockers", report_text)

        with cov_csv.open("r", encoding="utf-8") as f:
            rows = list(csv.DictReader(f))
        self.assertEqual(len(rows), 2)
        self.assertEqual(rows[0]["coverage_status"], "covered_by_task")

        cap_text = cap_md.read_text(encoding="utf-8")
        self.assertIn("Universe: `CORE_UNIVERSE`", cap_text)
        self.assertIn("CRY-REQ-CORE-AUDIT-0001", cap_text)


if __name__ == "__main__":
    unittest.main(verbosity=2)
