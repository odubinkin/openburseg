---
id: "202612290604-540TGJ"
title: "Specify shared campaign behavior and ROM-free testing"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T06:04:39.826Z"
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
    author: "DOCS"
    body: "Start: Trace campaign paths and specify parity and ROM provenance checks."
events:
  -
    type: "status"
    at: "2026-12-29T06:04:40.528Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace campaign paths and specify parity and ROM provenance checks."
doc_version: 3
doc_updated_at: "2026-12-29T06:07:18.303Z"
doc_updated_by: "DOCS"
description: "Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md"
sections:
  Summary: |-
    Specify shared campaign behavior and ROM-free testing

    Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md
  Scope: |-
    - In scope: Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md.
    - Out of scope: unrelated refactors not required for "Specify shared campaign behavior and ROM-free testing".
  Plan: "Compare local main and network paths, document shared behavior, migration and provenance in refactoring-06.md, validate and close."
  Verify Steps: "Check local links and cited code against main and network. Confirm explicit exceptions, differential tests, synthetic data and history audit criteria. Run node .agentplane/policy/check-routing.mjs and ap doctor. Review Git scope."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK.
    Command: ap doctor
    Result: pass
    Evidence: zero errors and warnings.
    Scope: docs/specs/refactoring-06.md
    Links: all 23 relative targets exist, including network.md, multiplayer-parity.md and multiplayer-orders-and-audio.md. Reviewed against main 624b6e8 and network 5035cd4.
    Command: python3 -B tools/provenance.py public
    Result: fail
    Evidence: existing src/network/protocol.rs:265 expected Join packet literal. Documented for implementation. Read-only research finding outside docs acceptance. No runtime or private ROM audit performed.
id_source: "generated"
---
## Summary

Specify shared campaign behavior and ROM-free testing

Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md

## Scope

- In scope: Compare network and main, define incremental migration, compatibility and data provenance gates in docs/specs/refactoring-06.md.
- Out of scope: unrelated refactors not required for "Specify shared campaign behavior and ROM-free testing".

## Plan

Compare local main and network paths, document shared behavior, migration and provenance in refactoring-06.md, validate and close.

## Verify Steps

Check local links and cited code against main and network. Confirm explicit exceptions, differential tests, synthetic data and history audit criteria. Run node .agentplane/policy/check-routing.mjs and ap doctor. Review Git scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK.
Command: ap doctor
Result: pass
Evidence: zero errors and warnings.
Scope: docs/specs/refactoring-06.md
Links: all 23 relative targets exist, including network.md, multiplayer-parity.md and multiplayer-orders-and-audio.md. Reviewed against main 624b6e8 and network 5035cd4.
Command: python3 -B tools/provenance.py public
Result: fail
Evidence: existing src/network/protocol.rs:265 expected Join packet literal. Documented for implementation. Read-only research finding outside docs acceptance. No runtime or private ROM audit performed.
