---
id: "202612291327-PKPCYQ"
title: "Revise multiplayer lobby, options and match results"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T13:27:16.313Z"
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
    body: "Start: implement approved multiplayer and main menu changes."
events:
  -
    type: "status"
    at: "2026-12-29T13:27:21.499Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement approved multiplayer and main menu changes."
doc_version: 3
doc_updated_at: "2026-12-29T13:27:21.499Z"
doc_updated_by: "CODER"
description: "Separate internet and LAN entry, copy connection details, share options and campaign results UI with live multiplayer."
sections:
  Summary: "Improve multiplayer menus and main menu options."
  Scope: "Rust menu, presentation, host input, clipboard, settings and tests."
  Plan: "Split connection modes, replace invitation with copy icons, share Options with context restrictions, render match results with popup, test offline."
  Verify Steps: "Run cargo test --offline, cargo build --offline, git diff --check and inspect menu transitions and live simulation flow."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore prior menus."
  Findings: "No external relay connection planned."
id_source: "generated"
---
## Summary

Improve multiplayer menus and main menu options.

## Scope

Rust menu, presentation, host input, clipboard, settings and tests.

## Plan

Split connection modes, replace invitation with copy icons, share Options with context restrictions, render match results with popup, test offline.

## Verify Steps

Run cargo test --offline, cargo build --offline, git diff --check and inspect menu transitions and live simulation flow.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore prior menus.

## Findings

No external relay connection planned.
