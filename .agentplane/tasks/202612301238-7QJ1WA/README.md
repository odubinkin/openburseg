---
id: "202612301238-7QJ1WA"
title: "Evaluate terrain culling and atlas lookup costs"
result_summary: "Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T12:38:45.606Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T13:13:39.230Z"
  updated_by: "CODER"
  note: "Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T13:13:36.409Z"
  updated_by: "EVALUATOR"
  note: "Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits."
  evaluated_sha: "22b8da00c8f0b7fcabe56ee0bb29fd82774cd242"
  blueprint_digest: "377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a"
  evidence_refs:
    - ".agentplane/tasks/202612301238-7QJ1WA/README.md"
    - ".agentplane/tasks/202612301238-7QJ1WA/quality/20261230-131336409-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612301238-7QJ1WA/quality/20261230-131336409-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612301238-7QJ1WA/quality/20261230-131336409-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612301238-7QJ1WA/blueprint/resolved-snapshot.json"
    - "docs/specs/performance-results.md"
  findings:
    - "No observed release divergence. Bounded batch lookup cuts scroll content lookups to 4606. Frame outliers were order dependent. GPU duration unavailable."
commit:
  hash: "22b8da00c8f0b7fcabe56ee0bb29fd82774cd242"
  message: "📊 7QJ1WA code: record paired timings, release parity and rollback decisions"
comments:
  -
    author: "CODER"
    body: "Start: Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions."
  -
    author: "CODER"
    body: "Verified: Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T12:38:46.242Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions."
  -
    type: "verify"
    at: "2026-12-30T13:13:34.950Z"
    author: "CODER"
    state: "ok"
    note: "Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits."
  -
    type: "verify"
    at: "2026-12-30T13:13:39.230Z"
    author: "CODER"
    state: "ok"
    note: "Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits."
  -
    type: "status"
    at: "2026-12-30T13:13:39.323Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T13:13:39.324Z"
doc_updated_by: "CODER"
description: "Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions."
sections:
  Summary: |-
    Evaluate terrain culling and atlas lookup costs

    Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions.
  Scope: |-
    - In scope: Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions.
    - Out of scope: unrelated refactors not required for "Evaluate terrain culling and atlas lookup costs".
  Plan: "Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions."
  Verify Steps: |-
    1. Run focused renderer tests and measure submissions and atlas lookups in R1 to R3 with both targets.
    2. Run stable trace, edge and route comparisons for accepted experiments and the combined revision. Reject changes without measurable gains.
    3. Run cargo test --locked -p openburseg --features graphical,test-support at the end and resolve any regressions. Record the decision report and check clean status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T13:13:34.950Z — VERIFY — ok

    By: CODER

    Note: Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T13:13:34.668Z, excerpt_hash=sha256:5247f58b2e87d0281c175450517b4001b234535ceaf728623a150f86828f24bf

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301238-7QJ1WA/blueprint/resolved-snapshot.json
    - old_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
    - current_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301238-7QJ1WA

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612301238-7QJ1WA
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T13:13:39.230Z — VERIFY — ok

    By: CODER

    Note: Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T13:13:34.999Z, excerpt_hash=sha256:5247f58b2e87d0281c175450517b4001b234535ceaf728623a150f86828f24bf

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301238-7QJ1WA/blueprint/resolved-snapshot.json
    - old_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
    - current_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301238-7QJ1WA

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612301238-7QJ1WA --result verified-202612301238-7QJ1WA --commit ef705cb52217f07bc1d5daa0eb0a702986955ed5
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
  Findings: "Command: cargo test --locked -p openburseg --features graphical,test-support. Result: pass. Evidence: 1044 top-level passes, 18 ignored after adapting host fixture b827e92. Scope: final suite. Command: python3 -B target/perf/final-gate.py. Result: pass. Evidence: 92883 ordered records per target against stable v0.5.0. Scope: trace, edge and route on both backends. Command: cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads. Result: pass. Evidence: audit complete, native and Chromium device audits also completed. Scope: F and G. Command: cargo fmt --all -- --check. Result: fail. Evidence: pre-existing formatting in cursor/art.rs, cursor.rs, combat.rs and starport.rs only. Scope: workspace. Changed src files passed isolated rustfmt checks."
id_source: "generated"
---
## Summary

Evaluate terrain culling and atlas lookup costs

Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions.

## Scope

- In scope: Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions.
- Out of scope: unrelated refactors not required for "Evaluate terrain culling and atlas lookup costs".

## Plan

Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions.

## Verify Steps

1. Run focused renderer tests and measure submissions and atlas lookups in R1 to R3 with both targets.
2. Run stable trace, edge and route comparisons for accepted experiments and the combined revision. Reject changes without measurable gains.
3. Run cargo test --locked -p openburseg --features graphical,test-support at the end and resolve any regressions. Record the decision report and check clean status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T13:13:34.950Z — VERIFY — ok

By: CODER

Note: Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T13:13:34.668Z, excerpt_hash=sha256:5247f58b2e87d0281c175450517b4001b234535ceaf728623a150f86828f24bf

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301238-7QJ1WA/blueprint/resolved-snapshot.json
- old_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
- current_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301238-7QJ1WA

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612301238-7QJ1WA
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T13:13:39.230Z — VERIFY — ok

By: CODER

Note: Verified F and G, both device audits, release parity and full Cargo suite. Reviewed K and L and retained the smaller changes. See performance-results.md for limits.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T13:13:34.999Z, excerpt_hash=sha256:5247f58b2e87d0281c175450517b4001b234535ceaf728623a150f86828f24bf

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301238-7QJ1WA/blueprint/resolved-snapshot.json
- old_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
- current_digest: 377e78fbb1a76f3e28793886f6a7140dbb693cf83a6bfe175189e7a63910bf4a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301238-7QJ1WA

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612301238-7QJ1WA --result verified-202612301238-7QJ1WA --commit ef705cb52217f07bc1d5daa0eb0a702986955ed5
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

Command: cargo test --locked -p openburseg --features graphical,test-support. Result: pass. Evidence: 1044 top-level passes, 18 ignored after adapting host fixture b827e92. Scope: final suite. Command: python3 -B target/perf/final-gate.py. Result: pass. Evidence: 92883 ordered records per target against stable v0.5.0. Scope: trace, edge and route on both backends. Command: cargo run --locked --release --features graphical,test-support --example render_audit -- --profile-workloads. Result: pass. Evidence: audit complete, native and Chromium device audits also completed. Scope: F and G. Command: cargo fmt --all -- --check. Result: fail. Evidence: pre-existing formatting in cursor/art.rs, cursor.rs, combat.rs and starport.rs only. Scope: workspace. Changed src files passed isolated rustfmt checks.
