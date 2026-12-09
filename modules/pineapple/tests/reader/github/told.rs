//! pineapple-github journalling what a resume of Joel's came to where
//! it ended no stop: what it named, and what of that it left.

use super::{github_reader, joel_resumes};
use crate::said::{told_it_ended_none, told_of_joels};
use crate::{a_stop, answering, home, until, until_decided};

#[test]
fn github_joels_resume_that_ends_no_stop_is_told_with_what_it_named_and_left() {
    let (origin, _) = answering(joel_resumes);
    let home = home();
    a_stop(&home, "live", "pr:example/shop#12", false, 120);
    a_stop(&home, "elsewhere", "quest:QEST-A", true, 120);
    let mut reading = github_reader(&home, &origin, &[]);
    until_decided(&home, 1);
    until("Joel's resume on GitHub was never told", || {
        told_of_joels(&home).is_some()
    });
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");
    told_it_ended_none(&home);
    std::fs::remove_dir_all(&home).expect("the case's home goes");
}
