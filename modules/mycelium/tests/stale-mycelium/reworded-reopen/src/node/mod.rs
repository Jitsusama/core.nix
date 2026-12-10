// The phrases a Reopen reads, kept only in this comment, which holds
// nothing: ", so it isn't reopened" and " is being reopened on ".
const NOT_REOPENED: &str = ", so it is left as it runs";
const BEING_REOPENED: &str = " is coming up on ";

fn held_already(asked: &str, machine: &str) -> String {
    format!("the session {asked:?} is held on {machine} already{NOT_REOPENED}")
}

fn still_live(asked: &str, machine: &str) -> String {
    format!("the session {asked:?} is still live on {machine}{NOT_REOPENED}")
}

fn being_reopened(session: &str, machine: &str) -> String {
    format!("the session {session:?}{BEING_REOPENED}{machine} already")
}
