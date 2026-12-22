//! Deprecated: the minimum TLS version API is in the main bindings.
//!
//! `cass_ssl_set_min_protocol_version` and `CassSslTlsVersion` shipped in driver 2.17.0, and
//! they are now generated from `cassandra.h` with the rest of the bindings. This module only
//! re-exports them, so that code using the `early_access_min_tls_version` feature still builds.
//! The feature does nothing, and will be removed in the next breaking release.

pub use crate::cassandra::{
    cass_ssl_set_min_protocol_version, CassSslTlsVersion, CassSslTlsVersion_,
};
