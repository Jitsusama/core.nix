# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# What the program that empties a machine makes, as a run starts, of
# a scratch laid after its session came on without it. A session's
# own pi lays the archive of its scratch once that lands, and its
# arrival's file then says the scratch is laid (`scratch.laid`) and
# when it was laid late (`scratchLate`, a time). The row this program
# kept of that scratch, whole or as its archive, bars the machine
# left until a later row ends it, so here each such row that stands,
# of whatever machine, has its session's arrival read again and is
# ended where that says so.
#
# The same is made of a session's whole log. A session leaves with
# its file rolled down to what it still reads, and the log that file
# was rolled from, its whole log, follows it (`parent`, with its
# `file`), laid where the session landed once it has landed whole.
# Until then its arrival's file names that log's file among what
# stayed and is needed, so a row is kept of it, and once it is laid
# the file says when (`parentLaid`, a time) and names it there no
# more. The row of that file is ended here on that word. A part of a-machine.sh,
# which reads it from its own folder once it knows what it was asked.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${state:?a-machine.sh reads this once it knows where it keeps what it asked}"
: "${arrivals?}" "${tab?}" "${dry?}"

# How far a landing machine's clock and this one may differ, either
# way, in seconds.
clocks_differ=60
# A name that is one part of a path and no more, as a node takes a
# file's, and a time in UTC as a row and an arrival say one.
one_name='^[A-Za-z0-9][A-Za-z0-9._-]*$'
a_time='^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\.[0-9]+)?Z$'

# The rows of the file of what stayed that stand, of a scratch
# whole, of an archive or of a session's whole log, less their
# why, in the order they were kept: a row stands until a later row
# of the same machine, address and path says it was laid or isn't
# needed.
stood_whole() {
	awk -F '\t' '
		NF < 6 || $1 == "" || $2 == "" || $3 == "" || $4 == "" || $5 == "" { next }
		{
			key = $2 FS $3 FS $5
			if ($6 ~ /^(laid:|not needed:)/) {
				delete last[key]
				next
			}
			last[key] = NR
			row[NR] = $1 FS $2 FS $3 FS $4 FS $5
			path[NR] = $5
			of[NR] = key
		}
		END {
			for (n = 1; n <= NR; n++) {
				if (!(n in row) || last[of[n]] != n) continue
				if (path[n] == "all of it" || path[n] ~ /\.scratch\.tar$/ ||
					path[n] ~ /\.jsonl\.parent(\.gz)?$/) print row[n]
			}
		}' "$state/stayed-needed.tsv"
}

# When an arrival's file says its session's scratch was laid late,
# for a row kept at a second: nothing unless the file says it came
# whole, that its scratch is laid, and a time it was laid late that
# is no earlier than the row, since a laying before the row is one
# the row was kept in spite of, and not yet to come; nor where it
# arrived after the row was kept, which is a later carry's arrival
# and says nothing of what the row's carry left.
laid_late() {
	jq -r --arg time "$a_time" --argjson kept "$2" --argjson differ "$clocks_differ" '
		def second: if type == "string" and test($time)
			then (try (sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch null)
			else null end;
		if type != "object" then empty else
			(.at | second) as $arrived | (.scratchLate | second) as $late
			| select(.whole == true and (.scratch | type) == "object"
				and .scratch.laid == true and $arrived != null and $late != null
				and $arrived <= $kept + $differ and $late >= $kept - $differ
				and $late <= now + $differ)
			| .scratchLate
		end' "$1" 2>/dev/null || true
}

# When an arrival's file says its session's whole log, the file a
# row names, was laid where the session landed, for a row
# kept at a second: nothing unless the file says it came whole, that
# the log it names (`parent.file`) is the row's, and a time it was
# laid (`parentLaid`), held to the row as a late laying's time is
# (`laid_late`). When the session arrived (`at`) stays the arrival's
# own time in a file said again once the log is laid.
log_laid() {
	jq -r --arg time "$a_time" --argjson kept "$2" --argjson differ "$clocks_differ" \
		--arg path "$3" '
		def second: if type == "string" and test($time)
			then (try (sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch null)
			else null end;
		if type != "object" then empty else
			(.at | second) as $arrived | (.parentLaid | second) as $laid
			| select(.whole == true and (.parent | type) == "object"
				and .parent.file == $path and $arrived != null and $laid != null
				and $arrived <= $kept + $differ and $laid >= $kept - $differ
				and $laid <= now + $differ)
			| .parentLaid
		end' "$1" 2>/dev/null || true
}

# Ends each row that stands of a scratch whole or of an archive whose
# session's pi laid it since, and of a session's whole log laid
# since where the session landed, by the list of sessions read on its
# input: the session of the row's address and quest, where the list
# holds one alone, and its arrival's file from the machine it stands
# on. A row of an archive is ended only where the archive is that
# session's, and one of a whole scratch only where the arrival says
# nothing that may be needed stayed, since no row here would keep it.
# A dry run says which rows it would end, and a file that holds as
# many rows as it may, which the run names, takes none. Nothing is
# said of a row left for any other reason: the file is read again as
# every run starts.
ends_late() {
	local rows sessions at left address quest path id machine file late kept came count
	local log why
	local most=$1 full=0 one now
	local -A stands_at=()
	[[ -n "$arrivals" && -s "$state/stayed-needed.tsv" ]] || return 0
	rows=$(stood_whole)
	[[ -n "$rows" ]] || return 0
	sessions=$(jq -r '.Ok.Sessions[]?
		| select([.address, .quest, .id, .machine] | all(type == "string" and . != ""))
		| [.address, .quest, .id, .machine] | join("\t")' 2>/dev/null) || sessions=""
	while IFS=$tab read -r address quest id machine; do
		[[ -n "$machine" ]] || continue
		# Two sessions of one address and quest are read as neither.
		if [[ -n "${stands_at[$address$tab$quest]+two}" ]]; then
			stands_at[$address$tab$quest]=""
		else
			stands_at[$address$tab$quest]="$id$tab$machine"
		fi
	done <<<"$sessions"
	while IFS=$tab read -r at left address quest path; do
		one=${stands_at[$address$tab$quest]-}
		id=${one%%"$tab"*} machine=${one#*"$tab"}
		if [[ ! "$at" =~ $a_time || ! "$quest" =~ $one_name || ! "$id" =~ $one_name ||
			! "$machine" =~ $one_name ]]; then
			continue
		fi
		log=0
		if [[ "$path" == *.jsonl.parent || "$path" == *.jsonl.parent.gz ]]; then
			log=1
		elif [[ "$path" != "all of it" && "$path" != "$id.scratch.tar" ]]; then
			continue
		fi
		file="$arrivals/$quest/outbox.from-$machine/$id.arrival.json"
		kept=$(date -u -d "$at" +%s 2>/dev/null) || continue
		[[ -f "$file" ]] || continue
		if ((log == 1)); then
			late=$(log_laid "$file" "$kept" "$path")
			[[ "$late" =~ $a_time ]] || continue
			said="of $address's whole log that stayed on $left ($path): its arrival on"
			said+=" $machine says it was laid there at $late"
			why="laid: beside its session's file on $machine at $late"
		else
			late=$(laid_late "$file" "$kept")
			[[ "$late" =~ $a_time ]] || continue
			said="of $address's scratch that stayed on $left ($path): its arrival on $machine"
			said+=" says the session's pi laid it at $late"
			why="laid: by the session's pi at $late"
		fi
		if [[ "$path" == "all of it" ]]; then
			came=$(scratch_came "$quest" "$id" "$machine")
			count=$(sed -n "s/^count$tab//p" <<<"$came")
			if [[ "${came%%$'\n'*}" != laid || ! "$count" =~ ^[0-9]+$ ]]; then
				say "leaves the row $said, and what else it says of that scratch can't be read"
				continue
			fi
			if ((10#$count != 0)); then
				one="$count paths"
				((10#$count != 1)) || one="1 path"
				say "leaves the row $said, and that $one that may be needed stayed"
				continue
			fi
		fi
		if ((dry == 1)); then
			say "would end the row $said"
			continue
		fi
		count=$(wc -l <"$state/stayed-needed.tsv")
		if ((count >= most)); then
			if ((full == 0)); then
				say "ends no row: $state/stayed-needed.tsv holds $count rows, $most at" \
					"the most: cut from it the rows that ended"
			fi
			full=1
			continue
		fi
		now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
		printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$now" "$left" \
			"$address" "$quest" "$path" "$why" \
			>>"$state/stayed-needed.tsv"
		say "ends the row $said"
	done <<<"$rows"
}
