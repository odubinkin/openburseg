---
id: "202612161232-34PQ6Q"
title: "Package the application icon for macOS, Windows, and Linux"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612161224-M3E9W2"
tags:
  - "code"
verify:
  - "cargo run --locked --offline -p openburseg-source-check"
  - "git diff --check"
  - "python3 tools/test_coverage.py public --offline --browser"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:32:55.837Z"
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
    body: "Start: use the approved PNG for all four platform icon formats and verify the generated application packages."
events:
  -
    type: "status"
    at: "2026-12-16T12:32:56.479Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: use the approved PNG for all four platform icon formats and verify the generated application packages."
doc_version: 3
doc_updated_at: "2026-12-16T12:32:56.479Z"
doc_updated_by: "CODER"
description: "Use the approved PNG as the source for a local macOS app bundle icon, a Windows executable resource, and a Linux desktop entry and icon. Keep packaged outputs separate from source and local game data."
sections:
  Summary: "Package the approved OpenBurseg icon for macOS, Windows, Linux, and the browser from one original PNG."
  Scope: |-
    - Native macOS app bundle with an ICNS resource and bundle metadata.
    - Windows graphical executable with an embedded Explorer icon and embedded window PNG.
    - Linux portable installation tree with a desktop entry and hicolor icon.
    - Browser build with a local PNG favicon and an inventory and smoke check.
    - Local packaging only. Preserve game-data inputs and build dependencies.
  Plan: |-
    1. Add native packaging and resource linking from the existing approved PNG.
    2. Include and verify the favicon in the packaged browser application.
    3. Build and inspect each package locally, run project checks offline, and commit.
  Verify Steps: |-
    1. Run `git diff --check` and `cargo run --locked --offline -p openburseg-source-check` to check the scoped changes and production source.
    2. Run `python3 tools/test_coverage.py public --offline --browser`. Expect the browser to receive the local favicon and the source, native and web checks to pass.
    3. Build the macOS app and verify that its plist, signed bundle, and ICNS resource agree.
    4. Cross-build the Windows executable offline and inspect its PE resource table for the icon group, image, and runtime PNG.
    5. Build the Linux package in an offline local container and verify the desktop entry, executable, and hicolor icon paths.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the packaging implementation commit and rerun the application build and public checks."
  Findings: ""
id_source: "generated"
---
## Summary

Package the approved OpenBurseg icon for macOS, Windows, Linux, and the browser from one original PNG.

## Scope

- Native macOS app bundle with an ICNS resource and bundle metadata.
- Windows graphical executable with an embedded Explorer icon and embedded window PNG.
- Linux portable installation tree with a desktop entry and hicolor icon.
- Browser build with a local PNG favicon and an inventory and smoke check.
- Local packaging only. Preserve game-data inputs and build dependencies.

## Plan

1. Add native packaging and resource linking from the existing approved PNG.
2. Include and verify the favicon in the packaged browser application.
3. Build and inspect each package locally, run project checks offline, and commit.

## Verify Steps

1. Run `git diff --check` and `cargo run --locked --offline -p openburseg-source-check` to check the scoped changes and production source.
2. Run `python3 tools/test_coverage.py public --offline --browser`. Expect the browser to receive the local favicon and the source, native and web checks to pass.
3. Build the macOS app and verify that its plist, signed bundle, and ICNS resource agree.
4. Cross-build the Windows executable offline and inspect its PE resource table for the icon group, image, and runtime PNG.
5. Build the Linux package in an offline local container and verify the desktop entry, executable, and hicolor icon paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the packaging implementation commit and rerun the application build and public checks.

## Findings
