//! Guest and host match loops.
use super::*;

/// Copy just the endpoint or room code, without a trailing newline.
/// - `value` Connection text to copy.
/// Returns whether copying succeeded.
#[cfg(not(target_arch = "wasm32"))]
fn copy_connection(value: &str) -> bool {
    miniquad::window::clipboard_set(value);
    if miniquad::window::clipboard_get().as_deref() == Some(value) {
        return true;
    }
    // Some macOS window backends fail to publish the pasteboard string.
    #[cfg(target_os = "macos")]
    {
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        if let Ok(mut child) = Command::new("/usr/bin/pbcopy")
            .stdin(Stdio::piped())
            .spawn()
        {
            let written = child
                .stdin
                .take()
                .is_some_and(|mut pipe| pipe.write_all(value.as_bytes()).is_ok());
            return child.wait().is_ok_and(|status| status.success()) && written;
        }
    }
    false
}

/// Run the guest lobby, match, and reconnect loop.
///
/// - `address` relay URL or LAN endpoint.
/// - `assets` game assets for compatibility, audio, and rendering.
/// - `code` optional relay invitation.
/// - `sound` output for multiplayer sound cues.
///
/// Returns success when the player leaves, or a transport or protocol error.
pub(super) async fn guest_room(
    assets: &GameAssets,
    address: &str,
    code: Option<&str>,
    sound: &mut Sound<'_>,
) -> net::Result<()> {
    let font = settings_font(assets);
    let mut client = Client::new(assets, "Guest".into(), now())?;
    let mut socket = Some(connect(address, code, false)?);
    let mut field = Battlefield::new();
    let nav = RefCell::new(Navigation::default());
    let mut pending_replay = None;
    let mut retry = 0;
    let mut deadline = None;
    loop {
        let time = now();
        if let Some(link) = socket.as_mut() {
            if let Err(e) = link.pump(&mut client, time) {
                if !matches!(client.phase(), PLAY | RESULTS) && client.error.is_none() {
                    return Err(e);
                }
                client.disconnect();
                socket = None;
                deadline.get_or_insert(time + 60000);
                retry = if client.seat == EMPTY {
                    u64::MAX
                } else {
                    time + 1000
                };
            } else if client.connected {
                deadline = None
            }
        } else if time >= retry {
            if deadline.is_some_and(|end| time >= end) {
                return Err(Error::Timeout);
            }
            client.resume(time)?;
            socket = Some(connect(address, code, true)?)
        }
        let mut ui = Ui::new();
        ui.font = Some(font.clone());
        if let Some((code, detail)) = client.error.take().filter(|(code, _)| *code != 8) {
            if code == 12 {
                socket = None;
                retry = u64::MAX;
                client.state = None;
            }
            if client.seat == EMPTY && matches!(code, 1 | 4 | 10 | 11) {
                socket = None;
                retry = u64::MAX;
            }
            field.notice = if code == 7 {
                format!("Refresh available in {} ms", detail)
            } else {
                error(code).into()
            }
        }
        let phase = client.phase();
        if phase == ABORTED {
            return Err(Error::Unavailable);
        }
        #[cfg(target_arch = "wasm32")]
        if client.flush_replay(browser::store_window).is_err() {
            field.notice = "Replay storage failed".into();
        }
        if phase != RESULTS {
            pending_replay = None;
        }
        if let Some(view) = client.replica.view() {
            ui.navigate(&nav);
            let enabled = client.can_order();
            let event = field.draw(
                &ui,
                assets,
                view,
                false,
                enabled,
                client.pending.len(),
                client.observed_tick,
                sound,
            );
            if !client.connected || client.refreshing || !matches!(phase, PLAY | RESULTS) {
                ui.rect(0., 0., 740., 48., BG);
            }
            if !client.connected {
                ui.text(20., 36., 24., "Disconnected - reconnecting", GOLD)
            } else if client.refreshing {
                ui.text(20., 36., 24., "Refreshing state", GOLD)
            } else if phase != PLAY && phase != RESULTS {
                ui.text(
                    20.,
                    36.,
                    24.,
                    if phase == COUNTDOWN {
                        "Get ready"
                    } else {
                        "Loading"
                    },
                    GOLD,
                )
            }
            let event = if matches!(event, Event::Leave) {
                event
            } else if let Some(progress) = client.progress() {
                field.notice = format!("Downloading replay {progress}%");
                Event::None
            } else if let Some(action) = pending_replay.take() {
                if client.replay.is_some() {
                    field.notice.clear();
                    action
                } else {
                    field.notice = "Download failed. Try again".into();
                    Event::None
                }
            } else {
                event
            };
            match event {
                Event::Issue(ids, intent) if enabled => {
                    let port = matches!(intent, Intent::Purchase { .. }).then(|| ids[0]);
                    let id = client.order(ids, intent)?;
                    field.submitted(id, port);
                }
                Event::Leave => return Ok(()),
                Event::Save | Event::Watch if client.replay.is_none() => {
                    #[cfg(target_arch = "wasm32")]
                    browser::obs_archive_reset();
                    if client.fetch_replay().is_ok() {
                        pending_replay = Some(event)
                    } else {
                        field.notice = "Recording unavailable".into()
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                Event::Save => field.save(client.replay.as_ref()),
                #[cfg(target_arch = "wasm32")]
                Event::Save => {
                    browser::obs_archive_save();
                    field.notice = "Replay downloaded".into();
                }
                Event::Watch => {
                    let identity = view.identity.clone();
                    let result =
                        playback::watch(&mut &*assets, sound, client.replay.clone(), |a| {
                            if let Some(link) = socket.as_mut() {
                                if link.pump(&mut client, now()).is_err() {
                                    client.disconnect();
                                    socket = None;
                                    deadline = Some(now() + 60000);
                                    retry = now() + 1000;
                                    return Ok(None);
                                }
                            }
                            Ok((client.phase() == RESULTS
                                && client
                                    .replica
                                    .view()
                                    .is_some_and(|v| v.identity == identity))
                            .then_some(*a))
                        })
                        .await;
                    if let Err(e) = result {
                        field.notice = format!("Replay error ({e:?})");
                    }
                }
                _ => (),
            }
            field.receive(&mut client.results);
            sound.play(assets, &client.cues, &mut field);
            client.cues.clear();
        } else {
            ui.navigate(&nav);
            sound.music(assets, false);
            ui.page("Guest");
            if let Some(state) = client
                .state
                .as_ref()
                .filter(|s| s.phase == OPEN && client.seat < 3)
            {
                match lobby(&ui, state, client.seat, &client.latency, assets, &mut false) {
                    Some(Action::Choose(h)) => client.choose(h)?,
                    Some(Action::Ready(on)) => client.ready(on)?,
                    _ => (),
                }
            } else {
                ui.text(
                    58.,
                    170.,
                    23.,
                    if socket.is_none() {
                        "Cannot join room"
                    } else {
                        "Waiting for the host..."
                    },
                    PALE,
                )
            }
            ui.text(58., 485., 20., &field.notice, GOLD);
            if ui.button(58., 532., 144., "Leave") || ui.back() {
                return Ok(());
            }
        }
        next_frame().await
    }
}
/// Run the native host lobby and the authoritative multiplayer session.
///
/// - `relay` relay URL, or None to host on the LAN.
/// - `assets` game assets used to prepare and render the match.
/// - `sound` output for multiplayer sound cues.
///
/// Returns success on normal exit, or an error from setup, transport, or the match.
#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn host_room(
    assets: &mut GameAssets,
    relay: Option<&str>,
    sound: &mut Sound<'_>,
) -> net::Result<()> {
    let (mut io, addresses) = if let Some(url) = relay {
        (HostIo::online(url)?, Vec::new())
    } else {
        HostIo::host_lan()?
    };
    let mut page = 0;
    let pages = addresses.len();
    let mut server = Server::new(Compatibility::local(assets)?)?;
    let mut notice = String::new();
    let mut bot_choice = false;
    let font = settings_font(assets);
    let mut confirmation = None;
    let nav = RefCell::new(Navigation::default());
    let dialog = RefCell::new(Navigation::default());
    loop {
        while server.state().phase == OPEN {
            sound.music(assets, false);
            io.pump(&mut server, None, now())?;
            let mut ui = Ui::new();
            ui.font = Some(font.clone());
            if confirmation.is_some() {
                ui.navigate(&dialog);
                ui.page("Confirm start");
            } else {
                ui.navigate(&nav);
            }
            if confirmation.is_none() {
                let (label, value) = if relay.is_some() {
                    ("Room code", io.address())
                } else {
                    (
                        "Host IP",
                        addresses.get(page).map(|addr| addr.ip().to_string()),
                    )
                };
                ui.page(if relay.is_some() { "INTERNET" } else { "LAN" });
                if let Some(value) = value {
                    let text = format!("{label}: {value}");
                    let width = (34. * text.len() as f32 * 0.54).min(465.);
                    ui.text(310., 78., width / (text.len() as f32 * 0.54), &text, PALE);
                    if ui.copy_button(310. + width + 8., 52.) {
                        notice = if copy_connection(&value) {
                            format!("Copied {value}")
                        } else {
                            "Clipboard unavailable".into()
                        };
                    }
                    if pages > 1 && ui.button(831., 52., 85., &format!("{}/{} >", page + 1, pages))
                    {
                        page = (page + 1) % pages;
                    }
                } else {
                    ui.text(
                        310.,
                        78.,
                        26.,
                        if relay.is_some() {
                            "Connecting..."
                        } else {
                            "No LAN address found"
                        },
                        PALE,
                    );
                }
            }
            if let Some(start @ Action::StartWithout { guests, .. }) = confirmation {
                let state = server.state();
                if confirmation != state.start_action() {
                    confirmation = None;
                    notice = "Lobby changed. Review players before starting.".into();
                } else {
                    let slot = guests.trailing_zeros() as usize;
                    let house = HOUSES
                        .get(state.houses[slot] as usize)
                        .copied()
                        .unwrap_or("No house");
                    ui.text(58., 200., 26., "Start without this player?", GOLD);
                    ui.text(
                        58.,
                        258.,
                        21.,
                        &format!("Guest {} ({house}) has not confirmed readiness.", slot + 1),
                        PALE,
                    );
                    ui.text(
                        58.,
                        298.,
                        21.,
                        "The match will start without this guest.",
                        PALE,
                    );
                    if ui.button(58., 360., 240., "Start without guest") {
                        confirmation = None;
                        if let Err(e) = server.configure(start, now()) {
                            notice = format!("Lobby: {e:?}");
                        }
                    } else if ui.button(320., 360., 152., "Cancel") || ui.back() {
                        confirmation = None;
                    }
                }
                next_frame().await;
                continue;
            }
            if let Some(action) = lobby(
                &ui,
                server.state(),
                0,
                &server.latency,
                assets,
                &mut bot_choice,
            ) {
                if matches!(action, Action::StartWithout { .. }) {
                    confirmation = Some(action);
                } else {
                    notice = match server.configure(action, now()) {
                        Ok(()) => String::new(),
                        Err(e) => format!("Lobby: {e:?}"),
                    }
                }
            }
            let pending = server
                .pending()
                .next()
                .map(|(id, name)| (id, name.to_string()));
            if let Some((id, name)) = pending {
                ui.text(58., 488., 21., &format!("Join request: {name}"), GOLD);
                if ui.button(500., 466., 140., "Accept") {
                    server.confirm(id, true)?
                }
                if ui.button(650., 466., 140., "Decline") {
                    server.confirm(id, false)?
                }
            } else {
                ui.text(58., 488., 20., &notice, GOLD)
            }
            if ui.button(58., 532., 150., "Close room") || ui.back() {
                return Ok(());
            }
            next_frame().await
        }
        let mut game = server.prepare(assets, now())?;
        let mut field = Battlefield::new();
        loop {
            io.pump(&mut server, Some(&mut game), now())?;
            field.receive(&mut server.results);
            sound.play(game.assets(), &server.cues, &mut field);
            let phase = server.state().phase;
            if phase == OPEN {
                break;
            }
            if phase == ABORTED {
                return Err(Error::Unavailable);
            }
            let mut ui = Ui::new();
            ui.font = Some(font.clone());
            ui.navigate(&nav);
            let view = game.view(0)?;
            if phase == RESULTS && server.replay.is_none() {
                field.notice = "Recording unavailable. Check storage and the 256 MiB limit.".into();
            }
            let enabled = phase == PLAY && view.status.ending.is_none() && !view.defeated();
            let event = field.draw(
                &ui,
                game.assets(),
                view,
                true,
                enabled,
                0,
                game.tick(),
                sound,
            );
            if matches!(phase, LOADING | COUNTDOWN) {
                ui.rect(0., 0., 740., 48., BG);
                ui.text(
                    22.,
                    36.,
                    24.,
                    if phase == COUNTDOWN {
                        "Get ready"
                    } else {
                        "Waiting for guests"
                    },
                    GOLD,
                )
            }
            match event {
                Event::Issue(subjects, intent) if enabled => {
                    let order = Order {
                        match_id: server.state().match_id,
                        id: game.next_id(0)?,
                        subjects,
                        intent,
                    };
                    let port =
                        matches!(order.intent, Intent::Purchase { .. }).then(|| order.subjects[0]);
                    let id = order.id;
                    if game.submit(0, order)? == net::orders::Admission::Queued {
                        field.submitted(id, port)
                    }
                }
                Event::Leave => {
                    server.abort();
                    io.pump(&mut server, Some(&mut game), now())?;
                    return Ok(());
                }
                Event::Save => field.save(server.replay.as_ref()),
                Event::Watch => {
                    let result = playback::watch(&mut game, sound, server.replay.clone(), |game| {
                        io.pump(&mut server, Some(game), now())?;
                        Ok((server.state().phase == RESULTS).then(|| game.assets()))
                    })
                    .await;
                    if let Err(e) = result {
                        field.notice = format!("Replay error ({e:?})");
                    }
                }
                Event::Rematch => match server.configure(Action::Rematch, now()) {
                    Ok(()) => break,
                    Err(Rejection::NotReady) => field.notice = "Waiting for state transfer".into(),
                    Err(_) => return Err(Error::Invalid),
                },
                _ => (),
            }
            next_frame().await
        }
    }
}
