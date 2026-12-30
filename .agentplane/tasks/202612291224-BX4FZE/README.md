---
id: "202612291224-BX4FZE"
title: "Refactoring 08 platform boundaries and parity"
result_summary: "Nine local stages completed with pending hardware checks recorded."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T12:24:28.456Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T13:09:05.902Z"
  updated_by: "CODER"
  note: "Verified nine local stages, 28 production unsafe blocks, 1456 matching historical records and zero pinned differences with hardware qualifications pending"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T13:09:12.975Z"
  updated_by: "EVALUATOR"
  note: "Local approval covers pending hardware checks. Reversible stages preserve pinned outputs, ABI and device error contracts under the available tests."
  evaluated_sha: "b86ac49ae6570b20a3000f97675dad28cad97a03"
  blueprint_digest: "6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b"
  evidence_refs:
    - ".agentplane/tasks/202612291224-BX4FZE/README.md"
    - ".agentplane/tasks/202612291224-BX4FZE/quality/20261229-130912975-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612291224-BX4FZE/quality/20261229-130912975-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612291224-BX4FZE/quality/20261229-130912975-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612291224-BX4FZE/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-08-results.md"
    - "tools/unsafe-sites.txt"
    - "cargo test --locked --workspace"
  findings:
    - "No deterministic mismatch in the pinned synthetic or historical comparisons. Compiler and source guards rejected a new violation. Clean Cargo discovery and stale audit inputs were corrected."
commit:
  hash: "b86ac49ae6570b20a3000f97675dad28cad97a03"
  message: "🔧 BX4FZE code: 06 record parity results and pending hardware qualification"
comments:
  -
    author: "CODER"
    body: "Start: establish the pre-08 baseline and track platform qualifications in sequence."
  -
    author: "CODER"
    body: "Verified: deterministic campaign and network comparisons, 866 workspace tests, 147 client cases including reruns, native and WebGL audits passed."
events:
  -
    type: "status"
    at: "2026-12-29T12:24:34.431Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: establish the pre-08 baseline and track platform qualifications in sequence."
  -
    type: "verify"
    at: "2026-12-29T13:08:52.644Z"
    author: "CODER"
    state: "ok"
    note: "Verified all locally approved stages. Workspace 866 passed. Client 84 default and 63 local tests passed including focused reruns. Native and WASM builds, 15 JS tests, two render audits, 1456 historical comparisons and pinned campaign and seat parity passed. Hardware gaps are recorded. Source and provenance checks passed."
  -
    type: "verify"
    at: "2026-12-29T13:09:05.902Z"
    author: "CODER"
    state: "ok"
    note: "Verified nine local stages, 28 production unsafe blocks, 1456 matching historical records and zero pinned differences with hardware qualifications pending"
  -
    type: "status"
    at: "2026-12-29T13:09:25.727Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: deterministic campaign and network comparisons, 866 workspace tests, 147 client cases including reruns, native and WebGL audits passed."
doc_version: 3
doc_updated_at: "2026-12-29T13:09:25.727Z"
doc_updated_by: "CODER"
description: "Execute the ordered stages in docs/specs/refactoring-08.md with separate local commits, targeted checks and one final full matrix. Track unavailable device evidence separately."
sections:
  Summary: |-
    Refactoring 08 platform boundaries and parity

    Execute the ordered stages in docs/specs/refactoring-08.md with separate local commits, targeted checks and one final full matrix. Track unavailable device evidence separately.
  Scope: |-
    - In scope: Execute the ordered stages in docs/specs/refactoring-08.md with separate local commits, targeted checks and one final full matrix. Track unavailable device evidence separately.
    - Out of scope: unrelated refactors not required for "Refactoring 08 platform boundaries and parity".
  Plan: "1. Pin reference and exercise deterministic observers and a negative control. 2. Qualify icon, live pointer, ALSA, waveOut and AudioQueue separately. 3. Bound browser scalar, storage, transport and audio interfaces separately. 4. Check renderer and diagnostics. 5. Enforce compiler guards and run final suite. Commit each step locally, retaining reviewed adapters when equivalence is unproven."
  Verify Steps: "Run offline targeted campaign and seat comparisons twice with negative controls, per-adapter focused tests, public provenance before and after staging and diff checks. Run the workspace and graphical suites only at the final gate alongside native, wasm and audit checks in docs/specs/refactoring-08.md. Require matching deterministic results, reject unreviewed unsafe sites and record pending hardware evidence separately."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T13:08:52.644Z — VERIFY — ok

    By: CODER

    Note: Verified all locally approved stages. Workspace 866 passed. Client 84 default and 63 local tests passed including focused reruns. Native and WASM builds, 15 JS tests, two render audits, 1456 historical comparisons and pinned campaign and seat parity passed. Hardware gaps are recorded. Source and provenance checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:08:52.364Z, excerpt_hash=sha256:b55d1d10af0351b70483a6b9ea5af2091ece25cecfc6eae2299847b8e190a4b5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291224-BX4FZE/blueprint/resolved-snapshot.json
    - old_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
    - current_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291224-BX4FZE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612291224-BX4FZE
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T13:09:05.902Z — VERIFY — ok

    By: CODER

    Note: Verified nine local stages, 28 production unsafe blocks, 1456 matching historical records and zero pinned differences with hardware qualifications pending
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:08:52.716Z, excerpt_hash=sha256:b55d1d10af0351b70483a6b9ea5af2091ece25cecfc6eae2299847b8e190a4b5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291224-BX4FZE/blueprint/resolved-snapshot.json
    - old_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
    - current_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612291224-BX4FZE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612291224-BX4FZE --result verified-202612291224-BX4FZE --commit b86ac49ae6570b20a3000f97675dad28cad97a03
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert affected stage commits in reverse order together with paired JS and Rust changes. Recheck the prior passing gate and keep independent reference tests."
  Findings: |-
    Command: cargo test --locked --workspace
    Result: pass
    Evidence: 866 passed, 57 ignored after moving the transfer helper out of automatic binary discovery.
    Scope: workspace from an initially empty target/ref08/clean.
    Command: cargo test --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: 84 passed. Separate -- --ignored --test-threads=1 run passed 58, then all five stale input and frame expectations passed on focused reruns.
    Scope: graphical client, local assets and macOS AudioQueue.
    Command: python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
    Result: pass
    Evidence: 1456 identical records, Chromium order vectors and 336 identical ticks. Direct pre-08 campaign and two-seat comparisons and controls passed. See docs/specs/refactoring-08-results.md for exact commands, independent tests, lints, offline packaging fallback and aggregate counts.
    Scope: authored and local campaign, host and network.
    Skipped: Windows and Linux native matrix, real dual-density display trials, desktop packaging, live relay and matched hardware timing.
    Reason: macOS ARM64 and WASM available locally, no full reference hardware matrix or running test relay.
    Risk: platform-specific behavior and timing remain unqualified. Retain reviewed adapters.
    Approval: user explicitly authorized pending checks and retained adapters.
    Command: cargo fmt --all -- --check
    Result: fail
    Evidence: five unrelated pre-existing files differ. Changed Rust files pass rustfmt --edition 2021 --config skip_children=true --check.
    Scope: workspace formatting only.
id_source: "generated"
---
## Summary

Refactoring 08 platform boundaries and parity

Execute the ordered stages in docs/specs/refactoring-08.md with separate local commits, targeted checks and one final full matrix. Track unavailable device evidence separately.

## Scope

- In scope: Execute the ordered stages in docs/specs/refactoring-08.md with separate local commits, targeted checks and one final full matrix. Track unavailable device evidence separately.
- Out of scope: unrelated refactors not required for "Refactoring 08 platform boundaries and parity".

## Plan

1. Pin reference and exercise deterministic observers and a negative control. 2. Qualify icon, live pointer, ALSA, waveOut and AudioQueue separately. 3. Bound browser scalar, storage, transport and audio interfaces separately. 4. Check renderer and diagnostics. 5. Enforce compiler guards and run final suite. Commit each step locally, retaining reviewed adapters when equivalence is unproven.

## Verify Steps

Run offline targeted campaign and seat comparisons twice with negative controls, per-adapter focused tests, public provenance before and after staging and diff checks. Run the workspace and graphical suites only at the final gate alongside native, wasm and audit checks in docs/specs/refactoring-08.md. Require matching deterministic results, reject unreviewed unsafe sites and record pending hardware evidence separately.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T13:08:52.644Z — VERIFY — ok

By: CODER

Note: Verified all locally approved stages. Workspace 866 passed. Client 84 default and 63 local tests passed including focused reruns. Native and WASM builds, 15 JS tests, two render audits, 1456 historical comparisons and pinned campaign and seat parity passed. Hardware gaps are recorded. Source and provenance checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:08:52.364Z, excerpt_hash=sha256:b55d1d10af0351b70483a6b9ea5af2091ece25cecfc6eae2299847b8e190a4b5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291224-BX4FZE/blueprint/resolved-snapshot.json
- old_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
- current_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291224-BX4FZE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612291224-BX4FZE
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T13:09:05.902Z — VERIFY — ok

By: CODER

Note: Verified nine local stages, 28 production unsafe blocks, 1456 matching historical records and zero pinned differences with hardware qualifications pending
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T13:08:52.716Z, excerpt_hash=sha256:b55d1d10af0351b70483a6b9ea5af2091ece25cecfc6eae2299847b8e190a4b5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612291224-BX4FZE/blueprint/resolved-snapshot.json
- old_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
- current_digest: 6a1acf43ba8b67c26724bfb110ead9cd68c481a143b32ad7776151c08b922b4b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612291224-BX4FZE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612291224-BX4FZE --result verified-202612291224-BX4FZE --commit b86ac49ae6570b20a3000f97675dad28cad97a03
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert affected stage commits in reverse order together with paired JS and Rust changes. Recheck the prior passing gate and keep independent reference tests.

## Findings

Command: cargo test --locked --workspace
Result: pass
Evidence: 866 passed, 57 ignored after moving the transfer helper out of automatic binary discovery.
Scope: workspace from an initially empty target/ref08/clean.
Command: cargo test --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: 84 passed. Separate -- --ignored --test-threads=1 run passed 58, then all five stale input and frame expectations passed on focused reruns.
Scope: graphical client, local assets and macOS AudioQueue.
Command: python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
Result: pass
Evidence: 1456 identical records, Chromium order vectors and 336 identical ticks. Direct pre-08 campaign and two-seat comparisons and controls passed. See docs/specs/refactoring-08-results.md for exact commands, independent tests, lints, offline packaging fallback and aggregate counts.
Scope: authored and local campaign, host and network.
Skipped: Windows and Linux native matrix, real dual-density display trials, desktop packaging, live relay and matched hardware timing.
Reason: macOS ARM64 and WASM available locally, no full reference hardware matrix or running test relay.
Risk: platform-specific behavior and timing remain unqualified. Retain reviewed adapters.
Approval: user explicitly authorized pending checks and retained adapters.
Command: cargo fmt --all -- --check
Result: fail
Evidence: five unrelated pre-existing files differ. Changed Rust files pass rustfmt --edition 2021 --config skip_children=true --check.
Scope: workspace formatting only.
