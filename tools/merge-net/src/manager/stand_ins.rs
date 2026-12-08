//! Stand-ins for `systemctl` and `systemd-run`, for the cases of what
//! `ready` does with the user's manager: a manager that answers through
//! the doors a case names, shows a unit as the case says, and keeps each
//! ask and each start it was given. Asked only its version, as a try
//! of whether it can be started asks, each keeps nothing, so a try
//! that outran its kill leaves no ask or start a case would count.
//! One made slow hangs when asked so, as a program that hangs when
//! tried, and keeps that it was waited out if it ever is, each in a
//! mark of its own.

use std::fs;
use std::path::PathBuf;

use super::Manager;

/// What systemd 262 said of each plain ask from inside a fence, on 6
/// December.
pub const REFUSED: &str =
    "Failed to connect to user scope bus via local transport: No data available";

/// What the manager shows of a unit that isn't there, as systemd 262
/// showed the merge train's on 6 December.
pub const STOPPED: &str = "ActiveState=inactive\nWorkingDirectory=\n";

/// A folder holding the two stand-ins and what they keep, gone when this
/// goes, so a case that fails leaves nothing behind.
pub struct StandIns {
    folder: PathBuf,
}

impl StandIns {
    /// Stand-ins of `name`'s own for a manager that answers through the
    /// doors `answering` names: `plain` for both, as outside a fence,
    /// `machine` for the machine's alone, as inside one, and anything
    /// else for neither. They are read by sh rather than run themselves,
    /// so no test writing a program of its own can leave one busy as it
    /// starts.
    pub fn new(name: &str, answering: &str) -> Self {
        let folder = std::env::temp_dir().join(format!(
            "merge-net-manager-stand-ins-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let at = folder.display();
        let systemctl = format!(
            "case \"$*\" in --version) [ ! -e '{at}/slow' ] || \
             {{ sleep 5 && : > '{at}/waited-out-systemctl'; }}; exit 0 ;; esac\n\
             printf '%s\\n' \"$*\" | tee -a '{at}/order' >> '{at}/asked'\n\
             [ ! -e '{at}/slow' ] || exec sleep 5\n\
             [ ! -e '{at}/deaf' ] || {{ trap '' TERM; sleep 5; }}\n\
             [ ! -e '{at}/slow-plain' ] || case \"$*\" in *--machine=*) ;; \
             *) exec sleep 5 ;; esac\n\
             [ ! -e '{at}/tried' ] || [ ! -e '{at}/slow-once-tried' ] || exec sleep 5\n\
             case \"{answering}:$*\" in\n\
             plain:* | machine:*--machine=*) ;;\n\
             *) echo '{REFUSED}' >&2; exit 1 ;;\n\
             esac\n\
             case \" $* \" in *' stop '*)\n\
             [ ! -e '{at}/stops-slowly' ] || sleep 4\n\
             exit 0 ;;\n\
             esac\n\
             [ ! -e '{at}/ends' ] || cat '{at}/ending' >> \"$(cat '{at}/ends')\"\n\
             if [ -e '{at}/tried' ] && [ -e '{at}/shown-once-tried' ]; then\n\
             cat '{at}/shown-once-tried'\n\
             else\n\
             cat '{at}/shown'\n\
             fi\n"
        );
        let systemd_run = format!(
            "case \"$*\" in --version) [ ! -e '{at}/starts-slowly' ] || \
             {{ sleep 5 && : > '{at}/waited-out-systemd-run'; }}; exit 0 ;; esac\n\
             n=$(ls '{at}' | grep -c '^heard-')\n\
             printf '%s\\n' \"$@\" > '{at}/heard-'\"$n\"\n\
             echo systemd-run >> '{at}/order'\n\
             : > '{at}/tried'\n\
             [ ! -e '{at}/starts-slowly' ] || exec sleep 5\n\
             if [ -e '{at}/refuses-once' ]; then rm '{at}/refuses-once'; exit 1; fi\n\
             [ ! -e '{at}/refuses' ]\n"
        );
        fs::write(folder.join("systemctl"), systemctl).unwrap();
        fs::write(folder.join("systemd-run"), systemd_run).unwrap();
        fs::write(folder.join("shown"), STOPPED).unwrap();
        Self { folder }
    }

    /// What `run` gives, handed a manager reached by these stand-ins for
    /// the user 1001, the asker's environment read by `named`.
    pub fn with<R>(&self, named: fn(&str) -> Option<String>, run: impl FnOnce(&Manager) -> R) -> R {
        self.within(&[], named, run)
    }

    /// As `with`, each ask, start and stop run under the words of
    /// `bound`.
    pub fn within<R>(
        &self,
        bound: &[&str],
        named: fn(&str) -> Option<String>,
        run: impl FnOnce(&Manager) -> R,
    ) -> R {
        self.bounded(bound, bound, named, run)
    }

    /// As `with`, each ask and start run under the words of `within`
    /// and each stop under those of `stops_within`.
    pub fn bounded<R>(
        &self,
        within: &[&str],
        stops_within: &[&str],
        named: fn(&str) -> Option<String>,
        run: impl FnOnce(&Manager) -> R,
    ) -> R {
        let read = |stand_in: &str| self.folder.join(stand_in).display().to_string();
        let (systemctl, systemd_run) = (read("systemctl"), read("systemd-run"));
        run(&Manager {
            within,
            stops_within,
            systemctl: &["/bin/sh", &systemctl],
            systemd_run: &["/bin/sh", &systemd_run],
            user: Some("1001".to_owned()),
            named,
        })
    }

    /// Have the manager show `shown` of every unit asked of, until a
    /// start is tried where `shows_once_tried` says otherwise.
    pub fn shows(&self, shown: &str) {
        fs::write(self.folder.join("shown"), shown).unwrap();
    }

    /// Have the manager show `shown` once a start was tried, taken or
    /// not, as when another's start won the race.
    pub fn shows_once_tried(&self, shown: &str) {
        fs::write(self.folder.join("shown-once-tried"), shown).unwrap();
    }

    /// Have every start refused.
    pub fn refuses_starts(&self) {
        fs::write(self.folder.join("refuses"), "").unwrap();
    }

    /// Have the next start refused, and those after it taken.
    pub fn refuses_one_start(&self) {
        fs::write(self.folder.join("refuses-once"), "").unwrap();
    }

    /// Have the manager take five seconds over each ask.
    pub fn answers_slowly(&self) {
        fs::write(self.folder.join("slow"), "").unwrap();
    }

    /// Have the manager take five seconds over each ask through the
    /// plain door, and answer the machine's as it would.
    pub fn plain_answers_slowly(&self) {
        fs::write(self.folder.join("slow-plain"), "").unwrap();
    }

    /// Have the manager take five seconds over each ask once a start
    /// was tried.
    pub fn answers_slowly_once_tried(&self) {
        fs::write(self.folder.join("slow-once-tried"), "").unwrap();
    }

    /// Have the manager take five seconds over each start.
    pub fn starts_slowly(&self) {
        fs::write(self.folder.join("starts-slowly"), "").unwrap();
    }

    /// Have the manager take five seconds over each ask, heeding no
    /// signal to stop that it can ignore.
    pub fn answers_deaf(&self) {
        fs::write(self.folder.join("deaf"), "").unwrap();
    }

    /// Have the file at `log` gain `ending` as the manager is asked
    /// what it shows, before it answers: a run that ends between an
    /// asker's read of its log and the manager's word of it.
    pub fn ends_as_asked(&self, log: &std::path::Path, ending: &str) {
        fs::write(self.folder.join("ending"), format!("{ending}\n")).unwrap();
        fs::write(self.folder.join("ends"), log.display().to_string()).unwrap();
    }

    /// Have the manager take four seconds over each stop.
    pub fn stops_slowly(&self) {
        fs::write(self.folder.join("stops-slowly"), "").unwrap();
    }

    /// The asks made of the manager, each as its words on a line.
    pub fn asked(&self) -> Vec<String> {
        self.lines("asked")
    }

    /// The asks made of the manager and the starts tried, in the order
    /// they came: an ask as its words, a start as `systemd-run`.
    pub fn order(&self) -> Vec<String> {
        self.lines("order")
    }

    /// The lines the stand-ins kept in `file`; none where they kept no
    /// such file, as when nothing was asked.
    fn lines(&self, file: &str) -> Vec<String> {
        fs::read_to_string(self.folder.join(file))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The stand-ins that, made slow and asked their version, were
    /// waited on until they had hung their five seconds out.
    pub fn waited_out(&self) -> Vec<&'static str> {
        ["systemctl", "systemd-run"]
            .into_iter()
            .filter(|stand_in| self.folder.join(format!("waited-out-{stand_in}")).exists())
            .collect()
    }

    /// The starts tried, each as the words it was given.
    pub fn heard(&self) -> Vec<Vec<String>> {
        (0..)
            .map_while(|start| fs::read_to_string(self.folder.join(format!("heard-{start}"))).ok())
            .map(|words| words.lines().map(str::to_owned).collect())
            .collect()
    }
}

impl Drop for StandIns {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// An asker's environment that names nothing.
pub fn nothing(_: &str) -> Option<String> {
    None
}

/// A fenced asker's environment: where its work is, beside a token and
/// a path no unit is told from here.
pub fn fenced(name: &str) -> Option<String> {
    let named = match name {
        "MERGE_NET_STATE" => "state/named/from/where/it/stands",
        "MERGE_NET_REPOSITORY" => "owner/proving",
        "NIX_REMOTE" => "unix:///run/fenced.sock",
        "GIT_CONFIG_GLOBAL" => "/fenced/gitconfig",
        "TMPDIR" => "/fenced/tmp",
        "GH_TOKEN" | "PATH" => "not told",
        _ => return None,
    };
    Some(named.to_owned())
}
