# Changelog

All notable changes to this project will be documented in this file.

This file's format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

## [Unreleased]
### Added

### Changed

### Fixed

## [2.1.0] - 2026-12-11
### Added
* `CASS_SSL_VERSION_TLS1_3`, from driver 2.17.2. Only driver 2.17.2 or later, built
  with OpenSSL 1.1.1 or later, accepts it in `cass_ssl_set_min_protocol_version`;
  other drivers return `CASS_ERROR_LIB_BAD_PARAMS`.

### Changed
* Regenerate the bindings from the driver 2.17.2 header, with the same bindgen version
  and options. The doc comments follow the new header: from driver 2.17.2,
  `cass_cluster_set_load_balance_dc_aware(_n)` accepts a NULL or empty `local_dc` and
  then uses the data center of the first connected node. Earlier drivers return
  `CASS_ERROR_LIB_BAD_PARAMS` for it.
* CI tests against driver 2.17.2.

## [2.0.0] - 2026-12-08
This is a breaking release. See [Upgrading to 2.0](README.md#upgrading-to-20).

### Added
* Every enum constant is re-exported at the top level of the crate, for example
  `CASS_OK`, `CASS_CONSISTENCY_QUORUM` and `cass_true`.
* Compile-time layout checks for the generated structs.

### Changed
* Every C enum, including `cass_bool_t`, is generated as a newtype struct with
  associated constants instead of a Rust `enum`. A `match` on one needs a `_` arm.
* Generate only the driver's own items. The glibc and stdint items that 1.x
  re-exported are gone.
* `CASS_UINT64_MAX` is a `cass_uint64_t`; bindgen typed it as `i32`.
* Generate the bindings with bindgen 0.73.2. The crate requires Rust 1.82 or later.
* The opaque handle structs, such as `CassCluster_` and `CassFuture_`, no longer
  derive `Copy` and `Clone`. bindgen 0.73 does not derive them for opaque types.
* `From<cass_bool_t> for bool` treats any value other than `cass_false` as true.

### Removed
* The `early_access_min_tls_version` feature and the `min_tls_version` module.
  The minimum TLS version API is in the main bindings since 1.2.0.

### Fixed
* Undefined behaviour when the driver returned an enum value that the header does
  not list. The driver passes some values straight from the server: an unknown
  server error code becomes a `CassError` (for example from
  `cass_future_error_code`), and a consistency level from an error response becomes
  a `CassConsistency`. A data type code with no `CassValueType` could also reach
  Rust. In 1.x, each of these was an invalid Rust `enum` value.

## [1.2.0] - 2026-12-08
### Added
* Bindings for the functions and types that driver 2.17 adds:
  `cass_cluster_set_histogram_refresh_interval`, `cass_ssl_set_min_protocol_version`
  and `CassSslTlsVersion`. These are now in the main bindings, so you no longer need the
  `early_access_min_tls_version` feature to use them. A program that calls them needs
  driver 2.17.0 or later.
* `metrics` example, which shows the histogram refresh interval. The `ssl` example
  now sets a minimum TLS version.
* `scripts/regenerate.sh`, which records how `src/cassandra.rs` is generated.
* Unit tests for `raw2utf8` and the `cass_bool_t` conversions.
* CI now runs the examples against the Cassandra service container.

### Changed
* Regenerate the bindings from the driver 2.17.1 header (previously 2.16.0), with the
  same bindgen version and options. The doc comments follow the new header. The leaked
  glibc constants (for example `__GLIBC_MINOR__`) now reflect the glibc of the machine
  that generated the file; they will be removed in 2.0.
* CI tests against driver 2.17.1.
* Use the 2021 edition (previously defaulted to 2015). This does not affect the public API.
* The build script now uses the target's OS and architecture rather than the host's
  when choosing the C++ standard library and multiarch library directories, so
  cross-compilation picks the right ones. It reads `CASSANDRA_SYS_LIB_PATH` at
  build-script run time and reruns when it changes.
* CI: replace the retired Ubuntu 20.04 runners with 24.04, update actions, and deny
  clippy warnings. The driver is fetched from its new home at
  `apache/cassandra-cpp-driver` and checked against the expected commit.

### Deprecated
* The `early_access_min_tls_version` feature does nothing. Its
  `min_tls_version` module now re-exports the generated items. The feature will be
  removed in the next breaking release.

### Fixed
* `raw2utf8` no longer has undefined behaviour when passed a null pointer (as left in
  an out-parameter when, e.g., `cass_value_get_string` returns
  `CASS_ERROR_LIB_NULL_VALUE`); it returns an empty string.
* Examples: fix stack buffer overflows when formatting UUIDs (`tuple`, `uuid`),
  use-after-free (`udt`, `uuid`), an infinite loop on error (`paging`), inverted
  null checks (`tuple`, `schema_meta`), a wrong column name and vacuous assertions
  (`bind_by_name`), a use-after-free on connect failure (`named_parameters`),
  a query against a table removed in Cassandra 3.0 (`ssl`), an unsupported protocol
  version request (`collections`), resource leaks, and assumptions that `c_char` is
  `i8`.

## [1.1.1] - 2024-06-18

### Changed
- Update repo location from
  [Metaswitch/cassandra-sys-rs](https://github.com/Metaswitch/cassandra-sys-rs) to
  [cassandra-rs/cassandra-sys-rs](https://github.com/cassandra-rs/cassandra-sys-rs),
  and update maintainer's affiliation.

## [1.1.0] - 2022-03-30
### Added
* Added feature flag `early_access_min_tls_version`, allowing use of the `cass_ssl_set_min_protocol_version` method yet to be released in the driver.

## [1.0.0] - 2022-03-09
### Changed
* Bump version to 1.0 (belatedly!) to reflect the fact that this has been supported and stable since 2017.

* Upgraded to version 2.16.0 of the C++ driver (was previously 2.10.0) to provide
API for using secure connection bundles. See that project's
[CHANGELOG](https://github.com/datastax/cpp-driver/blob/master/CHANGELOG.md) for more details.
This is the minimum supported version of the C++ driver.

* Move GitHub build to GitHub Actions (was previously Travis).
## [0.12.3] - 2021-04-30
### Fixed
* Remove assumption that char is signed. Allows building on M1.

## [0.12.2] - 2020-09-16
### Added
* `links` manifest key was added for customized build

### Changed
* Bumped dependencies on `log` and `env_logger`.

### Fixed

## [0.12.1] - 2020-01-29
### Fixed
* Fix compiling on macOS

## [0.12.0] - 2018-11-30
### Changed
* Upgraded cassandra-cpp-driver to 2.10.0 to get Datastax's fix for CPP-499

* Upgraded to version 2.8.0 of the C++ driver (was previously 2.4.3).  See that project's [CHANGELOG](https://github.com/datastax/cpp-driver/blob/master/CHANGELOG.md) for more details.  We noticed the following breaking changes:
  * `cass_error_result_actual` becomes `cass_error_result_responses_received`
  * `cass_error_result_required` becomes `cass_error_result_responses_required`
  * `CASS_WRITE_TYPE_UKNOWN` becomes `CASS_WRITE_TYPE_UNKNOWN`

## [0.11.0] - 2017-09-11
### Changed
- Regenerate using latest bindgen. Some type incompatibilities are possible, so bumping version as a precaution.

## [0.10.0] - 2017-08-02
### Changed
- Remove extraneous dependencies (e.g., log).
- Move examples to be proper examples.
- Remove use of error-chain; this is inappropriate for a -sys crate.
- Fix some warnings.
- Correct names of `cass_error_result_received`/`_required`.

- Historical note regarding version 0.9.0

At one point some development was done on preparing a version 0.9.0
using a newer version of bindgen, but the work was not completed or released. See the
[version-0.9](https://github.com/cassandra-rs/cassandra-sys-rs/tree/version-0.9) branch
to follow that development. In due course this may be merged to master, but for the moment we recommend you use the
released versions.

## [0.8.8] - 2017-06-29
### Changed
- Fork crate.
- Remove unused method `cass_cluster_set_queue_size_log`.

## [0.8.7] - 2016-12-15
### Changed
- (Pre-fork version.)

[Unreleased]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/2.1.0...HEAD
[2.1.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/2.0.0...2.1.0
[2.0.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/1.2.0...2.0.0
[1.2.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/1.1.1...1.2.0
[1.1.1]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/1.1.0...1.1.1
[1.1.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/1.0.0...1.1.0
[1.0.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.12.3...1.0.0
[0.12.3]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.12.2...0.12.3
[0.12.2]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.12.1...0.12.2
[0.12.1]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.12.0...0.12.1
[0.12.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.11.0...0.12.0
[0.11.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.10.0...0.11.0
[0.10.0]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.8.8...0.10.0
[0.8.8]: https://github.com/cassandra-rs/cassandra-sys-rs/compare/0.8.7...0.8.8
[0.8.7]: https://github.com/cassandra-rs/cassandra-sys-rs/tree/0.8.7
