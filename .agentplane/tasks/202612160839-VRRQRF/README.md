---
id: "202612160839-VRRQRF"
title: "Bound transport and Fremen searches on the old RNG"
result_summary: "Bounded transport and nested Fremen searches while preserving transactional failure and normal draws."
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
  - "Prove termination under controlled constant output, complete fallback at every budget boundary, rectangular origin feasibility, retry rollback, and old replay agreement until fallback."
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T09:35:16.489Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T10:55:24.793Z"
  updated_by: "CODER"
  note: "Controlled tests verify coordinate modes 0–5, five-pass modes 6/7, true empty and visible-only outcomes, scan order, 18,432 rectangle cases, the nested budget, rollback and music redraw 4,096. Sparse/saturated counts and the unchanged native old-stream replay passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 709 library and 81 host tests."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T10:55:26.277Z"
  updated_by: "EVALUATOR"
  note: "Transport and Fremen searches now terminate with one bounded fallback scan."
  evaluated_sha: "47e8d4e2f59f18b22a9b4c9040b087bf35987e17"
  blueprint_digest: "a823c5b9794e4f250f1f7836f3622fea6a9679703e7f56cee7690fb63694505f"
  evidence_refs:
    - ".agentplane/tasks/202612160839-VRRQRF/README.md"
    - ".agentplane/tasks/202612160839-VRRQRF/quality/20261216-105526277-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160839-VRRQRF/quality/20261216-105526277-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160839-VRRQRF/quality/20261216-105526277-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160839-VRRQRF/blueprint/resolved-snapshot.json"
    - "47e8d4e2f59f; controlled draw and 18,432 feasibility cases; native replay; comprehensive local and public verification"
  findings:
    - "Normal coordinate draws and candidate checks remain identical. Sparse row-major fallback bias is measured. Genuine failure preserves the RNG and Palace charge, and the music redraw cap is unchanged."
commit:
  hash: "47e8d4e2f59f18b22a9b4c9040b087bf35987e17"
  message: "🧩 VRRQRF code: bound transport and Fremen coordinate searches"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Bounded search, controlled music, old-stream native replay and full checks passed."
events:
  -
    type: "status"
    at: "2026-12-16T10:42:16.535Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T10:55:24.793Z"
    author: "CODER"
    state: "ok"
    note: "Controlled tests verify coordinate modes 0–5, five-pass modes 6/7, true empty and visible-only outcomes, scan order, 18,432 rectangle cases, the nested budget, rollback and music redraw 4,096. Sparse/saturated counts and the unchanged native old-stream replay passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 709 library and 81 host tests."
  -
    type: "status"
    at: "2026-12-16T10:55:34.750Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Bounded search, controlled music, old-stream native replay and full checks passed."
doc_version: 3
doc_updated_at: "2026-12-16T10:55:34.752Z"
doc_updated_by: "CODER"
description: "Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch."
sections:
  Summary: |-
    Bound transport and Fremen searches on the old RNG

    Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.
  Scope: |-
    - In scope: Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.
    - Out of scope: unrelated refactors not required for "Bound transport and Fremen searches on the old RNG".
  Plan: "Separate the coordinate domain from a bounded random probe and a one-pass fallback. Preserve row order, occupancy, fixed-axis draw behavior and RNG rollback. Use the same bounded probe for Fremen pairs and the off-screen feasibility scan. Keep the old generator for this task."
  Verify Steps: |-
    1. Exercise transport modes 0–5 with a constant draw, last-attempt success, a single remaining cell and an empty domain. Trace draw counts, row-major wrap and scan size. Verify modes 6 and 7 and failures preserve existing commit rules.
    2. Exercise Fremen fallback, its nested probe budget, off-screen feasibility on all 3x3 eligibility sets and rectangular viewports, visible-only failure, empty transport domain and retry rollback.
    3. Compare the native authored replay on the old stream until the first fallback. Inspect distribution on sparse and saturated fixtures. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T10:55:24.793Z — VERIFY — ok

    By: CODER

    Note: Controlled tests verify coordinate modes 0–5, five-pass modes 6/7, true empty and visible-only outcomes, scan order, 18,432 rectangle cases, the nested budget, rollback and music redraw 4,096. Sparse/saturated counts and the unchanged native old-stream replay passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 709 library and 81 host tests.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:53:11.506Z, excerpt_hash=sha256:3a2f36ada3d500f833ad59ca124e110dece3a0fd45524ef0c1b16054fe9ad698

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-VRRQRF/blueprint/resolved-snapshot.json
    - old_digest: a823c5b9794e4f250f1f7836f3622fea6a9679703e7f56cee7690fb63694505f
    - current_digest: a823c5b9794e4f250f1f7836f3622fea6a9679703e7f56cee7690fb63694505f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160839-VRRQRF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160839-VRRQRF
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
    The transport probe and fallback use one coordinate domain. Modes 0–5 preserve packed offsets, fixed axes and eligibility gates. Modes 6 and 7 still use five passes through related buildings. The constant-source tests exercised the 32nd attempt, row wrapping, a completely occupied map, and a successful retry with no committed draws on failure.

    A nested Fremen fixture ran 32 pairs of 32-attempt probes and used exactly 4,096 bytes for at most 2,048 candidate checks. The fallback consumed no bytes and used a single source cell. The mode-four scan covers at most 3,844 positions. Tests exhaust all 18,432 eligibility and rectangular viewport combinations on 3×3 cells and retain the independence of the two sampled axes. Palace and scheduler cases preserve charge, actors and RNG when all eligible cells are visible or the domain is empty. The music restart test allows the 4,096th draw and declines an unchanged selector without publishing audio or random state.

    With 8,192 generated legacy seeds and one eligible edge position, 4,943 searches selected the fallback and all returned the sole legal cell. With adjacent positions 17 and 18, 2,972 used the scan and it selected position 17 each time. Combined placements were 5,593 and 2,599. With a saturated edge, all searches declined and scanned exactly 62 coordinates each. This records the row-major fallback bias while keeping the 32-trial budget. The old-stream native replay checkpoint passed unchanged. A newly tested saturated nearby-building path exposed an old coverage exclusion on its closing brace, which was removed and the suite rerun.
id_source: "generated"
---
## Summary

Bound transport and Fremen searches on the old RNG

Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.

## Scope

- In scope: Preserve candidate predicates, coordinate draw order and rollback. Bound random probes and use deterministic single scans for transport and group origin. Establish feasibility and observe fallback distribution before the generator switch.
- Out of scope: unrelated refactors not required for "Bound transport and Fremen searches on the old RNG".

## Plan

Separate the coordinate domain from a bounded random probe and a one-pass fallback. Preserve row order, occupancy, fixed-axis draw behavior and RNG rollback. Use the same bounded probe for Fremen pairs and the off-screen feasibility scan. Keep the old generator for this task.

## Verify Steps

1. Exercise transport modes 0–5 with a constant draw, last-attempt success, a single remaining cell and an empty domain. Trace draw counts, row-major wrap and scan size. Verify modes 6 and 7 and failures preserve existing commit rules.
2. Exercise Fremen fallback, its nested probe budget, off-screen feasibility on all 3x3 eligibility sets and rectangular viewports, visible-only failure, empty transport domain and retry rollback.
3. Compare the native authored replay on the old stream until the first fallback. Inspect distribution on sparse and saturated fixtures. Run the source checker, workspace, graphical host, ignored extractor, public browser and full local suites.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T10:55:24.793Z — VERIFY — ok

By: CODER

Note: Controlled tests verify coordinate modes 0–5, five-pass modes 6/7, true empty and visible-only outcomes, scan order, 18,432 rectangle cases, the nested budget, rollback and music redraw 4,096. Sparse/saturated counts and the unchanged native old-stream replay passed. Source checker, workspace, graphical host, ignored extractor, public browser and full local suite passed with 709 library and 81 host tests.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T10:53:11.506Z, excerpt_hash=sha256:3a2f36ada3d500f833ad59ca124e110dece3a0fd45524ef0c1b16054fe9ad698

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160839-VRRQRF/blueprint/resolved-snapshot.json
- old_digest: a823c5b9794e4f250f1f7836f3622fea6a9679703e7f56cee7690fb63694505f
- current_digest: a823c5b9794e4f250f1f7836f3622fea6a9679703e7f56cee7690fb63694505f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160839-VRRQRF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160839-VRRQRF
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

The transport probe and fallback use one coordinate domain. Modes 0–5 preserve packed offsets, fixed axes and eligibility gates. Modes 6 and 7 still use five passes through related buildings. The constant-source tests exercised the 32nd attempt, row wrapping, a completely occupied map, and a successful retry with no committed draws on failure.

A nested Fremen fixture ran 32 pairs of 32-attempt probes and used exactly 4,096 bytes for at most 2,048 candidate checks. The fallback consumed no bytes and used a single source cell. The mode-four scan covers at most 3,844 positions. Tests exhaust all 18,432 eligibility and rectangular viewport combinations on 3×3 cells and retain the independence of the two sampled axes. Palace and scheduler cases preserve charge, actors and RNG when all eligible cells are visible or the domain is empty. The music restart test allows the 4,096th draw and declines an unchanged selector without publishing audio or random state.

With 8,192 generated legacy seeds and one eligible edge position, 4,943 searches selected the fallback and all returned the sole legal cell. With adjacent positions 17 and 18, 2,972 used the scan and it selected position 17 each time. Combined placements were 5,593 and 2,599. With a saturated edge, all searches declined and scanned exactly 62 coordinates each. This records the row-major fallback bias while keeping the 32-trial budget. The old-stream native replay checkpoint passed unchanged. A newly tested saturated nearby-building path exposed an old coverage exclusion on its closing brace, which was removed and the suite rerun.
