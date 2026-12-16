//! What a node is told of the harness its machine's sessions run
//! under: the folder it keeps its state in, and the link that names
//! the build its next session starts under.

use std::path::PathBuf;

use super::unit_said::HARNESS_LINK_SAID;

/// What a node is told of its sessions' harness.
#[derive(clap::Args)]
pub(super) struct HarnessFlags {
    /// The harness's own folder of this machine's sessions, the one
    /// that holds its `work` and its `quest-workflow`, named whole
    /// from the root. It is for a machine whose node's own account
    /// holds no work tree of a session, as a worker machine's, whose
    /// node runs as one account and its sessions as another: told
    /// it, the node seeks the harness's work trees, its records of
    /// the sessions holding each and pi's records of their quests
    /// under it and not under its own state home, and judges by them a run
    /// another machine's agent asks in one: such a run is refused
    /// where a quest of the tree isn't shared with that machine, and
    /// none is spared its fence on their word, nor is a run asked at
    /// the node's own socket named a quest by them. A unit says it
    /// as `MYCELIUM_HARNESS_STATE` in the node's environment, which a
    /// build from before this flag reads past. Told of none, the
    /// node reads its own state home.
    #[arg(long, value_name = "DIR")]
    pub(super) harness_state: Option<PathBuf>,
    /// The link whose target is the harness this machine's sessions
    /// start under, named whole from the root, as the module that
    /// lays that harness knows it. Told it, the node reads that link
    /// alone for the `starts_under` it says with its machine: the
    /// commit from `share/agentic-harness/commit` in the link's
    /// target where that file stands, else the last part of the
    /// target's own name where that is forty of 0-9 and a-f, and
    /// since when from the link's own time. A unit says it as
    /// `MYCELIUM_HARNESS_LINK` in the node's environment, which a
    /// build from before this flag reads past. Told of none, the
    /// node reads the profile its own takes of the harness move;
    /// told of one not named whole from the root it does the same,
    /// and its log says so. What the link yields is the word of
    /// whoever may write that link, any link on the way from it to
    /// the build's file, the build, or a folder above one of them.
    #[arg(long, value_name = "LINK")]
    pub(super) harness_link: Option<PathBuf>,
}

impl HarnessFlags {
    /// The link the node of `machine` reads what its sessions start
    /// under from, where it was told one named whole from the root:
    /// named by its parts, so a slash after it names the link still
    /// and never the folder it leads to; a part that is one dot is
    /// dropped so too, and one of two dots is kept as said. The log
    /// is told of it, and where no link to something stands there
    /// which of four that is: nothing there, what is no link, a
    /// link that leads to nothing that stands, with where it leads
    /// as the link says it, or a place the node can't look at, with
    /// why and, by why, what mends it. A link whose target can't be
    /// reached for any other reason is told as one that stands: why
    /// it isn't read is the measure's to say, at the measure's
    /// pace. Of one not named whole it is told that, and it is
    /// none. Each line is said once, as the node starts, which is
    /// the one time this is asked, and never at a measure, so none
    /// needs a pace. It is of how the place stood at that moment,
    /// by one reading of the link and one look where it leads: a
    /// link laid, taken or pointed anew after is said by nothing.
    pub(super) fn link(&self, machine: &str) -> Option<PathBuf> {
        let link = self.harness_link.as_ref()?;
        if !link.is_absolute() {
            tell!(
                "mycelium: {machine}'s node passes over the harness link it was told, {}: it \
                 isn't named whole from the root, as `--harness-link`, or \
                 `{HARNESS_LINK_SAID}` in its unit, must name it. It reads the profile its \
                 own takes of the harness move, as a node told of none does",
                link.display()
            );
            return None;
        }
        let link: PathBuf = link.components().collect();
        let told = format!(
            "mycelium: {machine}'s node is told {} as the link its sessions' harness stands at",
            link.display()
        );
        let another = format!("by --harness-link or {HARNESS_LINK_SAID} in its unit");
        let nothing = format!("so {machine} says nothing of what its sessions start under");
        match link.read_link() {
            Ok(leads) => {
                let found = link.metadata();
                if found.is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) {
                    tell!(
                        "{told}, and the link leads to {}, where nothing stands, {nothing} \
                         until something does; lay the build where it leads, point the link \
                         at the harness's build, or tell the node another {another}",
                        leads.display()
                    );
                } else {
                    tell!("{told}");
                }
            }
            // What stands there and is no link is read as a link by
            // nothing, which is the one thing this error says.
            Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => tell!(
                "{told}, and what stands there is no link, {nothing} while it stands; tell \
                 the node the link that leads to the harness's build, {another}"
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => tell!(
                "{told}, and no link stands there, {nothing} until one does; lay the link, \
                 or tell the node another {another}"
            ),
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => tell!(
                "{told}, which it can't look at: {error}, {nothing} until it can; let the \
                 node, as its unit runs it, reach the folders above the link, or tell the \
                 node another {another}"
            ),
            Err(error) => tell!(
                "{told}, which it can't look at: {error}, {nothing} until it can; mend the \
                 way to the link, or tell the node another {another}"
            ),
        }
        Some(link)
    }
}
