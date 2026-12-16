---
id: "202612160734-WHAK4X"
title: "Benchmark table and floating-point geometry"
result_summary: "Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "research"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T07:34:52.352Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T07:37:25.968Z"
  updated_by: "CODER"
  note: "Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T07:37:15.820Z"
  updated_by: "EVALUATOR"
  note: "Warm release measurements compare all requested primitives and the combined path on Apple M1 native and WASM."
  evaluated_sha: "a0bb3e95aaf9dac5d010c61316dbc53bbd8ba5e7"
  blueprint_digest: "46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8"
  evidence_refs:
    - ".agentplane/tasks/202612160734-WHAK4X/README.md"
    - ".agentplane/tasks/202612160734-WHAK4X/quality/20261216-073715820-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160734-WHAK4X/quality/20261216-073715820-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160734-WHAK4X/quality/20261216-073715820-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160734-WHAK4X/blueprint/resolved-snapshot.json"
    - "target/geometry-math-bench/summary.md"
  findings:
    - "Nine rotated repeats on two synthetic input distributions show consistent performance rankings. Timing and numerical parity are reported separately, and the harness contains no embedded reference tables."
commit:
  hash: "bac09f0448f4b65d0331d5eb5048ea406ed6cbcd"
  message: "🧩 WHAK4X research: record native and browser geometry benchmark results"
comments:
  -
    author: "CODER"
    body: "Start: measure geometry kernels in an isolated release harness."
  -
    author: "CODER"
    body: "Verified: Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T07:34:52.967Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: measure geometry kernels in an isolated release harness."
  -
    type: "verify"
    at: "2026-12-16T07:37:15.059Z"
    author: "CODER"
    state: "ok"
    note: "Native, Node WASM and Chromium WASM each returned 180 timing samples with identical corresponding checksums. Exact binary-search parity and generated/direct component parity passed. Baseline matches engine operations by source inspection. Application, tests and specs have no diff."
  -
    type: "verify"
    at: "2026-12-16T07:37:25.968Z"
    author: "CODER"
    state: "ok"
    note: "Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly"
  -
    type: "status"
    at: "2026-12-16T07:37:26.107Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T07:37:26.107Z"
doc_updated_by: "CODER"
description: "Measure Rust angle and movement arithmetic on native and WASM with a temporary data-free harness in target; report comparative timings and limitations."
sections:
  Summary: |-
    Benchmark table and floating-point geometry

    Measure Rust angle and movement arithmetic on native and WASM with a temporary data-free harness in target; report comparative timings and limitations.
  Scope: "Ignored target/geometry-math-bench and task metadata only. Benchmark native and locally available WASM, with authored inputs and runtime-loaded reference tables. Do not change application, tests or specification."
  Plan: "Build an isolated release microbenchmark, compare current bearing and movement components with direct floating-point variants and generated lookup, verify outputs and report timing spread."
  Verify Steps: "Check independently implemented reference kernels against engine source, assert identical output for exact optimizations, record nine rotated warm runs for native and WASM if available, report medians and spread, and confirm unchanged application and test tree."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T07:37:15.059Z — VERIFY — ok

    By: CODER

    Note: Native, Node WASM and Chromium WASM each returned 180 timing samples with identical corresponding checksums. Exact binary-search parity and generated/direct component parity passed. Baseline matches engine operations by source inspection. Application, tests and specs have no diff.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T07:37:14.789Z, excerpt_hash=sha256:64ddf1f4ff96480874b73e830f6049ab616af7f9e90f3f1122711470d8dbda3c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160734-WHAK4X/blueprint/resolved-snapshot.json
    - old_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
    - current_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160734-WHAK4X

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160734-WHAK4X
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T07:37:25.968Z — VERIFY — ok

    By: CODER

    Note: Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T07:37:15.112Z, excerpt_hash=sha256:64ddf1f4ff96480874b73e830f6049ab616af7f9e90f3f1122711470d8dbda3c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160734-WHAK4X/blueprint/resolved-snapshot.json
    - old_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
    - current_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160734-WHAK4X

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160734-WHAK4X --result verified-202612160734-WHAK4X --commit bac09f0448f4b65d0331d5eb5048ea406ed6cbcd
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
  Findings: "Apple M1, Rust 1.91.0 at opt-level 3, Chromium 160 and Node 26.13.0. Uniform inputs, native / Chromium median ns per input: linear angle 11.50 / 15.51, atan2 25.47 / 29.98, binary angle 4.30 / 6.68, current components 0.39 / 0.60, sin_cos 8.86 / 28.90, generated lookup 0.45 / 0.60. Combined current 12.48 / 17.39, direct float 34.83 / 63.01, hybrid 25.86 / 30.80. Mixed axis/diagonal inputs confirmed the ranking. Results are local warmed synthetic microbenchmarks and do not measure game frame cost. Raw measurements and the harness are kept under ignored target/geometry-math-bench."
extensions:
  implementation_commit:
    hash: "a0bb3e95aaf9dac5d010c61316dbc53bbd8ba5e7"
    message: "🧩 WHAK4X task: persist canonical task artifacts"
id_source: "generated"
---
## Summary

Benchmark table and floating-point geometry

Measure Rust angle and movement arithmetic on native and WASM with a temporary data-free harness in target; report comparative timings and limitations.

## Scope

Ignored target/geometry-math-bench and task metadata only. Benchmark native and locally available WASM, with authored inputs and runtime-loaded reference tables. Do not change application, tests or specification.

## Plan

Build an isolated release microbenchmark, compare current bearing and movement components with direct floating-point variants and generated lookup, verify outputs and report timing spread.

## Verify Steps

Check independently implemented reference kernels against engine source, assert identical output for exact optimizations, record nine rotated warm runs for native and WASM if available, report medians and spread, and confirm unchanged application and test tree.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T07:37:15.059Z — VERIFY — ok

By: CODER

Note: Native, Node WASM and Chromium WASM each returned 180 timing samples with identical corresponding checksums. Exact binary-search parity and generated/direct component parity passed. Baseline matches engine operations by source inspection. Application, tests and specs have no diff.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T07:37:14.789Z, excerpt_hash=sha256:64ddf1f4ff96480874b73e830f6049ab616af7f9e90f3f1122711470d8dbda3c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160734-WHAK4X/blueprint/resolved-snapshot.json
- old_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
- current_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160734-WHAK4X

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160734-WHAK4X
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T07:37:25.968Z — VERIFY — ok

By: CODER

Note: Benchmarked table search and floating-point geometry on Apple M1 native and Chromium WebAssembly
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T07:37:15.112Z, excerpt_hash=sha256:64ddf1f4ff96480874b73e830f6049ab616af7f9e90f3f1122711470d8dbda3c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160734-WHAK4X/blueprint/resolved-snapshot.json
- old_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
- current_digest: 46a0d09a2a44a171ed856c1f6dd1464c60cbd5c16becc66eb0627c3cd05238f8
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160734-WHAK4X

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160734-WHAK4X --result verified-202612160734-WHAK4X --commit bac09f0448f4b65d0331d5eb5048ea406ed6cbcd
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

Apple M1, Rust 1.91.0 at opt-level 3, Chromium 160 and Node 26.13.0. Uniform inputs, native / Chromium median ns per input: linear angle 11.50 / 15.51, atan2 25.47 / 29.98, binary angle 4.30 / 6.68, current components 0.39 / 0.60, sin_cos 8.86 / 28.90, generated lookup 0.45 / 0.60. Combined current 12.48 / 17.39, direct float 34.83 / 63.01, hybrid 25.86 / 30.80. Mixed axis/diagonal inputs confirmed the ranking. Results are local warmed synthetic microbenchmarks and do not measure game frame cost. Raw measurements and the harness are kept under ignored target/geometry-math-bench.
