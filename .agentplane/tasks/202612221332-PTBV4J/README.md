---
id: "202612221332-PTBV4J"
title: "Investigate frame drops over dense enemy bases"
result_summary: "Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 18
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-22T13:39:21.815Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-22T13:45:14.211Z"
  updated_by: "CODER"
  note: "Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-22T13:44:43.673Z"
  updated_by: "EVALUATOR"
  note: "Terrain batching preserves layer order, eliminates empty overlays and improves split-page redraws. Version and release trigger verified."
  evaluated_sha: "fb889d2157164acc6387ebc916e5a22847f7561f"
  blueprint_digest: "34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722"
  evidence_refs:
    - ".agentplane/tasks/202612221332-PTBV4J/README.md"
    - ".agentplane/tasks/202612221332-PTBV4J/quality/20261222-134443673-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612221332-PTBV4J/quality/20261222-134443673-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612221332-PTBV4J/quality/20261222-134443673-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json"
    - "target/PTBV4J-tests.log"
    - "target/PTBV4J-example.log"
    - "target/PTBV4J-parity.log"
    - "target/PTBV4J-after.log"
    - "target/PTBV4J-before.log"
  findings:
    - "All eight indexed checksums match. The 120-observation audit reported no faults. Documentation repair on main passed source layout."
commit:
  hash: "fb889d2157164acc6387ebc916e5a22847f7561f"
  message: "📝 PTBV4J code: document terrain layer inputs and draw order"
comments:
  -
    author: "CODER"
    body: "Start: Measure dense terrain rendering and isolate view-dependent costs."
  -
    author: "CODER"
    body: "Blocked: AgentPlane release plan is framework-only. Confirm the native Cargo and Git release path."
  -
    author: "CODER"
    body: "Start: Resume with user-approved Cargo and Git publication for v0.4.3."
  -
    author: "CODER"
    body: "Verified: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-22T13:32:22.104Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Measure dense terrain rendering and isolate view-dependent costs."
  -
    type: "status"
    at: "2026-12-22T13:39:37.026Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: AgentPlane release plan is framework-only. Confirm the native Cargo and Git release path."
  -
    type: "status"
    at: "2026-12-22T13:40:04.671Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Resume with user-approved Cargo and Git publication for v0.4.3."
  -
    type: "verify"
    at: "2026-12-22T13:43:16.658Z"
    author: "CODER"
    state: "ok"
    note: "Terrain redraws on a split atlas fell from 25–38 ms to under 0.5 ms. Eight output checksums and 120 parity observations matched. Workspace tests passed (823), plus 8 render audit tests. Cargo version, notes and git diff checks passed. GitHub confirmed main and v0.4.3 at 21f0d8c. Source documentation check passed after follow-up fb889d2."
  -
    type: "verify"
    at: "2026-12-22T13:44:26.698Z"
    author: "CODER"
    state: "ok"
    note: "Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901."
  -
    type: "verify"
    at: "2026-12-22T13:44:46.406Z"
    author: "CODER"
    state: "ok"
    note: "Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901."
  -
    type: "verify"
    at: "2026-12-22T13:45:14.211Z"
    author: "CODER"
    state: "ok"
    note: "Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901."
  -
    type: "status"
    at: "2026-12-22T13:45:15.565Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-22T13:45:15.567Z"
doc_updated_by: "CODER"
description: "Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity."
sections:
  Summary: |-
    Investigate frame drops over dense enemy bases

    Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
  Scope: |-
    - In scope: Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
    - Out of scope: unrelated refactors not required for "Investigate frame drops over dense enemy bases".
  Plan: "Release plan: version=0.4.3, tag=v0.4.3, scope=verified terrain batching and transparent overlay fix for dense bases. Check local tests, render parity, Cargo versions and notes, push main and tag to GitHub for Desktop release before task closure."
  Verify Steps: |-
    1. Compare dense walls, rubble and open ground using local timing and inspect the camera-dependent path.
    2. Run cargo test --offline --locked --features graphical,test-support to check rendering parity and gameplay regressions.
    3. Run git diff --check and review scope.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-22T13:43:16.658Z — VERIFY — ok

    By: CODER

    Note: Terrain redraws on a split atlas fell from 25–38 ms to under 0.5 ms. Eight output checksums and 120 parity observations matched. Workspace tests passed (823), plus 8 render audit tests. Cargo version, notes and git diff checks passed. GitHub confirmed main and v0.4.3 at 21f0d8c. Source documentation check passed after follow-up fb889d2.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:40:21.437Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
    - old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612221332-PTBV4J
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-22T13:44:26.698Z — VERIFY — ok

    By: CODER

    Note: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:44:24.470Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
    - old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612221332-PTBV4J --result verified-202612221332-PTBV4J --commit fb889d2157164acc6387ebc916e5a22847f7561f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-22T13:44:46.406Z — VERIFY — ok

    By: CODER

    Note: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:44:27.170Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
    - old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612221332-PTBV4J --result verified-202612221332-PTBV4J --commit fb889d2157164acc6387ebc916e5a22847f7561f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-22T13:45:14.211Z — VERIFY — ok

    By: CODER

    Note: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:44:46.813Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
    - old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612221332-PTBV4J --result verified-202612221332-PTBV4J --commit 622fda5154da32cabfe0bf55cfcf5eb7748bc46f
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
    Command: cargo run --offline --locked --release --features graphical,test-support --example render_audit -- --dense (temporary local probe, target/PTBV4J-probe.patch). Result: pass. Evidence: 60 forced terrain redraws per view, Atreides 8 exposed base plus concrete, wall and rubble fixtures. With a deliberately filled atlas page the base went from 25.34 to 0.35 ms, walls 29.57 to 0.36 ms, rubble 38.30 to 0.42 ms, concrete 0.66 to 0.33 ms. All eight indexed output checksums matched. Scope: terrain only, no player save or full-game FPS measurement.

    Command: target/cargo/release/examples/render_audit --local-pack. Result: pass. Evidence: 120 observations, zero faults. Scope: local desktop rendering parity.

    Command: cargo test --offline --locked --features graphical,test-support and cargo test --offline --locked --features graphical,test-support --example render_audit. Result: pass. Evidence: 823 passed, 112 ignored by suite defaults, plus 8 audit tests including layer order and transparency. Scope: gameplay, host, extractor and rendering.

    Command: ap release plan --patch. Result: unavailable, framework checkout only. User approved Cargo and Git publication. Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0, test -s docs/releases/v0.4.3.md and git diff --check. Result: pass. Evidence: version 0.4.3, release notes present and clean diff. Scope: Desktop release preflight.

    Command: git push --atomic origin refs/heads/main refs/tags/v0.4.3 and git ls-remote origin refs/heads/main refs/tags/v0.4.3^{}. Result: pass. Evidence: 21f0d8c in GitHub Desktop release run 51072115901, version and four Linux/Windows builds passed, macOS pending at closeout. Scope: requested build trigger.

    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check. Result: initially failed on missing layers argument and return descriptions, then passed. Evidence: 1129 paths and successful GitHub source layout step in run 51072544890 after git push origin refs/heads/main. Scope: five documentation lines in fb889d2 on main, published tag unchanged.
id_source: "generated"
---
## Summary

Investigate frame drops over dense enemy bases

Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.

## Scope

- In scope: Measure mission-eight-like walls and rubble, optimize confirmed camera-dependent overhead and verify visual parity.
- Out of scope: unrelated refactors not required for "Investigate frame drops over dense enemy bases".

## Plan

Release plan: version=0.4.3, tag=v0.4.3, scope=verified terrain batching and transparent overlay fix for dense bases. Check local tests, render parity, Cargo versions and notes, push main and tag to GitHub for Desktop release before task closure.

## Verify Steps

1. Compare dense walls, rubble and open ground using local timing and inspect the camera-dependent path.
2. Run cargo test --offline --locked --features graphical,test-support to check rendering parity and gameplay regressions.
3. Run git diff --check and review scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-22T13:43:16.658Z — VERIFY — ok

By: CODER

Note: Terrain redraws on a split atlas fell from 25–38 ms to under 0.5 ms. Eight output checksums and 120 parity observations matched. Workspace tests passed (823), plus 8 render audit tests. Cargo version, notes and git diff checks passed. GitHub confirmed main and v0.4.3 at 21f0d8c. Source documentation check passed after follow-up fb889d2.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:40:21.437Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
- old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612221332-PTBV4J
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-22T13:44:26.698Z — VERIFY — ok

By: CODER

Note: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:44:24.470Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
- old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612221332-PTBV4J --result verified-202612221332-PTBV4J --commit fb889d2157164acc6387ebc916e5a22847f7561f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-22T13:44:46.406Z — VERIFY — ok

By: CODER

Note: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:44:27.170Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
- old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612221332-PTBV4J --result verified-202612221332-PTBV4J --commit fb889d2157164acc6387ebc916e5a22847f7561f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-22T13:45:14.211Z — VERIFY — ok

By: CODER

Note: Batched terrain drawing, verified parity and pushed v0.4.3 to trigger Desktop release 51072115901.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-22T13:44:46.813Z, excerpt_hash=sha256:7f113fd8da1b256d880ba1bb7a0227c6b88e6e01d6b67e4cbe060b4fb24ed0d3

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612221332-PTBV4J/blueprint/resolved-snapshot.json
- old_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- current_digest: 34afd0189bf8cb73354e8d95bf35d40384bad72ac1807b312ac9714b2a5de722
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612221332-PTBV4J

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612221332-PTBV4J --result verified-202612221332-PTBV4J --commit 622fda5154da32cabfe0bf55cfcf5eb7748bc46f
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

Command: cargo run --offline --locked --release --features graphical,test-support --example render_audit -- --dense (temporary local probe, target/PTBV4J-probe.patch). Result: pass. Evidence: 60 forced terrain redraws per view, Atreides 8 exposed base plus concrete, wall and rubble fixtures. With a deliberately filled atlas page the base went from 25.34 to 0.35 ms, walls 29.57 to 0.36 ms, rubble 38.30 to 0.42 ms, concrete 0.66 to 0.33 ms. All eight indexed output checksums matched. Scope: terrain only, no player save or full-game FPS measurement.

Command: target/cargo/release/examples/render_audit --local-pack. Result: pass. Evidence: 120 observations, zero faults. Scope: local desktop rendering parity.

Command: cargo test --offline --locked --features graphical,test-support and cargo test --offline --locked --features graphical,test-support --example render_audit. Result: pass. Evidence: 823 passed, 112 ignored by suite defaults, plus 8 audit tests including layer order and transparency. Scope: gameplay, host, extractor and rendering.

Command: ap release plan --patch. Result: unavailable, framework checkout only. User approved Cargo and Git publication. Command: cargo metadata --offline --locked --no-deps --format-version 1, cargo tree --offline --locked -p openburseg --depth 0, test -s docs/releases/v0.4.3.md and git diff --check. Result: pass. Evidence: version 0.4.3, release notes present and clean diff. Scope: Desktop release preflight.

Command: git push --atomic origin refs/heads/main refs/tags/v0.4.3 and git ls-remote origin refs/heads/main refs/tags/v0.4.3^{}. Result: pass. Evidence: 21f0d8c in GitHub Desktop release run 51072115901, version and four Linux/Windows builds passed, macOS pending at closeout. Scope: requested build trigger.

Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check. Result: initially failed on missing layers argument and return descriptions, then passed. Evidence: 1129 paths and successful GitHub source layout step in run 51072544890 after git push origin refs/heads/main. Scope: five documentation lines in fb889d2 on main, published tag unchanged.
