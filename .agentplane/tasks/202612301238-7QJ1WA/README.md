---
id: "202612301238-7QJ1WA"
title: "Evaluate terrain culling and atlas lookup costs"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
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
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions."
events:
  -
    type: "status"
    at: "2026-12-30T12:38:46.242Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Evaluate F and G independently, reprofile for K and review L. Report the combined release comparison, run the complete test suite only at the end and fix regressions."
doc_version: 3
doc_updated_at: "2026-12-30T12:38:46.242Z"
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
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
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
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
