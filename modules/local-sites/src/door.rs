//! Who may come in. Every request names the server by a name its module
//! lists and the port it listens on, so a page elsewhere that points its
//! own name at this machine (DNS rebinding) is refused before anything is
//! read. A feed's WebSocket also says the page it came from, its origin,
//! which must be this server's own: a browser lets any site open a
//! WebSocket to loopback, and only the origin tells Joel's pages from a
//! stranger's.
//!
//! One name more is the acting name, on which the server serves only what
//! Nix built (files.rs) and never a document a session wrote, so that a
//! browser gives a page there an origin no document shares. The origin a
//! feed's handshake says then tells a page that may act from every other,
//! which is the first thing the gate asks of an act (gate.rs). A browser
//! can't forge an origin; any process here that reaches the port can say
//! any.

/// The names and port a request must name the server by.
#[derive(Debug, Clone)]
pub struct Door {
    names: Vec<String>,
    /// The acting name, where the server is given one.
    acting: Option<String>,
    port: u16,
}

/// Why no page may act on a server given no acting name.
const NAMELESS: &str = "no page may act: this server is given no name for those that may";

impl Door {
    /// A door for the server reached by `names` on `port`.
    pub fn new(names: &[String], port: u16) -> Self {
        Self {
            names: names.iter().map(|name| name.to_ascii_lowercase()).collect(),
            acting: None,
            port,
        }
    }

    /// The door, answering `acting` too where it is a name: the acting
    /// name, under which no document is served.
    pub fn acting(mut self, acting: Option<&str>) -> Self {
        self.acting = acting.map(str::to_ascii_lowercase);
        self
    }

    /// Whether a request's `Host` names this server, by any of its names.
    pub fn hosts(&self, host: &str) -> bool {
        let named = self.named(host);
        named.is_some_and(|name| self.names.contains(&name) || Some(name) == self.acting)
    }

    /// Whether a request's `Host` names this server by its acting name.
    pub fn acts(&self, host: &str) -> bool {
        self.acting.is_some() && self.named(host) == self.acting
    }

    /// The name a `Host` gives, in small letters, where this server's
    /// port follows it.
    fn named(&self, host: &str) -> Option<String> {
        let (name, port) = host.rsplit_once(':')?;
        (port.parse() == Ok(self.port)).then(|| name.to_ascii_lowercase())
    }

    /// Whether a WebSocket's `Origin` is a page this server served.
    pub fn admits(&self, origin: &str) -> bool {
        origin
            .strip_prefix("http://")
            .is_some_and(|host| self.hosts(host))
    }

    /// Why the page a WebSocket's `Origin` names may not act, in the words
    /// it is refused in, or none where the acting name served it.
    pub fn bars(&self, origin: &str) -> Option<String> {
        match self.origin() {
            Some(page) if page.eq_ignore_ascii_case(origin) => None,
            Some(page) => Some(format!("only a page at {page} may act")),
            None => Some(NAMELESS.to_owned()),
        }
    }

    /// The origin of the pages that may act, where the server is given
    /// an acting name: its own, as it was configured, and never one a
    /// page or a request named.
    pub fn origin(&self) -> Option<String> {
        let acting = self.acting.as_deref()?;
        Some(format!("http://{acting}:{}", self.port))
    }

    /// Where `path` is on the first of the plain names, which serve the
    /// documents and the home: where the acting name sends each path it
    /// never serves.
    pub fn plainly(&self, path: &str) -> String {
        let name = self.names.first().map_or("localhost", String::as_str);
        format!("http://{name}:{}{path}", self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door() -> Door {
        Door::new(
            &["sites.localhost".to_owned(), "127.0.0.1".to_owned()],
            8484,
        )
    }

    #[test]
    fn its_own_names_on_its_own_port_are_hosted() {
        assert!(door().hosts("sites.localhost:8484"), "its first name");
        assert!(
            door().hosts("Sites.Localhost:8484"),
            "a name's case is the browser's"
        );
        assert!(door().hosts("127.0.0.1:8484"), "its address as a name");
    }

    #[test]
    fn another_name_another_port_or_none_is_not() {
        assert!(!door().hosts("evil.example:8484"), "a rebound name");
        assert!(!door().hosts("sites.localhost:9000"), "another port");
        assert!(!door().hosts("sites.localhost"), "no port");
    }

    #[test]
    fn only_its_own_pages_are_admitted_to_a_feed() {
        assert!(door().admits("http://sites.localhost:8484"), "its own page");
        assert!(
            !door().admits("https://sites.localhost:8484"),
            "it serves no https"
        );
        assert!(!door().admits("http://evil.example"), "a stranger's page");
        assert!(!door().admits("null"), "a file or a sandboxed frame");
    }

    fn acting() -> Door {
        door().acting(Some("Live.localhost"))
    }

    #[test]
    fn the_acting_name_is_hosted_and_told_from_the_plain_ones() {
        assert!(acting().hosts("live.localhost:8484"), "the acting name");
        assert!(acting().acts("LIVE.localhost:8484"), "in a browser's case");
        assert!(acting().hosts("sites.localhost:8484"), "a plain name still");
        assert!(!acting().acts("sites.localhost:8484"), "a plain name");
        assert!(!acting().acts("live.localhost:9000"), "another port");
        assert!(
            !door().hosts("live.localhost:8484") && !door().acts("live.localhost:8484"),
            "a server given no acting name"
        );
        assert!(
            !door().acting(None).acts(":8484"),
            "no name is no acting name"
        );
    }

    #[test]
    fn only_a_page_the_acting_name_served_may_act() {
        assert_eq!(acting().bars("http://live.localhost:8484"), None);
        assert!(
            acting().admits("http://live.localhost:8484"),
            "and it opens a feed"
        );
        let why = "only a page at http://live.localhost:8484 may act";
        for other in [
            "http://sites.localhost:8484",
            "http://127.0.0.1:8484",
            "https://live.localhost:8484",
            "http://live.localhost:9000",
            "http://live.localhost.evil.example:8484",
            "http://live.localhost:8484/",
            "null",
        ] {
            assert_eq!(
                acting().bars(other),
                Some(why.to_owned()),
                "a page at {other} may not act, and is told who may"
            );
        }
        assert_eq!(
            door().bars("http://sites.localhost:8484"),
            Some("no page may act: this server is given no name for those that may".to_owned()),
            "a server given no acting name lets no page act"
        );
    }

    #[test]
    fn what_the_acting_name_never_serves_is_on_the_first_plain_name() {
        assert_eq!(
            acting().plainly("/tern/?q=1"),
            "http://sites.localhost:8484/tern/?q=1"
        );
    }
}
