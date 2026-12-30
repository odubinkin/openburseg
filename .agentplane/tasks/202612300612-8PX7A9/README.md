---
id: "202612300612-8PX7A9"
title: "Restore source quality checks and manual CI runs"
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
  updated_at: "2026-12-30T06:13:23.181Z"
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
    body: "Start: Repair the source validator failures confirmed by GitHub Actions and provide manual dispatch."
events:
  -
    type: "status"
    at: "2026-12-30T06:13:23.606Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Repair the source validator failures confirmed by GitHub Actions and provide manual dispatch."
doc_version: 3
doc_updated_at: "2026-12-30T06:13:23.606Z"
doc_updated_by: "CODER"
description: "Resolve 34 source validator findings, diagnose Actions and enable manual quality checks."
sections:
  Summary: |-
    Restore source quality checks and manual CI runs

    Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.
  Scope: |-
    - In scope: Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.
    - Out of scope: unrelated refactors not required for "Restore source quality checks and manual CI runs".
  Plan: "Inspect failed Actions logs, split parity tests and shorten redundant visibility documentation, complete Rustdoc, enable manual dispatch, and validate locally."
  Verify Steps: |-
    1. Run cargo run --locked --target-dir target/source-check -p openburseg-source-check and expect zero violations.
    2. Check workflow YAML for push, pull_request and workflow_dispatch and run git diff --check.
    3. Run public browser coverage and the CI documentation build. Record environmental limits and test results.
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

Restore source quality checks and manual CI runs

Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.

## Scope

- In scope: Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.
- Out of scope: unrelated refactors not required for "Restore source quality checks and manual CI runs".

## Plan

Inspect failed Actions logs, split parity tests and shorten redundant visibility documentation, complete Rustdoc, enable manual dispatch, and validate locally.

## Verify Steps

1. Run cargo run --locked --target-dir target/source-check -p openburseg-source-check and expect zero violations.
2. Check workflow YAML for push, pull_request and workflow_dispatch and run git diff --check.
3. Run public browser coverage and the CI documentation build. Record environmental limits and test results.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
