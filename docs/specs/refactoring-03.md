# Refactoring 03 — Native Macroquad rendering and scalable viewports

**Implementation proposal against `main` at `662893b`.** First reproduce the published battlefield exactly on the GPU at 320 × 224. Then allow a larger view of the world, independent UI scaling and optional postprocessing. Keep the software renderer available for comparisons and recovery. None of the proposed switches, GPU passes or performance targets below describe shipped behavior.

The final native path draws terrain, sprites, effects, interface and full-screen scenes from reusable GPU resources. It may compose layers into intermediate targets. In ordinary play it transfers **zero complete CPU-rendered frames to the GPU and reads back zero frames**. A larger CPU buffer uploaded every tick would still fail this criterion.

## Delivery map

Each row is an independently reviewable change. Dependencies identify the earliest point at which a block can begin. Keep the existing default until the final gate. The first playable milestone ends at block 05.

| Block | Requires | Deliverable | Evidence to advance |
| --- | --- | --- | --- |
| 01 | Current host | Frame comparison and baseline | Deliberate pixel and replay errors are detected |
| 02 | 01 | Immutable scene and backend selection | Software output survives the separation unchanged |
| 03 | 02 | GPU resource cache and palette lookup | Synthetic sampling works on desktop and web |
| 04 | 03 | Terrain passes | Ground, overlay and priority masks agree |
| 05 | 04 | Complete Classic battlefield | Exact unfiltered output and zero full-frame transfers |
| 06 | 02 | Separate simulation, view and input transforms | Resize and zoom leave the same replay unchanged |
| 07 | 05, 06 | Extended battlefield | Wider capture, clipping and targeting agree at all edges |
| 08 | 06, 07 | Adaptive HUD and display controls | Independent UI scale and correct hit testing |
| 09 | 05, 06 | Panels, startup, campaign and transitions | No CPU picture dependency in any migrated flow |
| 10 | 05, 08, 09 | Optional GPU filters | Each supported mode passes its own comparison |
| 11 | 01–10 | Default selection, recovery and cleanup | Desktop and browser pass the release matrix |

## Baseline and boundaries

- [Logical dimensions](../../src/presentation/live.rs#L50) determine the picture. The [window](../../src/bin/play.rs#L41) starts at 960 × 672 with resizing and HiDPI enabled. [FrameView](../../src/bin/host/mod.rs#L183) fits the picture to the window and converts pointer coordinates back into logical pixels. Resizing changes the fit, leaving world coverage fixed.
- [MissionFrames](../../src/presentation/live/frames.rs#L226) separates preparation from publication. [BattlefieldPaint](../../src/presentation/live/frames.rs#L203) reuses an unchanged publication when the host still has its picture. [Gameplay](../../src/bin/host/gameplay.rs#L771) otherwise produces a [Raster](../../src/presentation.rs#L16) and [uploads it](../../src/bin/host/mod.rs#L461). One ordinary RGBA upload carries 286,720 bytes. Count actual uploads separately from window refreshes.
- [Terrain sampling](../../src/presentation/live/render.rs#L402) and [sprite composition](../../src/presentation/live/frames.rs#L121) run on the CPU. The [desktop arrow](../../src/bin/host/pointer.rs#L73) already draws in window coordinates. Keep that distinction when testing the in-game cursor.
- The separate `codex/pause-display-filters` revision `70ce2a5` adds CPU filters and menu choices. This baseline has no such dependency. Block 10 defines how to integrate either history without importing the branch as a prerequisite.
- Preserve the [optional graphical dependency](../../Cargo.toml#L24), asset format, save schema, scheduler, random stream, audio timing and simulation rules. Exclude new artwork, gameplay rule changes, a second graphics engine and automatic asset extraction. Higher output resolution alone cannot add detail to existing art.

## Frame ownership and pass order

The host samples input once, advances scheduled observations, then presents the latest publication. One publication can feed multiple window frames. The proposed Macroquad backend owns textures, materials, meshes and render targets for the lifetime of the graphics context. The simulation and scene interface hold no handles to those objects.

| Pass | Reads | Writes | Reuse until |
| --- | --- | --- | --- |
| Terrain | Visible tiles, coverage and atlas pages | Terrain index and priority | Coverage, tile sources, view or target changes |
| Sprites | Ordered pieces and image banks | Winning index, occupancy and priority | Piece order, placement, graphics, view or target changes |
| Resolve | Both layers and palette | Unfiltered color | Either layer or palette changes |
| Present | Color, filter settings and layout | Window, including Extended HUD and optional host arrow | Present every requested frame, reusing unchanged inputs |

Use Macroquad camera transforms and textured quads for the first version. Bind each pass to its own destination and restore the default camera, material and clip state before window overlays. Clear newly allocated targets and invalidated regions explicitly. The same world transform and pixel centers must drive both priority layers. Never linearly interpolate packed indices or flags.

In Extended, size the default world targets to the drawable world area. Project world geometry directly into those targets, preserving subpixel camera motion where enabled. Pixel-perfect mode snaps the shared projection once to avoid cracks between tiles. A filter requiring a source pixel grid may request a separate view-sized input with an explicit scale. It must retain the full visible world rectangle. At 3840 × 2160, three RGBA8 surfaces alone require about 95 MiB before driver overhead. Count live surfaces, cap optional intermediates and test allocation failure before enabling additional passes.

## Data handling for every block

Follow [the repository distribution boundary](../../LEGAL.md) and the [data-free build plan](refactoring-02.md). Apply these rules to commits, task records, examples, reports, CI output and distributed files.

| Material | Allowed handling |
| --- | --- |
| ROM and any fragment, decoded or extracted data, packs and manifests | Keep local. Only the extractor reads the user-supplied ROM. Renderers load user-supplied resources at runtime through existing loaders. |
| Palettes, glyphs, text, tables, tile maps, atlases, shader constants and caches derived from those inputs | Generate in memory from the loaded pack. Never embed copies, slices, rearranged values, encoded blobs or generated equivalents in source, fixtures, documentation or binaries. |
| Stock frames, thumbnails, comparisons, pixel differences, GPU captures and browser recordings | Compare in memory by default. If inspection requires files, opt in locally under ignored `target/render-audit/`, outside all packaging inputs. Disable automated screenshots, traces and uploads for local pack runs. Delete temporary files on completion. |
| Public tests and examples | Author shapes and formulas independently. Generate asymmetric tiles, transparent holes, overlapping rectangles and distinct synthetic palette banks in tests. Document provenance. Never sample game art to make an expectation. |
| Tracked evidence | Record revision, target, mode, scenario name, counts, timing summaries, dimensions and pass/fail. Report first failing coordinate and phase without dumping pixel values, strings, command buffers or captured state from a real pack. |

Before committing, inspect the intended paths with `git status --short --untracked-files=all`, stage explicit paths, then inspect `git diff --cached --name-status`, `git diff --cached --numstat` and the complete staged diff. Reject unexplained binaries, generated files, embedded data and opaque literals. Run `python3 -B tools/provenance.py public`. Its [inventory](../../tools/provenance.py#L20) covers selected source roots and leaves documentation and task records to manual review. Ignore patterns alone cannot protect renamed or transformed content. If material slips into staging, remove it from the index before any commit. Stop publication if it has entered history.

## 01 — Establish a comparison harness and baseline

**Change.** Extend the [mission replay](../../src/world/scheduler/replay_tests.rs) with a renderer-independent scenario driver. Hold fixture version, seed, commands, simulation camera, clock observations and audio preferences constant. Record publication identity separately from presentation count. Feed the same immutable observation to both renderers. Running the scheduler twice for a single comparison would advance mutable state.

1. Capture the software result before scaling, filtering and the host arrow. Compare it to a test-only GPU target after normalizing row direction, stride and channel order. Use a linear RGBA8 representation with deterministic alpha, no multisampling, blending or implicit color conversion for the comparison. Compare all channels at every pixel.
2. Cover stationary redraws, several ticks before one paint, scrolling across a tile boundary, shroud, overlapping sprites, radar animation, panel entry and exit, pause, save/load and campaign return. Start with synthetic inputs. Keep real-pack comparisons local under the rules above.
3. Measure cold initialization separately from steady state. For each candidate and baseline run the same release workload after warm-up, at least three times per target. Record requested and delivered refresh rate, CPU preparation and submission time, frame interval p50/p95/p99, draw count, texture updates, transferred bytes, allocations and peak target memory. Label GPU timings unavailable when unsupported. Exclude synchronous test readback from timings.

**Acceptance.** An injected one-pixel error fails with location and publication. A changed input fails at the first divergent replay tick. Repeating an idle frame shows reuse. The [mock graphics host](../../src/bin/host/test_graphics.rs) can verify scheduling and counters, while an actual desktop context and a browser run verify shader output.

**Rollback.** Keep probes test-only and disable the comparison driver. Retain the baseline protocol for subsequent attempts.

## 02 — Expose a stable scene to two renderers

**Change.** Add a small, graphics-independent scene interface under `src/presentation/`. Keep GPU objects, window state and resource allocation in a proposed `src/bin/host/renderer/` module. Use an explicit host choice between Software and Macroquad, initially available only to tests and development builds. Keep Classic and Extended as separate view choices.

| Scene input | Contract |
| --- | --- |
| Publication | Stable identity for one retained pair of [sprites and terrain](../../src/presentation/live/frames.rs#L451), their camera, display tick and asset generation. Reject mismatched cameras. |
| Terrain | Visible patterns, coverage, animation phases, overlays, marker and retained image references. Expose read-only iteration without copying the world. |
| Sprite pieces | Preserve order, descriptor identity, space, projected position, source region, flips, priority and palette bank. Resolve private graphics, shared banks and cursor images using the [published versions](../../src/presentation/live/frames.rs#L512). |
| Presentation state | Identify the active screen, clip rectangle, palette, fade step, logical content revision and target generation. Separate a new picture from a request to present it again. |

Keep the existing software rasterizer as an independent reference. First route the host through a software adapter. Extract shared source resolution only under parity tests. Render calls must never prepare actors, advance effects, consume input, sample a newer world or mutate display history. Preserve delayed publications when the host renders less frequently than the simulation advances.

**Acceptance.** Compare old and adapted software output on every block 01 scenario. Publishing A, preparing B and redrawing A must still show A. Returning from a panel invalidates stale screen contents even when the battle publication is unchanged. Headless tests compile without Macroquad.

**Rollback.** Select the existing host calls while retaining the scene adapter in tests.

## 03 — Allocate atlases, palette resources and render targets

**Change.** Create a resource owner per loaded pack and graphics context. Decode static tile indices once, allocate atlas pages within device limits and map stable region handles to page and texel rectangles. Preserve the column-major layout of [sprite pieces](../../src/battlefield/sprites.rs#L137). Use nearest sampling, texel centers and padding at page boundaries. Apply any smooth sampling only after color resolution.

- Keep palette indices distinct from output colors. Test a portable normalized texture format on both targets. Recover integer indices with explicit rounding and select the palette bank before color lookup. Treat transparent ink according to the layer, including the opaque backdrop rule.
- Store dynamic HUD, cursor, shared image and animation banks by revision. Update changed regions or bounded pages. Never overwrite storage still referenced by a retained publication or fade. Reclaim old revisions after the last user releases them.
- Cache targets by dimensions, format and generation. Check size limits and allocation products before creation. Skip zero-size surfaces. Recreate window-dependent targets on resize and all device objects after context loss. Release obsolete pack resources at replacement.

**Acceptance.** Synthetic tests cover every ink index and bank, all flips, texture seams, missing tiles, palette-only updates, two live generations and repeated pack replacement. Verify that a palette change leaves static pages untouched and repeated redraws upload no unchanged images.

**Rollback.** If shader compilation, sampling parity or allocation fails, release partial resources and select Software Classic before advancing another observation.

## 04 — Render retained terrain on the GPU

**Change.** Build visible tile instances from [TerrainSnapshot](../../src/presentation/live/terrain.rs#L562). Resolve painted coverage, retained ground, edge impacts, owner markers, missing animation images and shroud from that publication. For Classic, preserve the existing clipped first and last cells and the timing of newly painted strips.

Render ground and overlay with their individual opacity and priority. Follow [the layer selection rule](../../src/presentation.rs#L96). An opaque overlay wins a tie. An opaque high-priority ground pixel beats a low-priority overlay. Where both are transparent, use the backdrop. Store the winning color or palette index and the logical OR of both opaque priority bits for block 05.

Start with visible quads. Measure submission cost before introducing meshes. Trial 8 × 8 cell chunks only if measurements justify caching. Key geometry by covered cells and source revisions. Invalidate changed chunks and affected neighbors at seams. Pure camera movement reuses unchanged overlap. Palette changes must leave geometry intact.

**Acceptance.** Compare terrain color and priority independently at all tile offsets, negative clipped positions, map corners, partial redraws, visibility changes and animated boundaries. A one-cell edit must leave unaffected output stable. Verify no terrain-sized RGBA upload on the candidate path.

**Rollback.** Keep the terrain pass behind the comparison driver until sprites are ready. Use the full software battlefield in playable builds during this block.

## 05 — Compose sprites and prove Classic parity

**Change.** Render all published pieces, including effects, selection, radar, credits and the in-game cursor, through the same ordered Classic pass. Preserve piece-level clipping, missing-image behavior and source palette overrides. Do not sort overlapping pieces by material. Batch adjacent compatible draws only when their relative order is preserved.

The [software occupancy rule](../../src/presentation/live/render.rs#L15) selects the first opaque sprite before checking terrain priority. A portable implementation clears a sprite target to empty, walks the accepted list in reverse, discards transparent ink and overwrites without blending. Store the winning sprite's color or index, presence and priority in separate channels. A final pass selects the result at each pixel.

| First opaque sprite | Terrain priority | Output |
| --- | --- | --- |
| None | Either | Terrain |
| High | Either | Sprite |
| Low | Low | Sprite |
| Low | High | Terrain, even if a later sprite has high priority |

Keep the Classic target at 320 × 224. Present with the current centered aspect fit and nearest sampling. On an idle redraw reuse the composited target. If another screen replaces it, recompose from retained state. Remove ordinary battle dependence on `last_live: Raster`. During migration, materialize a software picture on demand only at a documented boundary into an unmigrated screen. Count these exceptions separately and remove them in block 09.

**Acceptance.** Require zero differing RGBA pixels on the unfiltered Classic suite, including the [occluded first sprite regression](../../src/presentation/live/render.rs#L40), clipped pieces, changing shared banks and modal return. Verify exact replay and audio commands, zero full-frame CPU uploads and zero readbacks in ordinary GPU gameplay. The arrow appears once when the game cursor is absent.

**Rollback.** Switch the whole battlefield to Software at a publication boundary. Preserve the current tick and screen state. Never mix generations across passes.

## 06 — Separate the simulation camera from the displayed rectangle

**Change.** Retain the serialized [camera and navigation](../../src/save.rs#L214) as the logical control state. Keep its original bounds and [viewport origin](../../src/presentation/live/camera.rs#L140). The [scheduler input](../../src/bin/host/mod.rs#L527) must still use the [11 × 8 cell containment test](../../src/world/scripts.rs#L406). The 320 × 224 image spans ten by seven whole cell widths and heights. Rounding it into a replacement simulation rectangle would change behavior.

Introduce a host view transform with an output rectangle, drawable scale, world origin, world zoom and independent UI transform. Use the same transform snapshot for drawing and picking. Convert between window coordinates and drawable pixels once, including the [macOS pointer path](../../src/bin/host/macos_pointer.rs). Keep simulation math integral.

1. Classic uses the existing aspect fit. Integer scaling floors the fit when at least one whole multiple fits. Smaller windows use fractional fit to keep controls reachable. Reject pointer hits in margins and defer drawing or picking if either dimension is zero.
2. Extended initially follows the center of the logical camera. Derive visible world size by dividing the drawable world rectangle by pixels per world pixel. Clamp its origin to the playable region. Center a smaller map on the surplus axis and reject input in empty margins. A resize or zoom never writes back a new simulation origin.
3. Invert the world transform for picking. Floor only at the logical pixel or cell boundary. Route UI hits first. Convert valid world points to existing semantic commands. Keep visually interpolated camera coordinates out of simulation saves and replay inputs.

**Acceptance.** Round-trip interior points, cell boundaries and excluded edges at fractional DPI, very small windows, both map regions and after restore. Replay identical semantic commands and logical camera actions across sizes. Compare simulation fields, RNG, audio and scheduler outcomes independently of image size. In particular check [script budgets](../../src/world/scripts.rs#L133) and [off-screen spawn selection](../../src/world/transport/spawn.rs#L209).

**Rollback.** Retain Classic and the current `FrameView` mapping. No save migration is required.

## 07 — Extend capture, culling and world interaction

**Change.** Make Extended opt-in. Widen the data captured before drawing. Enlarging the destination rectangle alone cannot recover hidden cells or discarded pieces.

- Parameterize the [terrain span](../../src/presentation/live/terrain.rs#L612) by the requested world rectangle, rounding out to intersecting cells and clipping to the playable region. Keep Classic retained coverage intact. For additional cells initialize a separate view cache from the same observation, applying shroud and visible changes without revealing map state or writing into the logical coverage history.
- Move the [fixed sprite bounds](../../src/battlefield/sprites.rs#L104) behind a view-aware projection. Retain world anchors before cropping. Preserve Classic admission, ordering and [effect advancement before clipping](../../src/presentation/live/descriptors.rs#L695). Build extra visible pieces from immutable descriptors without a second timeline advance. Keep world effects separate from screen-space HUD anchors.
- On a resize between publications, project retained content immediately. Fill newly exposed, uncaptured margins with a neutral background until the next valid observation. Never combine old sprites with a newer terrain snapshot. For paused scenes, preserve the frozen picture and refit it.
- Provide bounded wheel zoom centered on the displayed view. Pan through existing logical camera actions. Use world coordinates for selection, orders and placement outside the Classic rectangle. Audit [placement bounds](../../src/presentation/live/camera.rs), edge scroll, grid navigation and radar separately. Never clamp a valid Extended click onto a different Classic cell.

**Gameplay decision.** An arrival outside the logical viewport can be visible in Extended. Preserve the original spawn rule and render the arrival if ordinary shroud rules permit. Document this visibility difference in the mode description. Any change to spawn eligibility, simulation budgets or unit behavior requires a separate gameplay proposal.

**Acceptance.** At 1920 × 1080 drawable pixels and 3× world scale, an unobstructed view spans 640 × 360 world pixels before map clipping. Test all four extra margins, partial sprites, both playable region sizes, ultrawide and portrait windows, zoom at map corners and identical commands from two different views. Compare overlap against Classic at aligned coordinates with equivalent coverage, excluding intentionally relocated HUD elements.

**Rollback.** Disable Extended selection. Keep the separated transforms and GPU Classic path.

## 08 — Decouple HUD layout and display controls

**Change.** Introduce a session-level video configuration outside mission saves. Keep independent choices for view mode, world zoom, UI scale, sampling and optional effect. Provide a reset to Classic with original sampling. Rebuild only resources affected by a setting. A change made while paused must apply without restarting a mission.

For Classic retain block 05 order and positions. For Extended, derive safe rectangles and anchors for credits, health bars, radar and status indicators. Keep selection markers and placement previews in world space. Draw the HUD in a separate pass with a bitmap glyph atlas built at runtime. Replace fixed offsets such as [the radar origin](../../src/presentation/live/camera.rs#L130) in both rendering and inverse mapping. Reserve room for labels at minimum size and constrain UI scale before controls overlap.

Use one layout result for drawing, pointer bounds, keyboard/controller focus and accessibility of menu items. A HUD click consumes the event before world picking or edge scrolling. Preserve the in-game cursor hotspot, fallback arrow and capture behavior when the pointer leaves the window. Recompute hover after a scale change without synthesizing a click.

**Acceptance.** Vary world scale with fixed UI scale and vice versa. Test radar corners and hidden radar, credit changes, selection, controller-only operation, pause/resume, switching views during play and restoring an older save. No double cursor, click-through or invisible actionable item is allowed.

**Rollback.** Restore the Classic layout and disable Extended together if interactive bounds disagree. Preserve existing mission and sound preferences.

## 09 — Migrate panels, campaign screens and fades

**Change.** Replace host-owned raster snapshots with a retained screen description and versioned GPU targets. Move one screen family at a time. Keep fixed-aspect authored compositions centered where extra world coverage has no meaning. Use the same fit for their hit regions.

| Slice | Starting points | Required behavior |
| --- | --- | --- |
| Production and Starport | [Panel composition](../../src/presentation/live.rs#L89), [panel transition](../../src/bin/host/panel_transition.rs) | Resolve card, glyph, animated window and retained ground layers at the published revision. Preserve transparent holes, selection motion and modal timing. |
| Pause and settings | [Host screens](../../src/bin/host/screens.rs), [pause presentation](../../src/presentation/pause.rs) | Preserve the frozen or live background as required. Cover passwords, save/load, navigation and cancel paths. |
| Startup and campaign | [Startup host](../../src/bin/startup_host/mod.rs), [briefings](../../src/presentation/briefing.rs), [mission entry](../../src/bin/host/entry.rs) | Migrate title, demo, tutorial, chooser, briefing and deployment including skips, return paths and first visible mission frame. |
| Results and finale | [Results host](../../src/bin/host/results.rs), [campaign presentation](../../src/presentation/campaign.rs) | Preserve ceremony order, banners, statistics, finale, restart and return to startup. |

Keep [palette clocks](../../src/presentation/palette.rs) in the presentation state machine. Reproduce the existing [fade direction and quantized blackening](../../src/presentation/palette.rs#L517) per observation, including equal-color waits, live replacement frames and fully hidden loading steps. A continuous wall-clock alpha fade would change those boundaries. Pin the outgoing scene until the last pass releases it. Rebuild from retained state after target loss.

**Acceptance.** Compare the last outgoing, hidden, first incoming and settled frame for each route plus every intermediate fade step on synthetic fixtures. Check input latching, audio events, timing and resumed camera. Inspect all host and startup presentation call sites for bypasses of backend selection. Remove the transitional software snapshots introduced in block 05.

**Rollback.** Route an affected screen family through its software adapter at the next safe transition. Restore the previous screen from retained state without replaying the transition.

## 10 — Add optional postprocessing without CPU round trips

**Change.** Define one presentation chain with an explicit source extent, output extent, sampling choice and optional shader passes. Classic processes the completed logical picture including HUD before aspect fit. Extended processes the world before drawing the independently scaled HUD. Apply full-screen fades to the intended layers and draw the desktop arrow last. Never apply a filter twice on a retained frame.

On the reviewed base, deliver nearest, linear and integer fit first. If the filter work at `70ce2a5` is integrated, inventory its 17 standard and 21 total optional-build choices against the actual merged menu. Keep feature gates and menu order. Use the existing CPU implementation as a comparison oracle for those modes. Avoid making the optional CPU library a prerequisite for basic GPU rendering.

| Family | Implementation work | Verification |
| --- | --- | --- |
| Sampling and integer fit | Choose texture sampling and destination geometry. Avoid an extra target for simple presentation. | Measure margins and pointer mapping under fractional and integer fit. |
| Pixel reconstruction | Port neighborhood rules individually, starting with Scale2x and Scale3x. Bound sampling at picture edges. Give multi-pass algorithms separate reusable targets. | Compare corners, diagonals, thin lines, repeated colors and page seams against synthetic CPU results. |
| Sharpening and anti-aliasing | Specify input color range, kernel constants, intermediate sizes and order for each mode. Review licensing and the provenance of any lookup tables. | Require exact discrete results. For floating-point kernels declare per-channel error limits before implementation and report maxima and affected pixel counts. |
| Scanlines and CRT | Define whether each pattern uses source rows or output pixels. Derive phase from the content origin. | Resize and move the viewport without phase drift or changes to input. |

Allocate only the targets used by the chosen chain. Check dimensions and memory before scaling. Avoid sampling from the target being written. Invalidate cached results on content, palette, mode or size changes. For an unsupported effect, explain the fallback in settings and offer original sampling. If preserving a pre-existing CPU mode requires Software Classic, make that choice explicit and keep it outside the native path.

**Acceptance.** Exercise all applicable menu entries on desktop and web, including feature-disabled builds, switching repeatedly during pause, tiny targets and allocation failure. Require unchanged logical inputs, bounded memory and zero CPU readback in native play. A mode with no verified implementation stays unavailable on that backend.

**Rollback.** Bypass one failed effect or the entire chain without replacing the world renderer.

## 11 — Qualify the default and remove migration code

**Change.** Run the matrix below on the same revision with the proposed default and an explicit software selection. Keep the software renderer for headless tests, diagnostics and recovery. Remove temporary dual rendering, unconditional creation of the startup framebuffer, redundant full-picture caches and direct host upload paths from native mode. Retain shared loaders and independent software composition tests.

| Target or failure | Required exercise | Promotion gate |
| --- | --- | --- |
| Data-free checkout | Run the public checks below and the synthetic GPU harness from block 01 | Builds and tests run without a ROM, pack or prebuilt atlas. GPU comparisons actually execute on graphics-capable runners. |
| Desktop and WASM | Test cold start, direct mission, multi-tick frames, menu transitions, save/load, campaign return, context recreation and pack replacement where supported | Exact Classic pixels and replay. No shader failures, stale targets or leaked generations. |
| View and input | Exercise 320 × 224, smaller windows, 960 × 672, 1280 × 720, 1920 × 1080, ultrawide, portrait, HiDPI and repeated resizing | No invalid dimensions, clipping mistakes or unintended simulation changes. |
| Performance | Repeat block 01 on the same machine, resolution, workload and refresh cap. Compare Classic to Classic. Report Extended separately by visible area and effect. | No full-frame transfers in native play. Investigate repeatable regressions in p95/p99 frame interval, CPU cost or retained memory before promotion. Report uncertainty where pacing hides differences. |
| Recovery | Inject missing shader support, invalid target size, lost context and failed allocation | Fall back once to a compatible view, report why and keep simulation, audio, saves and pending input intact. Avoid retry loops. |
| Local pack only | Run the [full suite](../../README.md) and local pixel comparisons through the existing pack loader | Record aggregate results only. Review the staged tree and public build inventory independently of the local captures. |

Run the existing checks during implementation from the repository root with the [documented prerequisites](../../README.md) installed.

```sh
python3 -B tools/provenance.py public
cargo run --locked -p openburseg-source-check
cargo test --locked -p openburseg --lib scheduler::replay_tests
python3 tools/test_coverage.py public --browser
```

The existing browser smoke test and mock graphics tests alone cannot establish pixel parity. Block 01 must supply a real-context comparison entry point and document how to run it. Treat unavailable hardware or missing local assets as unverified coverage. Keep this separate from results for the public suite.

**Acceptance.** Promote GPU Classic first on each verified target. Keep Extended opt-in. Record backend, scenario, revision, hardware, browser, build options, comparison counts, frame statistics, resource limits and any fallback reasons. A changed frame or replay requires a minimal independently authored reproducer before adjusting expectations. No performance gain is assumed.

**Rollback.** Restore Software Classic as the default on the affected target. Disable unsupported controls, preserve the session's logical camera and continue at the last published boundary. Keep the new path available for diagnostics until the failing gate passes again.
