"""Run the same host inputs in both native test builds, comparing each display poll."""
from pathlib import Path
import os
import subprocess

CASES = [
    "gameplay_settings_pause_the_actor_pass_and_resume_after_loading",
    "mouse_opens_the_yard_and_the_exit_card_returns_through_the_mission_reveal",
    "mouse_market_purchase_closes_starport_and_keeps_the_debit_after_the_reveal",
    "choosing_another_house_defers_mission_load_until_after_the_briefing",
    "campaign_results_route_a_regular_victory_to_briefing_and_the_final_victory_to_credits",
    "password_cancel_returns_to_settings_and_an_accepted_password_opens_its_briefing",
    "loading_a_checkpoint_deploys_the_next_mission",
    "defeats_and_final_victories_leave_saves_unchanged",
    "save_and_restore_a_running_battlefield",
    "paired_pacing_changes",
]

# Each test runs in its own harness thread and records only under target.
OBSERVER = """
fn parity_record(kind: &str, data: &[u8]) {
    use std::io::Write;
    let thread = std::thread::current();
    let test = thread.name().unwrap().rsplit("::").next().unwrap();
    let dir = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    let mut file = std::fs::OpenOptions::new().create(true).append(true)
        .open(dir.join(format!("host-{test}"))).unwrap();
    writeln!(file, "{kind} {}", data.len()).unwrap();
    file.write_all(data).unwrap();
}
"""


def capture_host(source, env, root):
    (source / "assets").symlink_to(root / "assets", target_is_directory=True)
    play = source / "src/bin/play.rs"
    text = play.read_text()
    start = text.index("        use openburseg::audio::AudioBank;", text.index("fn stock_graphics_with_silent_audio"))
    end = text.index("        (assets, audio)", start)
    text = text[:start] + '''        let assets = GameAssets::load("assets").unwrap();
        let audio = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
''' + text[end:]
    play.write_text(text + OBSERVER)
    graphics = source / "src/bin/host/test_graphics.rs"
    graphics.write_text(graphics.read_text().replace("    (result, draw)", '''
    crate::parity_record("input", format!("{:?}", (frame.elapsed, frame.mouse,
        frame.window, frame.gamepad, frame.keys, frame.text, frame.buttons)).as_bytes());
    crate::parity_record("pixels", draw.as_ref().map_or(&[][..], |d| d.pixels.as_slice()));
    (result, draw)'''))
    for relative in ["audio_output/mod.rs", "audio_output/desktop/mod.rs"]:
        audio = source / "src/bin" / relative
        key = "pub fn accept(&mut self, command: Command) {"
        audio.write_text(audio.read_text().replace(key, key + '''
            crate::parity_record("command", format!("{command:?}").as_bytes());'''))
    host = source / "src/bin/host/tests.rs"
    key = "fn observe(host: &mut Host, input: graphics::Frame) {"
    text = host.read_text()
    # The old hardcoded pointer position no longer hits Sound on pinned main.
    # Use the same keyboard navigation on both sides, retaining all assertions.
    start = text.index("    let sound = graphics::Frame", text.index("fn gameplay_settings_pause"))
    end = text.index("    observe(&mut host, sound);", start)
    text = text[:start] + """
    for _ in 0..6 {
        observe(&mut host, graphics::Frame { keys: &[KeyCode::Down], ..idle });
        for _ in 0..8 { observe(&mut host, idle); }
    }
    let sound = graphics::Frame { keys: &[KeyCode::Enter], ..idle };
""" + text[end:]
    host.write_text(text.replace(key, key + '''
    crate::parity_record("mission", format!("{:?}", (
        host.tick, host.simulation.tick(), host.simulation.random(),host.camera,
        host.simulation.display_tick(), host.simulation.outcome())).as_bytes());'''))
    with host.open("a") as stream:
        stream.write("""
#[test]
fn paired_pacing_changes() {
    let mut host = direct_mission();
    let first = host.simulation.tick();
    for elapsed in [0.01, 0.02, 0.04, 0.08, 0.02] {
        for _ in 0..12 {
            observe(&mut host, graphics::Frame { elapsed, ..Default::default() });
        }
    }
    assert!(!host.halted && host.simulation.tick() > first);
}
""")
    subprocess.run(["cargo", "test", "--locked", "-p", "openburseg", "--bin", "openburseg",
                    "--features", "graphical", "--", "--include-ignored", "--test-threads=1",
                    *CASES], cwd=source, env=env, check=True)
    for case in CASES:
        assert (Path(env["TRACE"]) / ("host-" + case)).stat().st_size > 0
