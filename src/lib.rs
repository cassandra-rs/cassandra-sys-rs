#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

pub use ffi_util::*;

pub use cassandra::*;
pub use reexports::*;

mod cassandra;
pub mod ffi_util;
mod reexports;

/// The largest `cass_uint64_t`. The driver uses it, for example, to mean "no
/// statement-level request timeout".
pub const CASS_UINT64_MAX: cass_uint64_t = cass_uint64_t::MAX;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_the_header_does_not_list_are_representable() {
        // A server error code that the header does not list, as the driver
        // returns it for a protocol v5 server (CDC_WRITE_FAILURE, 0x1600).
        let rc = CassError(CASS_ERROR_SERVER_SERVER_ERROR.0 & 0xFF00_0000 | 0x1600);
        assert_ne!(rc, CASS_OK);
        assert!(!matches!(rc, CASS_OK | CASS_ERROR_SERVER_SERVER_ERROR));
        assert_eq!(CassConsistency(0x1234).0, 0x1234);
    }

    #[test]
    fn uint64_max_has_the_right_type() {
        assert_eq!(CASS_UINT64_MAX, u64::MAX);
    }
}
