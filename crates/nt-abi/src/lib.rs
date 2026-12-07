//! NT ABI type definitions.
//!
//! This crate is deliberately boring and deliberately `#![forbid(unsafe_code)]`.
//! It contains no logic — only the types and constants that every other crate
//! in the workspace agrees on. It is also the crate that parses untrusted input
//! (PE headers, registry hives), which is why the compiler must be able to prove
//! things about it.
//!
//! # Provenance
//!
//! All values here are taken from publicly documented behavior: Microsoft Learn
//! documentation of the NT native API and *Windows Internals, 7th ed.* No
//! decompiled binaries, no leaked source. See `CONTRIBUTING.md`.

#![no_std]
#![forbid(unsafe_code)]

use core::fmt;

/// A pointer to an opaque kernel or executive object.
pub type Handle = *mut core::ffi::c_void;

/// A 32-bit unsigned integer, in the NT naming convention.
pub type Ulong = u32;

/// A 16-bit unsigned integer, in the NT naming convention.
pub type Ushort = u16;

/// A byte, in the NT naming convention.
pub type Uchar = u8;

/// A boolean as NT represents it: one byte, non-zero is true.
///
/// Do not use this in Rust-facing APIs. It exists at the ABI boundary only.
pub type Boolean = u8;

/// A pointer to void.
pub type Pvoid = *mut core::ffi::c_void;

/// An access mask.
pub type AccessMask = u32;

/// A 64-bit signed integer, in the NT naming convention.
pub type LargeInteger = i64;

// ---------------------------------------------------------------------------
// NTSTATUS
// ---------------------------------------------------------------------------

/// Severity class encoded in the top two bits of an [`NtStatus`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    /// The operation succeeded.
    Success,
    /// The operation is in progress or returned extra information.
    Informational,
    /// The operation completed with a warning.
    Warning,
    /// The operation failed.
    Error,
}

/// An NT status code.
///
/// The NT convention: the top two bits carry severity, bit 28 marks a
/// customer-defined code, and bits 16..28 carry the facility.
///
/// The ABI type is a signed `LONG`, and error codes are negative there. We store
/// the same bits as `u32` so that every documented constant can be written in
/// its canonical `0xC000_00XX` form, and expose [`as_i32`](Self::as_i32) for the
/// places that need to hand a `LONG` to the ABI.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NtStatus(pub u32);

impl NtStatus {
    /// The severity class of this status.
    #[must_use]
    pub const fn severity(self) -> Severity {
        match (self.0 >> 30) & 0b11 {
            0 => Severity::Success,
            1 => Severity::Informational,
            2 => Severity::Warning,
            _ => Severity::Error,
        }
    }

    /// True when the status indicates success (bit 31 clear, per the NT convention).
    #[must_use]
    pub const fn is_success(self) -> bool {
        self.0 < 0x8000_0000
    }

    /// True when the status indicates failure.
    #[must_use]
    pub const fn is_error(self) -> bool {
        !self.is_success()
    }

    /// The facility that produced this status.
    #[must_use]
    pub const fn facility(self) -> u16 {
        ((self.0 >> 16) & 0x0FFF) as u16
    }

    /// The raw 32-bit representation.
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// The same bits reinterpreted as the signed `LONG` the ABI expects.
    ///
    /// The wrap is the point: error statuses are negative `LONG` values, and
    /// the bit pattern is preserved exactly.
    #[must_use]
    #[allow(clippy::cast_possible_wrap)]
    pub const fn as_i32(self) -> i32 {
        self.0 as i32
    }
}

impl fmt::Debug for NtStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match STATUS_NAMES.iter().find(|(code, _)| *code == self.0) {
            Some((_, name)) => write!(f, "{name} ({:#010X})", self.0),
            None => write!(f, "NtStatus({:#010X})", self.0),
        }
    }
}

impl fmt::Display for NtStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match STATUS_NAMES.iter().find(|(code, _)| *code == self.0) {
            Some((_, name)) => f.write_str(name),
            None => write!(f, "STATUS_{:#010X}", self.0),
        }
    }
}

/// Lookup table used by the `Debug`/`Display` impls.
const STATUS_NAMES: &[(u32, &str)] = &[
    (STATUS_SUCCESS.0, "STATUS_SUCCESS"),
    (STATUS_WAIT_0.0, "STATUS_WAIT_0"),
    (STATUS_TIMEOUT.0, "STATUS_TIMEOUT"),
    (STATUS_PENDING.0, "STATUS_PENDING"),
    (STATUS_MORE_ENTRIES.0, "STATUS_MORE_ENTRIES"),
    (STATUS_NOT_IMPLEMENTED.0, "STATUS_NOT_IMPLEMENTED"),
    (STATUS_INFO_LENGTH_MISMATCH.0, "STATUS_INFO_LENGTH_MISMATCH"),
    (STATUS_ACCESS_VIOLATION.0, "STATUS_ACCESS_VIOLATION"),
    (STATUS_INVALID_HANDLE.0, "STATUS_INVALID_HANDLE"),
    (STATUS_INVALID_PARAMETER.0, "STATUS_INVALID_PARAMETER"),
    (STATUS_NO_SUCH_FILE.0, "STATUS_NO_SUCH_FILE"),
    (STATUS_END_OF_FILE.0, "STATUS_END_OF_FILE"),
    (STATUS_NO_MEMORY.0, "STATUS_NO_MEMORY"),
    (STATUS_ACCESS_DENIED.0, "STATUS_ACCESS_DENIED"),
    (STATUS_BUFFER_TOO_SMALL.0, "STATUS_BUFFER_TOO_SMALL"),
    (STATUS_OBJECT_NAME_INVALID.0, "STATUS_OBJECT_NAME_INVALID"),
    (
        STATUS_OBJECT_NAME_NOT_FOUND.0,
        "STATUS_OBJECT_NAME_NOT_FOUND",
    ),
    (
        STATUS_OBJECT_NAME_COLLISION.0,
        "STATUS_OBJECT_NAME_COLLISION",
    ),
    (
        STATUS_INSUFFICIENT_RESOURCES.0,
        "STATUS_INSUFFICIENT_RESOURCES",
    ),
    (STATUS_NOT_SUPPORTED.0, "STATUS_NOT_SUPPORTED"),
    (
        STATUS_INVALID_DEVICE_REQUEST.0,
        "STATUS_INVALID_DEVICE_REQUEST",
    ),
    (
        STATUS_OBJECT_PATH_NOT_FOUND.0,
        "STATUS_OBJECT_PATH_NOT_FOUND",
    ),
    (STATUS_DELETE_PENDING.0, "STATUS_DELETE_PENDING"),
];

macro_rules! statuses {
    ($($(#[$m:meta])* $name:ident = $value:expr;)*) => {
        $(
            $(#[$m])*
            pub const $name: NtStatus = NtStatus($value);
        )*
    };
}

statuses! {
    /// The operation completed successfully.
    STATUS_SUCCESS = 0x0000_0000;
    /// The lowest wait status.
    STATUS_WAIT_0 = 0x0000_0000;
    /// A wait timed out.
    STATUS_TIMEOUT = 0x0000_0102;
    /// The operation is pending.
    STATUS_PENDING = 0x0000_0103;
    /// More entries are available.
    STATUS_MORE_ENTRIES = 0x0000_0105;

    /// The requested function is not implemented.
    STATUS_NOT_IMPLEMENTED = 0xC000_0002;
    /// The buffer length does not match the information class.
    STATUS_INFO_LENGTH_MISMATCH = 0xC000_0004;
    /// The thread accessed an invalid address.
    STATUS_ACCESS_VIOLATION = 0xC000_0005;
    /// The handle is invalid.
    STATUS_INVALID_HANDLE = 0xC000_0008;
    /// A parameter is invalid.
    STATUS_INVALID_PARAMETER = 0xC000_000D;
    /// The file does not exist.
    STATUS_NO_SUCH_FILE = 0xC000_000F;
    /// The request is not valid for this device.
    STATUS_INVALID_DEVICE_REQUEST = 0xC000_0010;
    /// The end of the file was reached.
    STATUS_END_OF_FILE = 0xC000_0011;
    /// Not enough memory to complete the request.
    STATUS_NO_MEMORY = 0xC000_0017;
    /// Access is denied.
    STATUS_ACCESS_DENIED = 0xC000_0022;
    /// The buffer is too small for the result.
    STATUS_BUFFER_TOO_SMALL = 0xC000_0023;
    /// The object name is malformed.
    STATUS_OBJECT_NAME_INVALID = 0xC000_0033;
    /// The named object does not exist.
    STATUS_OBJECT_NAME_NOT_FOUND = 0xC000_0034;
    /// The named object already exists.
    STATUS_OBJECT_NAME_COLLISION = 0xC000_0035;
    /// The object path does not exist.
    STATUS_OBJECT_PATH_NOT_FOUND = 0xC000_003A;
    /// The object is marked for deletion.
    STATUS_DELETE_PENDING = 0xC000_005B;
    /// Insufficient resources to complete the request.
    STATUS_INSUFFICIENT_RESOURCES = 0xC000_009A;
    /// The request is not supported.
    STATUS_NOT_SUPPORTED = 0xC000_00BB;
}

// ---------------------------------------------------------------------------
// Shared structures
// ---------------------------------------------------------------------------

/// A counted UTF-16 string, as NT represents strings at the ABI boundary.
///
/// Note the units: `length` and `maximum_length` are in **bytes**, not
/// characters. This has confused every kernel developer at least once.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct UnicodeString {
    /// Length in bytes, excluding any terminator.
    pub length: Ushort,
    /// Capacity in bytes, including space for a terminator.
    pub maximum_length: Ushort,
    /// Pointer to the UTF-16 buffer.
    pub buffer: *mut Ushort,
}

impl fmt::Debug for UnicodeString {
    /// Renders the *descriptor*, not the contents.
    ///
    /// This crate forbids `unsafe`, so it cannot dereference `buffer`. Reading
    /// the characters is the job of the crate that owns the memory.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnicodeString")
            .field("length_bytes", &self.length)
            .field("capacity_bytes", &self.maximum_length)
            .field("buffer", &self.buffer)
            .finish()
    }
}

impl UnicodeString {
    /// The number of UTF-16 code units this string describes.
    #[must_use]
    pub const fn len_units(&self) -> usize {
        (self.length / 2) as usize
    }

    /// True when the descriptor has no characters.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.length == 0
    }
}

/// A 64-bit value with both signed and unsigned interpretations.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct LargeInteger64 {
    /// The value as a signed integer.
    pub quad_part: i64,
}

impl fmt::Debug for LargeInteger64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.quad_part.fmt(f)
    }
}

/// A client ID: the pair of (process, thread) that identifies a thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct ClientId {
    /// The owning process.
    pub unique_process: usize,
    /// The thread.
    pub unique_thread: usize,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn severity_classification() {
        assert_eq!(STATUS_SUCCESS.severity(), Severity::Success);
        // STATUS_PENDING and the informational codes carry severity 0 in NT:
        // "still running" is not a failure and not a warning.
        assert_eq!(STATUS_PENDING.severity(), Severity::Success);
        assert_eq!(STATUS_ACCESS_DENIED.severity(), Severity::Error);
        assert_eq!(NtStatus(0x4000_0000).severity(), Severity::Informational);
        assert_eq!(NtStatus(0x8000_0000).severity(), Severity::Warning);
        assert!(STATUS_SUCCESS.is_success());
        assert!(STATUS_PENDING.is_success());
        assert!(STATUS_ACCESS_DENIED.is_error());
        assert_eq!(STATUS_ACCESS_DENIED.as_i32(), -1_073_741_790);
    }

    #[test]
    fn facility_extraction() {
        // 0xC000_0008 → facility 0
        assert_eq!(STATUS_INVALID_HANDLE.facility(), 0);
    }

    #[test]
    fn unicode_string_layout_matches_abi() {
        assert_eq!(size_of::<UnicodeString>(), 16);
        assert_eq!(align_of::<UnicodeString>(), 8);
    }

    #[test]
    fn client_id_layout_matches_abi() {
        assert_eq!(size_of::<ClientId>(), 16);
    }

    #[test]
    fn debug_renders_names() {
        extern crate std;
        assert_eq!(
            std::format!("{STATUS_ACCESS_DENIED:?}"),
            "STATUS_ACCESS_DENIED (0xC0000022)"
        );
    }
}
