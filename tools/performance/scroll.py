"""Continuous retained rendering vs independent full redraw, after timed runs."""
CASES = ("Scroll", "Classic", "Open", "Partial")


def layout():
    for case in CASES:
        for frame in range(1, 37):
            for _ in range(2):
                yield case, frame, "pixels"


def install_scroll(workloads, main, replace, mode):
    replace(main, "    openburseg::world::scheduler::scenario::measure(&assets, mode, "
            "get_time, |s| info!(\"{}\", s), allocations::count);", "")
    source = workloads.read_text()
    start = source.index("    for work in [", source.index("pub(super) async fn run"))
    end = source.index("        let mut battle", start)
    cases = ", ".join("Work::" + name for name in CASES)
    workloads.write_text(source[:start] + f"    for work in [{cases}] {{\n" + source[end:])
    replace(workloads, "self.camera.pan(self.world.map.region,dx,dy);", """
                let (dx,dy) = if matches!(work, Work::Open | Work::Partial) {
                    (if frame < 18 {5} else {-5}, 2)
                } else { (dx,dy) };
                if work == Work::Partial && frame % 3 == 0 {
                    let cell = Cell { x: 24, y: 23 };
                    openburseg::world::scheduler::scenario::toggle(&mut self.world, cell);
                }
                self.camera.pan(self.world.map.region,dx,dy);""")
    scenario = main.parent.parent / "src/world/scheduler/scenario.rs"
    with scenario.open("a") as stream:
        stream.write("""
pub fn toggle(world: &mut World, cell: Cell) {
    let tile = world.map.at_mut(cell);
    tile.revealed = !tile.revealed;
}
""")
    replace(workloads, 'if matches!(env!("PERF_MODE"), "trace" | "edge") {',
            'if let Some(reference) = reference.as_mut() {')
    replace(workloads, '"time" => 5,', '"scroll" | "dirty" => 6, "time" => 5,')
    replace(workloads, '            let mut driver = Driver::new(assets, work);\n            let before',
            """            let mut reference = (run == 6).then(|| Battle::new(assets).unwrap());
            let mut driver = Driver::new(assets, work);
            let before""")
    replace(workloads, "                    battle.force_redraw();",
            """                    reference.configure_display(Some(view), settings).unwrap();
                    let battle = reference;
                    battle.force_redraw();""")
    replace(workloads, "let other = read(&mut battle, &refreshed);",
            "let other = read(battle, &refreshed);")
    replace(workloads, "            if run == 0 {", "            if run == 0 || run == 6 {")
    battle = main.parent.parent / "src/bin/host/renderer/battle.rs"
    replace(battle, "            if let Some(terrain) =", """            let land_start = get_time();
            if let Some(terrain) =""")
    replace(battle, "            if projection_changed || previous_outline",
            """            LAND_MS.with(|ms| ms.set(ms.get() + (get_time()-land_start)*1000.));
            if projection_changed || previous_outline""")
    with battle.open("a") as stream:
        stream.write("\nthread_local! { pub static LAND_MS: std::cell::Cell<f64> = const {std::cell::Cell::new(0.)}; }\n")
    replace(workloads, "            if run == 0 || run == 6 {", """
            let elapsed = super::battle::LAND_MS.with(|ms| ms.replace(0.));
            if run == 0 || run == 6 {""")
    replace(workloads, "            let allocated = allocations::count() - allocated;",
            """            info!("land {work:?} {run} {:.5}", elapsed / FRAMES as f64);
            let allocated = allocations::count() - allocated;""")
    if mode == "dirty":
        replace(workloads, "                self.camera.pan(self.world.map.region,dx,dy);", """
                openburseg::world::scheduler::scenario::change(&mut self.world, assets, frame);
                self.camera.pan(self.world.map.region,dx,dy);""")
        with scenario.open("a") as stream:
            stream.write("""
pub fn change(world: &mut World, assets: &GameAssets, frame: usize) {
    world.advance_visual_animations(assets, 2);
    world.map.advance_marker_display(2);
    for (x,overlay) in [(22,75),(23,111),(24,43),(25,52 + (frame % 16) as u8)] {
        world.map.at_mut(Cell {x,y:23}).overlay=overlay;
    }
}
""")
