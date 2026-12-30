//! The few Win32 calls oci-hermit needs that stable Rust's standard library does not offer, behind safe functions.
//!
//! The workspace denies `unsafe` (`unsafe_code = "deny"`). This crate is the one place on the host side that may
//! use it, and only in a block that is small enough to review on sight and carries its reason. Everything here is
//! Windows-only; on other hosts the crate is empty.
//!
//! # Why it exists (#105)
//!
//! `std::process::Command` on Windows calls `CreateProcessW` with `bInheritHandles = TRUE` and no handle list, so a
//! child inherits every inheritable handle of its parent, not only the stdio it was given. A shell that runs
//! `id=$(oci-hermit run -d ...)` hands oci-hermit an inheritable stdout pipe; the detached `__monitor` (and the QEMU
//! it starts) kept a copy, and `$(...)` waits for every writer to close the pipe, so it never returned. Stable Rust
//! cannot restrict inheritance yet: `CommandExt::inherit_handles` (rust-lang/rust#146407) and the handle-list
//! attribute (`raw_attribute`, #114854) are nightly-only. When one of them stabilizes, this crate can go.

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{StdioNotInherited, stdio_not_inherited};
