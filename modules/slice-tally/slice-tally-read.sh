# shellcheck shell=bash
# Reads the slice tally once (slice-tally.nft): writes what each standing group has sent
# and received to counters.json, where every account can read it, since reading the
# firewall needs a privilege no account should hold to look; and takes out of the table
# the elements of each group that has ended, so the table holds the groups there are and
# never those there were.
#
# nft names a control group by the path it finds for its number under /sys/fs/cgroup,
# searching every group for each element, which on a machine of a thousand groups is
# seconds of processor a read. So the unit hides that folder from it and shows the
# groups at $SLICE_TALLY_GROUPS instead: nft then says each number as it is, and one
# walk of the groups four and five deep says which path each number is, a group's number
# being its folder's inode. The walk and the last file reach jq as files, never as
# arguments, since one argument holds 128 KiB at most and a machine's groups can pass it.
#
# The groups are read after the table, so a group begun between the two is never taken
# for one that ended; one that ends between them is taken out at the next read. The
# file is written whole and then moved, so a reader never finds one half written, and
# only once jq has said every line, so a listing it can't read leaves the last file.
# said.jq reads that last file for the since it said of each group, and says why.
set -euo pipefail
out=${RUNTIME_DIRECTORY:?systemd names the runtime folder}/counters.json
groups=${SLICE_TALLY_GROUPS:?where the control groups are shown}
said=${SLICE_TALLY_SAID:?the jq program that says the counts}
# The table, as nft is told it: its family, then its name.
table=(inet slice-tally)
# With no groups to read every element would look ended, and each read would take every
# count out: better no file than that.
[[ -e ${groups}/cgroup.controllers ]] || {
  echo "${groups} shows no control groups, so nothing is read" >&2
  exit 1
}

work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
at=${EPOCHSECONDS}
nft --json list table "${table[@]}" >"${work}/listed"
# A line each, a group's number and its path with a slash after it. A group that ends
# as it is walked is passed over, and any other failure fails the read, since a walk
# that says too little would have every group it missed taken for ended. A group whose
# name holds a newline would write a line of its own choosing, so it and all under it
# are passed over, and count as ended.
find "${groups}" -ignore_readdir_race -maxdepth 5 \
  \( -name $'*\n*' -prune \) -o \
  \( -type d -path "${groups}/*/*/*/*" -printf '%i %P/\n' \) >"${work}/live"
# What the last read said, where it left a file that reads.
last=/dev/null
! jq --exit-status .groups "${out}" >/dev/null 2>&1 || last=${out}

# The counts are the first line jq says, and each line after it takes an ended element
# out.
spoken=$(jq --raw-output --rawfile live "${work}/live" --slurpfile last "${last}" \
  --argjson at "${at}" --arg table "${table[*]}" --from-file "${said}" "${work}/listed")
counts=${spoken%%$'\n'*}
ended=${spoken#"${counts}"}
ended=${ended#$'\n'}
printf '%s\n' "${counts}" >"${out}.part"
mv "${out}.part" "${out}"
# One transaction, so a group's elements go together. It fails whole where the
# firewall made the table afresh meanwhile, which took them out already; whatever
# else failed it, the next read asks again.
[[ -z ${ended} ]] || nft --file - <<<"${ended}" ||
  echo "the elements of the groups that ended weren't taken out" >&2
