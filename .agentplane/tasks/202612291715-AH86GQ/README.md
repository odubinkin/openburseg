---
id: "202612291715-AH86GQ"
title: "Randomize full-size multiplayer maps and separated starts with host refresh"
result_summary: "Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T17:15:20.338Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T17:20:51.425Z"
  updated_by: "CODER"
  note: "Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T17:20:43.555Z"
  updated_by: "EVALUATOR"
  note: "Both rosters support every full-size terrain with validated separation and consistent host-driven previews."
  evaluated_sha: "ff57447e9095bb527cc164a4a737e2712c0eaa7f"
  blueprint_digest: "c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80"
  evidence_refs:
    - ".agentplane/tasks/202612291715-AH86GQ/README.md"
    - ".agentplane/tasks/202612291715-AH86GQ/quality/20261229-172043555-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291715-AH86GQ/quality/20261229-172043555-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291715-AH86GQ/quality/20261229-172043555-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json"
    - "src/world/skirmish/maps.rs"
    - "src/network/integration.rs"
    - "cargo test --offline"
  findings:
    - "The stock check exercised every eligible ordered lineup. Guest synchronization and deterministic parity passed. The lobby draws only terrain classes."
commit:
  hash: "ff57447e9095bb527cc164a4a737e2712c0eaa7f"
  message: "🎮 AH86GQ code: randomize full-size maps and hidden starts with host refresh"
comments:
  -
    author: "CODER"
    body: "Start: Implement the requested full-size map pool, randomized starts and synchronized terrain preview."
  -
    author: "CODER"
    body: "Verified: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-29T17:15:20.833Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the requested full-size map pool, randomized starts and synchronized terrain preview."
  -
    type: "verify"
    at: "2026-12-29T17:20:31.945Z"
    author: "CODER"
    state: "ok"
    note: "Passed cargo test --offline, installed stock checks for all 1122 lineups, and git diff --check. Host refresh synchronized with guests."
  -
    type: "verify"
    at: "2026-12-29T17:20:36.903Z"
    author: "CODER"
    state: "ok"
    note: "Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions."
  -
    type: "verify"
    at: "2026-12-29T17:20:44.099Z"
    author: "CODER"
    state: "ok"
    note: "Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions."
  -
    type: "verify"
    at: "2026-12-29T17:20:51.425Z"
    author: "CODER"
    state: "ok"
    note: "Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions."
  -
    type: "status"
    at: "2026-12-29T17:20:51.525Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-29T17:20:51.525Z"
doc_updated_by: "CODER"
description: "Use every full-size terrain for either roster, hide starts on lobby previews, and synchronize host rerolls."
sections:
  Summary: "Randomize multiplayer terrain and hidden starting positions."
  Scope: "Rust multiplayer world, network settings, lobby UI, tests and network documentation."
  Plan: "Build separated spawn pools for all full-size maps. Synchronize terrain selection and host refresh. Draw terrain only and validate both rosters."
  Verify Steps: "Run cargo test --offline, installed terrain checks for both rosters, and git diff --check."
  Verification: |-
    Pending local checks.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T17:20:31.945Z — VERIFY — ok

    By: CODER

    Note: Passed cargo test --offline, installed stock checks for all 1122 lineups, and git diff --check. Host refresh synchronized with guests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:31.602Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
    - old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291715-AH86GQ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T17:20:36.903Z — VERIFY — ok

    By: CODER

    Note: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:32.004Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
    - old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291715-AH86GQ --result verified-202612291715-AH86GQ --commit ff57447e9095bb527cc164a4a737e2712c0eaa7f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T17:20:44.099Z — VERIFY — ok

    By: CODER

    Note: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:36.970Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
    - old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291715-AH86GQ --result verified-202612291715-AH86GQ --commit ff57447e9095bb527cc164a4a737e2712c0eaa7f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T17:20:51.425Z — VERIFY — ok

    By: CODER

    Note: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:44.154Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
    - old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291715-AH86GQ --result verified-202612291715-AH86GQ --commit 2775cfb7bf5b4743ea02d36eb43a398529959872
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: |-
    The initial network trace differed due to the rules and terrain update. Consecutive simulations agreed. Updated the reference and reran the suite. No manual graphical session or balance playtest.
    Command: cargo test --offline
    Result: pass
    Evidence: 865 passed, including parity and guest refresh.
    Scope: workspace regression.
    Command: cargo test --offline --lib stock_ -- --ignored
    Result: pass
    Evidence: verified 432 pairs and 690 triples on all 21 full-size maps.
    Scope: installed asset checks.
    Command: git diff --check
    Result: pass
    Evidence: no whitespace issues, staged check also clean.
    Scope: changed files.
id_source: "generated"
---
## Summary

Randomize multiplayer terrain and hidden starting positions.

## Scope

Rust multiplayer world, network settings, lobby UI, tests and network documentation.

## Plan

Build separated spawn pools for all full-size maps. Synchronize terrain selection and host refresh. Draw terrain only and validate both rosters.

## Verify Steps

Run cargo test --offline, installed terrain checks for both rosters, and git diff --check.

## Verification

Pending local checks.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T17:20:31.945Z — VERIFY — ok

By: CODER

Note: Passed cargo test --offline, installed stock checks for all 1122 lineups, and git diff --check. Host refresh synchronized with guests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:31.602Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
- old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291715-AH86GQ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T17:20:36.903Z — VERIFY — ok

By: CODER

Note: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:32.004Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
- old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291715-AH86GQ --result verified-202612291715-AH86GQ --commit ff57447e9095bb527cc164a4a737e2712c0eaa7f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T17:20:44.099Z — VERIFY — ok

By: CODER

Note: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:36.970Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
- old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291715-AH86GQ --result verified-202612291715-AH86GQ --commit ff57447e9095bb527cc164a4a737e2712c0eaa7f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T17:20:51.425Z — VERIFY — ok

By: CODER

Note: Enabled all 21 full-size terrains, randomized separated starts and host map refresh with hidden positions.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T17:20:44.154Z, excerpt_hash=sha256:f0c6243b386f885eeebdcd8e80b79902b947435385a7f4629ae8ca62f5c74291

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291715-AH86GQ/blueprint/resolved-snapshot.json
- old_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- current_digest: c8084ef16e7cad7a8a29fcc5da9a3bc6ed2a876d7ea4ffbe312453510cd58c80
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291715-AH86GQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291715-AH86GQ --result verified-202612291715-AH86GQ --commit 2775cfb7bf5b4743ea02d36eb43a398529959872
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

The initial network trace differed due to the rules and terrain update. Consecutive simulations agreed. Updated the reference and reran the suite. No manual graphical session or balance playtest.
Command: cargo test --offline
Result: pass
Evidence: 865 passed, including parity and guest refresh.
Scope: workspace regression.
Command: cargo test --offline --lib stock_ -- --ignored
Result: pass
Evidence: verified 432 pairs and 690 triples on all 21 full-size maps.
Scope: installed asset checks.
Command: git diff --check
Result: pass
Evidence: no whitespace issues, staged check also clean.
Scope: changed files.
