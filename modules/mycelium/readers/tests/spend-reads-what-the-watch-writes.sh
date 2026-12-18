#!/usr/bin/env bash
# Holds what readers/spend-counts.sh reads by name to what spend-watch
# still writes, since the two are built apart and a key renamed in the
# watch would leave every count unsaid with no check failing: each key
# of the collection, of a span and of a tally, the two reports asked
# for and the ask itself, as a line of the watch's source, with the
# budgets a tally names and the option that says whose each is; the
# eleven minutes a pass stands; the folder the watch's unit writes in
# and the one it reads the realm's hyphae from; and the
# order the script leans on hardest, that a pass writes its collection
# before it answers with its tallies, by which a tally that stands
# vouches for the file read after it. Each is a line of the script's
# own too, so one dropped from it isn't held here for nothing.
#
# Usage: readers/tests/spend-reads-what-the-watch-writes.sh SPEND-COUNTS SPEND-NIX WATCH
#
# SPEND-NIX is readers/spend.nix and WATCH is spend-watch's folder.
set -euo pipefail

counts=$1
reader=$2
watch=$3
fail() {
	echo "spend-reads-what-the-watch-writes: $*" >&2
	exit 1
}

# Fails unless the file $1 of the watch holds the line $2, blanks at
# its ends aside.
writes() {
	local lines
	lines=$(sed 's/^[[:space:]]*//; s/[[:space:]]*$//' "$watch/$1")
	grep -qxF -- "$2" <<<"$lines" ||
		fail "spend-watch's $1 no longer holds: $2"
}

# Fails unless the script holds $1.
reads() {
	grep -qF -- "$1" "$counts" || fail "spend-counts no longer reads: $1"
}

# The collection's keys, written in camel case, and a span's.
reads '.questsOverNames == "month"'
reads '(.questsOver | type) == "object"'
reads '.hold != true'
writes src/collection.rs 'pub quests_over: BTreeMap<String, report::Spans>,'
writes src/collection.rs 'pub quests_over_names: Option<&'"'"'static str>,'
writes src/collection.rs 'quests_over_names: Some("month"),'
writes src/collection.rs 'pub hold: bool,'
grep -B1 -x 'pub struct Collection {' "$watch/src/collection.rs" |
	grep -qxF '#[serde(rename_all = "camelCase")]' ||
	fail "spend-watch's collection is no longer written in camel case"
reads 'map(.today.dollars)'
reads 'map(.month.dollars)'
writes src/report/spans.rs 'pub today: Figure,'
writes src/report/spans.rs 'pub month: Figure,'
writes src/report/spans.rs 'pub dollars: f64,'

# The ask, its answer, the two reports and a tally's keys.
reads '{"id":1,"ask":"tally","report":"%s"}'
reads 'tally today/budget'
reads 'tally this-month/budget'
writes src/interface.rs '"tally" => Ask::Tally {'
writes src/interface.rs 'Some(tally) => json!({"id": id, "tally": tally}),'
writes src/report/cuts.rs 'Period::Today => "today",'
writes src/report/cuts.rs 'Period::ThisMonth => "this-month",'
writes src/report/cuts.rs 'Cut::Budget => "budget",'
reads '(.total | type) == "number"'
reads '(.at | type) == "number"'
reads "select(.from == \$from and .to == \$to)"
writes src/report/cuts.rs 'pub at: f64,'
writes src/report/cuts.rs 'pub from: i64,'
writes src/report/cuts.rs 'pub to: i64,'
writes src/report/cuts.rs 'pub total: f64,'

# A tally's budgets: each name with its dollars second, the name
# being the one the machine declares the budget under. Whose a budget
# is, the reader takes from the watch's own option, by the two words
# the watch has for money that isn't the person's own, so a third the
# watch gains is told to no cell until it is named here.
reads '(.names | type) == "array"'
reads "any(\$budgets[]; . == \$name)) | .[1]] | sum)"
writes src/report/cuts.rs 'pub names: Vec<(String, f64, bool, i64)>,'
writes src/report/cuts.rs 'Cut::Budget => piece.budget.to_string(),'
grep -qF '_: budget: budget.whose == "employer" || budget.whose == "team"' "$reader" ||
	fail "the reader no longer takes only the budgets declared an employer's or a team's"
grep -qF 'config.jitsusama.spend-watch.budgets or { }' "$reader" ||
	fail "the reader no longer takes whose a budget is from the watch's option"
writes home.nix 'whose = lib.mkOption {'
writes home.nix '"own"'
writes home.nix '"employer"'
writes home.nix '"team"'

# The folder the watch reads the realm's hyphae from, by the option the
# reader's program is given it from.
grep -qF 'config.jitsusama.spend-watch.paths.hyphae' "$reader" ||
	fail "the reader's program is no longer given the watch's folder of hyphae"
writes home.nix \
	"hyphae = path \"The harness's hyphae.\" \"\${harness.data}/quest-workflow/quests\";"
reads "find -H \"\$hyphae_at\" -mindepth 1 -maxdepth 1 -type d -name \"*-\$tag\""
reads "\"\$at/README.md\""

# How long a pass stands, and where the watch writes and listens.
reads 'stands=660'
writes src/daemon.rs 'pub(crate) const FAILING: Duration = Duration::from_mins(2 * 5 + 1);'
reads "\$folder/socket"
reads "\"\$folder/collection.json\""
grep -qF "\"\$XDG_RUNTIME_DIR/spend-watch\"" "$reader" ||
	fail "the reader's program no longer reads the watch under the runtime folder"
writes home.nix 'RuntimeDirectory = "spend-watch";'
grep -qF '.join("socket")' "$watch/src/config.rs" ||
	fail "spend-watch no longer listens at its runtime folder's socket"

# A pass writes its files and only then gives its tallies to what
# answers the socket, once each and in that order.
wrote=$(grep -nF 'writer.write(&config.runtime()?, &shown, &collection, Some(&standing))?;' \
	"$watch/src/daemon.rs" | cut -d: -f1 || true)
told=$(grep -nF 'hub.publish(&collection, Some(&standing));' "$watch/src/daemon.rs" |
	cut -d: -f1 || true)
[[ $wrote =~ ^[0-9]+$ && $told =~ ^[0-9]+$ && $wrote -lt $told ]] ||
	fail "spend-watch's pass no longer writes its collection, once, before it publishes it, once: \
writes at line ${wrote:-none}, publishes at ${told:-none} of src/daemon.rs"
writes src/interface.rs 'self.lock().tallies.clone_from(&collection.tallies);'
writes src/status.rs 'write_atomic(&runtime.join("collection.json"), &text)?;'
