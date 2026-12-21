//! WASM imports copy bytes synchronously. JS never retains a pointer to Rust memory.
use openburseg::network::{client::Client, Error, Result, MAX_HOST};
#[link(wasm_import_module = "env")]
extern "C" {
    fn obs_ws_open(ptr: *const u8, n: usize) -> i32;
    fn obs_ws_status() -> i32;
    fn obs_ws_resumed() -> i32;
    fn obs_ws_send(ptr: *const u8, n: usize) -> i32;
    fn obs_ws_read(ptr: *mut u8, n: usize) -> i32;
    fn obs_ws_close(generation: i32);
    fn obs_replay(ptr: *const u8, n: usize);
}
#[no_mangle]
pub extern "C" fn openburseg_network_crate_version() -> u32 {
    1
}

pub fn save(bytes: &[u8]) {
    // SAFETY: JS copies exactly the supplied slice before returning.
    unsafe { obs_replay(bytes.as_ptr(), bytes.len()) }
}
pub struct GuestSocket {
    generation: i32,
    invitation: Option<Vec<u8>>,
    joining: bool,
    scratch: Vec<u8>,
}
impl Drop for GuestSocket {
    fn drop(&mut self) {
        unsafe { obs_ws_close(self.generation) }
    }
}
impl GuestSocket {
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
    fn send(bytes: &[u8]) -> Result<()> {
        // SAFETY: send takes a private copy.
        if unsafe { obs_ws_send(bytes.as_ptr(), bytes.len()) } == 0 {
            return Err(Error::Limit);
        }
        Ok(())
    }
    pub fn pump(&mut self, client: &mut Client, now: u64) -> Result<()> {
        match unsafe { obs_ws_status() } {
            0 if !client.timed_out(now) => return Ok(()),
            1 => (),
            _ => return Err(Error::Unavailable),
        }
        if let Some(join) = self.invitation.take() {
            Self::send(&join)?
        }
        for _ in 0..128 {
            // SAFETY: the bridge verifies capacity before copying one binary message.
            let n = unsafe { obs_ws_read(self.scratch.as_mut_ptr(), self.scratch.len()) };
            if n == 0 {
                break;
            }
            let bytes = self.scratch.get(..n as usize).ok_or(Error::Invalid)?;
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
            if unsafe { obs_ws_resumed() } != 0 && client.replica.view().is_some() {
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
