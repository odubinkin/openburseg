//! Local playback has no transport, token or live world.
use super::*;

/// Present local recordings and wait for the user's choice.
/// Returns the loaded recording, cancellation, or an error listing or opening files.
#[cfg(not(target_arch = "wasm32"))]
async fn select() -> net::Result<Option<Vec<u8>>> {
    use std::io::Read;
    let dir = openburseg::native_storage::data_directory()
        .ok_or(Error::Unavailable)?
        .join("replays");
    let mut paths = std::fs::read_dir(dir)
        .map_err(|_| Error::Unavailable)?
        .flatten()
        .filter(|e| {
            e.file_type().is_ok_and(|t| t.is_file())
                && e.path().extension().is_some_and(|s| s == "obsr")
        })
        .map(|e| e.path())
        .collect::<Vec<_>>();
    if paths.is_empty() {
        return Err(Error::Unavailable);
    }
    paths.sort_unstable();
    paths.reverse();
    let mut page = 0;
    let nav = RefCell::new(Navigation::default());
    loop {
        next_frame().await;
        let mut ui = Ui::new();
        ui.navigate(&nav);
        ui.page("Local seat recordings");
        for (row, path) in paths.iter().skip(page * 9).take(9).enumerate() {
            if ui.button(
                60.,
                125. + row as f32 * 40.,
                820.,
                &path.file_name().unwrap().to_string_lossy(),
            ) {
                let mut bytes = Vec::new();
                std::fs::File::open(path)
                    .and_then(|f| f.take(256 * 1024 * 1024 + 1).read_to_end(&mut bytes))
                    .map_err(|_| Error::Unavailable)?;
                return Ok(Some(bytes));
            }
        }
        if ui.button(60., 530., 150., "Back") || ui.back() {
            return Ok(None);
        }
        if page > 0 && ui.button(490., 530., 180., "Newer") {
            page -= 1
        }
        if (page + 1) * 9 < paths.len() && ui.button(690., 530., 180., "Older") {
            page += 1
        }
    }
}

/// Request a replay file from the browser picker.
/// Returns the selected bytes, cancellation, or an error from the bridge.
#[cfg(target_arch = "wasm32")]
async fn select() -> net::Result<Option<Vec<u8>>> {
    #[link(wasm_import_module = "env")]
    #[allow(unsafe_code, reason = "Browser env ABI")]
    // SAFETY: picker commands and status use no memory arguments.
    unsafe extern "C" {
        /// Ask JavaScript to show the replay file picker.
        safe fn obs_pick_replay();
        /// Poll the browser for the selected replay length.
        /// Returns a positive length, zero while waiting, or a negative cancellation or error code.
        safe fn obs_replay_size() -> i32;
        /// Copy the selected replay bytes into WASM memory.
        ///
        /// - `n` expected byte count and destination capacity.
        /// - `ptr` pointer to writable replay storage.
        ///
        /// Returns one on success and zero if the selected file could not be copied.
        fn obs_read_replay(ptr: *mut u8, n: usize) -> i32;
    }
    /// Transfer the current selection without yielding to the event loop.
    /// - `bytes` Exact writable capacity.
    /// Returns whether JavaScript copied the entire selection.
    #[allow(unsafe_code, reason = "Synchronous replay copy")]
    fn copy(bytes: &mut [u8]) -> bool {
        // SAFETY: JS checks the exact length before writing and retains no pointer.
        unsafe { obs_read_replay(bytes.as_mut_ptr(), bytes.len()) == 1 }
    }
    obs_pick_replay();
    let nav = RefCell::new(Navigation::default());
    loop {
        next_frame().await;
        let mut ui = Ui::new();
        ui.navigate(&nav);
        ui.page("Choose a local .obsr recording");
        if ui.button(60., 530., 150., "Back") || ui.back() {
            return Ok(None);
        }
        match obs_replay_size() {
            -1 => return Ok(None),
            0 => continue,
            n if (1..=256 * 1024 * 1024).contains(&n) => {
                return crate::web_transfer::receive(n as usize, 256 << 20, copy)
                    .map(Some)
                    .ok_or(Error::Invalid);
            }
            _ => return Err(Error::Limit),
        }
    }
}

/// Open and play a local multiplayer recording.
///
/// - `assets` assets used to play and render the recording.
/// - `sound` output for recorded sound cues.
///
/// Returns success on cancellation or normal exit, or a recording error.
pub(super) async fn open(assets: &GameAssets, sound: &mut Sound<'_>) -> net::Result<()> {
    let Some(bytes) = select().await? else {
        return Ok(());
    };
    let replay = Replay::parse(&bytes)?;
    drop(bytes);
    let mut player = replay.player()?;
    let step = if player.view().settings.fast { 16 } else { 20 };
    let mut field = Battlefield::new();
    let mut tick = replay.start();
    let mut last = now();
    let mut paused = false;
    let nav = RefCell::new(Navigation::default());
    loop {
        next_frame().await;
        let time = now();
        if !paused {
            let n = (time - last) / step;
            tick = tick.saturating_add(n).min(replay.end());
            last += n * step;
            let cues = player.advance(tick)?;
            sound.play(assets, &cues, &mut field);
            paused = tick == replay.end();
        } else {
            last = time
        }
        let mut ui = Ui::new();
        ui.navigate(&nav);
        field.replay(&ui, assets, player.view(), tick, sound.settings);
        ui.rect(742., 0., 218., 48., BG);
        ui.rect(740., 222., 220., 378., BG);
        ui.rect(0., 559., 740., 41., BG);
        let gap = player
            .gap
            .map_or(String::new(), |t| format!("   /   Refresh gap at {t}"));
        let status = if replay.result().is_none() {
            "Incomplete"
        } else {
            "Replay"
        };
        ui.text(
            16.,
            585.,
            19.,
            &format!("{status}   {tick} / {}{gap}", replay.end()),
            GOLD,
        );
        if ui.button(748., 10., 198., "Back") || ui.back() {
            return Ok(());
        }
        if ui.button(748., 238., 198., if paused { "Play" } else { "Pause" })
            || is_key_pressed(KeyCode::Space)
        {
            paused = !paused
        }
        let mut seek = None;
        if ui.button(748., 278., 198., "Earlier") {
            seek = Some(tick.saturating_sub(1000))
        }
        if ui.button(748., 318., 198., "Later") {
            seek = Some(tick.saturating_add(1000))
        }
        if ui.button(748., 358., 198., "Restart") {
            seek = Some(replay.start());
            paused = false
        }
        if let Some(target) = seek {
            tick = target.clamp(replay.start(), replay.end());
            player.seek(tick)?;
            last = time;
        }
    }
}
