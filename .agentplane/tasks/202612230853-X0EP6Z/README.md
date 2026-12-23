---
id: "202612230853-X0EP6Z"
title: "Remove deprecated rustls provider call in relay"
status: "BLOCKED"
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
  updated_at: "2026-12-23T08:54:09.356Z"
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
    body: "Start: Remove the deprecated rustls constructor while preserving the relay trust and feature settings."
  -
    author: "CODER"
    body: "Blocked: A nondeprecated TLS provider is absent from the offline cache. Migration and network access require explicit scope approval."
events:
  -
    type: "status"
    at: "2026-12-23T08:54:09.752Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Remove the deprecated rustls constructor while preserving the relay trust and feature settings."
  -
    type: "status"
    at: "2026-12-23T08:56:28.452Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: A nondeprecated TLS provider is absent from the offline cache. Migration and network access require explicit scope approval."
doc_version: 3
doc_updated_at: "2026-12-23T08:56:28.452Z"
doc_updated_by: "CODER"
description: "Use the existing rustls default feature-selected builder for explicitly supplied trust anchors, with the same roots and no client certificate configuration."
sections:
  Summary: "Remove the deprecated direct rustls ring provider call used by the relay's custom CA client."
  Scope: "Replace the deprecated constructor in relay/src/socket.rs with the rustls default builder. Retain the selected ring feature, the existing certificate roots, and the client authentication configuration. Keep dependencies and the lockfile untouched."
  Plan: |-
    1. Use the default builder under the existing unambiguous feature selection.
    2. Verify the native graphical build and tests, formatting, and source quality offline.
    3. Record the TLS API maintenance in its own implementation commit.
  Verify Steps: |-
    1. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and confirm the deprecated provider diagnostic is absent.
    2. Run `cargo fmt --all -- --check`, `cargo run --offline --locked -p openburseg-source-check`, `cargo test --offline --locked --workspace`, and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
    3. Review the build's rustls features with `cargo tree --offline --locked -p openburseg --features graphical -e features -i rustls`. Verify scoped changes and clean Git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the relay commit if separately authorized and rerun the offline build."
  Findings: |-
    - Observation: Offline build and generated rustls 0.23.49 API documentation confirm that both ring::default_provider and ClientConfig::builder are deprecated. The graphical build enables ring as its only provider. The offline cache lacks aws-lc-rs and aws-lc-sys.
      Impact: A nondeprecated TLS provider requires dependency changes and network access to populate the cache. The exploratory builder change was reverted.
      Resolution: Await user approval for a provider migration and dependency download, then verify the checked-in changes offline.
id_source: "generated"
---
## Summary

Remove the deprecated direct rustls ring provider call used by the relay's custom CA client.

## Scope

Replace the deprecated constructor in relay/src/socket.rs with the rustls default builder. Retain the selected ring feature, the existing certificate roots, and the client authentication configuration. Keep dependencies and the lockfile untouched.

## Plan

1. Use the default builder under the existing unambiguous feature selection.
2. Verify the native graphical build and tests, formatting, and source quality offline.
3. Record the TLS API maintenance in its own implementation commit.

## Verify Steps

1. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and confirm the deprecated provider diagnostic is absent.
2. Run `cargo fmt --all -- --check`, `cargo run --offline --locked -p openburseg-source-check`, `cargo test --offline --locked --workspace`, and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
3. Review the build's rustls features with `cargo tree --offline --locked -p openburseg --features graphical -e features -i rustls`. Verify scoped changes and clean Git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the relay commit if separately authorized and rerun the offline build.

## Findings

- Observation: Offline build and generated rustls 0.23.49 API documentation confirm that both ring::default_provider and ClientConfig::builder are deprecated. The graphical build enables ring as its only provider. The offline cache lacks aws-lc-rs and aws-lc-sys.
  Impact: A nondeprecated TLS provider requires dependency changes and network access to populate the cache. The exploratory builder change was reverted.
  Resolution: Await user approval for a provider migration and dependency download, then verify the checked-in changes offline.
