"""Extend the archived renderer's real workload loop without changing the game."""
from pathlib import Path


def instrument(path, replace):
    replace(path, "enum Work {", "enum Work { Classic, Hidden, Partial, Open,")
    replace(path, "        let camera = Camera {", """        if let Some(amount) = match work {
            Work::Hidden => Some(0), Work::Partial => Some(1), Work::Open => Some(2), _ => None
        } {
            openburseg::world::scheduler::scenario::coverage(&mut world, amount);
        }
        let camera = Camera {""")
    replace(path, "mode: Mode::Extended(zoom),",
            "mode: if work == Work::Classic {Mode::Classic} else {Mode::Extended(zoom)},")
    replace(path, "Work::Scroll | Work::Combat | Work::Hud | Work::Radar",
            "Work::Scroll | Work::Combat | Work::Hud | Work::Radar | Work::Classic | Work::Hidden | Work::Partial | Work::Open")
    replace(path, "if work == Work::Scroll {", "if matches!(work, Work::Scroll | Work::Classic | Work::Hidden | Work::Partial | Work::Open) {")
    replace(path, """                self.camera.pan(
                    self.world.map.region,
                    if frame < FRAMES / 2 { 5 } else { -5 },
                    2,
                );""", """                let d = [1, 8, 32][frame/12] * if frame%4 < 2 {1} else {-1};
                let (dx,dy) = match frame {
                    10 => (-4096,-4096), 11 => (4096,4096),
                    _ => match (frame/4)%3 {0=>(d,0),1=>(0,d),_=>(d,d)},
                };
                self.camera.pan(self.world.map.region,dx,dy);""")
    source = path.read_text()
    start = source.index("    ]\n    .into_iter()", source.index("pub(super) async fn run"))
    end = source.index("        let mut battle", start)
    path.write_text(source[:start] + "        Work::Classic, Work::Hidden, Work::Partial, Work::Open,\n    ] {\n" + source[end:])
    replace(path, "        let mut battle = Battle::new(assets).unwrap();",
            """        if env!("PERF_MODE") == "edge" && !matches!(work, Work::Hidden | Work::Partial | Work::Open) {
            continue;
        }
        let mut battle = Battle::new(assets).unwrap();""")
    replace(path, "for run in 0..=3", '''for run in 0..=match env!("PERF_MODE") {
        "time" => 5, "trace" | "edge" => 0, _ => 1
    }''')
    replace(path, "                prep += prepared - start;",
            Path(__file__).with_name("frames.rs.in").read_text() + "                prep += prepared - start;")
    replace(path, "            intervals.sort_by(f64::total_cmp);",
            '            info!("intervals {:?} {} {:.4?}", work, run, intervals);\n            intervals.sort_by(f64::total_cmp);')
