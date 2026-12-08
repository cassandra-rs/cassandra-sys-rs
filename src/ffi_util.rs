use crate::cassandra::cass_bool_t;
use std::slice;
use std::str;

use std::str::Utf8Error;

/// Convert C pointer-and-length to Rust `String`. Fail if it is not valid UTF-8.
///
/// A null `data` pointer is treated as an empty string (and `length` is ignored).
/// This is the state the out-parameters are left in when a driver getter such as
/// `cass_value_get_string` fails (e.g. with `CASS_ERROR_LIB_NULL_VALUE` for a
/// NULL column) and the caller initialised them to zero.
///
/// # Safety
///
/// If `data` is non-null, safety concerns are identical to
/// [`std::slice::from_raw_parts`]; please see those docs for details.
pub unsafe fn raw2utf8(
    data: *const ::std::os::raw::c_char,
    length: usize,
) -> Result<String, Utf8Error> {
    if data.is_null() {
        return Ok(String::new());
    }
    let slice = slice::from_raw_parts(data as *const u8, length);
    Ok(str::from_utf8(slice)?.to_owned())
}

impl From<cass_bool_t> for bool {
    /// Any value other than `cass_false` is true, as in C.
    fn from(b: cass_bool_t) -> Self {
        b != cass_bool_t::cass_false
    }
}

impl From<bool> for cass_bool_t {
    fn from(b: bool) -> Self {
        if b {
            cass_bool_t::cass_true
        } else {
            cass_bool_t::cass_false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn raw2utf8_converts_valid_utf8() {
        let s = "héllo";
        let result = unsafe { raw2utf8(s.as_ptr() as *const _, s.len()) };
        assert_eq!(result.unwrap(), s);
    }

    #[test]
    fn raw2utf8_respects_length() {
        let s = "hello world";
        let result = unsafe { raw2utf8(s.as_ptr() as *const _, 5) };
        assert_eq!(result.unwrap(), "hello");
    }

    #[test]
    fn raw2utf8_rejects_invalid_utf8() {
        let bytes = [0x66u8, 0xff, 0x6f];
        let result = unsafe { raw2utf8(bytes.as_ptr() as *const _, bytes.len()) };
        assert!(result.is_err());
    }

    #[test]
    fn raw2utf8_treats_null_as_empty() {
        let result = unsafe { raw2utf8(ptr::null(), 0) };
        assert_eq!(result.unwrap(), "");
    }

    #[test]
    fn cass_bool_round_trips() {
        assert!(bool::from(cass_bool_t::from(true)));
        assert!(!bool::from(cass_bool_t::from(false)));
    }

    #[test]
    fn cass_bool_treats_any_nonzero_value_as_true() {
        assert!(bool::from(cass_bool_t(2)));
    }
}
