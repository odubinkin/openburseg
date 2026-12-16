---
id: "202612161232-34PQ6Q"
title: "Package the application icon for macOS, Windows, and Linux"
result_summary: "Package OpenBurseg icons for macOS, Windows, Linux, and web"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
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
  state: "ok"
  updated_at: "2026-12-16T12:38:28.027Z"
  updated_by: "CODER"
  note: "Package OpenBurseg icons for macOS, Windows, Linux, and web"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T12:38:18.787Z"
  updated_by: "EVALUATOR"
  note: "All four distribution surfaces use the original PNG and the produced packages match their platform icon contracts."
  evaluated_sha: "80bebeedd7dce26184cc940c1cea022b0fd7c706"
  blueprint_digest: "1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62"
  evidence_refs:
    - ".agentplane/tasks/202612161232-34PQ6Q/README.md"
    - ".agentplane/tasks/202612161232-34PQ6Q/quality/20261216-123818787-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161232-34PQ6Q/quality/20261216-123818787-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161232-34PQ6Q/quality/20261216-123818787-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161232-34PQ6Q/blueprint/resolved-snapshot.json"
    - "80bebeedd7dce26184cc940c1cea022b0fd7c706"
    - "target/package-34PQ6Q-public.log"
    - "target/package-34PQ6Q-windows-resources.log"
    - "target/desktop/OpenBurseg.app/Contents/Info.plist"
    - "target/desktop/OpenBurseg-linux/share/applications/openburseg.desktop"
  findings:
    - "The macOS bundle signature and ICNS metadata are valid, Windows PE resources contain the matching PNG, the Linux desktop entry matches its installed icon, and Chromium decoded the packaged favicon."
commit:
  hash: "80bebeedd7dce26184cc940c1cea022b0fd7c706"
  message: "🧩 34PQ6Q code: package native application and browser icons"
comments:
  -
    author: "CODER"
    body: "Start: use the approved PNG for all four platform icon formats and verify the generated application packages."
  -
    author: "CODER"
    body: "Verified: each platform package contains the approved icon in its native format and the browser smoke check decodes the local favicon."
events:
  -
    type: "status"
    at: "2026-12-16T12:32:56.479Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: use the approved PNG for all four platform icon formats and verify the generated application packages."
  -
    type: "verify"
    at: "2026-12-16T12:37:56.720Z"
    author: "CODER"
    state: "ok"
    note: |-
      Command: git diff --check
      Result: pass
      Evidence: no whitespace errors.
      Scope: native and web packaging changes.

      Command: cargo run --locked --offline -p openburseg-source-check
      Result: pass
      Evidence: 660 project paths and 241 production Rust files checked.
      Scope: source inventory and Rustdoc requirements.

      Command: python3 tools/test_coverage.py public --offline --browser
      Result: pass
      Evidence: native tests, provenance, and Chromium smoke passed. Chromium decoded the shipped local favicon as a 64 by 64 image. See target/package-34PQ6Q-public.log.
      Scope: application startup, web compatibility, favicon, and data-free web inventory.

      Command: python3 tools/build_desktop.py
      Result: pass
      Evidence: Apple Silicon OpenBurseg.app built; plutil validated Info.plist, codesign verified the bundle, OpenBurseg.icns was identified, and the native executable started and handled missing game data normally.
      Scope: macOS Finder and Dock icon and packaged native launch.

      Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm
      Result: pass
      Evidence: built offline with the existing LLVM MinGW toolchain and target sysroot. llvm-readobj --coff-resources found ICON, GROUP_ICON and RCDATA entries. Both image entries contain the approved PNG bytes. See target/package-34PQ6Q-windows-resources.log.
      Scope: x86-64 Windows PE resources. The Windows UI was not run on macOS.

      Command: python3 tools/build_desktop.py
      Result: pass
      Evidence: the existing Linux ARM64 build container used --pull=never and --network none; the package contains an executable ELF and correctly matched desktop entry and hicolor asset.
      Scope: Linux package assembly and desktop integration paths.

      Command: python3 tools/build_web.py --output target/openburseg-web-34PQ6Q
      Result: pass
      Evidence: packaged favicon matches the approved PNG byte for byte.
      Scope: reusable local web build.
  -
    type: "verify"
    at: "2026-12-16T12:38:28.027Z"
    author: "CODER"
    state: "ok"
    note: "Package OpenBurseg icons for macOS, Windows, Linux, and web"
  -
    type: "status"
    at: "2026-12-16T12:38:28.120Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: each platform package contains the approved icon in its native format and the browser smoke check decodes the local favicon."
doc_version: 3
doc_updated_at: "2026-12-16T12:38:28.121Z"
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
    ### 2026-12-16T12:37:56.720Z — VERIFY — ok

    By: CODER

    Note: Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: native and web packaging changes.

    Command: cargo run --locked --offline -p openburseg-source-check
    Result: pass
    Evidence: 660 project paths and 241 production Rust files checked.
    Scope: source inventory and Rustdoc requirements.

    Command: python3 tools/test_coverage.py public --offline --browser
    Result: pass
    Evidence: native tests, provenance, and Chromium smoke passed. Chromium decoded the shipped local favicon as a 64 by 64 image. See target/package-34PQ6Q-public.log.
    Scope: application startup, web compatibility, favicon, and data-free web inventory.

    Command: python3 tools/build_desktop.py
    Result: pass
    Evidence: Apple Silicon OpenBurseg.app built; plutil validated Info.plist, codesign verified the bundle, OpenBurseg.icns was identified, and the native executable started and handled missing game data normally.
    Scope: macOS Finder and Dock icon and packaged native launch.

    Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm
    Result: pass
    Evidence: built offline with the existing LLVM MinGW toolchain and target sysroot. llvm-readobj --coff-resources found ICON, GROUP_ICON and RCDATA entries. Both image entries contain the approved PNG bytes. See target/package-34PQ6Q-windows-resources.log.
    Scope: x86-64 Windows PE resources. The Windows UI was not run on macOS.

    Command: python3 tools/build_desktop.py
    Result: pass
    Evidence: the existing Linux ARM64 build container used --pull=never and --network none; the package contains an executable ELF and correctly matched desktop entry and hicolor asset.
    Scope: Linux package assembly and desktop integration paths.

    Command: python3 tools/build_web.py --output target/openburseg-web-34PQ6Q
    Result: pass
    Evidence: packaged favicon matches the approved PNG byte for byte.
    Scope: reusable local web build.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:32:56.479Z, excerpt_hash=sha256:af99ee9c84664a9e8be4ab9cf2a3c91f8341369c3d77a432242f4d004b09f292

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161232-34PQ6Q/blueprint/resolved-snapshot.json
    - old_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
    - current_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161232-34PQ6Q

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161232-34PQ6Q
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T12:38:28.027Z — VERIFY — ok

    By: CODER

    Note: Package OpenBurseg icons for macOS, Windows, Linux, and web
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:37:56.787Z, excerpt_hash=sha256:af99ee9c84664a9e8be4ab9cf2a3c91f8341369c3d77a432242f4d004b09f292

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161232-34PQ6Q/blueprint/resolved-snapshot.json
    - old_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
    - current_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161232-34PQ6Q

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161232-34PQ6Q --result verified-202612161232-34PQ6Q --commit 6af97d6ef757d31d347b66dfaeb961c3ee2305f2
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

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
### 2026-12-16T12:37:56.720Z — VERIFY — ok

By: CODER

Note: Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: native and web packaging changes.

Command: cargo run --locked --offline -p openburseg-source-check
Result: pass
Evidence: 660 project paths and 241 production Rust files checked.
Scope: source inventory and Rustdoc requirements.

Command: python3 tools/test_coverage.py public --offline --browser
Result: pass
Evidence: native tests, provenance, and Chromium smoke passed. Chromium decoded the shipped local favicon as a 64 by 64 image. See target/package-34PQ6Q-public.log.
Scope: application startup, web compatibility, favicon, and data-free web inventory.

Command: python3 tools/build_desktop.py
Result: pass
Evidence: Apple Silicon OpenBurseg.app built; plutil validated Info.plist, codesign verified the bundle, OpenBurseg.icns was identified, and the native executable started and handled missing game data normally.
Scope: macOS Finder and Dock icon and packaged native launch.

Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm
Result: pass
Evidence: built offline with the existing LLVM MinGW toolchain and target sysroot. llvm-readobj --coff-resources found ICON, GROUP_ICON and RCDATA entries. Both image entries contain the approved PNG bytes. See target/package-34PQ6Q-windows-resources.log.
Scope: x86-64 Windows PE resources. The Windows UI was not run on macOS.

Command: python3 tools/build_desktop.py
Result: pass
Evidence: the existing Linux ARM64 build container used --pull=never and --network none; the package contains an executable ELF and correctly matched desktop entry and hicolor asset.
Scope: Linux package assembly and desktop integration paths.

Command: python3 tools/build_web.py --output target/openburseg-web-34PQ6Q
Result: pass
Evidence: packaged favicon matches the approved PNG byte for byte.
Scope: reusable local web build.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:32:56.479Z, excerpt_hash=sha256:af99ee9c84664a9e8be4ab9cf2a3c91f8341369c3d77a432242f4d004b09f292

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161232-34PQ6Q/blueprint/resolved-snapshot.json
- old_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
- current_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161232-34PQ6Q

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161232-34PQ6Q
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T12:38:28.027Z — VERIFY — ok

By: CODER

Note: Package OpenBurseg icons for macOS, Windows, Linux, and web
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:37:56.787Z, excerpt_hash=sha256:af99ee9c84664a9e8be4ab9cf2a3c91f8341369c3d77a432242f4d004b09f292

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161232-34PQ6Q/blueprint/resolved-snapshot.json
- old_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
- current_digest: 1f8d09e63db61852e628293428b7af826dbb01a49654bc313e0a7d92d51bae62
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161232-34PQ6Q

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161232-34PQ6Q --result verified-202612161232-34PQ6Q --commit 6af97d6ef757d31d347b66dfaeb961c3ee2305f2
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the packaging implementation commit and rerun the application build and public checks.

## Findings
