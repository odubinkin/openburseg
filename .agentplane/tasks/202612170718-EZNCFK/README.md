---
id: "202612170718-EZNCFK"
title: "Qualify and review the battlefield refactoring"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on:
  - "202612170718-BN1SEF"
  - "202612170718-YWX1S1"
tags:
  - "code"
verify:
  - "cargo build --locked --offline --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown"
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:42.765Z"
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
    at: "2026-12-17T08:46:54.396Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T08:46:54.396Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 08. Run desktop and WASM qualifications, semantic replay and provenance, document aggregate evidence and limitations, and fix significant review findings."
sections:
  Summary: "Refactoring 04 block 08. Run desktop and WASM qualifications, semantic replay and provenance, document aggregate evidence and limitations, and fix significant review findings."
  Scope: "release audit tools, qualification report, source provenance, and implementation or test files implicated by unresolved scoped review findings. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit."
  Verify Steps: |-
    Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit.

    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline --features graphical,test-support --example render_audit`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `cargo build --locked --offline --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: "Pending execution."
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Pending verification."
id_source: "generated"
---
## Summary

Refactoring 04 block 08. Run desktop and WASM qualifications, semantic replay and provenance, document aggregate evidence and limitations, and fix significant review findings.

## Scope

release audit tools, qualification report, source provenance, and implementation or test files implicated by unresolved scoped review findings. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit.

## Verify Steps

Run WASM in the intercepted browser launcher, record actual backend and separation from desktop. Exercise window sizes, DPI, zoom, UI scale, fallback, effect and fault conditions. Report exact revisions, scope, counts and remaining configuration limitations. Review staged content before any commit.

- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline --features graphical,test-support --example render_audit`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `cargo build --locked --offline --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pending execution.

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Pending verification.
