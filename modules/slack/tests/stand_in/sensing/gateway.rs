//! A machine that holds no Slack sign-in of its own, lent only a token
//! for a tool gateway, reading for its cells through that gateway
//! (slack-senses): what is read and handed on is what slack-unreads
//! reads and hands on of the same Slack, but for what waits on the
//! person, which only their own machine counts, and for a direct
//! message, read for the cell that names it as a channel is, since the
//! token is the machine's, and told its sort beside; each call carries
//! the token lent; and no token lent asks the gateway nothing until one
//! is, without a restart.

use super::*;

/// The token lent for the gateway, as a machine's file holds it.
const LENT: &str = "lent-for-the-gateway";

/// The workspace's id the machine names, which a machine with no
/// sign-in of its own must, having none to learn it from.
const TEAM: &str = "T1";

impl Sensing {
    /// slack-senses started over `stand_in`, a gateway, its node's cells
    /// wanting `wants`, a unit a line, with the token in the case's
    /// folder where `lent`.
    fn through_gateway(test: &str, stand_in: &StandIn, wants: &str, lent: bool) -> Self {
        let odd = Odd {
            team: Some(TEAM),
            ..Odd::default()
        };
        let (folder, mycelium) = Self::folder(test, wants, odd);
        let token = folder.join("token");
        if lent {
            lend(&token);
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_slack-senses"));
        Self::senses(&mut command, &folder, &mycelium, odd);
        command.arg(&stand_in.origin).arg(&token).arg("50");
        crate::shut_out(&mut command);
        let run = folder.join("run");
        Self::spawned(command, folder, token, run)
    }
}

/// Lends the token at `token`, as a machine's lender writes it.
fn lend(token: &Path) {
    std::fs::write(token, format!("{LENT}\n")).unwrap();
}

/// What cells are handed of the planted Slack over `WANTS` through a
/// gateway: a channel's newest stamp and a thread's with its replies,
/// a direct message's as well, each with its sort.
fn handed_through_a_gateway() -> BTreeSet<String> {
    let direct = |unit: &str| {
        line(
            unit,
            serde_json::json!({"latest": DIRECT_AT, "sort": "direct"}),
        )
    };
    let mut handed = handed();
    handed.retain(|line| !line.contains("direct"));
    handed.remove(&two_wait());
    handed.extend([
        direct("slack/harbour/channels/D1"),
        direct("slack/harbour/channels/G1"),
        direct("slack/harbour/channels/C7"),
        line(
            "slack/harbour/channels/C7/1796497200.000200",
            serde_json::json!({"latest": "1796497800.000500", "replies": 2, "sort": "direct"}),
        ),
    ]);
    handed
}

/// What the journal says of a round over `WANTS` through a gateway: what
/// waits on the person is one more unit nothing here reads, and a
/// direct message's are read.
const ROUND_THROUGH_A_GATEWAY: &str = "<5>cells sense 11 units of Slack: 3 of no unit read \
                                       here, 2 Slack wouldn't read or kept failing on, the rest \
                                       read for the node as they change";

#[test]
fn what_cells_sense_of_slack_is_read_through_a_gateway_as_with_a_sign_in_of_its_own() {
    let stand_in = StandIn::gateway(planted);
    let sensing = Sensing::through_gateway("gateway", &stand_in, WANTS, true);
    let handed = handed_through_a_gateway();
    let heard = read_as_slack_says(&sensing, &stand_in, &handed, ROUND_THROUGH_A_GATEWAY, true);
    assert_eq!(
        times(&heard, "/api/unknown?"),
        0,
        "nothing but the three reads is asked of the gateway: {heard:?}"
    );
    for read in ["slack_read_channel", "slack_read_thread"] {
        assert!(
            heard
                .iter()
                .filter(|heard| heard.line.contains(read))
                .all(|heard| heard.line.contains(&format!("{read} json "))),
            "{read} is asked for Slack's own answer, which the rules read: {heard:?}"
        );
    }
    assert!(
        heard
            .iter()
            .all(|heard| heard.headers.iter().any(
                |header| header.eq_ignore_ascii_case(&format!("authorization: Bearer {LENT}"))
            )),
        "every call carries the token lent: {heard:?}"
    );
    assert_eq!(
        sensing.found(),
        handed,
        "and nothing more was ever handed on, of a direct message its stamps and sort"
    );
    for (path, held) in files(&sensing.folder) {
        for word in PLANTED {
            assert!(
                !held.to_lowercase().contains(word),
                "{} holds {word}, a word of the planted Slack: {held}",
                path.display()
            );
        }
    }
}

#[test]
fn no_token_lent_asks_the_gateway_nothing_and_one_lent_later_is_taken_without_a_restart() {
    let stand_in = StandIn::gateway(planted);
    let sensing = Sensing::through_gateway("unlent", &stand_in, WANTS, false);
    until("no token lent was never said", || {
        sensing.journalled("no token for the gateway is lent") > 0
    });
    assert!(
        stand_in.heard().is_empty(),
        "with no token, the gateway is asked nothing: {:?}",
        stand_in.heard()
    );
    lend(&sensing.credentials);
    until("the token lent was never taken", || {
        sensing.found() == handed_through_a_gateway()
    });
    assert_eq!(
        sensing.journalled("no token for the gateway is lent"),
        1,
        "a token not lent is said once, not each round: {}",
        sensing.kept("journal")
    );
}
