---
id: "202612300441-QM3M4V"
title: "Share campaign target acquisition with multiplayer"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T04:41:57.513Z"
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
    body: "Start: Measure stock campaign targets before sharing observer checks with multiplayer."
events:
  -
    type: "status"
    at: "2026-12-30T04:41:57.939Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Measure stock campaign targets before sharing observer checks with multiplayer."
doc_version: 3
doc_updated_at: "2026-12-30T04:41:57.939Z"
doc_updated_by: "CODER"
description: "Measure stock campaign aircraft acquisition and apply the same target knowledge rules to each network house while preserving campaign behavior and fog filtering."
sections:
  Summary: "Compare actual campaign and network automatic combat targeting."
  Scope: "World visibility, skirmish observation, targeting and regressions. Preserve campaign behavior and client disclosure boundaries."
  Plan: "Establish native campaign acquisition with extracted data, share combat knowledge across modes without changing campaign rules, compare both network seats and run offline regressions."
  Verify Steps: "Run cargo test --offline --lib stock_ornithopter -- --ignored before and after, cargo test --offline with local loopback, cargo check --offline --features graphical --bin openburseg, and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: ""
id_source: "generated"
---
## Summary

Compare actual campaign and network automatic combat targeting.

## Scope

World visibility, skirmish observation, targeting and regressions. Preserve campaign behavior and client disclosure boundaries.

## Plan

Establish native campaign acquisition with extracted data, share combat knowledge across modes without changing campaign rules, compare both network seats and run offline regressions.

## Verify Steps

Run cargo test --offline --lib stock_ornithopter -- --ignored before and after, cargo test --offline with local loopback, cargo check --offline --features graphical --bin openburseg, and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings
