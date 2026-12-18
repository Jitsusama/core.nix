//! What the server is told by its module: where it listens, the names a
//! browser reaches it by, the acting name beside them, the folder of
//! documents sessions write, the folders Nix built that it serves at
//! their own paths, and each feed a page may read, with the kinds and
//! fields that feed may show and the acts it takes. One JSON file written
//! by Nix, so nothing a page asks can widen it.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::act::{ACTS, ANSWERED_BY, SPOKEN};
use crate::house;

/// Everything the server serves, as its module declared it.
#[derive(Debug, Clone)]
pub struct Config {
    /// The address it listens on, a loopback one.
    pub listen: SocketAddr,
    /// The names a browser may reach it by, such as `sites.localhost`; a
    /// request naming any other is refused, so a page elsewhere that
    /// rebinds its own name to this machine reads nothing.
    pub names: Vec<String>,
    /// The acting name, such as `live.localhost`, apart from `names`:
    /// nothing a session wrote is served under it, so its pages share an
    /// origin with no document. No page may act where none is named.
    pub acting: Option<String>,
    /// The folder of documents sessions write, served below every mount.
    pub documents: PathBuf,
    /// Folders Nix built, each served at `/<name>/` ahead of the documents.
    pub mounts: BTreeMap<String, PathBuf>,
    /// The daemons a page may read, by the name in `/feed/<name>`.
    pub feeds: BTreeMap<String, Feed>,
    /// The folder the server keeps its word in, which a fence hides from
    /// every command it runs (proof.rs). Where one is named, only a page
    /// in a browser proven by that word may act; where none is, an act is
    /// as open as the acting name.
    pub proof: Option<PathBuf>,
    /// The program `local-sites prove` opens an address in his browser
    /// with, the address its one word.
    pub opener: Option<PathBuf>,
}

/// One daemon a page may read, and how much of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    /// Its socket, absolute, or under the user's runtime folder.
    pub socket: PathBuf,
    /// The kinds a page may read, each with what of it may be shown.
    pub kinds: BTreeMap<String, Kind>,
    /// How long its daemon may keep a watch's try waiting, to connect and
    /// then again for its first answer, before its pages are told so, said
    /// in milliseconds as `silent` within [`SILENT_WITHIN`]; the server's own
    /// time where none is named (upstream.rs). It is for a daemon timed
    /// past that on a machine, which the module's `silent` names, and for
    /// a test, which can't wait the server's time out.
    pub silent: Option<Duration>,
    /// The acts a page the acting name served may ask of its daemon, each
    /// one of [`ACTS`] or an act on the house ([`house::ACT`]); a feed
    /// naming none takes no act.
    pub acts: Vec<String>,
    /// The socket a talk and an answer are asked at, where the feed
    /// takes either: that of the feed [`ANSWERED_BY`] names, the
    /// launcher's own daemon.
    pub answers: Option<PathBuf>,
}

impl Feed {
    /// The feed as a server that proves no browser serves it: taking
    /// none of the acts that speak as the person ([`SPOKEN`]) and no act
    /// on the house, since there any process that reaches the port may
    /// say the acting origin, and what a session does on his word, as
    /// what is done to his home, is more than a steer does.
    pub fn unspoken(&self) -> Self {
        let spoken = |act: &&String| SPOKEN.contains(&act.as_str()) || act.as_str() == house::ACT;
        Self {
            acts: self
                .acts
                .iter()
                .filter(|act| !spoken(act))
                .cloned()
                .collect(),
            ..self.clone()
        }
    }

    /// The feed as a page that may not act reads it: no kind of it.
    /// The launcher's daemon's feed says what he said to each session
    /// and what it said back, which a document a session wrote, served
    /// under a plain name, must not read.
    pub fn unread(&self) -> Self {
        Self {
            kinds: BTreeMap::new(),
            ..self.clone()
        }
    }
}

/// The least and the most a feed may name as its `silent`, in
/// milliseconds. Under half a second a daemon starting on a busy machine
/// is said silent before it could answer, and its pages' line would move
/// at every try; past two minutes a person at the page has long stopped
/// waiting to be told, and a time that long is likelier a count in
/// another unit than one meant. The module's option refuses the same as
/// a machine is evaluated (home.nix), which
/// `local-sites-holds-a-feeds-time-to-the-servers-bounds` reads from here.
pub const SILENT_WITHIN: RangeInclusive<u64> = 500..=120_000;

/// What of a kind a page may read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kind {
    /// The only fields shown, besides the key; every field where none are
    /// named.
    pub fields: Option<Vec<String>>,
    /// The fields asked of the daemon deep, so a change inside one says
    /// only what moved in it (the node's `deep`).
    pub deep: Option<Vec<String>>,
    /// How many of the kind's records the daemon is asked to keep a page
    /// told of, the first in the order it lists the kind (the node's
    /// `limit`); every one where none is named.
    pub limit: Option<u64>,
}

impl Config {
    /// Reads the config from its JSON, a relative socket taken as under
    /// `runtime`, the user's runtime folder.
    pub fn from_json(text: &str, runtime: Option<&Path>) -> Result<Self, String> {
        let said: Value =
            serde_json::from_str(text).map_err(|why| format!("it isn't JSON: {why}"))?;
        let listen = text_of(&said, "listen")?
            .parse::<SocketAddr>()
            .map_err(|why| format!("listen isn't an address: {why}"))?;
        if !listen.ip().is_loopback() {
            return Err(format!(
                "listen is {listen}, which other machines reach; it serves loopback only"
            ));
        }
        let names = words(said.get("names")).ok_or("names isn't a list of names")?;
        if names.is_empty() {
            return Err("names is empty, so no browser could reach it".to_owned());
        }
        let acting = said.get("acting").filter(|acting| !acting.is_null());
        let acting = acting
            .map(|acting| acting.as_str().filter(|name| !name.is_empty()))
            .map(|acting| acting.ok_or("acting isn't a name"))
            .transpose()?
            .map(str::to_owned);
        if let Some(acting) = &acting
            && names.iter().any(|name| name.eq_ignore_ascii_case(acting))
        {
            return Err(format!(
                "acting is {acting}, which names lists too, so documents would be served \
                 under the acting name"
            ));
        }
        let documents = PathBuf::from(text_of(&said, "documents")?);
        let mounts = said
            .get("mounts")
            .and_then(Value::as_object)
            .map(|mounts| {
                mounts
                    .iter()
                    .map(|(name, path)| {
                        let path = path
                            .as_str()
                            .ok_or_else(|| format!("mount {name} isn't a path"))?;
                        Ok((name.clone(), PathBuf::from(path)))
                    })
                    .collect::<Result<_, String>>()
            })
            .transpose()?
            .unwrap_or_default();
        let feeds: BTreeMap<String, Feed> = said
            .get("feeds")
            .and_then(Value::as_object)
            .map(|feeds| {
                feeds
                    .iter()
                    .map(|(name, feed)| Ok((name.clone(), feed_of(name, feed, runtime)?)))
                    .collect::<Result<_, String>>()
            })
            .transpose()?
            .unwrap_or_default();
        let feeds = answered(feeds)?;
        Ok(Self {
            listen,
            names,
            acting,
            documents,
            mounts,
            feeds,
            proof: whole_path(&said, "proof")?,
            opener: whole_path(&said, "opener")?,
        })
    }
}

/// The `feeds` with each that takes a talk or an answer given the
/// socket one is asked at, the feed [`ANSWERED_BY`]'s, or why one that
/// takes either can't ask it: the launcher's daemon says whose words a
/// talk is and keeps what a choice bids of a post in the person's name
/// before it answers, so each goes by it or not at all.
fn answered(mut feeds: BTreeMap<String, Feed>) -> Result<BTreeMap<String, Feed>, String> {
    let daemon = feeds.get(ANSWERED_BY).map(|feed| feed.socket.clone());
    for (name, feed) in &mut feeds {
        let spoken = feed.acts.iter().find(|act| SPOKEN.contains(&act.as_str()));
        if let Some(act) = spoken {
            feed.answers = Some(daemon.clone().ok_or_else(|| {
                format!(
                    "feed {name}'s acts names {act}, which is asked of the daemon of \
                     the feed {ANSWERED_BY}, and no feed is named {ANSWERED_BY}: name \
                     one, or take {act} out"
                )
            })?);
        }
    }
    Ok(feeds)
}

/// The path `said` names as `field`, where it names one: a whole path,
/// since the server is run from no folder its config knows.
fn whole_path(said: &Value, field: &str) -> Result<Option<PathBuf>, String> {
    let Some(named) = said.get(field).filter(|named| !named.is_null()) else {
        return Ok(None);
    };
    let path = named.as_str().map(PathBuf::from);
    let path = path.filter(|path| path.is_absolute());
    path.map(Some)
        .ok_or_else(|| format!("{field} isn't a whole path"))
}

fn feed_of(name: &str, said: &Value, runtime: Option<&Path>) -> Result<Feed, String> {
    let socket = said
        .get("socket")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("feed {name} names no socket"))?;
    let socket = if Path::new(socket).is_absolute() {
        PathBuf::from(socket)
    } else {
        runtime
            .ok_or_else(|| {
                format!("feed {name}'s socket is under the runtime folder, and none is set")
            })?
            .join(socket)
    };
    let kinds = said
        .get("kinds")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("feed {name} names no kinds"))?
        .iter()
        .map(|(kind, what)| {
            // Nix writes an option left unset as null, which says as much
            // as its absence.
            let said = |name| what.get(name).filter(|value| !value.is_null());
            let fields = said("fields").map(|fields| {
                words(Some(fields))
                    .ok_or_else(|| format!("feed {name}'s {kind} fields aren't names"))
            });
            let deep = said("deep").map(|deep| {
                words(Some(deep)).ok_or_else(|| format!("feed {name}'s {kind} deep isn't names"))
            });
            let limit = said("limit").map(|limit| {
                limit
                    .as_u64()
                    .filter(|count| *count > 0)
                    .ok_or_else(|| format!("feed {name}'s {kind} limit isn't a count"))
            });
            Ok((
                kind.clone(),
                Kind {
                    fields: fields.transpose()?,
                    deep: deep.transpose()?,
                    limit: limit.transpose()?,
                },
            ))
        })
        .collect::<Result<_, String>>()?;
    let silent = said
        .get("silent")
        .filter(|silent| !silent.is_null())
        .map(|silent| {
            let milliseconds = silent
                .as_u64()
                .filter(|count| SILENT_WITHIN.contains(count));
            milliseconds.ok_or_else(|| {
                format!(
                    "feed {name}'s silent is {silent}, not a count of milliseconds from {} to {}",
                    SILENT_WITHIN.start(),
                    SILENT_WITHIN.end()
                )
            })
        })
        .transpose()?
        .map(Duration::from_millis);
    let acts = said.get("acts").filter(|acts| !acts.is_null());
    let acts = acts
        .map(|acts| words(Some(acts)).ok_or_else(|| format!("feed {name}'s acts aren't names")))
        .transpose()?
        .unwrap_or_default();
    let known = |act: &&String| ACTS.contains(&act.as_str()) || act.as_str() == house::ACT;
    if let Some(other) = acts.iter().find(|act| !known(act)) {
        return Err(format!(
            "feed {name}'s acts names {other}, which is none of {}, {}",
            ACTS.join(", "),
            house::ACT
        ));
    }
    Ok(Feed {
        socket,
        kinds,
        silent,
        acts,
        answers: None,
    })
}

fn text_of<'a>(said: &'a Value, field: &str) -> Result<&'a str, String> {
    said.get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{field} is missing"))
}

fn words(said: Option<&Value>) -> Option<Vec<String>> {
    said?
        .as_array()?
        .iter()
        .map(|word| word.as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: &str = r#"{
        "listen": "127.0.0.1:8484",
        "names": ["sites.localhost", "localhost"],
        "documents": "/home/joel/sites",
        "mounts": {"kit": "/nix/store/kit"},
        "feeds": {"node": {"socket": "mycelium/work.sock", "kinds": {
            "machine": {"fields": null, "deep": null, "limit": null},
            "session": {"fields": ["title", "presence"], "deep": ["presence"]},
            "message": {"fields": ["at"], "limit": 20}
        }}}
    }"#;

    #[test]
    fn a_whole_config_is_read_with_its_socket_under_the_runtime_folder() {
        let config = Config::from_json(WHOLE, Some(Path::new("/run/user/1000"))).expect("it reads");
        assert_eq!(config.listen.port(), 8484);
        assert_eq!(config.mounts["kit"], PathBuf::from("/nix/store/kit"));
        let node = &config.feeds["node"];
        assert_eq!(
            node.socket,
            PathBuf::from("/run/user/1000/mycelium/work.sock")
        );
        assert_eq!(
            node.kinds["machine"],
            Kind::default(),
            "null says what absence does"
        );
        assert_eq!(
            node.kinds["session"].fields.as_deref(),
            Some(&["title".to_owned(), "presence".to_owned()][..])
        );
    }

    #[test]
    fn a_kind_asks_only_its_first_records_where_it_names_how_many() {
        let config = Config::from_json(WHOLE, Some(Path::new("/run"))).expect("it reads");
        let kinds = &config.feeds["node"].kinds;
        assert_eq!(
            kinds["message"].limit,
            Some(20),
            "the message kind names 20"
        );
        assert_eq!(
            kinds["session"].limit, None,
            "a kind naming none asks for every one"
        );
        // home.nix's Nix writes `"limit": null` for every kind that names
        // none, so null must ask for every one, as absence does.
        assert_eq!(
            kinds["machine"].limit, None,
            "a kind whose limit Nix wrote as null asks for every one"
        );
        for wrong in ["0", "-1", "2.5", "\"20\""] {
            let said = WHOLE.replace(r#""limit": 20"#, &format!(r#""limit": {wrong}"#));
            let why = Config::from_json(&said, Some(Path::new("/run"))).expect_err("refused");
            assert!(why.contains("limit isn't a count"), "{wrong} gave {why}");
        }
    }

    #[test]
    fn a_feed_names_how_long_its_daemon_may_hold_a_connection_unanswered() {
        let node = |silent: &str| {
            let named = format!(r#""node": {{"silent": {silent}, "#);
            Config::from_json(
                &WHOLE.replace(r#""node": {"#, &named),
                Some(Path::new("/run")),
            )
            .map(|config| config.feeds["node"].clone())
        };
        let read = |silent: &str| node(silent).map(|node| node.silent);
        for (said, milliseconds) in [("500", 500), ("1500", 1500), ("120000", 120_000)] {
            assert_eq!(
                read(said),
                Ok(Some(Duration::from_millis(milliseconds))),
                "a feed's silent of {said} isn't read as that many milliseconds"
            );
        }
        let unnamed = Config::from_json(WHOLE, Some(Path::new("/run"))).expect("it reads");
        assert_eq!(
            node("null").as_ref(),
            Ok(&unnamed.feeds["node"]),
            "null says what absence does"
        );
        for wrong in ["0", "499", "120001", "-1", "2.5", "\"soon\""] {
            let why = read(wrong).err().unwrap_or_default();
            let told = format!("feed node's silent is {wrong}, not a count of milliseconds");
            assert!(
                why.contains(&told) && why.contains("from 500 to 120000"),
                "a silent of {wrong} wasn't refused naming its feed and the bounds: {why:?}"
            );
        }
    }

    #[test]
    fn an_address_other_machines_reach_is_refused() {
        let open = WHOLE.replace("127.0.0.1:8484", "0.0.0.0:8484");
        let why = Config::from_json(&open, Some(Path::new("/run"))).expect_err("refused");
        assert!(why.contains("loopback"), "{why}");
    }

    #[test]
    fn a_runtime_socket_without_a_runtime_folder_is_refused() {
        let why = Config::from_json(WHOLE, None).expect_err("refused");
        assert!(why.contains("runtime folder"), "{why}");
    }

    #[test]
    fn a_feed_naming_no_kinds_is_refused() {
        let none = WHOLE.replace(r#""kinds": {"#, r#""kinded": {"#);
        let why = Config::from_json(&none, Some(Path::new("/run"))).expect_err("refused");
        assert!(why.contains("names no kinds"), "{why}");
    }

    #[test]
    fn the_acting_name_is_read_apart_from_the_plain_ones() {
        let read = |acting: &str| {
            let named = format!(r#""acting": {acting}, "names""#);
            Config::from_json(
                &WHOLE.replace(r#""names""#, &named),
                Some(Path::new("/run")),
            )
            .map(|config| config.acting)
        };
        assert_eq!(
            read(r#""live.localhost""#),
            Ok(Some("live.localhost".to_owned()))
        );
        assert_eq!(read("null"), Ok(None), "null says what absence does");
        let unnamed = Config::from_json(WHOLE, Some(Path::new("/run"))).expect("it reads");
        assert_eq!(unnamed.acting, None, "a config naming none has none");
        for wrong in ["7", r#""""#, r#"["live.localhost"]"#] {
            assert_eq!(
                read(wrong),
                Err("acting isn't a name".to_owned()),
                "an acting name of {wrong}"
            );
        }
        for plain in [r#""localhost""#, r#""Sites.Localhost""#] {
            let why = read(plain).err().unwrap_or_default();
            assert!(
                why.contains("which names lists too"),
                "an acting name that serves documents too, {plain}, wasn't refused: {why:?}"
            );
        }
    }

    #[test]
    fn a_feed_takes_only_the_acts_it_names_and_none_where_it_names_none() {
        let node = |acts: &str| {
            let named = format!(r#""node": {{"acts": {acts}, "#);
            Config::from_json(
                &WHOLE.replace(r#""node": {"#, &named),
                Some(Path::new("/run")),
            )
            .map(|config| config.feeds["node"].acts.clone())
        };
        let unnamed = Config::from_json(WHOLE, Some(Path::new("/run"))).expect("it reads");
        assert_eq!(unnamed.feeds["node"].acts, [""; 0], "a feed naming none");
        assert_eq!(node("null"), Ok(Vec::new()), "null says what absence does");
        assert_eq!(node("[]"), Ok(Vec::new()), "as an empty list does");
        let every = r#"["pause", "resume", "wake", "park", "stop", "close"]"#;
        assert_eq!(
            node(every).map(|acts| acts.len()),
            Ok(6),
            "each of the six the node is asked is an act a feed may take"
        );
        assert_eq!(
            node(r#"["home"]"#),
            Ok(vec!["home".to_owned()]),
            "an act on the house is one a feed may take"
        );
        for other in ["carry", "move", "fill", "steer", "Pause"] {
            let why = node(&format!(r#"["pause", "{other}"]"#))
                .err()
                .unwrap_or_default();
            let told = format!("feed node's acts names {other}, which is none of pause, resume,");
            assert!(why.starts_with(&told), "{other} wasn't refused: {why:?}");
        }
        assert_eq!(
            node(r#""pause""#),
            Err("feed node's acts aren't names".to_owned()),
            "acts that are no list"
        );
    }

    /// The node's feed of [`WHOLE`] taking `acts`, read beside the
    /// `feeds` named before it, each written as JSON with its comma.
    fn node_beside(feeds: &str, acts: &str) -> Result<Feed, String> {
        let named = format!(r#""feeds": {{{feeds}"node": {{"acts": {acts}, "#);
        let whole = WHOLE.replace(r#""feeds": {"node": {"#, &named);
        Config::from_json(&whole, Some(Path::new("/run")))
            .map(|config| config.feeds["node"].clone())
    }

    const AGENTS: &str = r#""agents": {"socket": "daemons/agents.sock", "kinds": {}}, "#;

    #[test]
    fn a_feed_that_takes_an_answer_asks_it_of_the_launchers_daemon() {
        let answers = |feeds, acts| node_beside(feeds, acts).map(|feed| feed.answers);
        assert_eq!(
            answers(AGENTS, r#"["pause", "answer"]"#),
            Ok(Some(PathBuf::from("/run/daemons/agents.sock"))),
            "an answer is asked at the socket of the feed named agents"
        );
        assert_eq!(
            answers(AGENTS, r#"["pause", "talk"]"#),
            Ok(Some(PathBuf::from("/run/daemons/agents.sock"))),
            "a talk is asked at the socket of the feed named agents"
        );
        assert_eq!(
            answers(AGENTS, r#"["pause", "stop"]"#),
            Ok(None),
            "a feed that takes nothing spoken as him asks none of it"
        );
        assert_eq!(
            answers("", r#"["talk", "pause"]"#),
            Err(
                "feed node's acts names talk, which is asked of the daemon of the feed \
                 agents, and no feed is named agents: name one, or take talk out"
                    .to_owned()
            ),
            "a talk with no daemon to ask it of is refused as the server starts"
        );
        assert_eq!(
            answers("", r#"["pause", "answer"]"#),
            Err(
                "feed node's acts names answer, which is asked of the daemon of the feed \
                 agents, and no feed is named agents: name one, or take answer out"
                    .to_owned()
            ),
            "an answer with no daemon to ask it of is refused as the server starts"
        );
    }

    #[test]
    fn a_server_that_proves_no_browser_takes_no_act_that_speaks_as_him_or_moves_his_house() {
        let feed = node_beside(AGENTS, r#"["pause", "talk", "stop", "answer", "home"]"#)
            .expect("it reads");
        let unspoken = feed.unspoken();
        assert_eq!(
            unspoken.acts,
            ["pause", "stop"],
            "a talk, an answer or an act on the house stayed"
        );
        let acts = feed.acts.clone();
        assert_eq!(
            Feed { acts, ..unspoken },
            feed,
            "something else of the feed changed"
        );
    }
}
