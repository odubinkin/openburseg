---
id: "202612161744-K00RDW"
title: "Specify the native Macroquad rendering migration"
result_summary: "Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling."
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
  - "git diff --cached --check"
  - "node .agentplane/policy/check-routing.mjs"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T17:45:05.450Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T17:49:59.501Z"
  updated_by: "CODER"
  note: "Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T17:49:44.167Z"
  updated_by: "EVALUATOR"
  note: "The proposal meets the approved documentation scope and identifies measurable verification and rollback for all 11 blocks."
  evaluated_sha: "db6ddf3865982d44b19dae4261c279bd15045a5d"
  blueprint_digest: "2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef"
  evidence_refs:
    - ".agentplane/tasks/202612161744-K00RDW/README.md"
    - ".agentplane/tasks/202612161744-K00RDW/quality/20261216-174944167-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161744-K00RDW/quality/20261216-174944167-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161744-K00RDW/quality/20261216-174944167-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-03.md"
    - "node .agentplane/policy/check-routing.mjs"
    - "ap doctor"
    - "python3 -B tools/provenance.py public"
  findings:
    - "The baseline is main at 662893b. Filter work is explicitly conditional. The document separates synthetic public evidence from local input and forbids staging derived content."
commit:
  hash: "db6ddf3865982d44b19dae4261c279bd15045a5d"
  message: "📝 K00RDW docs: specify native Macroquad rendering and scalable viewports"
comments:
  -
    author: "DOCS"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T17:45:10.118Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T17:49:27.442Z"
    author: "DOCS"
    state: "ok"
    note: "Verified docs/specs/refactoring-03.md. Routing, doctor, public provenance and staged whitespace checks passed. Verified 49 links, 11 ordered change blocks, data handling boundaries and text-only changes. No game data or runtime changes."
  -
    type: "verify"
    at: "2026-12-16T17:49:33.094Z"
    author: "CODER"
    state: "ok"
    note: "Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling."
  -
    type: "verify"
    at: "2026-12-16T17:49:49.764Z"
    author: "CODER"
    state: "ok"
    note: "Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling."
  -
    type: "verify"
    at: "2026-12-16T17:49:59.501Z"
    author: "CODER"
    state: "ok"
    note: "Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling."
  -
    type: "status"
    at: "2026-12-16T17:49:59.592Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T17:49:59.592Z"
doc_updated_by: "CODER"
description: "Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only."
sections:
  Summary: |-
    Specify the native Macroquad rendering migration

    Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.
  Scope: |-
    - In scope: Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.
    - Out of scope: unrelated refactors not required for "Specify the native Macroquad rendering migration".
  Plan: "1. Review the rendering and viewport boundaries at 662893b and distinguish the separate display filter branch. 2. Write a numbered English specification in docs/specs/refactoring-03.md with dependencies, compatibility, validation, data handling and rollback per delivery block. 3. Validate references, provenance and documentation checks, review the staged text and close the task locally."
  Verify Steps: |-
    1. Check relative links and line anchors against the checkout and review ordered work blocks for acceptance, rollback, visibility and local-only data rules.
    2. Run node .agentplane/policy/check-routing.mjs, ap doctor and python3 -B tools/provenance.py public. Require success and separately inspect documentation outside the scan.
    3. Stage only the spec and this task record. Check git diff --cached --check, review staged paths and content for data and confirm git status --short --untracked-files=all after closure.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T17:49:27.442Z — VERIFY — ok

    By: DOCS

    Note: Verified docs/specs/refactoring-03.md. Routing, doctor, public provenance and staged whitespace checks passed. Verified 49 links, 11 ordered change blocks, data handling boundaries and text-only changes. No game data or runtime changes.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:27.183Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
    - old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161744-K00RDW

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161744-K00RDW
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T17:49:33.094Z — VERIFY — ok

    By: CODER

    Note: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:27.490Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
    - old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161744-K00RDW

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161744-K00RDW --result verified-202612161744-K00RDW --commit db6ddf3865982d44b19dae4261c279bd15045a5d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T17:49:49.764Z — VERIFY — ok

    By: CODER

    Note: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:33.144Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
    - old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161744-K00RDW

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161744-K00RDW --result verified-202612161744-K00RDW --commit db6ddf3865982d44b19dae4261c279bd15045a5d
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T17:49:59.501Z — VERIFY — ok

    By: CODER

    Note: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:49.819Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
    - old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161744-K00RDW

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161744-K00RDW --result verified-202612161744-K00RDW --commit 3445afda0437fdbc566f5eb1d70e94f9f67c2674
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
    Scope: docs/specs/refactoring-03.md and local task records. Links: 49 references checked against the checkout. The CPU filters at 70ce2a5 are separate from main at 662893b.
    - Command: node .agentplane/policy/check-routing.mjs. Result: pass. Evidence: policy routing OK.
    - Command: ap doctor. Result: pass. Evidence: zero errors or warnings, one blueprint compatibility info.
    - Command: python3 -B tools/provenance.py public. Result: pass. Evidence: 364 source paths checked without game data. Reviewed the added documentation and workflow metadata separately.
    - Command: git diff --cached --check. Result: pass. Evidence: clean staged diff, text only.
    - Additional review: all 11 numbered blocks include changes, acceptance and rollback. The inline reference checker passed after correcting a shell delimiter in an invocation. No runtime or local asset tests were needed for a proposal.
id_source: "generated"
---
## Summary

Specify the native Macroquad rendering migration

Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.

## Scope

- In scope: Write docs/specs/refactoring-03.md against main at 662893b on graphics-refactoring. Detail staged rendering changes, parity, extended view, input, verification, rollback and safeguards against committing game data. Documentation only.
- Out of scope: unrelated refactors not required for "Specify the native Macroquad rendering migration".

## Plan

1. Review the rendering and viewport boundaries at 662893b and distinguish the separate display filter branch. 2. Write a numbered English specification in docs/specs/refactoring-03.md with dependencies, compatibility, validation, data handling and rollback per delivery block. 3. Validate references, provenance and documentation checks, review the staged text and close the task locally.

## Verify Steps

1. Check relative links and line anchors against the checkout and review ordered work blocks for acceptance, rollback, visibility and local-only data rules.
2. Run node .agentplane/policy/check-routing.mjs, ap doctor and python3 -B tools/provenance.py public. Require success and separately inspect documentation outside the scan.
3. Stage only the spec and this task record. Check git diff --cached --check, review staged paths and content for data and confirm git status --short --untracked-files=all after closure.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T17:49:27.442Z — VERIFY — ok

By: DOCS

Note: Verified docs/specs/refactoring-03.md. Routing, doctor, public provenance and staged whitespace checks passed. Verified 49 links, 11 ordered change blocks, data handling boundaries and text-only changes. No game data or runtime changes.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:27.183Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
- old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161744-K00RDW

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161744-K00RDW
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T17:49:33.094Z — VERIFY — ok

By: CODER

Note: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:27.490Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
- old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161744-K00RDW

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161744-K00RDW --result verified-202612161744-K00RDW --commit db6ddf3865982d44b19dae4261c279bd15045a5d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T17:49:49.764Z — VERIFY — ok

By: CODER

Note: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:33.144Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
- old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161744-K00RDW

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161744-K00RDW --result verified-202612161744-K00RDW --commit db6ddf3865982d44b19dae4261c279bd15045a5d
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T17:49:59.501Z — VERIFY — ok

By: CODER

Note: Specified native Macroquad rendering in 11 blocks with parity gates, viewport isolation, rollback and local-only game data handling.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T17:49:49.819Z, excerpt_hash=sha256:efdb3baff66806ab10279ae4e020dfe6e8f79d7456605b6da5cbba8b072af6b4

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161744-K00RDW/blueprint/resolved-snapshot.json
- old_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- current_digest: 2cd5d3309cd0b70e92f5636ab492f212fa7961e7641e5a78d127a4bd77a6adef
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161744-K00RDW

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161744-K00RDW --result verified-202612161744-K00RDW --commit 3445afda0437fdbc566f5eb1d70e94f9f67c2674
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

Scope: docs/specs/refactoring-03.md and local task records. Links: 49 references checked against the checkout. The CPU filters at 70ce2a5 are separate from main at 662893b.
- Command: node .agentplane/policy/check-routing.mjs. Result: pass. Evidence: policy routing OK.
- Command: ap doctor. Result: pass. Evidence: zero errors or warnings, one blueprint compatibility info.
- Command: python3 -B tools/provenance.py public. Result: pass. Evidence: 364 source paths checked without game data. Reviewed the added documentation and workflow metadata separately.
- Command: git diff --cached --check. Result: pass. Evidence: clean staged diff, text only.
- Additional review: all 11 numbered blocks include changes, acceptance and rollback. The inline reference checker passed after correcting a shell delimiter in an invocation. No runtime or local asset tests were needed for a proposal.
