//! macOS implementations of the operating system interfaces.

use std::io;

#[cfg(target_os = "macos")]
mod dialogs;
#[cfg(target_os = "macos")]
pub use dialogs::MacWindows;

#[cfg(unix)]
/// Turns core dumps off for this process, for good: both the current and the maximum limit become 0, so
/// the process cannot raise it again. A crash then leaves no file that could hold a secret.
pub fn disable_core_dumps() -> io::Result<()> {
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `setrlimit` reads the one initialised struct, which lives through the call.
    let result = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(unix)]
/// The current and the maximum core dump size of this process, in bytes.
pub fn core_dump_limits() -> io::Result<(u64, u64)> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes into the one struct, which lives through the call.
    let result = unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut limit) };
    if result == 0 {
        Ok((limit.rlim_cur, limit.rlim_max))
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Keeps the computer from going to sleep while it is alive: it runs `caffeinate -i`, which the system ends
/// with the process. Dropping it ends the hold.
#[cfg(target_os = "macos")]
pub struct SleepBlock {
    child: std::process::Child,
}

#[cfg(target_os = "macos")]
impl SleepBlock {
    /// Starts holding the computer awake.
    pub fn start() -> io::Result<Self> {
        let child = std::process::Command::new("/usr/bin/caffeinate")
            .args(["-i", "-w", &std::process::id().to_string()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()?;
        Ok(Self { child })
    }

    /// True while the hold is in place.
    pub fn is_active(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

#[cfg(target_os = "macos")]
impl Drop for SleepBlock {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Other systems have no implementation yet: the call fails instead of pretending to protect the process.
#[cfg(not(unix))]
pub fn disable_core_dumps() -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

/// Other systems have no implementation yet.
#[cfg(not(unix))]
pub fn core_dump_limits() -> io::Result<(u64, u64)> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

#[cfg(all(test, unix))]
#[allow(non_snake_case)] // criterion IDs in test names
mod tests {
    use super::{core_dump_limits, disable_core_dumps};

    #[test]
    fn E03_C19_core_dumps_are_disabled_for_the_process() {
        disable_core_dumps().expect("setting the limit works");
        assert_eq!(core_dump_limits().expect("reading the limit works"), (0, 0));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn E03_C35_the_sleep_block_holds_while_it_lives_and_ends_when_dropped() {
        let mut block = super::SleepBlock::start().expect("caffeinate starts");
        assert!(block.is_active());
        drop(block);
    }

    #[test]
    fn E03_C19_the_limit_cannot_be_raised_again() {
        disable_core_dumps().expect("setting the limit works");
        let raise = libc::rlimit {
            rlim_cur: 1,
            rlim_max: 1,
        };
        // SAFETY: `setrlimit` reads the one initialised struct, which lives through the call.
        let result = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &raise) };
        assert_eq!(result, -1);
        assert_eq!(core_dump_limits().expect("reading the limit works"), (0, 0));
    }
}
