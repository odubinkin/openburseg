---
id: "202612161640-4W1AKH"
title: "Set Windows desktop linker defaults for portable builds"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:40:20.125Z"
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
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-16T16:40:24.135Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-16T16:42:19.274Z"
doc_updated_by: "CODER"
description: "Reserve a 16 MiB stack for the Windows game and extractor and link the LLVM MinGW unwind runtime statically through the standard desktop build."
sections:
  Summary: |-
    Set Windows desktop linker defaults for portable builds

    Reserve a 16 MiB stack for the Windows game and extractor and link the LLVM MinGW unwind runtime statically through the standard desktop build.
  Scope: |-
    - In scope: Reserve a 16 MiB stack for the Windows game and extractor and link the LLVM MinGW unwind runtime statically through the standard desktop build.
    - Out of scope: unrelated refactors not required for "Set Windows desktop linker defaults for portable builds".
  Plan: "Use the Windows build-time module shared by the game and extractor to emit the linker stack reserve and the static linker-driver option for the LLVM MinGW target. Verify the normal desktop entry point without externally supplied stack or static flags. Keep asset packaging, version, and release history outside this task."
  Verify Steps: |-
    1. Run the offline standard desktop packager for x86_64-pc-windows-gnullvm with the existing local compiler, Rust sysroot and offline Cargo cache. Provide no external stack-size or static link flags.
    2. Inspect both PE32+ binaries using llvm-objdump and llvm-readobj. Confirm a 16 MiB stack reserve, no libunwind.dll import, and the existing application icon resources.
    3. Build the host desktop package with the same standard entry point and validate its macOS signature. Check the edited Rust module formatting and git diff whitespace.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    - Observation: The first Windows packager run produced the correct stack reserve, but its PE imports still included libunwind.dll when only the linker driver received -static.
      Impact: A driver-only setting leaves Rust's preselected unwind runtime import in the portable package.
      Resolution: Enable crt-static for the LLVM MinGW target in Cargo configuration and repeat the same offline package and PE checks.
id_source: "generated"
---
## Summary

Set Windows desktop linker defaults for portable builds

Reserve a 16 MiB stack for the Windows game and extractor and link the LLVM MinGW unwind runtime statically through the standard desktop build.

## Scope

- In scope: Reserve a 16 MiB stack for the Windows game and extractor and link the LLVM MinGW unwind runtime statically through the standard desktop build.
- Out of scope: unrelated refactors not required for "Set Windows desktop linker defaults for portable builds".

## Plan

Use the Windows build-time module shared by the game and extractor to emit the linker stack reserve and the static linker-driver option for the LLVM MinGW target. Verify the normal desktop entry point without externally supplied stack or static flags. Keep asset packaging, version, and release history outside this task.

## Verify Steps

1. Run the offline standard desktop packager for x86_64-pc-windows-gnullvm with the existing local compiler, Rust sysroot and offline Cargo cache. Provide no external stack-size or static link flags.
2. Inspect both PE32+ binaries using llvm-objdump and llvm-readobj. Confirm a 16 MiB stack reserve, no libunwind.dll import, and the existing application icon resources.
3. Build the host desktop package with the same standard entry point and validate its macOS signature. Check the edited Rust module formatting and git diff whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

- Observation: The first Windows packager run produced the correct stack reserve, but its PE imports still included libunwind.dll when only the linker driver received -static.
  Impact: A driver-only setting leaves Rust's preselected unwind runtime import in the portable package.
  Resolution: Enable crt-static for the LLVM MinGW target in Cargo configuration and repeat the same offline package and PE checks.
