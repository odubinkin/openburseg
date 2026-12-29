---
id: "202612291423-BWCW0C"
title: "Compare final house statistics with animated campaign bars"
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
  updated_at: "2026-12-29T14:24:09.775Z"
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
    body: "Start: implement terminal house statistics and campaign bar animation."
events:
  -
    type: "status"
    at: "2026-12-29T14:24:10.179Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement terminal house statistics and campaign bar animation."
doc_version: 3
doc_updated_at: "2026-12-29T14:24:10.179Z"
doc_updated_by: "CODER"
description: "Send house totals only at match end and present campaign-style animated statistics for all active houses including bots."
sections:
  Summary: "Compare two or three houses on the network results screen."
  Scope: "Network schema, match totals, statistics rendering, popup integration and tests."
  Plan: "Replicate validated totals only on match completion, animate campaign tile bars grouped by metric, preserve popup and test multiplayer lifecycle."
  Verify Steps: "Run cargo test --offline, cargo build --offline --features graphical, cargo test --offline --features graphical --bin openburseg multiplayer_input and git diff --check. Check pre-result privacy, final replication, two and three houses and replay."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit together on all peers."
  Findings: "The approved plan permits the terminal protocol change. No external relay is required."
id_source: "generated"
---
## Summary

Compare two or three houses on the network results screen.

## Scope

Network schema, match totals, statistics rendering, popup integration and tests.

## Plan

Replicate validated totals only on match completion, animate campaign tile bars grouped by metric, preserve popup and test multiplayer lifecycle.

## Verify Steps

Run cargo test --offline, cargo build --offline --features graphical, cargo test --offline --features graphical --bin openburseg multiplayer_input and git diff --check. Check pre-result privacy, final replication, two and three houses and replay.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit together on all peers.

## Findings

The approved plan permits the terminal protocol change. No external relay is required.
