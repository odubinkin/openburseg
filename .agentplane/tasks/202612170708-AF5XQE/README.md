---
id: "202612170708-AF5XQE"
title: "Specify battlefield rendering parity and shared radar in Refactoring 04"
result_summary: "verified-202612170708-AF5XQE"
status: "DONE"
priority: "med"
owner: "DOCS"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify:
  - "ap doctor"
  - "git diff --cached --check -- docs/specs/refactoring-04.md"
  - "node .agentplane/policy/check-routing.mjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:08:47.090Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T07:13:35.541Z"
  updated_by: "CODER"
  note: "verified-202612170708-AF5XQE"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T07:13:20.513Z"
  updated_by: "EVALUATOR"
  note: "Refactoring 04 meets the documentation scope and distinguishes target behavior from observed coverage."
  evaluated_sha: "e4a75bade8efabcbda36b432f1e8ac572a3480ed"
  blueprint_digest: "9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae"
  evidence_refs:
    - ".agentplane/tasks/202612170708-AF5XQE/README.md"
    - ".agentplane/tasks/202612170708-AF5XQE/quality/20261217-071320513-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170708-AF5XQE/quality/20261217-071320513-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170708-AF5XQE/quality/20261217-071320513-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-04.md"
    - "git diff --check a09ba1a e4a75ba -- docs/specs/refactoring-04.md"
    - "node .agentplane/policy/check-routing.mjs"
    - "ap doctor"
    - "python3 -B tools/provenance.py public"
  findings:
    - "The three rendering paths share one viewport indicator and terrain policy. The migration preserves existing user packs, normal pointer behavior and animation timing. Acceptance checks distinguish backend, layout and simulation."
    - "The scoped commit contains only original English Markdown. All relative references resolve and the repository checks passed."
commit:
  hash: "e4a75bade8efabcbda36b432f1e8ac572a3480ed"
  message: "🧩 AF5XQE docs: specify shared radar and battlefield rendering parity"
comments:
  -
    author: "DOCS"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612170708-AF5XQE. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-17T07:08:55.257Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T07:12:57.019Z"
    author: "DOCS"
    state: "ok"
    note: "Verified the eight-block rendering specification, 35 links and source anchors, radar retirement, terrain rules, transition coverage, measurement gates and data boundary. Routing, doctor, public provenance and staged whitespace checks passed."
  -
    type: "verify"
    at: "2026-12-17T07:13:04.226Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170708-AF5XQE"
  -
    type: "verify"
    at: "2026-12-17T07:13:27.791Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170708-AF5XQE"
  -
    type: "verify"
    at: "2026-12-17T07:13:35.541Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170708-AF5XQE"
  -
    type: "status"
    at: "2026-12-17T07:13:35.630Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612170708-AF5XQE. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-17T07:13:35.630Z"
doc_updated_by: "CODER"
description: "Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only."
sections:
  Summary: |-
    Specify battlefield rendering parity and shared radar in Refactoring 04

    Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.
  Scope: |-
    - In scope: Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.
    - Out of scope: unrelated refactors not required for "Specify battlefield rendering parity and shared radar in Refactoring 04".
  Plan: |-
    1. Trace current draw paths and the separate radar pointer, terrain coverage and audit boundaries.
    2. Specify a common visual contract, migration sequence, conformance tests and measured optimizations in docs/specs/refactoring-04.md.
    3. Validate links, scope and repository checks. Record verification and commit the document with task metadata only.
  Verify Steps: |-
    1. Run node .agentplane/policy/check-routing.mjs and ap doctor. Both must succeed.
    2. Check the relative links and read docs/specs/refactoring-04.md against the three rendering paths. Verify the sole radar outline, cursor asset retirement, unified terrain, transition and performance acceptance criteria.
    3. Run git diff --cached --check -- docs/specs/refactoring-04.md and inspect the staged paths. Only the English specification and this task record may be committed. Exclude all game data and generated asset evidence.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T07:12:57.019Z — VERIFY — ok

    By: DOCS

    Note: Verified the eight-block rendering specification, 35 links and source anchors, radar retirement, terrain rules, transition coverage, measurement gates and data boundary. Routing, doctor, public provenance and staged whitespace checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:12:56.768Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
    - old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170708-AF5XQE
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T07:13:04.226Z — VERIFY — ok

    By: CODER

    Note: verified-202612170708-AF5XQE
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:12:57.068Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
    - old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170708-AF5XQE --result verified-202612170708-AF5XQE --commit e4a75bade8efabcbda36b432f1e8ac572a3480ed
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T07:13:27.791Z — VERIFY — ok

    By: CODER

    Note: verified-202612170708-AF5XQE
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:13:04.276Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
    - old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170708-AF5XQE --result verified-202612170708-AF5XQE --commit e4a75bade8efabcbda36b432f1e8ac572a3480ed
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T07:13:35.541Z — VERIFY — ok

    By: CODER

    Note: verified-202612170708-AF5XQE
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:13:27.841Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
    - old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170708-AF5XQE --result verified-202612170708-AF5XQE --commit 7721c42c03976f7140ead1f228817b90ee55a1f5
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Scope covers docs/specs/refactoring-04.md only. Links include docs/specs/refactoring-03.md, docs/render-audit.md and LEGAL.md.
    - Command `node .agentplane/policy/check-routing.mjs` — pass. Evidence: policy routing OK.
    - Command `ap doctor` — pass. Evidence: zero errors and zero warnings.
    - Command `git diff --cached --check -- docs/specs/refactoring-04.md` — pass. Evidence: no whitespace issues. The staged diff contained only this specification.
    - Command `python3 -B tools/provenance.py public` — pass. Evidence: 380 source paths checked. The document and task records contain original prose and links only.
    - Checked 35 relative links and source anchors, all eight delivery blocks and the separation of proposed behavior from current evidence. Runtime conformance and pack migration remain implementation work.
id_source: "generated"
---
## Summary

Specify battlefield rendering parity and shared radar in Refactoring 04

Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.

## Scope

- In scope: Document a single procedural radar outline, consistent modern terrain and animation semantics across both Classic renderers and Extended, with measurable parity and optimization gates. Documentation only.
- Out of scope: unrelated refactors not required for "Specify battlefield rendering parity and shared radar in Refactoring 04".

## Plan

1. Trace current draw paths and the separate radar pointer, terrain coverage and audit boundaries.
2. Specify a common visual contract, migration sequence, conformance tests and measured optimizations in docs/specs/refactoring-04.md.
3. Validate links, scope and repository checks. Record verification and commit the document with task metadata only.

## Verify Steps

1. Run node .agentplane/policy/check-routing.mjs and ap doctor. Both must succeed.
2. Check the relative links and read docs/specs/refactoring-04.md against the three rendering paths. Verify the sole radar outline, cursor asset retirement, unified terrain, transition and performance acceptance criteria.
3. Run git diff --cached --check -- docs/specs/refactoring-04.md and inspect the staged paths. Only the English specification and this task record may be committed. Exclude all game data and generated asset evidence.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T07:12:57.019Z — VERIFY — ok

By: DOCS

Note: Verified the eight-block rendering specification, 35 links and source anchors, radar retirement, terrain rules, transition coverage, measurement gates and data boundary. Routing, doctor, public provenance and staged whitespace checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:12:56.768Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
- old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170708-AF5XQE
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T07:13:04.226Z — VERIFY — ok

By: CODER

Note: verified-202612170708-AF5XQE
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:12:57.068Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
- old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170708-AF5XQE --result verified-202612170708-AF5XQE --commit e4a75bade8efabcbda36b432f1e8ac572a3480ed
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T07:13:27.791Z — VERIFY — ok

By: CODER

Note: verified-202612170708-AF5XQE
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:13:04.276Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
- old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170708-AF5XQE --result verified-202612170708-AF5XQE --commit e4a75bade8efabcbda36b432f1e8ac572a3480ed
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T07:13:35.541Z — VERIFY — ok

By: CODER

Note: verified-202612170708-AF5XQE
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:13:27.841Z, excerpt_hash=sha256:7eb32d87401ac7cf161909d83b35e7e95fc77d3e8f9f0eb151e2bda869392a70

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170708-AF5XQE/blueprint/resolved-snapshot.json
- old_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- current_digest: 9d1b2b266bce9ebac0018b06c4d176d8b2bf6fe27a6ae882af02ceb719aae5ae
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170708-AF5XQE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170708-AF5XQE --result verified-202612170708-AF5XQE --commit 7721c42c03976f7140ead1f228817b90ee55a1f5
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Scope covers docs/specs/refactoring-04.md only. Links include docs/specs/refactoring-03.md, docs/render-audit.md and LEGAL.md.
- Command `node .agentplane/policy/check-routing.mjs` — pass. Evidence: policy routing OK.
- Command `ap doctor` — pass. Evidence: zero errors and zero warnings.
- Command `git diff --cached --check -- docs/specs/refactoring-04.md` — pass. Evidence: no whitespace issues. The staged diff contained only this specification.
- Command `python3 -B tools/provenance.py public` — pass. Evidence: 380 source paths checked. The document and task records contain original prose and links only.
- Checked 35 relative links and source anchors, all eight delivery blocks and the separation of proposed behavior from current evidence. Runtime conformance and pack migration remain implementation work.
