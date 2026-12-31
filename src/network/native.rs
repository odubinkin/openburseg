//! Direct LAN and outbound relay adapters. The host never blocks on a handshake.
use super::{client::Client, server::Server, *};
use openburseg_relay::{socket::Socket, *};
use socket2::{Domain, Socket as TcpSocket, Type};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::{IpAddr, SocketAddr, TcpListener},
    sync::Arc,
};

/// Default TCP port for direct matches.
const LAN_PORT: u16 = 8788;

/// Parse a LAN IP address with an optional explicit port.
/// - `input` LAN endpoint text.
/// Returns the parsed endpoint or an address error.
pub fn lan_address(input: &str) -> Result<SocketAddr> {
    let input = input.trim();
    input
        .parse()
        .or_else(|_| {
            input
                .parse::<IpAddr>()
                .map(|ip| SocketAddr::new(ip, LAN_PORT))
        })
        .map_err(|_| Error::Invalid)
}

#[test]
fn optional_lan_port() {
    assert_eq!(lan_address("127.0.0.1").unwrap().port(), 8788);
    assert_eq!(lan_address("127.0.0.1:9000").unwrap().port(), 9000);
    assert_eq!(lan_address("::1").unwrap().port(), 8788);
    assert!(lan_address("127.0.0.1:bad").is_err());
}

/// Open a native WebSocket on a worker.
///
/// - `url` relay or direct LAN URL.
///
/// Returns the pending socket endpoint.
fn dial(url: String) -> Socket {
    #[cfg(test)]
    if url.starts_with("wss://") {
        if let Some(path) = std::env::var_os("BURSEG_TEST_CA") {
            return Socket::with_ca(url, std::fs::read(path).expect("test CA"));
        }
    }
    Socket::connect(url)
}
/// Identify addresses allowed for direct LAN traffic.
///
/// - `ip` address to classify.
///
/// Returns whether the address belongs to a supported local range.
fn trusted(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local(),
        IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
    }
}
/// Validate a relay endpoint before dialing it.
///
/// - `url` relay URL supplied by the player.
///
/// Returns success for an accepted endpoint, or an invalid-input error.
fn endpoint(url: &str) -> Result<()> {
    if url.contains(['@', '#', '?'])
        || !(url.starts_with("wss://")
            || url
                .strip_prefix("ws://")
                .and_then(|s| s.parse::<SocketAddr>().ok())
                .is_some_and(|a| a.ip().is_loopback()))
    {
        return Err(Error::Invalid);
    }
    Ok(())
}
/// Native transport for a multiplayer guest.
pub struct GuestSocket {
    /// WebSocket worker endpoint.
    socket: Socket,
    /// Whether relay admission is still pending.
    joining: bool,
}
impl GuestSocket {
    /// Open a direct connection to a LAN host.
    ///
    /// - `address` LAN host socket address.
    ///
    /// Returns the guest transport or an invalid-address error.
    pub fn lan(address: SocketAddr) -> Result<Self> {
        if !trusted(address.ip()) {
            return Err(Error::Invalid);
        }
        Ok(Self {
            socket: dial(format!("ws://{address}")),
            joining: false,
        })
    }
    /// Queue an invitation on a relay connection.
    ///
    /// - `code` room invitation code.
    /// - `resume` whether to resume a previous connection.
    /// - `url` relay WebSocket URL.
    ///
    /// Returns the guest transport or an endpoint, invitation, or queue error.
    pub fn online(url: &str, code: &str, resume: bool) -> Result<Self> {
        endpoint(url)?;
        let join = invitation(code, resume).ok_or(Error::Invalid)?;
        let socket = dial(url.into());
        if !socket.send(join) {
            return Err(Error::Unavailable);
        }
        Ok(Self {
            socket,
            joining: true,
        })
    }
    /// Forward packets between the socket and guest state machine.
    ///
    /// - `client` guest that processes packets and produces replies.
    /// - `now` monotonic time in milliseconds.
    ///
    /// Returns success or a socket, decoding, or queue error.
    pub fn pump(&mut self, client: &mut Client, now: u64) -> Result<()> {
        for _ in 0..128 {
            let Some(bytes) = self.socket.receive().map_err(|_| Error::Unavailable)? else {
                break;
            };
            if self.joining {
                super::relay_admission(&bytes)?;
                self.joining = false
            } else {
                client.receive(&bytes, now)?
            }
        }
        if !self.joining {
            while let Some(bytes) = client.pop() {
                if !self.socket.send(bytes) {
                    return Err(Error::Limit);
                }
            }
        }
        if client.timed_out(now) {
            return Err(Error::Timeout);
        }
        Ok(())
    }
}
/// Host endpoint for direct LAN clients.
pub struct Listener {
    /// One nonblocking socket per listening address family.
    listeners: Vec<TcpListener>,
    /// Accepted guest sockets keyed by transport ID.
    peers: BTreeMap<u64, Socket>,
    /// Last allocated direct guest connection ID.
    serial: u64,
}
/// Host endpoint for an outbound relay connection.
pub struct Relay {
    /// Relay URL used for initial connection and reconnection.
    url: String,
    /// Current WebSocket worker endpoint.
    socket: Socket,
    /// Invitation code received after room creation.
    code: Option<String>,
    /// Credential for reattaching the host to its relay room.
    token: [u8; 16],
    /// Active relay guest connection IDs.
    routes: BTreeSet<u64>,
    /// Start time of the current relay recovery attempt.
    retry: Option<u64>,
    /// Last advertised seat count and room phase.
    capacity: Option<((u8, u8), u64)>,
    /// Cursor used to rotate relay guest processing order.
    turn: usize,
}
/// Native host transport selected for the multiplayer room.
pub enum HostIo {
    /// Direct LAN listener and its connected guests.
    Lan(Listener),
    /// Outbound relay transport and routed guests.
    Online(Relay),
}
/// Bind each available address family separately to keep IPv4 peers in native form.
/// - `port` Starport receiving the order.
/// Returns the bound listeners or a socket error.
fn bind_lan(mut port: u16) -> Result<Vec<TcpListener>> {
    let mut listeners = Vec::new();
    for ip in [IpAddr::from([0; 4]), IpAddr::from([0u16; 8])] {
        let addr = SocketAddr::new(ip, port);
        let Ok(socket) = TcpSocket::new(Domain::for_address(addr), Type::STREAM, None) else {
            continue;
        };
        // Match TcpListener::bind so a closed room can immediately be reopened.
        #[cfg(unix)]
        socket
            .set_reuse_address(true)
            .map_err(|_| Error::Unavailable)?;
        if ip.is_ipv6() {
            socket.set_only_v6(true).map_err(|_| Error::Unavailable)?;
        }
        if let Err(err) = socket.bind(&addr.into()) {
            if err.kind() == std::io::ErrorKind::AddrNotAvailable {
                continue;
            }
            return Err(Error::Unavailable);
        }
        socket.listen(16).map_err(|_| Error::Unavailable)?;
        let listener = TcpListener::from(socket);
        port = listener
            .local_addr()
            .map_err(|_| Error::Unavailable)?
            .port();
        listeners.push(listener);
    }
    if listeners.is_empty() {
        return Err(Error::Unavailable);
    }
    Ok(listeners)
}

/// Keep only distinct, joinable addresses served by the active listeners.
/// - `ips` Local interface addresses.
/// - `listeners` Bound LAN sockets.
/// Returns the advertised socket addresses.
fn lan_endpoints(listeners: &[TcpListener], ips: impl Iterator<Item = IpAddr>) -> Vec<SocketAddr> {
    let bound: Vec<_> = listeners
        .iter()
        .filter_map(|l| l.local_addr().ok())
        .collect();
    ips.filter(|ip| !ip.is_loopback() && trusted(*ip))
        .filter_map(|ip| {
            let addr = bound.iter().find(|a| a.is_ipv4() == ip.is_ipv4())?;
            Some(SocketAddr::new(ip, addr.port()))
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

#[test]
fn wildcard_lan_accepts_both_loopbacks_and_lists_only_lan_endpoints() {
    let listeners = bind_lan(0).unwrap();
    for local in ["127.0.0.1:0", "[::1]:0"] {
        if let Ok(probe) = TcpListener::bind(local) {
            let v4 = probe.local_addr().unwrap().is_ipv4();
            assert!(listeners
                .iter()
                .any(|l| l.local_addr().unwrap().is_ipv4() == v4));
        }
    }
    let port = listeners[0].local_addr().unwrap().port();
    for listener in &listeners {
        let addr = listener.local_addr().unwrap();
        assert!(addr.ip().is_unspecified());
        assert_eq!(addr.port(), port);
        let ip = if addr.is_ipv4() { "127.0.0.1" } else { "::1" };
        let _client =
            std::net::TcpStream::connect(SocketAddr::new(ip.parse().unwrap(), port)).unwrap();
        assert!(trusted(listener.accept().unwrap().1.ip()));
    }
    let ips = [
        "127.0.0.1",
        "::1",
        "192.168.1.4",
        "192.168.1.4",
        "fd00::2",
        "0.0.0.0",
        "::",
        "203.0.113.1",
    ];
    let addresses = lan_endpoints(&listeners, ips.into_iter().map(|s| s.parse().unwrap()));
    assert_eq!(addresses.len(), listeners.len());
    for addr in addresses {
        assert!(matches!(
            addr.ip().to_string().as_str(),
            "192.168.1.4" | "fd00::2"
        ));
        assert_eq!(lan_address(&addr.to_string()).unwrap(), addr);
    }
}

impl HostIo {
    /// Start a LAN room and return the local endpoints guests can enter.
    /// Returns the host and available endpoints or a setup error.
    pub fn host_lan() -> Result<(Self, Vec<SocketAddr>)> {
        let listeners = bind_lan(LAN_PORT)?;
        let interfaces = if_addrs::get_if_addrs().unwrap_or_default();
        let addresses = lan_endpoints(&listeners, interfaces.iter().map(|i| i.ip()));
        Ok((Self::from_listeners(listeners)?, addresses))
    }

    /// Bind a nonblocking LAN host socket.
    ///
    /// - `address` local interface and port to listen on.
    ///
    /// Returns the host transport or an address or binding error.
    pub fn lan(address: SocketAddr) -> Result<Self> {
        if !trusted(address.ip()) && !address.ip().is_unspecified() {
            return Err(Error::Invalid);
        }
        let listener = TcpListener::bind(address).map_err(|_| Error::Unavailable)?;
        Self::from_listeners(vec![listener])
    }

    /// Initialize the host from bound listening sockets.
    /// - `listeners` Bound LAN sockets.
    /// Returns the initialized transport or a listener error.
    fn from_listeners(listeners: Vec<TcpListener>) -> Result<Self> {
        for listener in &listeners {
            listener
                .set_nonblocking(true)
                .map_err(|_| Error::Unavailable)?;
        }
        Ok(Self::Lan(Listener {
            listeners,
            peers: Default::default(),
            serial: 0,
        }))
    }
    /// Open a relay connection and request a new room.
    ///
    /// - `url` relay WebSocket URL.
    ///
    /// Returns the host transport or a URL or queue error.
    pub fn online(url: &str) -> Result<Self> {
        endpoint(url)?;
        let socket = dial(url.to_owned());
        if !socket.send(vec![CREATE]) {
            return Err(Error::Unavailable);
        }
        Ok(Self::Online(Relay {
            url: url.into(),
            socket,
            code: None,
            token: [0; 16],
            routes: Default::default(),
            retry: None,
            capacity: None,
            turn: 0,
        }))
    }
    /// Read the address that guests should use to join.
    /// Returns a LAN socket address or an available relay invitation code.
    pub fn address(&self) -> Option<String> {
        match self {
            Self::Lan(l) => l
                .listeners
                .first()?
                .local_addr()
                .ok()
                .map(|a| a.to_string()),
            Self::Online(r) => r.code.clone(),
        }
    }
    /// Poll host transport events and pass them to the server.
    ///
    /// - `game` active game authority when a match exists.
    /// - `now` monotonic time in milliseconds.
    /// - `server` room protocol state receiving events and producing output.
    ///
    /// Returns success or an error from transport or authoritative game processing.
    pub fn pump(
        &mut self,
        server: &mut Server,
        mut game: Option<&mut Authority>,
        now: u64,
    ) -> Result<()> {
        match self {
            Self::Lan(l) => {
                for listener in &l.listeners {
                    if l.peers.len() >= 8 {
                        break;
                    }
                    if let Ok((stream, addr)) = listener.accept() {
                        if trusted(addr.ip()) {
                            l.serial += 1;
                            server.connect(l.serial, now)?;
                            l.peers.insert(
                                l.serial,
                                Socket::accept(stream, MAX_GUEST, Arc::default()),
                            );
                        }
                    }
                }
                l.peers.retain(|&id, socket| {
                    for _ in 0..64 {
                        match socket.receive() {
                            Ok(None) => break,
                            Ok(Some(bytes))
                                if server.receive(id, &bytes, now, game.as_deref_mut()).is_ok() =>
                            {
                                ()
                            }
                            _ => {
                                server.disconnect(id, now);
                                return false;
                            }
                        }
                    }
                    true
                });
                for id in server.poll(now, game)? {
                    l.peers.remove(&id);
                }
                l.peers.retain(|&id, socket| {
                    while socket.queued() < 256 * 1024 {
                        let Some(bytes) = server.pop(id) else { break };
                        if !socket.send(bytes) {
                            server.disconnect(id, now);
                            return false;
                        }
                    }
                    server.attached(id)
                });
            }
            Self::Online(r) => {
                if let Some(at) = r.retry {
                    if now < at {
                        server.poll(now, game)?;
                        return Ok(());
                    }
                    let code = r.code.as_ref().ok_or(Error::Unavailable)?;
                    r.socket = dial(r.url.clone());
                    let mut msg = vec![REBIND];
                    msg.extend(code.bytes());
                    msg.extend(r.token);
                    r.socket.send(msg);
                    r.retry = None;
                }
                for _ in 0..128 {
                    let bytes = match r.socket.receive() {
                        Ok(Some(b)) => b,
                        Ok(None) => break,
                        Err(_) => {
                            if r.code.is_none() {
                                return Err(Error::Unavailable);
                            }
                            server.outage(now);
                            for id in std::mem::take(&mut r.routes) {
                                server.disconnect(id, now)
                            }
                            r.retry = Some(now + 1000);
                            r.capacity = None;
                            return Ok(());
                        }
                    };
                    if bytes.first() == Some(&CREATED) && bytes.len() == 25 {
                        if r.code.is_some() {
                            server.rebind(now)?
                        }
                        r.code = Some(
                            std::str::from_utf8(&bytes[1..9])
                                .map_err(|_| Error::Invalid)?
                                .to_string(),
                        );
                        r.token.copy_from_slice(&bytes[9..]);
                        continue;
                    }
                    let (id, payload) = route(&bytes).ok_or(Error::Invalid)?;
                    match bytes[0] {
                        OPENED => {
                            server.connect(id, now)?;
                            r.routes.insert(id);
                        }
                        LOST => {
                            server.disconnect(id, now);
                            r.routes.remove(&id);
                        }
                        DATA => {
                            if server
                                .receive(id, payload, now, game.as_deref_mut())
                                .is_err()
                            {
                                server.disconnect(id, now);
                                r.routes.remove(&id);
                                r.socket.send(routed(DROP, id, &[]));
                            }
                        }
                        _ => return Err(Error::Invalid),
                    }
                }
                for id in server.pending().map(|(id, _)| id).collect::<Vec<_>>() {
                    server.confirm(id, true)?
                }
                for id in server.poll(now, game)? {
                    r.routes.remove(&id);
                    r.socket.send(routed(DROP, id, &[]));
                }
                let capacity = (server.state().free(), server.state().phase);
                if r.code.is_some()
                    && r.capacity.is_none_or(|(last, sent)| {
                        last != capacity
                            || (capacity.1 == lobby::OPEN && now.saturating_sub(sent) >= 30000)
                    })
                    && r.socket.send(vec![CAPACITY, capacity.0, capacity.1])
                {
                    r.capacity = Some((capacity, now))
                }
                let mut routes = r.routes.iter().copied().collect::<Vec<_>>();
                if routes.len() == 2 {
                    routes.rotate_left(r.turn % 2);
                    r.turn += 1
                }
                for id in routes {
                    if !server.attached(id) {
                        r.socket.send(routed(DROP, id, &[]));
                        r.routes.remove(&id);
                        continue;
                    }
                    for _ in 0..16 {
                        if r.socket.queued() > 512 * 1024 {
                            break;
                        }
                        let Some(payload) = server.pop(id) else { break };
                        if !r.socket.send(routed(DATA, id, &payload)) {
                            server.disconnect(id, now);
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
