---
id: "202612161224-M3E9W2"
title: "Use the pixel dune artwork as the desktop application icon"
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
  - "cargo run --locked --offline -p openburseg-source-check"
  - "git diff --check"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:24:27.004Z"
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
    body: "Start: convert the approved pixel dune artwork and configure the native window and Dock icon."
events:
  -
    type: "status"
    at: "2026-12-16T12:24:31.244Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: convert the approved pixel dune artwork and configure the native window and Dock icon."
doc_version: 3
doc_updated_at: "2026-12-16T12:24:31.244Z"
doc_updated_by: "CODER"
description: "Convert the approved Sand Horizon ImageGen artwork to a small source-form pixel asset and use it in the native graphics configuration without game data or new dependencies."
sections:
  Summary: "Use the approved pixel-art Sand Horizon image as the OpenBurseg desktop application icon."
  Scope: |-
    - Native graphical startup and its configuration test.
    - The pixel grid and palette derived from the approved, original ImageGen preview.
    - Browser branding, packaging, game assets, and dependency changes are outside this task.
  Plan: |-
    1. Sample the approved preview into a small, visually inspectable palette-indexed raster and derive 16, 32, and 64 pixel RGBA variants.
    2. Set the native window configuration icon and exercise it through the existing native window test.
    3. Validate the visual output at each size, run the public suite and source checks offline, and commit the verified change.
  Verify Steps: |-
    1. Compare the derived 16, 32, and 64 pixel images to the approved preview. Expect the amber sun and two dune ridges over the dark background to remain recognizable in all three.
    2. Run `cargo run --locked --offline -p openburseg-source-check`. Expect source and Rustdoc checks to pass.
    3. Run `python3 tools/test_coverage.py public --offline --browser`. Expect the native configuration test, public provenance checks, Rust suite, and browser smoke checks to pass.
    4. Run `git diff --check`. Expect no whitespace errors and review the scoped diff before committing.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore the previous window icon, then rerun public verification."
  Findings: ""
id_source: "generated"
---
## Summary

Use the approved pixel-art Sand Horizon image as the OpenBurseg desktop application icon.

## Scope

- Native graphical startup and its configuration test.
- The pixel grid and palette derived from the approved, original ImageGen preview.
- Browser branding, packaging, game assets, and dependency changes are outside this task.

## Plan

1. Sample the approved preview into a small, visually inspectable palette-indexed raster and derive 16, 32, and 64 pixel RGBA variants.
2. Set the native window configuration icon and exercise it through the existing native window test.
3. Validate the visual output at each size, run the public suite and source checks offline, and commit the verified change.

## Verify Steps

1. Compare the derived 16, 32, and 64 pixel images to the approved preview. Expect the amber sun and two dune ridges over the dark background to remain recognizable in all three.
2. Run `cargo run --locked --offline -p openburseg-source-check`. Expect source and Rustdoc checks to pass.
3. Run `python3 tools/test_coverage.py public --offline --browser`. Expect the native configuration test, public provenance checks, Rust suite, and browser smoke checks to pass.
4. Run `git diff --check`. Expect no whitespace errors and review the scoped diff before committing.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore the previous window icon, then rerun public verification.

## Findings
