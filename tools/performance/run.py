"""Run the same synthetic observers in isolated Git archives. No pack input."""
import argparse
import scroll
import hashlib
from compare import compare, parse, edge_layout
from render import instrument
import json
import os
import shutil
import sys
from pathlib import Path
from counters import install
import subprocess as sp
from urllib.request import urlopen

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CACHE = ROOT / "target/performance"
DEV = "96780d5b304d4b15fc2874ea44e2acad72fc4324"
API = "https://api.github.com/repos/odubinkin/openburseg/releases/latest"


def commit(ref):
    return sp.check_output(["git", "rev-parse", "--verify", "--end-of-options",
                            ref + "^{commit}"], cwd=ROOT, text=True).strip()


def stable():
    with urlopen(API, timeout=20) as response:
        data = json.load(response)
    if data["draft"] or data["prerelease"]:
        raise ValueError("Expected a published stable release")
    tag = data["tag_name"]
    return tag, commit("refs/tags/" + tag)


def replace(path, old, new):
    source = path.read_text()
    if source.count(old) != 1:
        raise ValueError(f"Observer needs review in {path}: {old}")
    path.write_text(source.replace(old, new))


def scenario_source(name):
    """Convert the module heading to a comment when appending to an existing module."""
    return (HERE / name).read_text().replace("//!", "//", 1)


def build(rev, target, mode):
    directory = CACHE / rev / mode
    directory.mkdir(parents=True, exist_ok=True)
    archive = directory / "source.tar"
    sp.run(["git", "archive", rev, "-o", archive], cwd=ROOT, check=True)
    sp.run(["tar", "-xf", archive], cwd=directory, check=True)
    archive.unlink()
    main = directory / "examples/render_audit.rs"
    parity = directory / "examples/render_audit/parity.rs"
    scenario = directory / "src/world/scheduler/scenario.rs"
    with scenario.open("a") as stream:
        stream.write(scenario_source("simulation.rs"))
        stream.write(scenario_source("retry.rs"))
        if mode == "route":
            stream.write(scenario_source("route.rs"))
        if mode == "components":
            stream.write(scenario_source("components.rs"))
        counter = "crate::world::WORLD_CLONES.with(|c| c.get())" if mode == "count" else "0"
        stream.write("fn clone_sample() -> usize {" + counter + "}\n")
    replace(parity, "        hud_pixels(n, &expected_pixels, &output.bytes, color.width as usize)",
            (HERE / "observe.rs.in").read_text() +
            "        hud_pixels(n, &expected_pixels, &output.bytes, color.width as usize)")
    replace(main, "async fn main() {", """async fn main() {
    assert_eq!(openburseg::PERF_BUILD, env!("PERF_BUILD"));
    info!("performance build {}", openburseg::PERF_BUILD);
    let assets = openburseg::authored_host_assets();
    let mode = env!("PERF_MODE");
    if mode == "edge" {
        openburseg::world::scheduler::scenario::retry(|s| info!("{}", s));
        let mut mixed = assets;
        for (i, tile) in mixed.battlefield.atlas.terrain.bytes.chunks_exact_mut(32).enumerate() {
            match i%4 {
                0 => tile.fill(0),
                1 => tile[7] &= 0x0f,
                2 => tile[5] &= 0xf0,
                _ => {}
            }
        }
        for group in &mut mixed.battlefield.metatiles {
            for (i, tile) in group.iter_mut().enumerate() {
                if i%2 == 1 {tile.0 |= 0x800;}
                if i%3 == 1 {tile.0 |= 0x1000;}
                if i%5 == 1 {tile.0 |= 0x8000;}
            }
        }
        workloads::run(&mixed).await;
        info!("audit complete");
        return;
    }
    openburseg::world::scheduler::scenario::measure(&assets, mode, get_time, |s| info!("{}", s), allocations::count);
    if mode == "trace" {
        parity::run(&assets, true).await;
    }
    workloads::run(&assets).await;
    info!("audit complete");
    return;
""")
    if mode == "route":
        replace(main, '    let mode = env!("PERF_MODE");', """    openburseg::world::scheduler::scenario::route_probe(get_time, |s| info!("{}",s));
    info!("audit complete");
    return;
    let mode = env!("PERF_MODE");""")
    if mode == "components":
        replace(scenario, "                records = sim.world.units().len();",
                """                components(name, sim.world(), clock, &emit);
                records = sim.world.units().len();""")
        replace(main, "    workloads::run(&assets).await;\n    info!", "    info!")
    workloads = directory / "examples/render_audit/workloads.rs"
    instrument(workloads, replace)
    if mode in ("scroll", "dirty"):
        scroll.install_scroll(workloads, main, replace, mode)
    if mode != "count":
        replace(main, '#[path = "render_audit/allocations.rs"]\nmod allocations;',
                'mod allocations { pub fn count()->usize {0} pub fn bytes()->usize {0} }')
    else:
        install(directory / "src", replace)
        replace(scenario, "            let mut samples = Vec::with_capacity(ticks);",
                """            crate::world::PERF.with(|cell| cell.set([0;4]));
            let mut samples = Vec::with_capacity(ticks);""")
        replace(scenario, '            emit(&format!("stats {name}',
                """            let [script,terrain,empty,sight]=crate::world::PERF.with(|cell| cell.get());
            emit(&format!("copies {name} script={script} terrain={terrain} empty={empty} sight={sight}"));
            emit(&format!("stats {name}""")
    # Archive timestamps can precede an existing cache entry for a different
    # checkout. Make the library fingerprint depend on the exact input too.
    version = hashlib.sha256()
    for source in sorted(HERE.iterdir()):
        if source.suffix in (".py", ".rs", ".in"):
            version.update(source.read_bytes())
    build_id = f"{rev}-{mode}-{target}-{version.hexdigest()}"
    with (directory / "src/lib.rs").open("a") as stream:
        stream.write('\n/// Audit build identity.\npub const PERF_BUILD: &str = env!("PERF_BUILD");\n')
    for name in ("relay/src/lib.rs", "tools/save-derive/src/lib.rs"):
        (directory / name).touch()
    out = CACHE / "build"
    command = ["cargo", "build", "--locked", "--release", "--features",
               "graphical,test-support", "--example", "render_audit"]
    binary = out / "release/examples/render_audit"
    if target == "web":
        command += ["--target", "wasm32-unknown-unknown"]
        binary = out / command[-1] / "release/examples/render_audit.wasm"
    env = dict(os.environ, CARGO_TARGET_DIR=str(out), OPENBURSEG_SKIP_ASSET_TESTS="1",
               PERF_MODE=mode, PERF_BUILD=build_id)
    with (directory / (target + ".build")).open("w") as log:
        sp.run(command, cwd=directory, env=env, stderr=log, check=True)
    local = directory / binary.name
    shutil.copy2(binary, local)
    return local


def capture(binary, path, target):
    command = [binary]
    if sys.platform == "darwin":
        command = ["/usr/bin/time", "-l", binary]
    if target == "web":
        loader = ROOT / "target/audit-loader/mq_js_bundle.js"
        if path.parent.name in ("time", "route", "components", "scroll", "dirty"):
            clock = path.parent / "monotonic.js"
            shutil.copyfile(loader, clock)
            replace(clock, "Date.now() / 1000.0", "performance.now() / 1000.0")
            loader = clock
        command = ["node", "tools/render_audit.cjs", loader, binary]
    with path.open("w") as log:
        sp.run(command, cwd=ROOT, stdout=log, stderr=sp.STDOUT, check=True, timeout=1800)
    output = path.read_text()
    if path.parent.name == "count" and ("copies S3 " not in output or "clones=0 " in output):
        raise ValueError(f"Missing operation counters: {path}")
    if "audit complete" not in output:
        raise ValueError(f"Unfinished audit: {path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=["native", "web"])
    parser.add_argument("mode", choices=["trace", "edge", "time", "count", "route", "components", "scroll", "dirty"])
    parser.add_argument("revision", nargs="?", default="HEAD")
    parser.add_argument("--reuse-reference", action="store_true",
                        help="Within one unchanged series, revalidate existing stable and dev logs")
    args = parser.parse_args()
    parity = args.mode in ("trace", "edge", "route", "scroll", "dirty")
    if parity:
        release = stable()
        print("Stable", *release, flush=True)
        revisions = [release[1], DEV, commit(args.revision)]
    else:
        revisions = [commit(args.revision)]
    reference = None
    for rev in dict.fromkeys(revisions):
        reuse = args.reuse_reference and parity and rev in (release[1], DEV)
        if not reuse:
            binary = build(rev, args.target, args.mode)
        for run in range(2 if parity and reference is None else 1):
            path = CACHE / rev / args.mode / f"{args.target}-{run}.log"
            print(path, flush=True)
            if not reuse:
                capture(binary, path, args.target)
            if parity:
                log = path.read_text()
                if "audit complete" not in log:
                    raise ValueError(f"Incomplete reference {path}")
                layout = edge_layout() if args.mode == "edge" else None
                if args.mode == "route":
                    layout = (("route", n, "state events rng") for n in range(1, 241))
                if args.mode in ("scroll", "dirty"):
                    layout = scroll.layout()
                records = parse(log, layout)
                compare(reference or records, records)
                if reference is None:
                    reference = records
    if parity and release != stable():
        raise ValueError("Stable release changed. Repeat comparison.")


if __name__ == "__main__":
    main()
