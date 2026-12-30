use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};

use windows_sys::Win32::Foundation::{GetHandleInformation, HANDLE_FLAG_INHERIT, SetHandleInformation};

/// While alive, this process's standard input, output and error are not inheritable, so a child started now keeps
/// none of them unless it is given them explicitly (`Stdio::inherit()` would then get an invalid handle). Dropping
/// it makes them inheritable again, as they were.
///
/// Inheritance is a property of the handle, shared by every thread of the process, so a child that another thread
/// starts with `Stdio::inherit()` while the guard is alive does not get them either. Keep the guard around a single
/// spawn.
#[must_use = "the handles become inheritable again when the guard is dropped"]
#[derive(Debug)]
pub struct StdioNotInherited {
    /// The handles this guard made non-inheritable, to make inheritable again.
    cleared: Vec<RawHandle>,
}

/// Makes this process's standard input, output and error non-inheritable until the returned guard is dropped.
///
/// A handle that is missing (no console, closed) or already not inheritable is left alone.
pub fn stdio_not_inherited() -> io::Result<StdioNotInherited> {
    let mut guard = StdioNotInherited { cleared: Vec::new() };
    for handle in [
        io::stdin().as_raw_handle(),
        io::stdout().as_raw_handle(),
        io::stderr().as_raw_handle(),
    ] {
        // The same handle can serve two streams (`2>&1`); clear it once and restore it once.
        if handle.is_null() || guard.cleared.contains(&handle) {
            continue;
        }
        // A handle not inheritable already, or one this process cannot query (INVALID_HANDLE_VALUE, a console
        // pseudo-handle on an old Windows), gives a child nothing to inherit: leave it alone.
        if inherit_flag(handle) == Some(true) {
            set_inherit_flag(handle, false)?;
            guard.cleared.push(handle);
        }
    }
    Ok(guard)
}

impl Drop for StdioNotInherited {
    fn drop(&mut self) {
        for &handle in &self.cleared {
            // Best effort: the handle is still this process's, so this only fails if it was closed meanwhile.
            let _ = set_inherit_flag(handle, true);
        }
    }
}

/// Whether `handle` is inheritable, or `None` if Windows cannot say (not a valid handle of this process).
#[expect(
    unsafe_code,
    reason = "GetHandleInformation only reads the handle's flags; an invalid handle makes it fail, not misbehave"
)]
fn inherit_flag(handle: RawHandle) -> Option<bool> {
    let mut flags = 0u32;
    // SAFETY: `handle` comes from std's stdio and is only passed by value; `flags` is a valid, writable u32 for the
    // length of the call. Windows validates the handle and returns 0 for one that is not valid.
    let ok = unsafe { GetHandleInformation(handle, &mut flags) };
    (ok != 0).then_some(flags & HANDLE_FLAG_INHERIT != 0)
}

/// Sets or clears `HANDLE_FLAG_INHERIT` on `handle`, leaving its other flags alone.
#[expect(
    unsafe_code,
    reason = "SetHandleInformation changes one flag on a handle we own; it takes no pointers"
)]
fn set_inherit_flag(handle: RawHandle, inherit: bool) -> io::Result<()> {
    let value = if inherit { HANDLE_FLAG_INHERIT } else { 0 };
    // SAFETY: `handle` is one of this process's stdio handles, passed by value; the mask limits the change to the
    // inherit flag. Windows validates the handle and reports failure through the return value.
    let ok = unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, value) };
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    /// Each stdio handle that is inheritable before the guard is not while it lives, and is again after.
    #[test]
    fn guard_clears_and_restores_the_inherit_flag() {
        let handles = [
            io::stdin().as_raw_handle(),
            io::stdout().as_raw_handle(),
            io::stderr().as_raw_handle(),
        ];
        let before: Vec<Option<bool>> = handles.iter().map(|&h| inherit_flag(h)).collect();
        let guard = stdio_not_inherited().unwrap();
        for &h in &handles {
            assert_ne!(
                inherit_flag(h),
                Some(true),
                "{h:?} is still inheritable under the guard"
            );
        }
        drop(guard);
        let after: Vec<Option<bool>> = handles.iter().map(|&h| inherit_flag(h)).collect();
        assert_eq!(before, after);
    }

    /// How long reading a pipe takes to reach end of file once we drop our write end, while a child started with
    /// that end `inheritable` or not runs for a few seconds. This is #105 in small: the shell's stdout pipe was the
    /// write end, and the monitor was the child.
    fn time_to_end_of_file(inheritable: bool) -> std::time::Duration {
        use std::io::Read;

        let (mut reader, writer) = io::pipe().unwrap();
        set_inherit_flag(writer.as_raw_handle(), inheritable).unwrap();
        let mut child = Command::new("cmd")
            .args(["/d", "/c", "ping -n 6 127.0.0.1 > nul"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        drop(writer);
        let started = std::time::Instant::now();
        reader.read_to_end(&mut Vec::new()).unwrap();
        let waited = started.elapsed();
        let _ = child.kill();
        let _ = child.wait();
        waited
    }

    #[test]
    fn a_child_keeps_an_inheritable_pipe_open_but_not_a_cleared_one() {
        let held = time_to_end_of_file(true);
        assert!(
            held >= std::time::Duration::from_secs(3),
            "an inheritable pipe closed after {held:?}"
        );
        let cleared = time_to_end_of_file(false);
        assert!(
            cleared < std::time::Duration::from_secs(2),
            "a cleared pipe stayed open for {cleared:?}"
        );
    }
}
