#!/usr/bin/env bash
# Holds what readers/spend-counts.sh reads by name to what spend-watch
# still writes, since the two are built apart and a key renamed in the
# watch would leave every count unsaid with no check failing: each key
# of the collection, of a span, of the status and of a tally, the two
# reports asked for and the ask itself, as a line of the watch's source;
# the eleven minutes a pass stands; and the folder the watch's unit
# writes in. Each is a line of the script's own too, so one dropped
# from it isn't held here for nothing.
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

# The status's heartbeat.
reads '(.heartbeat | type) == "number"'
writes src/status.rs 'pub heartbeat: f64,'

# The ask, its answer, the two reports and a tally's keys.
reads '{"id":1,"ask":"tally","report":"%s"}'
reads 'tally today/budget'
reads 'tally this-month/budget'
writes src/interface.rs '"tally" => Ask::Tally {'
writes src/interface.rs 'Some(tally) => json!({"id": id, "tally": tally}),'
writes src/report/cuts.rs 'Period::Today => "today",'
writes src/report/cuts.rs 'Period::ThisMonth => "this-month",'
writes src/report/cuts.rs 'Cut::Budget => "budget",'
for key in at from to total; do
	reads ".$key"
done
writes src/report/cuts.rs 'pub at: f64,'
writes src/report/cuts.rs 'pub from: i64,'
writes src/report/cuts.rs 'pub to: i64,'
writes src/report/cuts.rs 'pub total: f64,'

# How long a pass stands, and where the watch writes and listens.
reads 'stands=660'
writes src/daemon.rs 'pub(crate) const FAILING: Duration = Duration::from_mins(2 * 5 + 1);'
# shellcheck disable=SC2016 # Each is the script's own text, unexpanded.
{
	reads '$folder/socket'
	reads 'collection=$folder/collection.json'
	reads 'status=$folder/status.json'
	grep -qF '"$XDG_RUNTIME_DIR/spend-watch"' "$reader" ||
		fail "the reader's program no longer reads the watch under the runtime folder"
}
writes home.nix 'RuntimeDirectory = "spend-watch";'
grep -qF '.join("socket")' "$watch/src/config.rs" ||
	fail "spend-watch no longer listens at its runtime folder's socket"
