---
id: "202612160839-P6N2RD"
title: "Measure and replace the bearing threshold search"
result_summary: "Replaced the linear bearing threshold lookup with an exact measured partition search."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160839-7293RT"
tags:
  - "code"
  - "refactoring-02"
verify:
  - "Check invented threshold boundaries and native replay agreement. Measure the bearing kernels separately and run the existing WASM checks."
  - "python3 tools/test_coverage.py public --offline --browser"
  - "python3 tools/test_coverage.py full --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:30:49.800Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T09:45:06.734Z"
  updated_by: "CODER"
  note: "32,513 native geometry cases match the preceding revision, threshold edge and native replay tests pass. Nine warmed runs per kernel and target retained equal checksums. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed; the full instrumented run covered 686 library and 81 host tests."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T09:45:07.237Z"
  updated_by: "EVALUATOR"
  note: "Exact threshold partition passed the complete acceptance suite."
  evaluated_sha: "febe061d9262e610b06205c9d56ca2f867b734bb"
  blueprint_digest: "b03921dbda850e7a3e7dafd0464e32bf13bc4fdb029f500c4ec58e2bf0a33b96"
  evidence_refs:
    - ".agentplane/tasks/202612160839-P6N2RD/README.md"
    - ".agentplane/tasks/202612160839-P6N2RD/quality/20261216-094507237-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-P6N2RD/quality/20261216-094507237-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-P6N2RD/quality/20261216-094507237-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-P6N2RD/blueprint/resolved-snapshot.json"
    - "febe061, native replay and 32,513 geometry comparisons, warmed kernel report in Findings, and full browser smoke"
  findings:
    - "Uniform bearing kernels improved; mixed combined native spreads overlap and no mission speedup is asserted. Only the threshold lookup changed and tests use independently authored thresholds."
commit:
  hash: "febe061d9262e610b06205c9d56ca2f867b734bb"
  message: "🧩 P6N2RD code: partition the descending bearing thresholds"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Exact threshold lookup, native checkpoints, warmed release kernels and full public/local checks passed."
events:
  -
    type: "status"
    at: "2026-12-16T09:36:49.368Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T09:45:06.734Z"
    author: "CODER"
    state: "ok"
    note: "32,513 native geometry cases match the preceding revision, threshold edge and native replay tests pass. Nine warmed runs per kernel and target retained equal checksums. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed; the full instrumented run covered 686 library and 81 host tests."
  -
    type: "status"
    at: "2026-12-16T09:45:10.056Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Exact threshold lookup, native checkpoints, warmed release kernels and full public/local checks passed."
doc_version: 3
doc_updated_at: "2026-12-16T09:45:10.057Z"
doc_updated_by: "CODER"
description: "Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay."
sections:
  Summary: |-
    Measure and replace the bearing threshold search

    Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.
  Scope: |-
    - In scope: Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.
    - Out of scope: unrelated refactors not required for "Measure and replace the bearing threshold search".
  Plan: "Replace the single linear threshold search with partition_point. Keep externally loaded components and displacement unchanged. Add an independent linear reference for synthetic threshold boundaries. Run native replay, existing browser checks and isolated measurements."
  Verify Steps: |-
    1. Compare bearing against the original linear selection at equality and one below and above each invented threshold, using the unchanged axis reflection. Include zero, axes and diagonals. Verify the native mission checkpoints remain identical.
    2. Reproduce the existing alternated isolated kernels with local tables. Record warmed bearing and bearing-plus-displacement results separately, with spread and identical checksums within each target. The existing browser tools cover the WASM build and runtime.
    3. Run the source checker, workspace, graphical host, public browser, ignored extractor and full local checks. Review the targeted diff and local provenance before closure.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T09:45:06.734Z — VERIFY — ok

    By: CODER

    Note: 32,513 native geometry cases match the preceding revision, threshold edge and native replay tests pass. Nine warmed runs per kernel and target retained equal checksums. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed; the full instrumented run covered 686 library and 81 host tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:40:27.587Z, excerpt_hash=sha256:d3e268e9b260a6af0cb47cb4c7278d16c5838244b5ee67c49064d7413957988a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-P6N2RD/blueprint/resolved-snapshot.json
    - old_digest: b03921dbda850e7a3e7dafd0464e32bf13bc4fdb029f500c4ec58e2bf0a33b96
    - current_digest: b03921dbda850e7a3e7dafd0464e32bf13bc4fdb029f500c4ec58e2bf0a33b96
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-P6N2RD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-P6N2RD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    The only gameplay change is selecting the first eligible descending threshold with partition_point. The existing local verifier linked separately against the parent and candidate release libraries. Each passed 32513 bearing and scalar displacement cases, including full small-cell deltas. The new ordinary unit test uses 32 invented thresholds and checks one below, equality, and one above in both reflected quadrants. Native replay checkpoints agreed.

    Re-ran the existing isolated Rust 1.91 probes on Apple M1 and Headless Chromium 160.0.8195.19. Each kernel used two warm-up batches and nine alternated batches of 384 passes through 8192 authored inputs. Uniform native bearing medians were 11.20 and 4.30 ns, with ranges 11.08–13.52 and 4.29–4.58. Uniform Chromium medians were 15.45 and 6.52 ns, with ranges 15.00–15.93 and 6.52–6.74. Mixed native medians were 6.38 and 3.84 ns. Mixed Chromium medians were 8.71 and 5.66 ns. Checksums matched within each target for both bearing and movement kernels.

    Uniform bearing plus displacement medians were 12.71 and 7.80 ns on native and 17.20 and 10.94 ns in Chromium. The mixed combined native ranges overlapped at 7.45–8.10 and 7.12–8.97 ns, with medians 7.47 and 7.20 ns. The mixed Chromium medians were 9.82 and 9.76 ns. These are isolated operation measurements. The test made no mission or presentation timing claim. All loaded movement bytes remained local and transient.
id_source: "generated"
---
## Summary

Measure and replace the bearing threshold search

Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.

## Scope

- In scope: Change only the descending threshold search to partition_point. Preserve external sine and cosine and existing displacement arithmetic. Check invented threshold boundaries and run isolated alternated kernels and deterministic replay.
- Out of scope: unrelated refactors not required for "Measure and replace the bearing threshold search".

## Plan

Replace the single linear threshold search with partition_point. Keep externally loaded components and displacement unchanged. Add an independent linear reference for synthetic threshold boundaries. Run native replay, existing browser checks and isolated measurements.

## Verify Steps

1. Compare bearing against the original linear selection at equality and one below and above each invented threshold, using the unchanged axis reflection. Include zero, axes and diagonals. Verify the native mission checkpoints remain identical.
2. Reproduce the existing alternated isolated kernels with local tables. Record warmed bearing and bearing-plus-displacement results separately, with spread and identical checksums within each target. The existing browser tools cover the WASM build and runtime.
3. Run the source checker, workspace, graphical host, public browser, ignored extractor and full local checks. Review the targeted diff and local provenance before closure.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T09:45:06.734Z — VERIFY — ok

By: CODER

Note: 32,513 native geometry cases match the preceding revision, threshold edge and native replay tests pass. Nine warmed runs per kernel and target retained equal checksums. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed; the full instrumented run covered 686 library and 81 host tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T09:40:27.587Z, excerpt_hash=sha256:d3e268e9b260a6af0cb47cb4c7278d16c5838244b5ee67c49064d7413957988a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-P6N2RD/blueprint/resolved-snapshot.json
- old_digest: b03921dbda850e7a3e7dafd0464e32bf13bc4fdb029f500c4ec58e2bf0a33b96
- current_digest: b03921dbda850e7a3e7dafd0464e32bf13bc4fdb029f500c4ec58e2bf0a33b96
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-P6N2RD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-P6N2RD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The only gameplay change is selecting the first eligible descending threshold with partition_point. The existing local verifier linked separately against the parent and candidate release libraries. Each passed 32513 bearing and scalar displacement cases, including full small-cell deltas. The new ordinary unit test uses 32 invented thresholds and checks one below, equality, and one above in both reflected quadrants. Native replay checkpoints agreed.

Re-ran the existing isolated Rust 1.91 probes on Apple M1 and Headless Chromium 160.0.8195.19. Each kernel used two warm-up batches and nine alternated batches of 384 passes through 8192 authored inputs. Uniform native bearing medians were 11.20 and 4.30 ns, with ranges 11.08–13.52 and 4.29–4.58. Uniform Chromium medians were 15.45 and 6.52 ns, with ranges 15.00–15.93 and 6.52–6.74. Mixed native medians were 6.38 and 3.84 ns. Mixed Chromium medians were 8.71 and 5.66 ns. Checksums matched within each target for both bearing and movement kernels.

Uniform bearing plus displacement medians were 12.71 and 7.80 ns on native and 17.20 and 10.94 ns in Chromium. The mixed combined native ranges overlapped at 7.45–8.10 and 7.12–8.97 ns, with medians 7.47 and 7.20 ns. The mixed Chromium medians were 9.82 and 9.76 ns. These are isolated operation measurements. The test made no mission or presentation timing claim. All loaded movement bytes remained local and transient.
