//! End the native session while the window and graphics context are still alive.
use std::future::{poll_fn, Future};
use std::task::Poll;

/// Catch termination even while the graphics backend is creating the window.
#[cfg(target_os = "linux")]
pub(super) fn install_signal_handler() {
    if let Err(error) = termination::install() {
        eprintln!("OpenBurseg shutdown: cannot handle SIGTERM: {error}");
    }
}

/// Run the game until normal completion or an external close request.
/// - `session` Owns every screen and its resources, including audio.
pub(super) async fn run(session: impl Future<Output = ()>) {
    macroquad::input::prevent_quit();
    until_close(session, || {
        #[cfg(target_os = "linux")]
        if termination::requested() {
            eprintln!("OpenBurseg shutdown: received SIGTERM");
            return true;
        }
        macroquad::input::is_quit_requested()
    })
    .await;
    eprintln!("OpenBurseg shutdown: session ended");
}

/// Macroquad polls once per frame, including inside nested menus and replays.
/// - `session` Dropped before returning control to the window backend.
/// - `close` Checks external requests before any more game work.
async fn until_close(session: impl Future<Output = ()>, mut close: impl FnMut() -> bool) {
    let mut session = std::pin::pin!(session);
    poll_fn(|cx| {
        if close() {
            eprintln!("OpenBurseg shutdown: closing session on external request");
            Poll::Ready(())
        } else {
            session.as_mut().poll(cx)
        }
    })
    .await
}

#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
mod termination {
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Remains set until this single-session process exits.
    static REQUESTED: AtomicBool = AtomicBool::new(false);

    /// Only a lock-free flag store is safe here. Logging happens on the next frame.
    extern "C" fn request(_: libc::c_int) {
        REQUESTED.store(true, Ordering::Relaxed);
    }

    /// Return whether the launcher requested termination.
    pub(super) fn requested() -> bool {
        REQUESTED.load(Ordering::Relaxed)
    }

    /// Let a second SIGTERM terminate normally if the graphics thread stalls.
    /// Returns the OS error if the handler could not be installed.
    #[allow(unsafe_code, reason = "Install the native SIGTERM handler")]
    pub(super) fn install() -> std::io::Result<()> {
        // SAFETY: zero initializes the platform action fields. The mask is
        // initialized before registration and the C callback lives forever.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = request as *const () as libc::sighandler_t;
            action.sa_flags = libc::SA_RESETHAND | libc::SA_RESTART;
            if libc::sigemptyset(&mut action.sa_mask) != 0
                || libc::sigaction(libc::SIGTERM, &action, std::ptr::null_mut()) != 0
            {
                return Err(std::io::Error::last_os_error());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::Cell,
        task::{Context, Waker},
    };

    #[test]
    fn external_close_drops_pending_screen_without_polling_another_frame() {
        let close = Cell::new(false);
        let frames = Cell::new(0);
        let owner = std::rc::Rc::new(());
        let weak = std::rc::Rc::downgrade(&owner);
        let screen = poll_fn(|_| {
            frames.set(frames.get() + 1);
            Poll::Pending
        });
        let mut game = std::pin::pin!(until_close(
            async move {
                let _resource = owner;
                screen.await
            },
            || close.get()
        ));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(game.as_mut().poll(&mut cx).is_pending());
        assert!(weak.upgrade().is_some());
        close.set(true);
        assert!(game.as_mut().poll(&mut cx).is_ready());
        assert_eq!(frames.get(), 1);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn menu_completion_and_immediate_close_both_return_in_one_poll() {
        for close in [false, true] {
            let started = Cell::new(false);
            let game = until_close(async { started.set(true) }, || close);
            assert!(std::pin::pin!(game)
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_ready());
            assert_eq!(started.get(), !close);
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    #[allow(unsafe_code, reason = "Signal only the isolated test process")]
    fn sigterm_requests_session_end() {
        const CHILD: &str = "OBS_SHUTDOWN_CHILD";
        if std::env::var_os(CHILD).is_none() {
            assert!(std::process::Command::new(std::env::current_exe().unwrap())
                .env(CHILD, "1")
                .args(["--exact", "shutdown::tests::sigterm_requests_session_end"])
                .status()
                .unwrap()
                .success());
            return;
        }
        termination::install().unwrap();
        assert!(!termination::requested());
        // SAFETY: raise targets this child thread with the installed handler.
        assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
        assert!(termination::requested());
    }
}
