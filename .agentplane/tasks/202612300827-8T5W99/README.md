---
id: "202612300827-8T5W99"
title: "Unify ROM selection with native dialogs and browser drops"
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
  updated_at: "2026-12-30T08:27:55.281Z"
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
    body: "Start: Implement approved native dialog, web drop handling and matching ROM prompts."
events:
  -
    type: "status"
    at: "2026-12-30T08:27:55.736Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved native dialog, web drop handling and matching ROM prompts."
doc_version: 3
doc_updated_at: "2026-12-30T08:27:55.736Z"
doc_updated_by: "CODER"
description: "Match ROM onboarding on desktop and web, support picker and drag and drop on both, show MD5 instead of SHA-1."
sections:
  Summary: "Offer file selection and drops in both ROM prompts."
  Scope: "Graphical native builds, browser onboarding, ROM digests, tests and documentation."
  Plan: "Add native file selection and browser drops, align both prompts, replace SHA-1 with MD5, update instructions and verify."
  Verify Steps: "Build the native graphical host and web distribution, run native graphical tests and node --test web/*.test.cjs. Check picker, drop, retry, matching screenshots and MD5 against local ROM. Check formatting for changed Rust files."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore the previous prompts."
  Findings: "The browser loader installs a global drop handler. Intercept file drops before it reads them."
id_source: "generated"
---
## Summary

Offer file selection and drops in both ROM prompts.

## Scope

Graphical native builds, browser onboarding, ROM digests, tests and documentation.

## Plan

Add native file selection and browser drops, align both prompts, replace SHA-1 with MD5, update instructions and verify.

## Verify Steps

Build the native graphical host and web distribution, run native graphical tests and node --test web/*.test.cjs. Check picker, drop, retry, matching screenshots and MD5 against local ROM. Check formatting for changed Rust files.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore the previous prompts.

## Findings

The browser loader installs a global drop handler. Intercept file drops before it reads them.
