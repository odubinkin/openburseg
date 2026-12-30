---
id: "202612300800-2VTK0R"
title: "Guide first launch and extract local ROMs in browser"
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
  updated_at: "2026-12-30T08:00:47.701Z"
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
    body: "Start: Implement approved desktop and browser onboarding and release instructions."
events:
  -
    type: "status"
    at: "2026-12-30T08:00:49.610Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved desktop and browser onboarding and release instructions."
doc_version: 3
doc_updated_at: "2026-12-30T08:00:49.610Z"
doc_updated_by: "CODER"
description: "Show ROM instructions and errors on desktop and web, preserve hosted packs and document unsigned releases first."
sections:
  Summary: "Guide users through supplying a supported ROM on desktop and web."
  Scope: "Desktop startup, local browser extraction, picker tests and user README."
  Plan: "Guide desktop first run and rejected ROMs, extract local ROMs in WASM after hosted pack fallback, document releases and verify both paths."
  Verify Steps: "Run cargo fmt --all -- --check, cargo test --locked --features graphical --bin openburseg, node --test web/*.test.cjs and a graphical wasm32 build. Check local ROM digests, release filenames and startup paths."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore pack selection."
  Findings: "The release workflow covers three OS families and two architectures."
id_source: "generated"
---
## Summary

Guide users through supplying a supported ROM on desktop and web.

## Scope

Desktop startup, local browser extraction, picker tests and user README.

## Plan

Guide desktop first run and rejected ROMs, extract local ROMs in WASM after hosted pack fallback, document releases and verify both paths.

## Verify Steps

Run cargo fmt --all -- --check, cargo test --locked --features graphical --bin openburseg, node --test web/*.test.cjs and a graphical wasm32 build. Check local ROM digests, release filenames and startup paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore pack selection.

## Findings

The release workflow covers three OS families and two architectures.
