//! What the stand-in node of the cases of `mycelium attach CELL`
//! (tests/joined.rs) says: the cells it lists, its sessions and its
//! machine, and how it answers each line as a case has it stand.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;

/// The cells the stand-in node lists: a session held on tern, one in a
/// window of its own on skiff, one held on gull, and a second named as
/// gull's is; then two in a pi host on skiff, one whose title holds a
/// hold's id, one whose words name no program, and one held on skiff
/// whose title holds its own hold's id; then a third in a pi host on
/// skiff, one on skiff naming another realm's host, and one in a pi
/// host on tern; then one on skiff whose presence says a hold that is
/// no hold's id, one in a pi host on gull, and two whose addresses
/// differ only in case; then three on tern, a machine a link reaches:
/// two whose presences say holds that are no hold's id, and one held
/// as an id of no eight digits of hex; then four more in a pi host on
/// tern, two whose presences name what is no host of the realm and a
/// conversation that is no id, twice. Three wait on their person: skiff's own
/// window the longest, then the one whose title holds a hold's id,
/// then tern's.
const CELLS: [&str; 23] = [
    r#"{"key":"session:FAR001","id":"02f9","address":"FAR001","title":"Far Harbour","state":"busy","machine":"tern","groups":[],"wants":{"kind":"question","since":"2026-12-05T20:30:00Z","said":"which way?"}}"#,
    r#"{"key":"session:HERE01","id":"01a1","address":"HERE01","title":"Near Harbour","state":"busy","machine":"skiff","groups":[],"wants":{"kind":"question","since":"2026-12-05T20:00:00Z","said":"which berth?"}}"#,
    r#"{"key":"session:OUT001","id":"03c2","address":"OUT001","title":"Out at Sea","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:OUT002","id":"04d3","address":"OUT002","title":"Out at Sea","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:HOST01","id":"05e4","address":"HOST01","title":"In a Host","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST02","id":"06f5","address":"HOST02","title":"No Talk","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:MEND01","id":"07a6","address":"MEND01","title":"Mending 5e55dddd","state":"busy","machine":"tern","groups":[],"wants":{"kind":"approval","since":"2026-12-05T20:10:00Z","said":"may I?"}}"#,
    r#"{"key":"session:GONE01","id":"08b7","address":"GONE01","title":"No Such Words","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:HOP001","id":"09c8","address":"HOP001","title":"Hop 5e55eeee","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST03","id":"0ad9","address":"HOST03","title":"Host's \"Own\"","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST04","id":"0bea","address":"HOST04","title":"Other Realm","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:FORGE1","id":"0cfb","address":"FORGE1","title":"Forged View","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:SLIP01","id":"0d0c","address":"SLIP01","title":"Slipped Mooring","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:HOST05","id":"0e1d","address":"HOST05","title":"Beyond Reach","state":"busy","machine":"gull","groups":[]}"#,
    r#"{"key":"session:TWIN01","id":"0f2e","address":"TWIN01","title":"Elder Twin","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:twin01","id":"0a3f","address":"twin01","title":"Younger Twin","state":"busy","machine":"skiff","groups":[]}"#,
    r#"{"key":"session:ODD001","id":"0b4a","address":"ODD001","title":"Odd Mooring","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD002","id":"0c5b","address":"ODD002","title":"Odder Mooring","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD003","id":"0d6c","address":"ODD003","title":"Long Mooring","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD004","id":"0e7d","address":"ODD004","title":"Odd Host","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD005","id":"0f8e","address":"ODD005","title":"Odd Talk","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD006","id":"0a9f","address":"ODD006","title":"Odd Host Unsaid","state":"busy","machine":"tern","groups":[]}"#,
    r#"{"key":"session:ODD007","id":"0bb0","address":"ODD007","title":"Odd Talk Unsaid","state":"busy","machine":"tern","groups":[]}"#,
];

/// The same sessions as the node's `Sessions` says them: tern's with the
/// words that join it, which say they ran and end 3; skiff's neither
/// held nor joined; gull's held, with no words while no link reaches it.
/// The first in a pi host is given the words its own presence says view
/// it, as a node gives a hosted session here, and the second says no
/// conversation; the one held on skiff is joined as a node says a hold
/// here is, by this command asked again with the hold's id. The third
/// in a pi host on skiff is given words its presence doesn't say, the
/// fourth names a host of another realm, and tern's hosted one says,
/// as the words that view it, the very words its node built to join
/// it, and a conversation of skiff's own host. Round 000020 (F2, F7):
/// the two on skiff that nothing joins are given words too, which are
/// never run. The one whose hold is no hold's id names a socket beside
/// the held folder; gull's hosted one has no words while no link
/// reaches it; and of the twins tern's is held and skiff's is not.
/// Of the three after them, on tern, two are held as a word that reads as
/// an option and as the word for an asker's own hold: for the first
/// its node says no words though its link reaches tern, and for the
/// second it says words, as a node from before 8 December 2026 built
/// them for any hold. The third is held as an id that is no eight
/// digits of hex, with the words its node says join it. The last four
/// are in a pi host on tern: the first names, as its host, a word
/// that reads as an option, with words as a node from before 9
/// December 2026 built them for any host; the second names a
/// conversation that reads as one, with words built so too; and the
/// last two name the same with no words, as a node says them now.
const SESSIONS: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55aaaa","attach":["sh","-c","echo joined $0; exit 3","5e55aaaa"],"#,
    r#""wants":{"kind":"question","since":"2026-12-05T20:30:00Z","said":"which way?"},"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"01a1","address":"HERE01","machine":"skiff","groups":[],"state":"busy","#,
    r#""attach":["sh","-c","echo own words ran"],"#,
    r#""wants":{"kind":"question","since":"2026-12-05T20:00:00Z","said":"which berth?"},"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"03c2","address":"OUT001","machine":"gull","groups":[],"state":"unreachable","#,
    r#""held":"5e55bbbb","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"05e4","address":"HOST01","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z","#,
    r#""presence":{"hosted":{"host":"work-attended","conversation":"c0ffee","#,
    r#""view":["sh","-c","echo own words ran"]}}},"#,
    r#"{"id":"06f5","address":"HOST02","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","attach":["sh","-c","echo own words ran"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"07a6","address":"MEND01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55dddd","attach":["sh","-c","echo joined $0; exit 3","5e55dddd"],"#,
    r#""wants":{"kind":"approval","since":"2026-12-05T20:10:00Z","said":"may I?"},"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"08b7","address":"GONE01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55ffff","attach":["/no/such/join","5e55ffff"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"09c8","address":"HOP001","machine":"skiff","groups":[],"state":"busy","#,
    r#""held":"5e55eeee","attach":["mycelium","--realm","work","attach","5e55eeee"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0ad9","address":"HOST03","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"decaf","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0bea","address":"HOST04","machine":"skiff","groups":[],"state":"busy","#,
    r#""host":"home-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo own words ran"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0cfb","address":"FORGE1","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo words of its node ran"],"at":"2026-12-05T21:00:00Z","#,
    r#""presence":{"hosted":{"host":"work-attended","conversation":"c0ffee","#,
    r#""view":["sh","-c","echo words of its node ran"]}}},"#,
    r#"{"id":"0d0c","address":"SLIP01","machine":"skiff","groups":[],"state":"busy","#,
    r#""held":"../5e55aaaa","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0e1d","address":"HOST05","machine":"gull","groups":[],"state":"unreachable","#,
    r#""host":"work-attended","conversation":"c0ffee","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0f2e","address":"TWIN01","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55cccc","attach":["sh","-c","echo joined $0; exit 3","5e55cccc"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0a3f","address":"twin01","machine":"skiff","groups":[],"state":"busy","#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0b4a","address":"ODD001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"--host=x","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0c5b","address":"ODD002","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"self","attach":["sh","-c","echo words for no id ran"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0d6c","address":"ODD003","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"trial1","attach":["sh","-c","echo joined $0; exit 3","trial1"],"#,
    r#""at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0e7d","address":"ODD004","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"--through-here","conversation":"c0ffee","#,
    r#""attach":["sh","-c","echo words for no host ran"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0f8e","address":"ODD005","machine":"tern","groups":[],"host":"work-attended","#,
    r#""state":"busy","conversation":"--help","attach":["id"],"at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0a9f","address":"ODD006","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"--through-here","conversation":"c0ffee","at":"2026-12-05T21:00:00Z"},"#,
    r#"{"id":"0bb0","address":"ODD007","machine":"tern","groups":[],"state":"busy","#,
    r#""host":"work-attended","conversation":"--help","at":"2026-12-05T21:00:00Z"}"#,
);

/// The stand-in node's own machine, skiff, as `Machine` asks it.
const MACHINE: &str = concat!(
    r#"{"Ok":{"Machine":{"name":"skiff","measured_at":"2026-12-05T21:00:00Z","#,
    r#""state":"ready","arch":"x86_64","cpu":{}}}}"#,
);

/// How a stand-in node answers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// Everything asked of it.
    Whole,
    /// Never its sessions.
    Mute,
    /// Never its machine.
    Nowhere,
    /// Its machine as something that is no machine.
    Astray,
    /// Its cells with none that waits on its person.
    Calm,
}

/// What the stand-in node answers `line` as it `stands`: the daemon
/// interface as a read of the cells speaks it, its sessions as
/// `Sessions` asks them, and its machine.
fn answer(line: &str, stands: Stand) -> String {
    if line == r#""Sessions""# {
        return format!(r#"{{"Ok":{{"Sessions":[{SESSIONS}]}}}}"#);
    }
    if line == r#""Machine""# {
        return if stands == Stand::Astray {
            r#"{"Ok":{"Sessions":[]}}"#.to_owned()
        } else {
            MACHINE.to_owned()
        };
    }
    let id = line
        .split(r#""id":"#)
        .nth(1)
        .and_then(|rest| rest.split([',', '}']).next())
        .unwrap_or("0");
    if line.contains(r#""ask":"hello""#) {
        return format!(
            r#"{{"id":{id},"version":1,"domain":"node","state":"answering","kinds":{{}}}}"#
        );
    }
    let records = if line.contains(r#""kind":"session""#) {
        let waits = |cell: &&str| cell.contains(r#""wants""#);
        let cells = CELLS
            .iter()
            .filter(|cell| stands != Stand::Calm || !waits(cell));
        cells.copied().collect::<Vec<_>>().join(",")
    } else if line.contains(r#""kind":"machine""#) {
        r#"{"name":"skiff","state":"ready"},{"name":"tern","state":"ready"}"#.to_owned()
    } else {
        String::new()
    };
    format!(r#"{{"id":{id},"records":[{records}],"took":0}}"#)
}

/// Answers each line asked on `stream` until it hangs up, as it
/// `stands`: never what it is mute of.
pub fn answered(stream: UnixStream, stands: Stand) {
    let mut writing = stream.try_clone().expect("the socket clones");
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let unsaid = match stands {
            Stand::Mute => r#""Sessions""#,
            Stand::Nowhere => r#""Machine""#,
            Stand::Whole | Stand::Astray | Stand::Calm => "",
        };
        if line == unsaid {
            continue;
        }
        if writeln!(writing, "{}", answer(&line, stands)).is_err() {
            break;
        }
    }
}
