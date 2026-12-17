//! What `mycelium timings` takes and prints: how long the acts this
//! machine kept took, each act and each of its steps.

use std::io;

use mycelium::timings::Record;

use super::{Here, kept_lines, print_line, timings_folder};

/// What is asked of this machine's timings.
#[derive(clap::Args)]
pub(super) struct TimingsAsked {
    /// How many hours back to read.
    #[arg(long, default_value_t = 24)]
    hours: u16,
    #[command(flatten)]
    here: Here,
}

/// Prints how long the acts kept in this machine's timings over the last
/// `hours` took, each act and each of its steps.
pub(super) fn timings(asked: &TimingsAsked) -> io::Result<()> {
    let now = jiff::Zoned::now();
    let since = now
        .timestamp()
        .checked_sub(jiff::SignedDuration::from_hours(i64::from(asked.hours)))
        .map_err(io::Error::other)?;
    let since_day = since.to_zoned(now.time_zone().clone()).date();
    let folder = timings_folder(&asked.here);
    let records: Vec<Record> = kept_lines(&folder, since_day)?
        .into_iter()
        .filter(|record: &Record| {
            record
                .at
                .parse()
                .is_ok_and(|at: jiff::Timestamp| at >= since)
        })
        .collect();
    print_line(&serde_json::json!({
        "hours": asked.hours,
        "acts": mycelium::timings::summary(&records),
    }))
}
