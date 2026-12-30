---
id: "202612290852-EK7NR4"
title: "Specify the next four battlefield refactoring tracks"
result_summary: "Specified four battlefield refactoring tracks with per-stage main comparisons"
status: "DONE"
priority: "med"
owner: "DOCS"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
task_kind: "docs"
mutation_scope: "docs"
verify:
  - "ap doctor"
  - "node .agentplane/policy/check-routing.mjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T08:52:16.446Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T08:55:36.587Z"
  updated_by: "CODER"
  note: "Specified four battlefield refactoring tracks with per-stage main comparisons"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T08:55:28.192Z"
  updated_by: "EVALUATOR"
  note: "The specification covers the requested four tracks with a single mandatory pinned campaign gate across the delivery sequence. Recommend closure."
  evaluated_sha: "08aa8a2173872be1edb96191817d14d33468050f"
  blueprint_digest: "6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b"
  evidence_refs:
    - ".agentplane/tasks/202612290852-EK7NR4/README.md"
    - ".agentplane/tasks/202612290852-EK7NR4/quality/20261229-085528192-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290852-EK7NR4/quality/20261229-085528192-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290852-EK7NR4/quality/20261229-085528192-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290852-EK7NR4/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-07.md"
    - "git diff --check 39a241f 08aa8a2"
  findings:
    - "The document separates campaign equivalence from network disclosure and performance. It identifies the historical network reference in the existing harness and requires an explicit replacement for this comparison before production work."
commit:
  hash: "af97a44fc0ca08c820555622282ba4117271cb93"
  message: "📝 EK7NR4 task: record battlefield specification review and link checks"
comments:
  -
    author: "DOCS"
    body: "Start: Specify command, market, session and presentation boundaries with pinned main comparisons for each implementation stage."
  -
    author: "CODER"
    body: "Verified: Specified four battlefield refactoring tracks with per-stage main comparisons. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-29T08:52:16.820Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Specify command, market, session and presentation boundaries with pinned main comparisons for each implementation stage."
  -
    type: "verify"
    at: "2026-12-29T08:55:20.967Z"
    author: "DOCS"
    state: "ok"
    note: "Confirmed four requested tracks, ordered stages 00 through 08, focused outcomes, common pinned main comparison, network baseline, failure handling and evidence requirements. Routing, doctor, links and patch checks passed."
  -
    type: "verify"
    at: "2026-12-29T08:55:36.587Z"
    author: "CODER"
    state: "ok"
    note: "Specified four battlefield refactoring tracks with per-stage main comparisons"
  -
    type: "status"
    at: "2026-12-29T08:55:36.722Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Specified four battlefield refactoring tracks with per-stage main comparisons. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-29T08:55:36.722Z"
doc_updated_by: "CODER"
description: "Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only."
sections:
  Summary: |-
    Specify the next four battlefield refactoring tracks

    Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.
  Scope: |-
    - In scope: Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.
    - Out of scope: unrelated refactors not required for "Specify the next four battlefield refactoring tracks".
  Plan: "Map the four requested follow-up areas to current callers and pinned references. Write an English specification with ordered delivery, per-stage campaign comparisons and seat checks. Validate links, command references, routing and repository health. No gameplay changes."
  Verify Steps: "Run node .agentplane/policy/check-routing.mjs and ap doctor. Validate relative file links, pinned revisions, runner options and the per-stage gate for all four tracks. Run git diff --cached --check before committing."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T08:55:20.967Z — VERIFY — ok

    By: DOCS

    Note: Confirmed four requested tracks, ordered stages 00 through 08, focused outcomes, common pinned main comparison, network baseline, failure handling and evidence requirements. Routing, doctor, links and patch checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:55:20.689Z, excerpt_hash=sha256:527c8d3f4a811ab52f4ea7cdab359702dcfdb63f686aed2a4a194f484cbac4b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290852-EK7NR4/blueprint/resolved-snapshot.json
    - old_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
    - current_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290852-EK7NR4

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290852-EK7NR4
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T08:55:36.587Z — VERIFY — ok

    By: CODER

    Note: Specified four battlefield refactoring tracks with per-stage main comparisons
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:55:21.018Z, excerpt_hash=sha256:527c8d3f4a811ab52f4ea7cdab359702dcfdb63f686aed2a4a194f484cbac4b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290852-EK7NR4/blueprint/resolved-snapshot.json
    - old_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
    - current_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290852-EK7NR4

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612290852-EK7NR4 --result verified-202612290852-EK7NR4 --commit af97a44fc0ca08c820555622282ba4117271cb93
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
    Command: node .agentplane/policy/check-routing.mjs. Result: pass. Evidence: policy routing OK. Scope: documentation route.
    Command: ap doctor. Result: pass. Evidence: zero errors and warnings, one informational compatibility note. Scope: workspace health.
    Command: git diff --cached --check. Result: pass. Evidence: clean patch. Scope: docs/specs/refactoring-07.md.
    Command: python3 -B tools/campaign_parity/run.py --help. Result: pass. Evidence: stock, host, browser and wire flags exist. Scope: documented interface. Local Python validation also resolved all 44 paths and anchors, checked 00 through 08 in sequence and matched main and pre-task network pins. Links: docs/specs/refactoring-06.md, docs/specs/refactoring-06-results.md, tools/campaign_parity/run.py and tools/campaign_parity/load.py. The implementation and gameplay comparisons are future deliverables.
extensions:
  implementation_commit:
    hash: "08aa8a2173872be1edb96191817d14d33468050f"
    message: "📝 EK7NR4 docs: specify shared battlefield decisions and per-stage parity gates"
id_source: "generated"
---
## Summary

Specify the next four battlefield refactoring tracks

Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.

## Scope

- In scope: Write docs/specs/refactoring-07.md with staged implementation, boundaries and per-stage regression comparisons to pinned main. Documentation only.
- Out of scope: unrelated refactors not required for "Specify the next four battlefield refactoring tracks".

## Plan

Map the four requested follow-up areas to current callers and pinned references. Write an English specification with ordered delivery, per-stage campaign comparisons and seat checks. Validate links, command references, routing and repository health. No gameplay changes.

## Verify Steps

Run node .agentplane/policy/check-routing.mjs and ap doctor. Validate relative file links, pinned revisions, runner options and the per-stage gate for all four tracks. Run git diff --cached --check before committing.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T08:55:20.967Z — VERIFY — ok

By: DOCS

Note: Confirmed four requested tracks, ordered stages 00 through 08, focused outcomes, common pinned main comparison, network baseline, failure handling and evidence requirements. Routing, doctor, links and patch checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:55:20.689Z, excerpt_hash=sha256:527c8d3f4a811ab52f4ea7cdab359702dcfdb63f686aed2a4a194f484cbac4b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290852-EK7NR4/blueprint/resolved-snapshot.json
- old_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
- current_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290852-EK7NR4

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290852-EK7NR4
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T08:55:36.587Z — VERIFY — ok

By: CODER

Note: Specified four battlefield refactoring tracks with per-stage main comparisons
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:55:21.018Z, excerpt_hash=sha256:527c8d3f4a811ab52f4ea7cdab359702dcfdb63f686aed2a4a194f484cbac4b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290852-EK7NR4/blueprint/resolved-snapshot.json
- old_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
- current_digest: 6155174795cba644557b804bc832bb33bbd83a1153660af1a289165b9f8d453b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290852-EK7NR4

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612290852-EK7NR4 --result verified-202612290852-EK7NR4 --commit af97a44fc0ca08c820555622282ba4117271cb93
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

Command: node .agentplane/policy/check-routing.mjs. Result: pass. Evidence: policy routing OK. Scope: documentation route.
Command: ap doctor. Result: pass. Evidence: zero errors and warnings, one informational compatibility note. Scope: workspace health.
Command: git diff --cached --check. Result: pass. Evidence: clean patch. Scope: docs/specs/refactoring-07.md.
Command: python3 -B tools/campaign_parity/run.py --help. Result: pass. Evidence: stock, host, browser and wire flags exist. Scope: documented interface. Local Python validation also resolved all 44 paths and anchors, checked 00 through 08 in sequence and matched main and pre-task network pins. Links: docs/specs/refactoring-06.md, docs/specs/refactoring-06-results.md, tools/campaign_parity/run.py and tools/campaign_parity/load.py. The implementation and gameplay comparisons are future deliverables.
