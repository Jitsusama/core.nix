//! The cores a run a worker machine beside asks says it needs: the
//! run is taken tolerating what it says, and the cores it says
//! beside its work are told the launcher such a run goes through,
//! where this machine declares the word that opens them.
//!
//! A launcher for such a run counts it against its machine's cores
//! before it starts, and was told none: it took every run for the
//! eight a build takes, so a one-line read waited behind builds.
//! The word is the machine's to declare, since a launcher from
//! before it would run the word as the command.

use super::super::makers::BESIDE;
use super::super::runs_beside::{a_machine_sharing, declared, handed_on, strict_runs};
use super::*;

/// What a run says of its fence, of whether its launcher was told it
/// is a machine beside's, and of the cores that launcher was told.
const SAYS: &str = "echo ${FENCED:-unfenced} ${BESIDE:-untold} ${CORES:-unsaid}";

/// Has skiff's strict fence declare, where `beside`, the words a
/// run a machine beside asks goes through, its launcher's stand-in
/// reading a first word after its own that opens `--cores=` as the
/// run's cores, as a launcher that takes the word does; and `opens`
/// as what opens that word, nothing where it is null.
fn declares(link: &Shared<Memory>, beside: bool, opens: &Value) {
    let mut told = strict_runs(link);
    // After the stand-in's own `shift`, which drops the `--` its
    // words end with.
    let reads = "shift; export BESIDE=told; case \"$1\" in --cores=*) export \
                 CORES=\"${1#--cores=}\"; shift;; esac; ";
    told[2] = told[2].replacen("shift; ", reads, 1);
    let mut said = declared(link);
    said["fence"]["strict"]["runs_beside"] = if beside { json!(told) } else { Value::Null };
    said["fence"]["strict"]["runs_beside_cores"] = opens.clone();
    fs::write(&link.declared, said.to_string()).expect("its declaration is written");
}

/// A run of [`SAYS`] on skiff as its link's end hands on one the
/// machine beside asked, saying `cores` beside its work where it
/// says any, as the link writes them, and tolerating a taint.
fn saying(cores: Option<u32>) -> Run {
    let mut run = handed_on(BESIDE, SAYS);
    run.work.tolerates.push("stepping".to_owned());
    let mut said = serde_json::to_value(run).expect("a run as a link writes it");
    if let Some(cores) = cores {
        said["cores"] = json!(cores);
    }
    serde_json::from_value(said).expect("a run as a link reads it")
}

/// What a run `asked` of skiff says on its output.
async fn said_by(link: &Shared<Memory>, asked: Run) -> String {
    let (_, said) = link.run(asked).await.expect("it is taken");
    let (out, _) = heard(said).await;
    String::from_utf8_lossy(&out).into_owned()
}

// A machine beside's run that tolerated a taint was refused whole,
// and the cores a run said never reached the machine it ran on. It
// is taken, and its launcher is told the cores it said, by the
// word this machine declares, first after the launcher's own
// words. A run that said none is handed no such word, so its
// launcher counts it as it did: a word that understated a build
// would let it in where it has no place.
#[tokio::test]
async fn a_machine_besides_run_tells_its_launcher_the_cores_it_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares(&link, true, &json!("--cores="));
    assert_eq!(
        said_by(&link, saying(Some(4))).await,
        "strict told 4\n",
        "the cores it said, as the word this machine declares opens them"
    );
    assert_eq!(
        said_by(&link, saying(None)).await,
        "strict told unsaid\n",
        "a run saying no cores is handed no cores word"
    );
}

// The word is read only beside the words such a run goes through: a
// launcher every run goes through was never said to take it. And a
// machine that declares those words and no word for cores, as one
// from before it does, is handed none.
#[tokio::test]
async fn a_launcher_is_told_cores_only_where_its_machine_says_it_takes_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    declares(&link, false, &json!("--cores="));
    assert_eq!(
        said_by(&link, saying(Some(4))).await,
        "strict untold unsaid\n",
        "the word alone is passed unread, and the run goes as every other does"
    );
    declares(&link, true, &Value::Null);
    assert_eq!(
        said_by(&link, saying(Some(4))).await,
        "strict told unsaid\n",
        "a machine that declares no word for cores is handed none"
    );
    // What opens the word is an option's name and nothing a command
    // could be: anything else spoils the fence it stands in, as its
    // other words do misshapen.
    for misshapen in [
        json!(""),
        json!("cores "),
        json!("sh"),
        json!(8),
        json!(["--cores="]),
    ] {
        declares(&link, true, &misshapen);
        let refused = refused(&link, saying(Some(4))).await;
        assert!(
            refused.contains("declares no way to run"),
            "{misshapen}: {refused}"
        );
    }
}
