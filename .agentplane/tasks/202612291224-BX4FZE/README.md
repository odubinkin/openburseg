---
id: "202612291224-BX4FZE"
title: "Refactoring 08 platform boundaries and parity"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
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
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: establish the pre-08 baseline and track platform qualifications in sequence."
events:
  -
    type: "status"
    at: "2026-12-29T12:24:34.431Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: establish the pre-08 baseline and track platform qualifications in sequence."
doc_version: 3
doc_updated_at: "2026-12-29T12:24:34.431Z"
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
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert affected stage commits in reverse order together with paired JS and Rust changes. Recheck the prior passing gate and keep independent reference tests."
  Findings: ""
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
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert affected stage commits in reverse order together with paired JS and Rust changes. Recheck the prior passing gate and keep independent reference tests.

## Findings
