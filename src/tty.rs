//! Raw byte reads from the controlling terminal, for the one exchange that
//! happens before crossterm takes over input (see `graphics::query`).

use std::{
    fs::File,
    io::IsTerminal,
    os::fd::{AsRawFd, RawFd},
    sync::OnceLock,
    time::Duration,
};

/// The fd crossterm reads input from: stdin when it is a terminal,
/// otherwise `/dev/tty`.
fn input_fd() -> Option<RawFd> {
    static TTY: OnceLock<Option<File>> = OnceLock::new();
    if std::io::stdin().is_terminal() {
        return Some(std::io::stdin().as_raw_fd());
    }
    TTY.get_or_init(|| File::open("/dev/tty").ok())
        .as_ref()
        .map(AsRawFd::as_raw_fd)
}

/// Reads one byte, waiting at most `timeout`.
pub fn read_byte(timeout: Duration) -> Option<u8> {
    let fd = input_fd()?;
    let mut pfd = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    let ms = timeout.as_millis().clamp(1, i32::MAX as u128) as libc::c_int;
    // SAFETY: one valid pollfd; a one-byte buffer that outlives the call.
    if unsafe { libc::poll(&mut pfd, 1, ms) } <= 0 || pfd.revents & libc::POLLIN == 0 {
        return None;
    }
    let mut byte = 0u8;
    let n = unsafe { libc::read(fd, (&mut byte as *mut u8).cast(), 1) };
    (n == 1).then_some(byte)
}
