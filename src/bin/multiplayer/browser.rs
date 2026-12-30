//! WASM imports copy bytes synchronously. JS never retains a pointer to Rust memory.
use openburseg::network::{client::Client, Error, Result, MAX_HOST};
#[link(wasm_import_module = "env")]
#[allow(unsafe_code, reason = "Browser env ABI")]
// SAFETY: the three scalar imports neither borrow nor retain Rust memory.
unsafe extern "C" {
    /// Ask JavaScript to open a WebSocket.
    ///
    /// - `n` byte length of the URL.
    /// - `ptr` pointer to UTF-8 URL bytes.
    ///
    /// Returns the generation handle, or zero if opening failed.
    fn obs_ws_open(ptr: *const u8, n: usize) -> i32;
    /// Query whether the bridge can deliver messages or is waiting for a socket.
    /// Returns one when open or when messages are queued, zero while connecting, or a closing status.
    safe fn obs_ws_status() -> i32;
    /// Read and clear the bridge's reconnection notification.
    /// Returns a nonzero value for a resumed connection.
    safe fn obs_ws_resumed() -> i32;
    /// Copy a binary message to the browser WebSocket.
    ///
    /// - `n` message length in bytes.
    /// - `ptr` pointer to the message buffer.
    ///
    /// Returns a nonzero value if JavaScript accepted the bytes.
    fn obs_ws_send(ptr: *const u8, n: usize) -> i32;
    /// Read one complete binary message from the browser WebSocket.
    ///
    /// - `n` destination capacity in bytes.
    /// - `ptr` pointer to writable memory.
    ///
    /// Returns the copied length, zero when empty, or a negative error code.
    fn obs_ws_read(ptr: *mut u8, n: usize) -> i32;
    /// Close the socket associated with a browser generation.
    ///
    /// - `generation` handle returned by the bridge when it opened the socket.
    safe fn obs_ws_close(generation: i32);
    pub(super) safe fn obs_archive_reset();
    pub(super) safe fn obs_archive_save();
    pub(super) safe fn obs_archive_open();
    /// Poll or start a browser storage operation.
    /// - `offset` Start in the temporary file.
    /// - `ptr` Source in WASM memory.
    /// - `n` Number of bytes to copy.
    /// - `last` Whether this completes the file.
    /// Returns zero while busy, one on completion or a negative error code.
    fn obs_archive_window(offset: usize, ptr: *const u8, n: usize, last: i32) -> i32;
}
/// Expose the network bridge version to JavaScript.
/// Returns the current bridge ABI version.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn openburseg_network_crate_version() -> u32 {
    1
}

/// Poll an IndexedDB write without keeping a WASM pointer across frames.
/// - `offset` Byte position in the download.
/// - `bytes` Received window.
/// - `last` Whether to assemble the final Blob.
/// Returns completion status or a storage error.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
pub fn store_window(offset: usize, bytes: &[u8], last: bool) -> Result<bool> {
    // SAFETY: JS copies this slice synchronously before scheduling storage.
    match unsafe { obs_archive_window(offset, bytes.as_ptr(), bytes.len(), i32::from(last)) } {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::Unavailable),
    }
}
/// Read at most one message without exposing a foreign length to the client.
/// - `scratch` Reusable receive storage.
/// Returns a borrowed packet, an empty queue or a bridge error.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
fn receive(scratch: &mut [u8]) -> Result<Option<&[u8]>> {
    // SAFETY: JS checks destination capacity and copies before returning.
    let count = unsafe { obs_ws_read(scratch.as_mut_ptr(), scratch.len()) };
    match count {
        0 => Ok(None),
        n if n > 0 => scratch.get(..n as usize).map(Some).ok_or(Error::Invalid),
        _ => Err(Error::Invalid),
    }
}

/// Browser-side transport for a guest connection.
pub struct GuestSocket {
    /// Browser generation used to release this connection.
    generation: i32,
    /// Join or resume message waiting for the socket to open.
    invitation: Option<Vec<u8>>,
    /// Whether relay admission still needs confirmation.
    joining: bool,
    /// Reusable receive buffer for one host message.
    scratch: Vec<u8>,
}
impl Drop for GuestSocket {
    /// Release this connection's browser WebSocket generation.
    fn drop(&mut self) {
        obs_ws_close(self.generation)
    }
}
impl GuestSocket {
    /// Open a guest connection through the browser bridge.
    ///
    /// - `code` room invitation code.
    /// - `resume` whether to request reconnection.
    /// - `url` relay WebSocket URL.
    ///
    /// Returns the guest transport or an error if the invitation or socket is invalid.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    pub fn online(url: &str, code: &str, resume: bool) -> Result<Self> {
        let invitation = openburseg_relay::invitation(code, resume).ok_or(Error::Invalid)?;
        // SAFETY: JS decodes the URL synchronously.
        let generation = unsafe { obs_ws_open(url.as_ptr(), url.len()) };
        if generation == 0 {
            return Err(Error::Unavailable);
        }
        Ok(Self {
            generation,
            invitation: Some(invitation),
            joining: true,
            scratch: vec![0; MAX_HOST],
        })
    }
    /// Queue one wire message through the browser bridge.
    ///
    /// - `bytes` binary message to copy.
    ///
    /// Returns success or a queue-limit error.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    fn send(bytes: &[u8]) -> Result<()> {
        // SAFETY: send takes a private copy.
        if unsafe { obs_ws_send(bytes.as_ptr(), bytes.len()) } == 0 {
            return Err(Error::Limit);
        }
        Ok(())
    }
    /// Exchange relay admission and game protocol traffic for this guest.
    ///
    /// - `client` guest state machine that receives and emits packets.
    /// - `now` elapsed time in milliseconds.
    ///
    /// Returns success or an error if polling, decoding, or sending failed.
    pub fn pump(&mut self, client: &mut Client, now: u64) -> Result<()> {
        match obs_ws_status() {
            0 if !client.timed_out(now) => return Ok(()),
            1 => (),
            _ => return Err(Error::Unavailable),
        }
        if let Some(join) = self.invitation.take() {
            Self::send(&join)?
        }
        for _ in 0..128 {
            let Some(bytes) = receive(&mut self.scratch)? else {
                break;
            };
            if self.joining {
                if bytes != [openburseg_relay::JOINED] {
                    return Err(Error::Limit);
                }
                self.joining = false
            } else {
                client.receive(bytes, now)?
            }
        }
        if !self.joining {
            if obs_ws_resumed() != 0 && client.replica.view().is_some() {
                client.request(3)?
            }
            while let Some(bytes) = client.pop() {
                Self::send(&bytes)?
            }
        }
        if client.timed_out(now) {
            return Err(Error::Timeout);
        }
        Ok(())
    }
}
