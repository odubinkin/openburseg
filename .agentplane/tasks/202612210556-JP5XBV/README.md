---
id: "202612210556-JP5XBV"
title: "Fix browser gamepad WASM linking"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Build the release web distribution and inspect the gamepad import."
  - "Run the gamepad plugin tests and source checker."
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T05:57:25.149Z"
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
  -
    author: "CODER"
    body: "Blocked: release WASM links, but packaging requires cached locked Cargo dependencies. Awaiting approval to prefetch them."
  -
    author: "CODER"
    body: "Start: resume approved WASM packaging checks with network access for locked Cargo dependencies."
events:
  -
    type: "status"
    at: "2026-12-21T05:57:31.815Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2026-12-21T05:58:23.327Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: release WASM links, but packaging requires cached locked Cargo dependencies. Awaiting approval to prefetch them."
  -
    type: "status"
    at: "2026-12-21T12:00:12.757Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: resume approved WASM packaging checks with network access for locked Cargo dependencies."
doc_version: 3
doc_updated_at: "2026-12-21T12:00:44.643Z"
doc_updated_by: "CODER"
description: "Declare the existing browser gamepad function as a WASM import and verify the packaged release distribution."
sections:
  Summary: "Fix the release WebAssembly link failure for the browser gamepad bridge."
  Scope: "Declare the existing JavaScript gamepad function as an env import in src/bin/host/gamepad.rs."
  Plan: "Use the existing env WebAssembly import pattern for the browser gamepad bridge. Package and inspect the release build, then run the plugin and source checks."
  Verify Steps: |-
    1. Run `python3 tools/build_web.py --output target/web-gamepad-ci-202612210556-JP5XBV` and confirm the release distribution builds.
    2. Inspect the packaged module with Node's WebAssembly.Module.imports API and require a function import named env.openburseg_gamepad.
    3. Run `node --test web/gamepad.test.cjs` to verify the existing JavaScript provider.
    4. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check`.
  Verification: "Pending implementation."
  Rollback Plan: "Revert the gamepad WebAssembly import declaration change."
  Findings: |-
    Scope: src/bin/host/gamepad.rs and the release WASM import.
    Command: cargo fetch --locked
    Result: pass
    Evidence: user approved network access. Downloaded missing cfg_aliases v0.2.2 and locked platform dependencies. Cargo.lock unchanged.
    Command: python3 tools/build_web.py --output target/web-gamepad-ci-202612210556-JP5XBV
    Result: pass
    Evidence: optimized offline data-free distribution packaged.
    Command: node -e "const fs=require('node:fs'),dir='target/web-gamepad-ci-202612210556-JP5XBV',file=fs.readdirSync(dir).find(n=>n.endsWith('.wasm')),imports=WebAssembly.Module.imports(new WebAssembly.Module(fs.readFileSync(dir+'/'+file))).filter(i=>i.name==='openburseg_gamepad'); console.log(file,imports); if(imports.length!==1||imports[0].module!=='env'||imports[0].kind!=='function')process.exit(1)"
    Result: pass
    Evidence: openburseg.wasm imports exactly one function named env.openburseg_gamepad.
    Command: node --test web/gamepad.test.cjs
    Result: pass
    Evidence: 3 passed, 0 failed.
    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: 1113 project paths, 291 production and 96 test-only Rust files.
    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
id_source: "generated"
---
## Summary

Fix the release WebAssembly link failure for the browser gamepad bridge.

## Scope

Declare the existing JavaScript gamepad function as an env import in src/bin/host/gamepad.rs.

## Plan

Use the existing env WebAssembly import pattern for the browser gamepad bridge. Package and inspect the release build, then run the plugin and source checks.

## Verify Steps

1. Run `python3 tools/build_web.py --output target/web-gamepad-ci-202612210556-JP5XBV` and confirm the release distribution builds.
2. Inspect the packaged module with Node's WebAssembly.Module.imports API and require a function import named env.openburseg_gamepad.
3. Run `node --test web/gamepad.test.cjs` to verify the existing JavaScript provider.
4. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check`.

## Verification

Pending implementation.

## Rollback Plan

Revert the gamepad WebAssembly import declaration change.

## Findings

Scope: src/bin/host/gamepad.rs and the release WASM import.
Command: cargo fetch --locked
Result: pass
Evidence: user approved network access. Downloaded missing cfg_aliases v0.2.2 and locked platform dependencies. Cargo.lock unchanged.
Command: python3 tools/build_web.py --output target/web-gamepad-ci-202612210556-JP5XBV
Result: pass
Evidence: optimized offline data-free distribution packaged.
Command: node -e "const fs=require('node:fs'),dir='target/web-gamepad-ci-202612210556-JP5XBV',file=fs.readdirSync(dir).find(n=>n.endsWith('.wasm')),imports=WebAssembly.Module.imports(new WebAssembly.Module(fs.readFileSync(dir+'/'+file))).filter(i=>i.name==='openburseg_gamepad'); console.log(file,imports); if(imports.length!==1||imports[0].module!=='env'||imports[0].kind!=='function')process.exit(1)"
Result: pass
Evidence: openburseg.wasm imports exactly one function named env.openburseg_gamepad.
Command: node --test web/gamepad.test.cjs
Result: pass
Evidence: 3 passed, 0 failed.
Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: 1113 project paths, 291 production and 96 test-only Rust files.
Command: git diff --check
Result: pass
Evidence: no whitespace errors.
