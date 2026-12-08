extern crate cassandra_cpp_sys;
mod examples_util;
use examples_util::*;

use cassandra_cpp_sys::*;

use std::mem;

/// Print the request latency histogram and the connection count.
fn print_metrics(session: &CassSession, label: &str) {
    unsafe {
        let mut metrics: CassMetrics = mem::zeroed();
        cass_session_get_metrics(session, &mut metrics);
        println!(
            "{}: {} requests/s (mean), latency min {} us, median {} us, max {} us, {} connections",
            label,
            metrics.requests.mean_rate,
            metrics.requests.min,
            metrics.requests.median,
            metrics.requests.max,
            metrics.stats.total_connections,
        );
    }
}

fn main() {
    unsafe {
        let cluster = create_cluster();
        let session = &mut *cass_session_new();

        // The refresh interval must be greater than zero.
        assert_eq!(
            cass_cluster_set_histogram_refresh_interval(cluster, 0),
            CASS_ERROR_LIB_BAD_PARAMS
        );

        // Refresh the latency histograms at most once a second. When a snapshot is requested
        // after the interval has passed, the driver rebuilds the histograms from the requests
        // since the last refresh and caches the result. Until the next refresh, it returns
        // the cached snapshot. Without this, the histograms cover the whole life of the session.
        assert_eq!(
            cass_cluster_set_histogram_refresh_interval(cluster, 1000),
            CASS_OK
        );

        match connect_session(session, cluster) {
            Ok(()) => {
                let interval = std::time::Duration::from_millis(1100);

                for _ in 0..10 {
                    execute_query(session, "SELECT release_version FROM system.local").unwrap();
                }
                print_metrics(session, "Before the first refresh (cached, empty)");

                std::thread::sleep(interval);
                print_metrics(session, "After a refresh (the 10 queries)");

                std::thread::sleep(interval);
                print_metrics(session, "After another refresh (no new queries)");

                let close_future = cass_session_close(session);
                cass_future_wait(close_future);
                cass_future_free(close_future);
            }
            Err(rc) => println!("Unable to connect: {:?}", rc),
        }

        cass_session_free(session);
        cass_cluster_free(cluster);
    }
}
