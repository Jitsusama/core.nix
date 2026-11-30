use super::super::super::by_key;
use super::*;

/// A reset as model-relay's `said_reset` writes it since it says the body's
/// size and the seconds since it went; `RESET_AGAIN` keeps the shape from
/// before, which a journal across the switch holds too.
const RESET: &str = "model-relay: the origin reset a request on connection 0.407, kept, as one \
                     was retired lately, its 48213 bytes handed over 0.8 s before, after 60 \
                     asked and 6 cancelled on it: http2 error: stream error received: \
                     unspecific protocol error detected; pi goes directly";
const RESET_AGAIN: &str = "model-relay: the origin reset a request on connection 2.410, already \
                           out of use, after 55 asked and 8 cancelled on it: http2 error: stream \
                           error received: unspecific protocol error detected; it goes once \
                           more, if another connection will take it";
const SENT_AGAIN: &str = "model-relay: a request reset on connection 0.406 is sent again on \
                          connection 0.407";
const UNCARRIED_AGAIN: &str = "model-relay: a request sent again from connection 0.408 couldn't \
                               be carried again, so pi goes directly: http2 error: keep-alive \
                               timed out: operation timed out";
const ANSWERED: &str = "model-relay: a request couldn't be carried, so pi is answered 502: http2 \
                        error: keep-alive timed out: operation timed out";
const ANSWERED_RESET: &str = "model-relay: a request couldn't be carried, so pi is answered 502: \
                              connection error: connection reset";

/// A reset the relay answers 502 rather than sending direct, as
/// model-relay's `said_reset` writes it: its outcome last, after a `; `.
/// Its cause says to calm down, the origin's verdict, since a refused
/// stream goes once more and then direct, never to a 502.
const RESET_ANSWERED: &str = "model-relay: the origin reset a request on connection 1.12, kept, \
                              as one was retired lately, its 2048 bytes handed over 12.4 s \
                              before, after 40 asked and 2 cancelled on it: http2 error: stream \
                              error received: detected excessive load generating behavior; pi \
                              is answered 502";

const UNTAKEN: &str = "model-relay: a request reset on connection 0.272 couldn't be sent again, \
                       as no other connection would take it; pi goes directly";
const CLOSED: &str =
    "model-relay: connection 1.432 carried 56 asked, 11 of them cancelled and 0 cut";

// A reset said in the shape from before the relay said a body's size, and
// the same reset said after, read as one cause and one outcome, since a
// journal across the switch that brought the size in holds both.
#[test]
fn a_reset_reads_the_same_with_its_bodys_size_or_without() {
    let before = "model-relay: the origin reset a request on connection 0.407, kept, as one was \
                  retired lately, after 60 asked and 6 cancelled on it: http2 error: stream \
                  error received: unspecific protocol error detected; pi goes directly";
    let read = tallied(&[before, RESET].join("\n"));
    assert_eq!(read.resets, 2, "a reset in either shape went uncounted");
    assert_eq!(
        read.reset_why.into_iter().collect::<Vec<_>>(),
        [(
            "http2 error: stream error received: unspecific protocol error detected".to_owned(),
            2
        )],
        "the two shapes read as different causes"
    );
    assert_eq!(
        read.direct_why.values().sum::<usize>(),
        2,
        "a reset in either shape wasn't read as sent direct"
    );
    assert_eq!(
        read.direct_why.len(),
        1,
        "the two shapes read as different outcomes"
    );
}

/// The relay's ten-minute tally, `asked` since it started.
fn tally(asked: u64) -> String {
    format!(
        "model-relay: {asked} asked, 0 refused, 745 failed, 679 of them reset or left out; 969 \
         reset or left out and sent again; pi cancelled 7214; 0 cut as it was stopped; 147 \
         connections opened, 4 taking requests; 36 broken off midway"
    )
}

#[test]
fn each_line_counts_toward_what_it_says() {
    let journal = [
        RESET,
        RESET_AGAIN,
        SENT_AGAIN,
        UNCARRIED_AGAIN,
        ANSWERED,
        ANSWERED_RESET,
        RESET_ANSWERED,
        CLOSED,
        &tally(1000),
        UNTAKEN,
        &tally(1100),
    ]
    .join("\n");
    let measures = relay(Some(&journal));
    assert_eq!(
        by_key(&measures, RESETS).now,
        3.0,
        "a reset sent direct, one sent again and one answered 502"
    );
    assert_eq!(
        by_key(&measures, DIRECT).now,
        3.0,
        "a reset given to pi, a retry and a request no connection took"
    );
    assert_eq!(
        by_key(&measures, ANSWERED_502).now,
        3.0,
        "two requests carried nowhere and a reset, each answered 502"
    );
    assert_eq!(
        by_key(&measures, SHARE).target,
        Some(SHARE_AT_MOST),
        "two tallies weigh the share"
    );
}

/// The lend's 502s, each as model-relay writes it.
const LENT_ANSWERED: [&str; 5] = [
    "model-relay: a request couldn't be carried, so the lend's request is answered 502: \
     connection error: connection reset",
    "model-relay: the origin reset a request on connection 1.12, kept, as one was retired \
     lately, its 2048 bytes handed over 12.4 s before, after 40 asked and 2 cancelled on it: \
     http2 error: stream error received: detected excessive load generating behavior; the \
     lend's request is answered 502",
    "model-relay: 4 of the lend's requests already go alone, so one more is answered 502",
    "model-relay: the lend's request had no connection to go alone on, so it's answered 502",
    "model-relay: the lend's request went alone on connection 4.17 and couldn't be carried, so \
     it's answered 502: connection error: connection reset",
];

#[test]
fn the_lends_502s_count_with_pis_under_their_own_causes() {
    let journal = LENT_ANSWERED.join("\n");
    let measures = relay(Some(&journal));
    let answered = by_key(&measures, ANSWERED_502);
    assert_eq!(answered.now, 5.0, "each of the lend's 502s counts once");
    assert_eq!(
        answered.behind,
        [
            "2 on connection error: connection reset",
            "1 on 4 of the lend's requests already go alone",
            "1 on http2 error: stream error received: detected excessive load generating \
             behavior",
        ],
        "the lend's 502s group by their causes, the most first"
    );
    assert_eq!(
        by_key(&measures, DIRECT).now,
        0.0,
        "a 502 of the lend's was counted as sent direct"
    );
}

#[test]
fn each_of_the_lends_502s_keeps_its_own_cause_whichever_connection_it_went_on() {
    // Past the causes the card shows, so each line's cause is read from
    // the tally itself. The relay names the connection a lend went alone
    // on, and its error after the 502, so two connections group by that.
    let alone = [
        "model-relay: the lend's request went alone on connection 4.17 and couldn't be carried, \
         so it's answered 502: http2 error: keep-alive timed out",
        "model-relay: the lend's request went alone on connection 11.3 and couldn't be carried, \
         so it's answered 502: http2 error: keep-alive timed out",
    ];
    let journal = [LENT_ANSWERED.join("\n"), alone.join("\n")].join("\n");
    let why = tallied(&journal).answered_why;
    let said = |cause: &str| why.get(cause).copied().unwrap_or(0);
    assert_eq!(
        said("the lend's request had no connection to go alone on"),
        1,
        "the lend's 502 with no connection to go alone on wasn't its own cause: {why:?}"
    );
    assert_eq!(
        said("http2 error: keep-alive timed out"),
        2,
        "the lend's 502s on two connections didn't group by their error: {why:?}"
    );
    assert!(
        why.keys().all(|cause| !cause.contains("connection 4.17")),
        "a connection was kept in a lend's 502 cause: {why:?}"
    );
}

#[test]
fn a_reset_answered_502_is_counted_under_its_resets_own_error() {
    let journal = [RESET_ANSWERED, RESET_ANSWERED].join("\n");
    let measures = relay(Some(&journal));
    assert_eq!(
        by_key(&measures, ANSWERED_502).behind,
        [
            "2 on http2 error: stream error received: detected excessive load generating \
             behavior"
        ],
        "a reset's 502 is grouped apart from its own outcome"
    );
    assert_eq!(
        by_key(&measures, DIRECT).now,
        0.0,
        "a reset answered 502 was counted as sent direct"
    );
}

#[test]
fn a_request_no_connection_took_groups_by_its_cause_not_its_connection() {
    let other = UNTAKEN.replace("0.272", "3.41");
    let journal = [UNTAKEN, &other].join("\n");
    let behind = by_key(&relay(Some(&journal)), DIRECT).behind.clone();
    assert_eq!(behind, ["2 on as no other connection would take it"]);
}

#[test]
fn a_cause_is_cut_short_before_it_reaches_the_card() {
    let long = format!(
        "model-relay: a request couldn't be carried, so pi is answered 502: {}",
        "x".repeat(500)
    );
    let behind = by_key(&relay(Some(&long)), ANSWERED_502).behind.clone();
    assert_eq!(
        behind[0].len(),
        "1 on ".len() + CAUSE_AT_MOST,
        "cut: {behind:?}"
    );
}

#[test]
fn each_is_past_its_ceiling_only_above_it() {
    let at = |line: &str, n: usize| vec![line; n].join("\n");
    let at_most = [
        at(RESET_AGAIN, 400),
        at(UNCARRIED_AGAIN, 150),
        at(ANSWERED, 50),
    ]
    .join("\n");
    let measures = relay(Some(&at_most));
    for key in [RESETS, DIRECT, ANSWERED_502] {
        assert_eq!(
            by_key(&measures, key).past(),
            None,
            "{key} at its ceiling is not past it"
        );
    }
    let past = [
        at(RESET_AGAIN, 401),
        at(UNCARRIED_AGAIN, 151),
        at(ANSWERED, 51),
    ]
    .join("\n");
    let measures = relay(Some(&past));
    for key in [RESETS, DIRECT, ANSWERED_502] {
        assert!(
            by_key(&measures, key).past().is_some(),
            "{key} one above its ceiling is past it"
        );
    }
}

#[test]
fn the_share_weighs_the_resets_between_tallies_against_what_was_asked_between_them() {
    let journal = [
        RESET_AGAIN.to_owned(),
        tally(1000),
        [RESET_AGAIN; 3].join("\n"),
        tally(1100),
        RESET_AGAIN.to_owned(),
    ]
    .join("\n");
    let share = by_key(&relay(Some(&journal)), SHARE).clone();
    assert_eq!(share.now, 3.0, "3 resets of 100 asked between the tallies");
    assert!(share.past().is_some(), "3% is past 2%");
    let at_most = [tally(1000), [RESET_AGAIN; 2].join("\n"), tally(1100)].join("\n");
    assert_eq!(
        by_key(&relay(Some(&at_most)), SHARE).past(),
        None,
        "2% is the most"
    );
}

#[test]
fn a_relay_started_again_counts_its_tally_from_nought() {
    let journal = [tally(5000), RESET_AGAIN.to_owned(), tally(40), tally(50)].join("\n");
    let share = by_key(&relay(Some(&journal)), SHARE).clone();
    assert_eq!(share.now, 2.0, "1 reset of 50 asked");
}

#[test]
fn an_hour_of_fewer_than_two_tallies_leaves_the_share_unjudged() {
    let journal = [RESET, CLOSED, &tally(1000)].join("\n");
    let share = by_key(&relay(Some(&journal)), SHARE).clone();
    assert_eq!(share.target, None);
}

#[test]
fn an_hour_with_no_relay_line_is_unjudged_not_green() {
    let measures = relay(Some("\n"));
    assert_eq!(measures.len(), 4, "all four: {measures:?}");
    for m in &measures {
        assert_eq!(m.target, None, "{} read green with the relay idle", m.key);
        assert!(
            m.says.contains("carried nothing"),
            "it says why: {}",
            m.says
        );
    }
}

#[test]
fn a_journal_unread_leaves_every_one_unjudged() {
    let measures = relay(None);
    assert_eq!(measures.len(), 4, "all four: {measures:?}");
    assert!(
        measures.iter().all(|m| m.target.is_none()),
        "unread is unjudged: {measures:?}"
    );
    assert!(
        measures.iter().all(|m| m.key.starts_with(PREFIX)),
        "each is the relay's: {measures:?}"
    );
}

#[test]
fn behind_each_count_its_commonest_causes_come_first() {
    let journal = [ANSWERED, ANSWERED, ANSWERED_RESET].join("\n");
    let behind = by_key(&relay(Some(&journal)), ANSWERED_502).behind.clone();
    assert_eq!(
        behind,
        [
            "2 on http2 error: keep-alive timed out: operation timed out",
            "1 on connection error: connection reset",
        ]
    );
}

#[test]
fn the_journal_is_the_users_relay_for_the_hour() {
    let args = journal(7200);
    assert_eq!(
        args[..4],
        ["--user", "--quiet", "-u", "model-relay-agents.service"]
    );
    assert!(
        args.contains(&"--since=@3600".to_owned()),
        "read from the hour's start: {args:?}"
    );
    assert!(
        args.contains(&"--until=@7200".to_owned()),
        "read to the hour's end: {args:?}"
    );
}
