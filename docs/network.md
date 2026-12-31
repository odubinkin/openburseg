# Private skirmishes

Choose **Multiplayer** from the main menu on the title screen. Every player needs a compatible build and their own local game data. The browser prompts for a local pack at startup. No game data is supplied by the relay. Keep the host and relay trusted. The host controls the simulation and the relay can read the messages it forwards.

## Join or create a match

* On a trusted LAN, enter the host's private IP address on both desktops, for example `192.168.1.12`. The default port is `8788`. To override it, enter an address such as `192.168.1.12:9000`. Choose **Host** on that machine, **Join** on the other and accept the guest on the host. The default loopback address works on one machine. LAN traffic uses plain WebSockets. Keep the listener off public networks.
* For Internet play, enter the same WSS endpoint on every machine. A desktop player selects **Create room** and privately shares the eight-character invitation. Guests enter the code and select **Join by code**. A browser can join an Internet room. The host needs only an outgoing connection.
* Each player chooses a different house. The host plays against one or two opponents in any combination of guests and bots. Use **Add bot** and choose a house for each bot. Bots are always ready. **Remove bot** frees the highest-numbered bot seat. A disconnected human keeps their seat during recovery.
* The host chooses 1,000, 2,000 or 5,000 credits and normal or fast speed. Check the map preview and latency. A lobby change clears readiness. If a house was taken, select another from the updated roster. If compatibility fails, verify the local pack and use matching builds.
* Each human, including the host, selects **Ready**. Select **Not ready** to change house. Only the host can select **Start**, once the host and at least one opponent are ready. If a guest is unready, the host can cancel or confirm starting without that guest. The countdown begins once all participating guests have loaded, or immediately after setup when playing against bots alone.

## Play and recovery

Battlefield controls follow the campaign. In Modern mode, left-click to select a unit or give a contextual order. Drag to select a group. Right-click cancels or clears selection. Left-handed mode swaps the buttons. Use WASD to move the cursor, Enter or Space to confirm, and Backspace to cancel. Pan with the arrow keys or the minimap. In Extended view, zoom with the wheel or the plus and minus keys.

Press H or gamepad Y to return the camera to base. Press R or gamepad X to recall the last unit selection without moving the camera. LB and RB cycle through friendly units or buildings. Open the match menu with P, Escape or Start. The match continues while the menu is open.

Select a production building again or click its main portrait to open the production panel. Balances change after the host processes orders. Each player starts with a construction yard and three Quads. Build a windtrap and a refinery to start harvesting. Buildings start at upgrade level zero. Select **Upgrade** in the building menu to buy each available improvement for your house.

The lobby randomly selects one of the 21 full-size (64×64) campaign maps for either two or three players. The preview shows terrain and spice. The host can use the circular arrow beside it to draw a different map, clearing readiness. Changing the roster keeps the map. At launch the host draws from six candidate bases per map, keeping every pair of construction yards at least 30 cells apart. Only the terrain comes from the local campaign data. Multiplayer uses its own starting forces.

Esc opens local options while simulation continues. **Request full state** refreshes your seat, including explored areas outside the camera. Wait five seconds between manual requests. Orders are disabled during recovery. Leave the process or browser tab open during a connection interruption. The client uses an in-memory credential to reconnect. Reloading the page loses that credential. The host keeps a disconnected seat for 60 seconds, then forfeits it. A host relay outage pauses the online match for up to 60 seconds. Losing the host ends an unfinished match without a score.

Confirm **Surrender** to give up your seat. As in the campaign, losing the last qualifying building eliminates a house. A surviving windtrap counts. Paving, walls, turrets and mobile construction vehicles do not. When three players become two, the eliminated army and its remaining structures explode. When at most one player remains, combat stops and surviving objects stay on the map. Destruction effects finish before the 180-frame ceremony and results. The host recording includes these phases and the final battlefield.

A defeated player sees the last permitted view and public results. A defeated host should keep the game open until the remaining players finish. **Close hosted match** aborts play for everyone. A rematch draws a different map and fresh starts, removes all bots and requires a fresh ready check.

The desktop host automatically streams one full-map replay to a temporary file. Live players still see only their permitted view. After the match, choose **Watch replay** or **Save replay**. Guests download the finished recording once per match. Keep the host room open until everyone has finished downloading. A rematch clears the previous result. Internet games need a relay that supports replay requests and blocks (tags 33 and 34).

**Save replay** keeps a copy under `replays` in the [application data directory](../README.md). Browsers download the file and keep a library copy in IndexedDB. Recordings are limited to 256 MiB. The viewer also accepts older seat-specific `.obsr` files with their original visibility. Space pauses, J and L seek ten seconds, and Escape or the close icon returns to the library or match results.

## Deploy with Docker Compose and Dokploy

Point both DNS names at the Traefik host. The two Compose projects share
the external `dokploy-network` and use the `websecure` entrypoint and
`letsencrypt` resolver. Replace these example values in the server environment.

```sh
# Relay project
export TRAEFIK_DOMAIN=relay.example.com
export BURSEG_ORIGINS=https://game.example.com
docker compose -f docker-compose.relay.yml up -d --build

# Web project
export FRONTEND_TRAEFIK_DOMAIN=game.example.com
export BURSEG_RELAY=wss://relay.example.com
docker compose -f docker-compose.web.yml up -d --build
```

The relay needs `TRAEFIK_DOMAIN` (hostname only). For browser access,
set `BURSEG_ORIGINS` to a comma-separated list of exact allowed origins.
With an empty list, only native clients can join. Keep one relay replica.

The web project's `web-build` service reads `BURSEG_RELAY` (full WSS URL)
when compiling the game. Redeploy the web project after changing it.
Without a build override, the multiplayer menu defaults to `wss://ob-relay.dubinkin.me`.
Desktop builds use the same build-time variable. A custom address is saved
as `relay_url` in `settings.ini` on Back or online play and takes precedence.
You can also edit that file before launching the game, for example
`relay_url=wss://relay.example.com`.
Clear the field to restore the build default. Browser edits last until reload.

## Operate a relay

Build the standalone binary with `cargo build --locked --release -p openburseg-relay`. It needs no assets or ROM. A typical deployment runs it behind a TLS reverse proxy.

```sh
BURSEG_BIND=127.0.0.1:8787 BURSEG_ROOMS=128 \
BURSEG_ORIGINS=https://play.example.org BURSEG_CONTROL=stdin \
target/cargo/release/openburseg-relay
```

| Setting | Behavior |
| --- | --- |
| BURSEG_BIND | Listener address. Defaults to 127.0.0.1 on port 8787. Keep the plain listener private. |
| BURSEG_MONITOR_BIND | Private HTTP listener. Defaults to `127.0.0.1:8788`. Set an empty value to disable it or choose another port for each additional relay. |
| RUST_LOG | JSON stdout log level. Use `off`, `error`, `warn`, `info` (default), `debug` or `trace`. |
| BURSEG_ROOMS | Maximum simultaneous rooms, from 1 through 4,096. Default 128. Size for three connections per room plus pending handshakes. |
| BURSEG_ORIGINS | Comma-separated exact browser origins, including scheme and nondefault port. Empty denies browsers. Native clients omit Origin. |
| BURSEG_CONTROL | Set to `stdin` for a private supervisor input pipe. Send a line reading `drain` to refuse new rooms and exit after existing rooms expire, or `shutdown` to stop immediately. EOF alone does nothing. |

For example, a Caddy site with a publicly trusted certificate can forward WebSocket upgrades.

```caddyfile
relay.example.org {
    reverse_proxy 127.0.0.1:8787
}
```

Set the client endpoint to `wss://relay.example.org`. Preserve Origin and binary frames and allow idle intervals longer than the heartbeat timeout. Keep all connections to a room on the same process. The service stores its rooms in memory. A restart discards them. Limit connections at the proxy per client IP. The relay limits accepts per immediate source address, including a shared proxy, to 32 per 10 seconds. Disable payload tracing, invitation logging and URL credentials. Plan uplink for the sum of both filtered guest streams. One bot uses no guest connection.

Idle lobbies expire after ten minutes, results after two minutes. A disconnected creator has 60 seconds to rebind. Start draining before maintenance. Stop the relay independently of desktop LAN play. To prefill the endpoint, set `BURSEG_RELAY` at client build time. To hide multiplayer, set `BURSEG_DISABLE_NETWORK=1` at build time. Offline startup opens no network connection.

### Monitor the relay

Set `RUST_LOG=info` in the deployment environment to include lifecycle events even when the host exports a stricter level. Inspect the relay logs in Dokploy or run `docker compose -f docker-compose.relay.yml logs -f relay`. Filter JSON lines by `fields.event`. Follow the process-local `fields.room` number across `room_created`, `guest_attached`, `host_rebound`, `phase_changed` and `room_expired`. A guest resume sets `resumed` to true. Match `fields.connection` to a `disconnected` event for the reason and duration. Identifiers reset on restart. Logs omit invitation codes, tokens, addresses of clients and packet contents.

On a standalone relay, run these commands on the same host.

```sh
curl -fsS http://127.0.0.1:8788/health
curl -fsS http://127.0.0.1:8788/metrics
```

Compose binds the monitor to `0.0.0.0:8788` inside the container. It publishes no host port or Traefik route for monitoring. Other containers on `dokploy-network` can reach it. Keep this network trusted because there is no HTTP authentication. Configure Prometheus on that network to scrape `relay:8788` at `/metrics` using the service DNS name for your deployment.

- `GET /health` returns 200 while the relay loop responds, including during drain, and 503 if the loop misses the one-second deadline.
- Gauges `burseg_relay_rooms`, `burseg_relay_players` and `burseg_relay_connections` count retained rooms (including pending host recovery), attached hosts and guests, and TCP peers including handshakes.
- Counters `burseg_relay_received_bytes_total` and `burseg_relay_sent_bytes_total` count binary payload bytes processed and successfully written, including relay messages and excluding WebSocket framing.
- `burseg_relay_protocol_errors_total` counts disconnects from rejected relay messages and malformed or unsupported WebSocket frames. `burseg_relay_connection_rate_limits_total` counts refused TCP attempts above the address quota. `burseg_relay_message_rate_limits_total` counts peers disconnected for exceeding the message quota. All counters reset on restart.

See [qualification and test commands](network-testing.md) and the [wire and game rules](specs/network.md).
