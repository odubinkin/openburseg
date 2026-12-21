//! Direct LAN and outbound relay adapters. The host never blocks on a handshake.
use super::{client::Client, server::Server, *};
use openburseg_relay::{socket::Socket, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::{IpAddr, SocketAddr, TcpListener},
    sync::Arc,
};

fn dial(url: String) -> Socket {
    #[cfg(test)]
    if url.starts_with("wss://") {
        if let Some(path) = std::env::var_os("BURSEG_TEST_CA") {
            return Socket::with_ca(url, std::fs::read(path).expect("test CA"));
        }
    }
    Socket::connect(url)
}
fn trusted(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local(),
        IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
    }
}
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
pub struct GuestSocket {
    socket: Socket,
    joining: bool,
}
impl GuestSocket {
    pub fn lan(address: SocketAddr) -> Result<Self> {
        if !trusted(address.ip()) {
            return Err(Error::Invalid);
        }
        Ok(Self {
            socket: dial(format!("ws://{address}")),
            joining: false,
        })
    }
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
    pub fn pump(&mut self, client: &mut Client, now: u64) -> Result<()> {
        for _ in 0..128 {
            let Some(bytes) = self.socket.receive().map_err(|_| Error::Unavailable)? else {
                break;
            };
            if self.joining {
                if bytes != [JOINED] {
                    return Err(Error::Limit);
                }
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
pub struct Listener {
    listener: TcpListener,
    peers: BTreeMap<u64, Socket>,
    serial: u64,
}
pub struct Relay {
    url: String,
    socket: Socket,
    code: Option<String>,
    token: [u8; 16],
    routes: BTreeSet<u64>,
    retry: Option<u64>,
    capacity: Option<(u8, u8)>,
    turn: usize,
}
pub enum HostIo {
    Lan(Listener),
    Online(Relay),
}
impl HostIo {
    pub fn lan(address: SocketAddr) -> Result<Self> {
        if !trusted(address.ip()) && !address.ip().is_unspecified() {
            return Err(Error::Invalid);
        }
        let listener = TcpListener::bind(address).map_err(|_| Error::Unavailable)?;
        listener
            .set_nonblocking(true)
            .map_err(|_| Error::Unavailable)?;
        Ok(Self::Lan(Listener {
            listener,
            peers: Default::default(),
            serial: 0,
        }))
    }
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
    pub fn address(&self) -> Option<String> {
        match self {
            Self::Lan(l) => l.listener.local_addr().ok().map(|a| a.to_string()),
            Self::Online(r) => r.code.clone(),
        }
    }
    pub fn pump(
        &mut self,
        server: &mut Server,
        mut game: Option<&mut Authority>,
        now: u64,
    ) -> Result<()> {
        match self {
            Self::Lan(l) => {
                if l.peers.len() < 8 {
                    if let Ok((stream, addr)) = l.listener.accept() {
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
                    && r.capacity != Some(capacity)
                    && r.socket.send(vec![CAPACITY, capacity.0, capacity.1])
                {
                    r.capacity = Some(capacity)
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
