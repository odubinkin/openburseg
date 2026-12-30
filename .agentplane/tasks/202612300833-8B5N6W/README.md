---
id: "202612300833-8B5N6W"
title: "Sharpen desktop ROM prompt text"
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
  updated_at: "2026-12-30T08:33:45.167Z"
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
    body: "Start: Compare and improve native prompt typography without replacing the font."
events:
  -
    type: "status"
    at: "2026-12-30T08:33:45.548Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare and improve native prompt typography without replacing the font."
doc_version: 3
doc_updated_at: "2026-12-30T08:33:45.548Z"
doc_updated_by: "CODER"
description: "Improve built-in font readability in the native ROM prompt using pixel-aligned text without new dependencies."
sections:
  Summary: "Sharpen native ROM dialog text at normal and high DPI."
  Scope: "Native ROM prompt typography only. Keep existing font and dependencies."
  Plan: "Compare raster sizes for the built-in font, align native prompt text to physical pixels and verify the result."
  Verify Steps: "Compare local before and after renders at normal and high DPI. Check error text and hashes. Run graphical host tests, rustfmt on the edited file and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the typography commit."
  Findings: "Fractional glyph advances and linear filtering soften the built-in pixel font."
id_source: "generated"
---
## Summary

Sharpen native ROM dialog text at normal and high DPI.

## Scope

Native ROM prompt typography only. Keep existing font and dependencies.

## Plan

Compare raster sizes for the built-in font, align native prompt text to physical pixels and verify the result.

## Verify Steps

Compare local before and after renders at normal and high DPI. Check error text and hashes. Run graphical host tests, rustfmt on the edited file and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the typography commit.

## Findings

Fractional glyph advances and linear filtering soften the built-in pixel font.
