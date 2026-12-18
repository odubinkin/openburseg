---
id: "202612181618-DWF2XC"
title: "Configure own structure attacks and bump OpenBurseg to 0.4.1"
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
  updated_at: "2026-12-18T16:18:57.785Z"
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
    body: "Start: implement approved Controls preference and local 0.4.1 version update."
events:
  -
    type: "status"
    at: "2026-12-18T16:19:03.223Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved Controls preference and local 0.4.1 version update."
doc_version: 3
doc_updated_at: "2026-12-18T16:19:03.223Z"
doc_updated_by: "CODER"
description: "Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only."
sections:
  Summary: |-
    Configure own structure attacks and bump OpenBurseg to 0.4.1

    Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.
  Scope: |-
    - In scope: Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.
    - Out of scope: unrelated refactors not required for "Configure own structure attacks and bump OpenBurseg to 0.4.1".
  Plan: "Release plan: version=0.4.1, tag=none, scope=local Cargo metadata only. Add persistent Attack Own Base control, route blocked friendly attacks to selection and test both settings. No publication."
  Verify Steps: |-
    1. Run cargo test --offline --locked for menu, persistence, default behavior, single and group structure selection and regressions.
    2. Check label fit and package version parity in Cargo.toml and Cargo.lock.
    3. Run git diff --check for whitespace errors.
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

Configure own structure attacks and bump OpenBurseg to 0.4.1

Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.

## Scope

- In scope: Persist an Allow/Block control defaulting to Allow. Select owned buildings instead of attacking when blocked for single and grouped units. Update local package version only.
- Out of scope: unrelated refactors not required for "Configure own structure attacks and bump OpenBurseg to 0.4.1".

## Plan

Release plan: version=0.4.1, tag=none, scope=local Cargo metadata only. Add persistent Attack Own Base control, route blocked friendly attacks to selection and test both settings. No publication.

## Verify Steps

1. Run cargo test --offline --locked for menu, persistence, default behavior, single and group structure selection and regressions.
2. Check label fit and package version parity in Cargo.toml and Cargo.lock.
3. Run git diff --check for whitespace errors.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
