"""Compare test-only observers in disposable copies, leaving both inputs untouched."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MAIN = "624b6e8c4bd61e074b9f931b92686a12610956e1"
NETWORK = "5035cd41542e0185f25a0caf2d7725319dff4e3e"
CACHE = ROOT / "target" / "campaign-parity"


# Actor streams recorded on the fixed campaign reference with stock assets.
PASSES = {
    "pass-a_blocked_reinforcement_retries_the_same_delivery_without_aging_its_reserve",
    "pass-a_failed_palace_target_search_preserves_the_missile_and_countdown",
    "pass-a_missing_unit_program_blocks_the_house_before_committing_a_harvester_delivery",
    "pass-a_repaired_building_visual_retries_the_same_build_visit",
    "pass-a_retired_terrain_queue_entry_blocks_and_retries_its_own_build_callback",
    "pass-dropped_command_diverges_at_first_input",
    "pass-extended_coverage_preserves_classic_history_and_extra_clicks",
    "pass-native_replay_matches_authored_reference_and_detects_a_changed_stream",
    "pass-native_workload_matches_the_recorded_scheduler_and_display",
    "pass-paired_campaign",
    "pass-paired_campaign_reload",
    "pass-paired_panel",
    "pass-paired_stock_entries",
    "pass-repairing_a_missing_team_program_resumes_the_original_pass_without_replaying_fields",
    "pass-resized_views_keep_semantic_replay_and_script_budgets",
    "pass-retained_briefing_input_defers_the_first_gameplay_callback_for_one_pass",
    "pass-retained_frame_survives_modal_and_save_boundaries",
    "pass-retained_scene_never_observes_future_banks",
    "pass-synthetic_mission_replay",
}


def snapshot(path, revision):
    source = path / "source"
    source.mkdir(parents=True)
    if revision:
        archive = path / "source.tar"
        subprocess.run(["git", "archive", revision, "-o", archive], cwd=ROOT, check=True)
        subprocess.run(["tar", "-xf", archive], cwd=source, check=True)
    else:
        tracked = subprocess.check_output(
            ["git", "ls-files", "-co", "--exclude-standard", "-z"], cwd=ROOT)
        for name in os.fsdecode(tracked).split("\0"):
            if name and (ROOT / name).is_file():
                (source / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, source / name)
    return source


def capture(path, revision, reference, stock, host, *, platform=False):
    source = snapshot(path, revision)
    for dest, observer in [("control/tests.rs", "yard.rs"), ("starport/tests.rs", "market.rs"), ("scheduler/scenario.rs", "observe.rs")]:
        with (source / "src/world" / dest).open("a") as stream:
            stream.write("\n" + (HERE / observer).read_text().partition("\n")[2])
    if stock:
        with (source / "src/world/scheduler/scenario.rs").open("a") as stream:
            stream.write("\n" + (HERE / "stock.rs").read_text().partition("\n")[2])
            if reference:
                stream.write("\n#[cfg(test)] use crate::world::network_tests::parity_match as intermission;\n")
                with (source / "src/world/network_tests.rs").open("a") as tests:
                    tests.write("\n" + (HERE / "intermission.rs").read_text().partition("\n")[2])
            else:
                stream.write("\n#[cfg(test)] fn intermission(_: &mut GameAssets) {}\n")
    # Collect the authored replay before the scheduler observer is present.
    replay = source / "src/world/scheduler/replay_tests.rs"
    with replay.open("a") as stream:
        stream.write("""
#[test]
fn observer_equivalence() {
    let path = std::path::PathBuf::from(std::env::var_os("REPLAY").unwrap());
    let (samples, _) = replay();
    assert_eq!(samples.len(), 120);
    let data = format!("{samples:?}");
    if std::env::var_os("BARE_REPLAY").is_some() {
        std::fs::write(path, data).unwrap();
    } else {
        assert!(data == std::fs::read_to_string(path).unwrap(), "observer changed replay");
    }
}
""")
    frame = source / "src/world/scheduler/frame.rs"
    hook = "            match &mut frame.work {"
    body = frame.read_text()
    assert body.count(hook) == 1
    body = body.replace(hook, "            #[cfg(test)] paired_boundary(self, frame);\n" + hook)
    boundary = (HERE / "boundary.rs").read_text().partition("\n")[2]
    if reference:
        boundary = boundary.replace("    use crate::save::Save;",
                                    "    if simulation.world.skirmish.is_some() { return; }\n    use crate::save::Save;")
    trace = path / "trace"
    trace.mkdir()
    env = dict(os.environ, STOCK=str(ROOT / "assets"), TRACE=str(trace), REFERENCE=str(reference or trace),
               CARGO_TARGET_DIR=str(CACHE / path.name), CARGO_NET_OFFLINE="true")
    env.pop("BARE_REPLAY", None)
    env.pop("MODERN_REFERENCE", None)
    if platform:
        env["MODERN_REFERENCE"] = "1"
    env["REPLAY"] = str(path / "replay")
    subprocess.run(["cargo", "test", "--locked", "-p", "openburseg", "--lib",
                    "scheduler::replay_tests::observer_equivalence"], cwd=source,
                   env=dict(env, BARE_REPLAY="1"), check=True)
    assert (path / "replay").stat().st_size > 0
    frame.write_text(body + "\n" + boundary)
    cases = ["::paired_", "gameplay_tests::resumption::", "placing_a_finished_refinery_dispatches",
             "scheduler::replay_tests::observer_equivalence" if platform else "scheduler::replay_tests::"]
    if platform and not reference:
        repeat = path / "repeat"
        repeat.mkdir()
        targets = [repeat, trace]
    else:
        targets = [trace]
    for target in targets:
        subprocess.run(["cargo", "test", "--locked", "-p", "openburseg", "--lib",
                        "--", "--test-threads=1", *cases], cwd=source,
                       env=dict(env, TRACE=str(target), REFERENCE=str(reference or target)), check=True)
    if len(targets) == 2:
        from filecmp import cmp
        assert sorted(p.name for p in repeat.iterdir()) == sorted(p.name for p in trace.iterdir())
        for record in repeat.iterdir():
            assert cmp(record, trace / record.name, shallow=False), record.name
    assert (trace / "pass-observer_equivalence").stat().st_size > 0
    # This additional stream is an instrumentation check, outside the historical manifest.
    (trace / "pass-observer_equivalence").rename(path / "observer-visits")
    for direct in ("true", "false"):
        for tick in range(1, 121):
            for field in ("state", "events", "pixels"):
                assert (trace / f"synthetic-{direct}-{tick:03}-{field}").stat().st_size > 0
    for mask in range(8):
        for field in ("market", "cue"):
            assert (trace / f"{field}-{mask}").stat().st_size > 0
    if stock:
        for house in ("Atreides", "Harkonnen", "Ordos"):
            for stage in range(1, 10):
                for tick in range(1, 9):
                    for field in ("state", "events", "pixels"):
                        assert (trace / f"stock-{house}-{stage}-{tick}-{field}").stat().st_size > 0
    assert len(list(trace.glob("market-*"))) == 8
    assert len(list(trace.glob("save-*"))) == 36
    assert len(list(trace.glob("panel-*"))) == len(list(trace.glob("yard-*"))) == 2
    for case in ["paired_campaign", "paired_panel",
                 "a_blocked_reinforcement_retries_the_same_delivery_without_aging_its_reserve"]:
        assert (trace / ("pass-" + case)).stat().st_size > 0
    if host:
        from host_probe import capture_host
        capture_host(source, env, ROOT)
    return {p.name: p for p in trace.iterdir()}


def browser(root, stock, wire):
    binaries = []
    env = dict(os.environ, CARGO_NET_OFFLINE="true",
               PLAYWRIGHT_BROWSERS_PATH=str(ROOT / "target/web-smoke/browsers"))
    if wire:
        env["CHECK_ORDERS"] = "1"
    for name in ("main", "candidate"):
        source = root / name / "source"
        with (source / "src/world/scheduler/scenario.rs").open("a") as stream:
            stream.write("\n" + (HERE / "entry.rs").read_text().partition("\n")[2])
        shutil.copyfile(HERE / "browser.rs", source / "examples/campaign_probe.rs")
        if wire and name == "candidate":
            shutil.copyfile(HERE / "wire.rs", source / "examples/wire.rs")
            with (source / "examples/campaign_probe.rs").open("a") as probe:
                probe.write("\nmod wire;\n")
        with (source / "Cargo.toml").open("a") as manifest:
            manifest.write('\n[[example]]\nname="campaign_probe"\ncrate-type=["cdylib"]\n')
        target = CACHE / name
        env["CARGO_TARGET_DIR"] = str(target)
        subprocess.run(["cargo", "build", "--locked", "--features", "test-support",
                        "--target", "wasm32-unknown-unknown", "--example", "campaign_probe"],
                       cwd=source, env=env, check=True)
        binaries.append(target / "wasm32-unknown-unknown/debug/examples/campaign_probe.wasm")
    if stock:
        pack = root / "assets.pack"
        subprocess.run(["python3", "-B", "tools/pack_local.py", "--output", pack],
                       cwd=ROOT, check=True)
        binaries.append(pack)
    subprocess.run(["node", HERE / "browser.cjs", *binaries], cwd=ROOT, env=env, check=True)


def compare_passes(name, reference, candidate):
    with reference.open("rb") as left, candidate.open("rb") as right:
        observation = 0
        while True:
            field = left.readline()
            other = right.readline()
            assert field == other, (name, observation, field, other)
            if not field:
                break
            count = int(field.split(maxsplit=1)[0])
            a, b = left.read(count), right.read(count)
            if len(a) != count or a != b:
                index = next((i for i, pair in enumerate(zip(a, b)) if pair[0] != pair[1]), min(len(a), len(b)))
                raise AssertionError((name, observation, field, index, a[index:index+8], b[index:index+8]))
            observation += 1
        assert observation > 0
        print(name, "visits", observation)


def compare_host(name, reference, candidate):
    with reference.open("rb") as left, candidate.open("rb") as right:
        poll = 0
        while True:
            field = left.readline()
            assert field == right.readline(), (name, poll, field)
            if not field:
                break
            kind, size = field.split()
            poll += int(kind == b"input")
            count = int(size)
            a, b = left.read(count), right.read(count)
            if len(a) != count or a != b:
                offset = next((i for i, pair in enumerate(zip(a, b)) if pair[0] != pair[1]), min(len(a), len(b)))
                raise AssertionError((name, poll, kind, offset, a[offset:offset+12], b[offset:offset+12]))
        assert poll > 0, name
        print(name, "polls", poll)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--network-reference", help="compare this network commit instead of the working tree")
    parser.add_argument("--reviewed", action="store_true", help="reproduce the original S2 failure")
    parser.add_argument("--stock", action="store_true", help="also run all local mission entries")
    parser.add_argument("--browser", action="store_true", help="compare WASM in local Chromium")
    parser.add_argument("--before-fix", action="store_true",
                        help="require exactly the known S2 difference on the working tree")
    parser.add_argument("--host", action="store_true", help="compare native campaign transitions with local assets")
    parser.add_argument("--wire", action="store_true", help="test v2 packets inside the candidate WASM build")
    args = parser.parse_args()
    if not __debug__:
        parser.error("trace assertions require non-optimized Python")
    if args.network_reference and (args.reviewed or args.before_fix):
        parser.error("choose a reference or historical reproduction, not both")
    if (args.stock or args.host) and not (ROOT / "assets/asset-manifest.tsv").is_file():
        parser.error("missing local asset manifest")
    revision = NETWORK if args.reviewed else args.network_reference
    if revision:
        revision = subprocess.check_output(
            ["git", "rev-parse", "--verify", "--end-of-options", revision + "^{commit}"],
            cwd=ROOT, text=True).strip()
    print("main", MAIN, "candidate", revision or "working tree", flush=True)
    if args.wire and (not args.browser or args.reviewed):
        parser.error("--wire requires --browser on the working tree")
    baseline = args.reviewed or args.before_fix
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as directory:
        root = Path(directory)
        expected = capture(root / "main", MAIN, None, args.stock, args.host)
        actual = capture(root / "candidate", revision, root / "main/trace", args.stock, args.host)
        assert actual.keys() == expected.keys()
        if args.stock and args.host:
            visits = {name for name in expected if name.startswith("pass-")}
            assert visits == PASSES, visits ^ PASSES
            assert len(expected) == 1456, len(expected)
            if not baseline:
                assert expected["cue-1"].read_bytes() == b"[]"
        differences = []
        for name in sorted(expected):
            if name.startswith("pass-"):
                compare_passes(name, expected[name], actual[name])
                continue
            if name.startswith("host-"):
                compare_host(name, expected[name], actual[name])
                continue
            left, right = expected[name].read_bytes(), actual[name].read_bytes()
            if left != right:
                index = next((i for i, (a, b) in enumerate(zip(left, right)) if a != b),
                             min(len(left), len(right)))
                print(name, index, left[index:index+32], right[index:index+32])
                differences.append(name)
        if baseline:
            assert expected["cue-1"].read_bytes() == b"[]"
            assert actual["cue-1"].read_bytes() == b"[Effect(47)]"
        assert differences == (["cue-1"] if baseline else []), differences[:5]
        print(f"{len(expected)} comparisons, {len(differences)} differences", flush=True)
        if args.browser:
            browser(root, args.stock, args.wire)


if __name__ == "__main__":
    main()
