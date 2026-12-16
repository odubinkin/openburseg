---
id: "202612161640-4W1AKH"
title: "Set Windows desktop linker defaults for portable builds"
result_summary: "verified-202612161640-4W1AKH"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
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
  state: "ok"
  updated_at: "2026-12-16T16:43:51.422Z"
  updated_by: "CODER"
  note: "verified-202612161640-4W1AKH"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T16:43:37.699Z"
  updated_by: "EVALUATOR"
  note: "Standard Windows and macOS packaging succeeds using repository linker defaults"
  evaluated_sha: "2418d365ce12f7a2dfe5d9f0232d5932e9fcfd87"
  blueprint_digest: "0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c"
  evidence_refs:
    - ".agentplane/tasks/202612161640-4W1AKH/README.md"
    - ".agentplane/tasks/202612161640-4W1AKH/quality/20261216-164337699-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161640-4W1AKH/quality/20261216-164337699-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161640-4W1AKH/quality/20261216-164337699-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161640-4W1AKH/blueprint/resolved-snapshot.json"
    - "branding/windows_resources.rs"
    - ".cargo/config.toml"
    - "target/4W1AKH/windows-verification.log"
  findings:
    - "Both Windows executables retain their icons and reserve 16 MiB; PE import inspection found only system DLLs."
    - "The macOS arm64 desktop bundle passed strict deep signature verification."
commit:
  hash: "10d64da5b1b16926ffe9e683de3b86d555e43ca1"
  message: "🧩 4W1AKH task: record Windows linker checks"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612161640-4W1AKH. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T16:40:24.135Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T16:43:29.739Z"
    author: "CODER"
    state: "ok"
    note: "The standard offline desktop packager produced both x86_64 Windows PE32+ binaries using only the external toolchain and sysroot settings. LLVM inspection confirmed a 16 MiB stack, system DLL imports only, and both Windows icon resources. The macOS arm64 package passed strict deep signature verification. Targeted rustfmt, git diff --check, policy routing, and AgentPlane doctor passed."
  -
    type: "verify"
    at: "2026-12-16T16:43:51.422Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612161640-4W1AKH"
  -
    type: "status"
    at: "2026-12-16T16:43:51.549Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612161640-4W1AKH. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T16:43:51.550Z"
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
    ### 2026-12-16T16:43:29.739Z — VERIFY — ok

    By: CODER

    Note: The standard offline desktop packager produced both x86_64 Windows PE32+ binaries using only the external toolchain and sysroot settings. LLVM inspection confirmed a 16 MiB stack, system DLL imports only, and both Windows icon resources. The macOS arm64 package passed strict deep signature verification. Targeted rustfmt, git diff --check, policy routing, and AgentPlane doctor passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:42:19.274Z, excerpt_hash=sha256:e2add758113b4f170e8eb3d1ac413acb1a8dd1e58f40f087c0e52d76fe2ed133

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161640-4W1AKH/blueprint/resolved-snapshot.json
    - old_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
    - current_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161640-4W1AKH

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161640-4W1AKH
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T16:43:51.422Z — VERIFY — ok

    By: CODER

    Note: verified-202612161640-4W1AKH
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:43:29.794Z, excerpt_hash=sha256:e2add758113b4f170e8eb3d1ac413acb1a8dd1e58f40f087c0e52d76fe2ed133

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161640-4W1AKH/blueprint/resolved-snapshot.json
    - old_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
    - current_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161640-4W1AKH

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161640-4W1AKH --result verified-202612161640-4W1AKH --commit 10d64da5b1b16926ffe9e683de3b86d555e43ca1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    - Observation: The first Windows packager run produced the correct stack reserve, but its PE imports still included libunwind.dll when only the linker driver received -static.
      Impact: A driver-only setting leaves Rust's preselected unwind runtime import in the portable package.
      Resolution: Enable crt-static for the LLVM MinGW target in Cargo configuration and repeat the same offline package and PE checks.
extensions:
  implementation_commit:
    hash: "2418d365ce12f7a2dfe5d9f0232d5932e9fcfd87"
    message: "🛠 4W1AKH code: configure portable Windows linker defaults"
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
### 2026-12-16T16:43:29.739Z — VERIFY — ok

By: CODER

Note: The standard offline desktop packager produced both x86_64 Windows PE32+ binaries using only the external toolchain and sysroot settings. LLVM inspection confirmed a 16 MiB stack, system DLL imports only, and both Windows icon resources. The macOS arm64 package passed strict deep signature verification. Targeted rustfmt, git diff --check, policy routing, and AgentPlane doctor passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:42:19.274Z, excerpt_hash=sha256:e2add758113b4f170e8eb3d1ac413acb1a8dd1e58f40f087c0e52d76fe2ed133

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161640-4W1AKH/blueprint/resolved-snapshot.json
- old_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
- current_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161640-4W1AKH

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161640-4W1AKH
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T16:43:51.422Z — VERIFY — ok

By: CODER

Note: verified-202612161640-4W1AKH
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:43:29.794Z, excerpt_hash=sha256:e2add758113b4f170e8eb3d1ac413acb1a8dd1e58f40f087c0e52d76fe2ed133

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161640-4W1AKH/blueprint/resolved-snapshot.json
- old_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
- current_digest: 0541403392ca2e06282d8dd4b5a92d5d283f78761520c683474ae060a214c46c
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161640-4W1AKH

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161640-4W1AKH --result verified-202612161640-4W1AKH --commit 10d64da5b1b16926ffe9e683de3b86d555e43ca1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

- Observation: The first Windows packager run produced the correct stack reserve, but its PE imports still included libunwind.dll when only the linker driver received -static.
  Impact: A driver-only setting leaves Rust's preselected unwind runtime import in the portable package.
  Resolution: Enable crt-static for the LLVM MinGW target in Cargo configuration and repeat the same offline package and PE checks.
