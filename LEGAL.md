# Rights and distribution

## What you can share

The [MIT License](LICENSE) covers original OpenBurseg contributions to the
engine, extractor, host applications, tools, tests and documentation.
You may modify, redistribute and sell that software. Include the license
text with copies or substantial portions, including binary distributions.
Keep the [third-party notices](THIRD_PARTY_NOTICES.md) and the accompanying
[license texts](licenses/) with packaged builds.

OpenBurseg is an unofficial compatibility project. The names Dune, Dune II,
The Battle for Arrakis, Sega and Mega Drive identify the game and hardware.
Their use implies no sponsorship. The project grants no trademark rights
or rights in the original game or franchise.

## What stays local

| Material | Where it appears | What to watch for |
| --- | --- | --- |
| Cartridge image | `rom/` | A raw dump can have the same `.md` suffix as documentation. |
| Extracted game data | `assets/` or a custom destination | Includes game scripts, scenarios, maps, artwork, fonts, audio, text and tables. Converting them to another format does not put them under MIT. |
| Local browser pack | `target/local-assets/assets.pack` by default | The user selects this file on their device. Keep it outside every served directory. |
| Captures and exports | User-selected paths and `target/` | Map previews, audio exports and screenshots can reproduce game content. Check attachments, logs and build artifacts too. |

Use a dump only where your rights and applicable law allow copying and
extraction. The project supplies no permission to obtain or redistribute
these materials. Use the default directories or put custom output under
`target/`. Ignore rules cannot recognize every copy, renamed file or
alternate output directory.

The public browser build writes application files and license notices to a
new or empty directory. The pack command produces a separate user-supplied
runtime input. Share only the verified browser distribution inventory.

## Source provenance

The [desktop icon](branding/openburseg-icon.png) is original OpenBurseg
artwork generated in ImageGen and converted to a 64 × 64 pixel PNG. It
contains no cartridge artwork. The desktop and browser packagers derive
their application icons from this file.

The extractor checks the [SHA-256 digest of the complete local ROM](README.md#build-and-play)
before decoding resources. It reads tables from that image and uses digests
to check individual regions. Asset format 8 stores the [team action and
movement tags](src/mission.rs), the visibility mask and search order used by
the [selection rules](src/world/control.rs), the [cursor dimensions and
rough-ground sprite offsets](src/battlefield/sprites.rs) and the
[tutorial caption layout](extractor/src/asset_export/tutorial.rs).
These resources stay in the local pack and are excluded from the project license.

Some Rust routines, including the [terrain loader](extractor/src/terrain_map.rs)
and [resource decoder](extractor/src/emc_loader/boot/dispatch/scenario/briefing/raster/second/decompress.rs),
model behavior observed at specific cartridge addresses. This project makes
no clean-room claim. The MIT grant extends only to rights the contributors
hold. A source scan cannot establish independent authorship.

## Sharing a snapshot

Earlier revisions contained literal cartridge instructions and tables in
extractor checks. A clone with that history still includes those revisions.
For a source-only handoff, review the current commit and create a snapshot
from the repository root. This command excludes Git history, local files,
build outputs and development workflow templates.

```sh
mkdir -p target
git archive --format=tar --prefix=openburseg/ -o target/openburseg-source.tar HEAD -- \
  LICENSE LEGAL.md README.md THIRD_PARTY_NOTICES.md licenses Cargo.toml Cargo.lock build.rs \
  .cargo .gitignore branding src extractor tests tools web
tar -tf target/openburseg-source.tar
```

Check the listing before sharing. The source checker needs a Git checkout.
For contributions, use synthetic test
fixtures or load local resources in ignored tests. Keep cartridge bytes,
translated game text and extracted tables out of source, comments and
test expectations.

## Third-party notices

- The [notice inventory](THIRD_PARTY_NOTICES.md) covers the locked Rust
  dependencies and the ProggyClean font embedded by macroquad. The
  browser builder copies these notices and license texts alongside the
  application. It includes miniquad's `js/gl.js` in `mq_js_bundle.js`.
- When dependencies change, use `Cargo.lock` and
  `cargo metadata --locked --format-version 1 --all-features` to identify
  versions and declared licenses. Check what the selected target actually
  ships and update the license texts and notices.
- The AgentPlane workflow templates and launcher in `AGENTS.md` and
  `.agentplane/` include material from
  [AgentPlane 0.6.30](https://github.com/basilisk-labs/agentplane/blob/v0.6.30/LICENSE).
  Copyright (c) 2025 Denis Smirnov. The [MIT terms](LICENSE) apply to that
  material with this copyright notice. Keep both when redistributing it.
