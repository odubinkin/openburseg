---
id: "202612291423-BWCW0C"
title: "Compare final house statistics with animated campaign bars"
result_summary: "Verified animated campaign comparisons for all houses after multiplayer matches"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 14
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T14:24:09.775Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T14:29:52.336Z"
  updated_by: "CODER"
  note: "Verified animated campaign comparisons for all houses after multiplayer matches"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T14:29:49.684Z"
  updated_by: "EVALUATOR"
  note: "Verified house statistics and campaign animation"
  evaluated_sha: "e4940798c9841eecdbad5bfa4a31faa1339d7724"
  blueprint_digest: "166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b"
  evidence_refs:
    - ".agentplane/tasks/202612291423-BWCW0C/README.md"
    - ".agentplane/tasks/202612291423-BWCW0C/quality/20261229-142949684-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291423-BWCW0C/quality/20261229-142949684-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291423-BWCW0C/quality/20261229-142949684-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291423-BWCW0C/blueprint/resolved-snapshot.json"
    - "cargo test --offline"
    - "cargo build --offline --features graphical"
  findings:
    - "All seats receive totals only after the match ends. Final frame renders for two and three houses."
commit:
  hash: "e4940798c9841eecdbad5bfa4a31faa1339d7724"
  message: "🎮 BWCW0C code: animate final house comparisons with campaign statistics tiles"
comments:
  -
    author: "CODER"
    body: "Start: implement terminal house statistics and campaign bar animation."
  -
    author: "CODER"
    body: "Verified: Verified animated campaign comparisons for all houses after multiplayer matches. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-29T14:24:10.179Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement terminal house statistics and campaign bar animation."
  -
    type: "verify"
    at: "2026-12-29T14:29:49.393Z"
    author: "CODER"
    state: "ok"
    note: "854 default tests plus six graphical input tests passed. Reviewed actual game asset renders and terminal-only replication."
  -
    type: "verify"
    at: "2026-12-29T14:29:52.336Z"
    author: "CODER"
    state: "ok"
    note: "Verified animated campaign comparisons for all houses after multiplayer matches"
  -
    type: "status"
    at: "2026-12-29T14:29:52.426Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Verified animated campaign comparisons for all houses after multiplayer matches. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-29T14:29:52.427Z"
doc_updated_by: "CODER"
description: "Send house totals only at match end and present campaign-style animated statistics for all active houses including bots."
sections:
  Summary: "Compare two or three houses on the network results screen."
  Scope: "Network schema, match totals, statistics rendering, popup integration and tests."
  Plan: "Replicate validated totals only on match completion, animate campaign tile bars grouped by metric, preserve popup and test multiplayer lifecycle."
  Verify Steps: "Run cargo test --offline, cargo build --offline --features graphical, cargo test --offline --features graphical --bin openburseg multiplayer_input and git diff --check. Check pre-result privacy, final replication, two and three houses and replay."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T14:29:49.393Z — VERIFY — ok

    By: CODER

    Note: 854 default tests plus six graphical input tests passed. Reviewed actual game asset renders and terminal-only replication.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T14:29:49.125Z, excerpt_hash=sha256:6e012828e52dec5c592a127c36dd1681aba0ed119e2ca7d528071142d440c3c9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291423-BWCW0C/blueprint/resolved-snapshot.json
    - old_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
    - current_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291423-BWCW0C

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291423-BWCW0C
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T14:29:52.336Z — VERIFY — ok

    By: CODER

    Note: Verified animated campaign comparisons for all houses after multiplayer matches
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T14:29:49.442Z, excerpt_hash=sha256:6e012828e52dec5c592a127c36dd1681aba0ed119e2ca7d528071142d440c3c9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291423-BWCW0C/blueprint/resolved-snapshot.json
    - old_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
    - current_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291423-BWCW0C

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291423-BWCW0C --result verified-202612291423-BWCW0C --commit f19d619fcb96d85c8f92049cabf3593cd98d5041
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit together on all peers."
  Findings: |-
    Command: cargo test --offline
    Result: pass
    Evidence: 854 passed, 57 ignored. Initial terminal rendering check exposed a missing third synthetic tile. Extended the fixture and reran successfully.
    Scope: final totals, early disclosure rejection, snapshot, replay, bot matches, comparison scales, zero and wide counts.

    Command: cargo build --offline --features graphical
    Result: pass
    Evidence: dev build completed.
    Scope: graphical client.

    Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
    Result: pass
    Evidence: 6 passed.
    Scope: popup navigation and input.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: implementation.

    Rendered sample frames using the local game assets for all three houses. Inspected two and three player layouts and scroll. External relay not tested. Schema 5 requires matching peers and does not load schema 4 replay files.
id_source: "generated"
---
## Summary

Compare two or three houses on the network results screen.

## Scope

Network schema, match totals, statistics rendering, popup integration and tests.

## Plan

Replicate validated totals only on match completion, animate campaign tile bars grouped by metric, preserve popup and test multiplayer lifecycle.

## Verify Steps

Run cargo test --offline, cargo build --offline --features graphical, cargo test --offline --features graphical --bin openburseg multiplayer_input and git diff --check. Check pre-result privacy, final replication, two and three houses and replay.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T14:29:49.393Z — VERIFY — ok

By: CODER

Note: 854 default tests plus six graphical input tests passed. Reviewed actual game asset renders and terminal-only replication.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T14:29:49.125Z, excerpt_hash=sha256:6e012828e52dec5c592a127c36dd1681aba0ed119e2ca7d528071142d440c3c9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291423-BWCW0C/blueprint/resolved-snapshot.json
- old_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
- current_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291423-BWCW0C

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291423-BWCW0C
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T14:29:52.336Z — VERIFY — ok

By: CODER

Note: Verified animated campaign comparisons for all houses after multiplayer matches
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T14:29:49.442Z, excerpt_hash=sha256:6e012828e52dec5c592a127c36dd1681aba0ed119e2ca7d528071142d440c3c9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291423-BWCW0C/blueprint/resolved-snapshot.json
- old_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
- current_digest: 166bc85f5c7183dec75ff214fbb4a825accb51fb5719ade2acf879d9f045bc5b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291423-BWCW0C

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291423-BWCW0C --result verified-202612291423-BWCW0C --commit f19d619fcb96d85c8f92049cabf3593cd98d5041
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit together on all peers.

## Findings

Command: cargo test --offline
Result: pass
Evidence: 854 passed, 57 ignored. Initial terminal rendering check exposed a missing third synthetic tile. Extended the fixture and reran successfully.
Scope: final totals, early disclosure rejection, snapshot, replay, bot matches, comparison scales, zero and wide counts.

Command: cargo build --offline --features graphical
Result: pass
Evidence: dev build completed.
Scope: graphical client.

Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
Result: pass
Evidence: 6 passed.
Scope: popup navigation and input.

Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: implementation.

Rendered sample frames using the local game assets for all three houses. Inspected two and three player layouts and scroll. External relay not tested. Schema 5 requires matching peers and does not load schema 4 replay files.
