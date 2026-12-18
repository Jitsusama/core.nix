# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-made-machine-is-spot-and-holds-no-account: gcp-provider,
# asked as a node asks it, through stand-in-gcloud.sh and a stand-in ssh
# that writes down what it was asked, as gcloud's does. Long because each
# fact below reads what the ones before it made, over the same stand-ins
# and state, so a part apart would make them again; the person's keep is
# apart already (a-kept-machine-is-the-persons.sh).
#
# - It offers its four shapes, each a line of JSON with the facts a node
#   reads, in bytes, and what its build declares, its strict fence's
#   `runs` the store's strict launcher as worker, then `--`, letting
#   in no builder, forge or secret, its fenced agents' fence the
#   same, no level saying it holds no agent's session, and
#   the person's `none` letting in nothing either, run by the store's
#   unfenced launcher as worker, so a fenced agent's start may land
#   on what it makes, and that each holds as many sessions at most as
#   package.nix says (SESSIONS).
# - It makes nothing for an asker not said or unknown, since every machine
#   costs.
# - What it makes is spot, deleted at its end and never kept past twelve
#   hours, on a boot disk of the size and kind package.nix says, with no
#   public address, the network tag the firewall holds
#   off the builders by, no account and so no token on its
#   metadata server for a cell to take, the cell's labels, and metadata
#   that lets in only the two keys made for it, beside the realm and this
#   machine's name.
# - A machine made for one purpose is told so in its metadata from its
#   make, by --no-seats WHY and --builder, the person's own by
#   room-kept, and a word it doesn't know makes nothing. Why it has
#   no seats is kept with its place as well, in its no-seats file,
#   which a machine made to seat sessions has none of.
# - Its keys are kept under the state folder package.nix names, which a fence
#   empties, private to Joel's account.
# - Its link and each run ssh with the host key pinned, forwarding nothing,
#   running no local command, offering no agent and compressed, since
#   they cross the person's own upload, and each run, not the
#   link, is written down in `openings` with the time, the VM and who
#   asked. Each goes over one master for its account and VM, started in
#   a session of its own, so ending a call's process group leaves the
#   tunnel every other call shares, and in a user scope of its own where
#   systemd makes one, so ending the unit that dialled it leaves it too.
#   A master whose own dial fails ends the call there, never dialling
#   alone a second tunnel to a machine the first found silent.
# - A run opens for the person on any VM, an agent's included, and
#   otherwise only for the asker the VM was made for, said exactly as
#   then; a place keeping no asker opens for the person alone, and each
#   refusal is written down in `openings` too.
# - A stop stops the VM made here in its zone and deletes nothing, for its
#   asker said exactly or the person alone, never for a VM made again
#   under its name, and each stop, refusal and failure is written down in
#   `stops`.
# - A start starts the stopped VM made here again, for the same askers
#   alone, never one made again under its name or one Compute Engine
#   doesn't describe as stopped, never while another asker's place holds
#   its fold, and never past the most, where a place being started
#   counts, past its end too, though its VM is still listed as stopped.
#   Its place's end is written anew, the run the VM keeps past the start
#   or, of a VM keeping none, its release; the second its start ended in
#   is kept, and each start, refusal and failure is written down in
#   `stops` too. A start the cloud failed is kept as one that went
#   unless the cloud describes the VM as stopped after, and a stop
#   takes away the mark a start cut off left.
# - No VM is made for an asker whose fold a VM here not yet at its end,
#   or being started, holds for another, so no two askers share a fold,
#   and a make waits while another holds the places, asking the cloud
#   nothing.
# - No VM is made while MOST places here, package.nix's `most`, for any
#   askers, are short of their end, counted as the fold's ends are, and
#   two makes asked at once, one short, make one VM between them. A place
#   whose VM Compute Engine lists as stopped or suspended, by the id
#   make kept, counts for none, since it holds no machine; one being
#   stopped, made again under its name, keeping no id or not listed
#   counts, as each does when the list can't be had or is cut off
#   part-way, which the refusal says, and as one does whose start ended
#   since the list was asked. The list is asked only at the most, within
#   twenty seconds and with make's lock let go, and nothing else is.
# - The host key is read once, at the first link, and kept: a key the VM
#   publishes later, as a cell there could, is never taken. It is read
#   only of the instance made here, by the id make kept, asked before and
#   after, and only as one ed25519 key on one line.
# - No VM is made of an image but the one gcp-image's make logged, by its
#   id, nor of one whose disk is larger than the boot disk package.nix
#   says or says no size, and one whose boot disk is of another is
#   deleted. While no line names its own, it falls back to the newest
#   of the node image's name logged from a landed commit at or past
#   package.nix's floor, numbered by its first line, held the same, said
#   on stderr and in the place's record, and refuses, naming the floor,
#   with none.
# - Each VM is made with a data disk of its own, named for it, going with
#   it: blank while there's no `data-snapshot`, else made of the one it
#   names, no smaller than that snapshot's disk. No VM is made of a
#   snapshot by another id than the one kept there, or one gone, or named
#   in other words, on more than one line or in an empty file, and none
#   is kept whose data disk was made of another, each refused for its
#   own reason.
# - A zone out of stock is passed for the next; any other refusal ends the
#   make, and a create that failed after the cloud took it, as a timeout
#   can, leaves no VM billing.
# - An asker of no letter or digit, or a second make under a name being
#   made, is refused before the cloud is asked.
# - It links only for the realm it makes machines of.
# - A link to a VM Compute Engine describes as stopped or suspended says
#   so, in the words mycelium reads, `mycelium-stopped:`, and ends 69
#   before any tunnel and before its host key is asked for, never saying
#   it's gone, since a stopped VM keeps its lanes' homes, and the notice
#   gcloud writes on its error output doesn't hide it. It's asked within
#   half a minute and with no input of the link's. One being stopped or
#   suspended, as a spot VM being deleted reads, a VM made again under
#   its name, or one whose describe was cut off at its time, is said to
#   be neither, and its link goes on to its tunnel. A link over a master
#   that answers asks the cloud nothing of its VM.
# - A link or a stop that reads a VM stopped marks its place by the VM's
#   id, and a start or a read of it running takes the mark away. A run
#   or an attach to a marked place is refused before any tunnel, in
#   mycelium's words, ending 69: with nothing asked within a quarter
#   hour of the mark, and after it only once the cloud says the VM is
#   stopped still, the mark then written anew. A mark dated ahead of
#   now is taken as old, and a read asked before a start ended marks
#   nothing.
# - A place whose `tunnel` file says `iap-tunnel` is tunnelled by the
#   light tunnel, in gcloud's own words, and one with no such file by
#   gcloud. Every tunnel's file of the last three hours is kept past
#   the newest 300, up to the newest 3,000, and older ones past those
#   are swept.
# - A link to a VM Compute Engine no longer has says on stderr that it's
#   gone, in the words mycelium reads, before its host key is asked for,
#   and says so only then: never when describing it fails otherwise, its
#   zone isn't found, or its place was made in another project or kept
#   none, each of whose links goes on to its tunnel.
# - The words are its own: a far end saying either word, at a line's
#   start or anywhere in one, is passed on marked as the far end's, in
#   lines no longer than mycelium keeps whole, counted in bytes whatever
#   the locale, with every other line as it was said, an empty one and
#   one cut off with no end included, and what passes them on holds no
#   end of the link itself.
# - Its release deletes the VM, even once its folder here is gone, and
#   each VM of its name in any zone, and refuses a name it never makes.
# - A link or run to a place released says it's gone as mycelium reads it,
#   a line starting `mycelium-gone:`, even when its release was cut off
#   part-way; one to a name it never makes, to a place whose folder is
#   gone with no release, as a state folder moved would leave, or to one
#   made afresh under a name released in the same second, doesn't.
#
# - For an image reading a cache through an account, its rooms alone are
#   made as the one account that may read it, scoped to reading Cloud
#   Storage; its spot machines still hold none.
#
# Long because every case asks the one provider through the same
# stand-in gcloud and ssh, reading the same state folder and logs that
# the cases before it left, so splitting it would make each part build
# that data again.
#
#   bash a-made-machine-is-spot-and-holds-no-account.sh PROVIDER SESSIONS READING MOST
#
# READING is the provider for an image that reads the cache, and MOST
# package.nix's most places that may run at once.
set -euo pipefail

provider=$1 sessions=$2 reading=$3 most=$4
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
# Bytes, not characters, are what's counted and matched here, whatever
# locale it's run from: mycelium keeps a line by its bytes.
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
places=${state}/places
# The log of the image's make, as whatever publishes it keeps it: a refusal, then the image
# made, which the stand-in cloud describes.
mkdir -p "${state}"
image_made='{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}'
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":null}' "${image_made}" \
  >"${state}/images.jsonl"

fail() {
  printf 'a-made-machine-is-spot-and-holds-no-account: %s\n--- gcloud and ssh were asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

# Whether the last create gcloud was asked holds the word $1, as it is.
created_with() {
  local last
  last=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
  grep -qF "	$1	" <<<"${last}	"
}

offered=$("${provider}" offers)
[[ "$(jq -s length <<<"${offered}")" = 4 ]] || fail "it offered no four shapes: ${offered}"
jq -se 'map(.shape) == ["c3-standard-4-spot", "c3-standard-8-spot", "c3-standard-22-spot", "c3-standard-22-room"]' \
  <<<"${offered}" >/dev/null || fail "its shapes aren't the three C3 spot ones and the room: ${offered}"
# The room lives thirty days, so only work saying it lasts past the spot
# ones' twelve hours needs it, and is tainted prefer_not, so work saying
# nothing of how long it lasts is given a spot machine first.
jq -se '(map(select(.shape | endswith("-spot"))) | all(.[]; .lasts == 43200
    and .facts.declared.taints == []))
  and (map(select(.shape == "c3-standard-22-room")) | all(.[]; .lasts == 2592000
    and (.facts.declared.taints | map([.key, .effect])) == [["kept-room", "prefer_not"]]))' \
  <<<"${offered}" >/dev/null || fail "its offers' lives and taints aren't the spot ones' and the room's: ${offered}"
jq -se --argjson sessions "${sessions}" 'all(.[]; .facts.system == "linux" and .facts.arch == "x86_64"
  and .facts.memory == .facts.cores * 4 * 1073741824 and .facts.disk == 100 * 1073741824
  and .facts.declared.costs_money == true and .facts.declared.arrives_fenced == true and .facts.declared.reach == ["made-up-network", "model-gateway"]
  and .facts.declared.sessions_at_most == $sessions
  and (.facts.declared.trees.cut | test("^/nix/store/[a-z0-9]{32}-cut-a-tree/bin/cut-a-tree$"))
  and (.facts.declared.trees.repository | test("^/nix/store/[a-z0-9]{32}-cut-a-repositorys-tree/bin/cut-a-repositorys-tree$"))
  and (.facts.declared.fence | keys) == ["fence", "none", "strict"]
  and (.facts.declared.fence.none | del(.runs, .runs_beside)) == {builders: [], forges: [], secrets: []}
  and (.facts.declared.fence.strict.runs_beside[0] | test("^/nix/store/[a-z0-9]{32}-run-as-worker-beside$"))
  and .facts.declared.fence.strict.runs_beside[1:] == ["--beside", "--"]
  and (.facts.declared.fence.strict.runs_beside as $b | .facts.declared.fence | all(.[]; .runs_beside == $b))
  and (.facts.declared.fence.none.runs[0] | test("^/nix/store/[a-z0-9]{32}-run-as-worker-none$"))
  and .facts.declared.fence.none.runs[1:] == ["--"]
  and (.facts.declared.fence.fence | del(.runs, .runs_beside)) == (.facts.declared.fence.strict | del(.runs, .runs_beside))
  and (.facts.declared.fence | all(.[]; has("holds_no_agent") | not))
  and (.facts.declared.fence.fence.runs[0] | test("^/nix/store/[a-z0-9]{32}-run-as-worker-fence$"))
  and .facts.declared.fence.fence.runs[1:] == ["--"]
  and .facts.declared.fence.strict.builders == [] and .facts.declared.fence.strict.forges == []
  and .facts.declared.fence.strict.secrets == []
  and (.facts.declared.fence.strict.runs[0] | test("^/nix/store/[a-z0-9]{32}-run-as-worker-strict$"))
  and .facts.declared.fence.strict.runs[1:] == ["--"]
  and .costs.currency == "USD")' <<<"${offered}" >/dev/null ||
  fail "its offers' facts aren't what a node reads: ${offered}"

if MYCELIUM_ASKER='' "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
  fail "it made a machine for an asker not said"
fi
for unknown in unknown Unknown UN-KNOWN; do
  if MYCELIUM_ASKER=${unknown} "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
    fail "it made a machine for an unknown asker, said as ${unknown}"
  fi
done
if MYCELIUM_ASKER=_-. "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
  fail "it made a machine for an asker of no letter or digit, which release refuses"
fi
# The person's fold is the person's: no other asker of it is made for,
# which would hold it from the person's own makes.
for not_person in Person PERSON Per-son; do
  if MYCELIUM_ASKER=${not_person} "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
    fail "it made a machine for ${not_person}, which folds to the person's name"
  fi
done
! grep -q create "${ASKED}" || fail "it asked for a machine for an asker not proved"

before=$(date +%s)
made=$(MYCELIUM_ASKER=Some-Agent_7 OUT_OF=us-central1-a ENDS_SEEN=${work}/ends-seen \
  "${provider}" make c3-standard-8-spot --lasting 600) || fail "it made nothing"
# While the cloud makes it, its end is kept an hour late, as a place
# keeping none is taken, since its run counts from the create.
(($(cat "${work}/ends-seen") >= before + 600 + 3600)) ||
  fail "it kept $(cat "${work}/ends-seen") as the end while making a VM asked at ${before}"
place=$(jq -r .place <<<"${made}")
[[ "${place}" =~ ^made-gcp-machine-someagent7-[0-9]+$ ]] ||
  fail "its place ${place} isn't named as the agents' account may make"
[[ "$(jq -r .machine <<<"${made}")" = "${place}" ]] || fail "its machine isn't its place: ${made}"
# Its end is kept as the create's second and the 600 it lasts, not the
# hour-late end it kept until the create said.
ends=$(cat "${places}/${place}/ends")
after=$(date +%s)
((ends > after && ends <= after + 600)) ||
  fail "it kept ${ends} as the end of a VM made by ${after} to last 600 seconds"
until=$(jq -r .until <<<"${made}")
[[ "${until}" =~ ^[0-9-]+T[0-9:]+Z$ ]] || fail "it said no end: ${made}"
if ! grep -qF "	--zone=us-central1-a	" "${ASKED}" || ! created_with --zone=us-central1-b; then
  fail "it didn't pass the zone out of stock for the next"
fi
[[ "$(cat "${CLOUD}/${place}")" = us-central1-b ]] || fail "it made the machine elsewhere"
for word in --machine-type=c3-standard-8 --provisioning-model=SPOT \
  --instance-termination-action=DELETE --max-run-duration=600s \
  --maintenance-policy=TERMINATE --no-restart-on-failure --no-address \
  --boot-disk-size=100GB --boot-disk-type=pd-balanced \
  --subnet=made-up-subnet --tags=made-gcp-machine --no-service-account --no-scopes --image=made-gcp-machine-node-standin \
  --shielded-vtpm --shielded-integrity-monitoring --no-shielded-secure-boot \
  --enable-nested-virtualization \
  --labels=owner=somebody,cell=gcp-provider \
  --metadata=block-project-ssh-keys=TRUE,enable-oslogin=FALSE,enable-guest-attributes=TRUE,mycelium-realm=work,mycelium-from=home,mycelium-leaves-at=${until},mycelium-carries=none \
  "--metadata-from-file=mycelium-link-key=${places}/${place}/key.pub,mycelium-run-key=${places}/${place}/run.pub"; do
  created_with "${word}" || fail "it made the machine without ${word}"
done
created_with "--format=value(id)" || fail "it made the machine without asking its id"
created_with "--create-disk=name=${place}-data,device-name=data,size=200GB,type=pd-balanced,auto-delete=yes" ||
  fail "it made the machine without a blank data disk of its own, going with it"
! grep -q "^compute	snapshots	" "${ASKED}" || fail "it asked for a snapshot none named"
[[ "$(cat "${places}/${place}/id")" =~ ^[0-9]+$ ]] || fail "it kept no instance id for ${place}"
for key in key run; do
  [[ "$(stat -c %a "${places}/${place}/${key}")" = 600 ]] || fail "its ${key} key is open to others"
  grep -q '^ssh-ed25519 ' "${places}/${place}/${key}.pub" || fail "its ${key} key isn't ed25519"
done
[[ "$(stat -c %a "${places}/${place}")" = 700 ]] || fail "its place's folder is open to others"
cmp -s "${places}/${place}/key.pub" "${places}/${place}/run.pub" &&
  fail "it gave the link and run the one key"

grep -q -- '--service-account=\|--scopes=' "${ASKED}" &&
  fail "it made the machine with an account, whose token a cell could take"

# The link and a run each ssh pinned and forwarding nothing, as the link
# and worker accounts each, as does the master each starts, which is
# the connection the call goes over; the run alone is written down. The
# link compresses and the run never does, since a run's stdin can carry
# a key. Each gives up a tunnel that brings no greeting in 13 s.
: >"${ASKED}"
"${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" ||
  fail "its link failed"
# It says in one line how long each stage before its ssh took, which a
# node journals beside the link, so a slow dial says which stage held it.
stages() {
  grep '^gcp-provider: the ' "$1" | sed -E 's/[0-9]+\.[0-9]{3} s/N s/g'
}
# Whether the link's error output, in the file $1, said its stages, its
# VM read to run by $2 and its master's stage ending in $3.
stages_were() {
  local want="gcp-provider: the link to ${place} took N s to read that its VM runs ($2)"
  want+=", N s to read its key, N s $3"
  [[ "$(stages "$1")" = "${want}" ]]
}
mastered='to have its master; its ssh begins now'
stages_were "${work}/said" 'the cloud was asked' "${mastered}" ||
  fail "its first link didn't say its stages: $(cat "${work}/said")"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- sh -c 'exit 7' \
  </dev/null 2>"${work}/said" || fail "its run failed"
# A run says none, since its error output may be a person's terminal.
[[ -z "$(stages "${work}/said")" ]] || fail "its run said a link's stages"
calls=$(grep "^ssh	" "${ASKED}" || true)
started=$(grep "^ssh-master	" "${ASKED}" || true)
for option in ClearAllForwardings=yes ForwardAgent=no ForwardX11=no PermitLocalCommand=no \
  IdentitiesOnly=yes IdentityAgent=none StrictHostKeyChecking=yes BatchMode=yes \
  "HostKeyAlias=${place}" "UserKnownHostsFile=${places}/${place}/known_hosts" \
  GlobalKnownHostsFile=/dev/null ServerAliveInterval=15 ServerAliveCountMax=3 \
  ConnectTimeout=13; do
  [[ "$(grep -cF "	-o	${option}	" <<<"${calls}")" = 2 ]] ||
    fail "its link or run sshed without ${option}"
  [[ "$(grep -cF "	-o	${option}	" <<<"${started}")" = 2 ]] ||
    fail "its link's or run's master sshed without ${option}"
done
# A master knows a dead path in fifteen seconds, three asks five apart,
# given before the pinned 45 s, as ssh keeps the first it's given.
[[ "$(grep -cF "	-f	-N	-o	ServerAliveInterval=5	-o	ServerAliveCountMax=3	" <<<"${started}")" = 2 ]] ||
  fail "its link's or run's master didn't know a dead path in fifteen seconds"
for asked in "${calls}" "${started}"; do
  grep "	mycelium@${place}" <<<"${asked}" | grep -qF "	-o	Compression=yes	" ||
    fail "its link, or the master it started, sshed uncompressed"
  grep "	worker@${place}" <<<"${asked}" | grep -qF "	-o	Compression=no	" ||
    fail "its run, or the master it started, sshed compressed, where its stdin can carry a key"
done
# No ssh config of the account's, which could share a connection or
# name another host, reaches the link or a run, their masters or the
# check for one.
[[ "$(grep -c "^ssh	-F	/dev/null	" "${ASKED}")" = 2 ]] ||
  fail "its link or run sshed with an ssh config"
[[ "$(grep -c "^ssh-master	-F	/dev/null	" "${ASKED}")" = 2 ]] ||
  fail "its link's or run's master sshed with an ssh config"
[[ "$(grep -c "^ssh-check	" "${ASKED}")" = "$(grep -c "^ssh-check	-F	/dev/null	" "${ASKED}")" ]] ||
  fail "its check for a master sshed with an ssh config"
grep -q "^ssh	.*	mycelium@${place}	mycelium	link	--realm	work$" "${ASKED}" ||
  fail "its link didn't reach the mycelium account for its end of the link"
grep -q "^ssh	.*	worker@${place}	" "${ASKED}" || fail "its run didn't reach the worker account"
# Each word goes quoted, as one, so the far shell runs what was asked.
grep -qF "worker@${place}	'sh' '-c' 'exit 7'" "${ASKED}" ||
  fail "its run gave ssh the words unquoted, for the far shell to split"
[[ "$(cat "${state}/openings" 2>/dev/null)" =~ ^[0-9-]+T[0-9:]+Z\ "${place}"\ Some-Agent_7$ ]] ||
  fail "its run wasn't written down once, with the time, the VM and who asked, in openings"
# Each offers its own key alone: node-keys lets the link's in as mycelium
# and the run's as worker, and neither as the other.
grep -qF "	-i	${places}/${place}/key	" <(grep "	mycelium@${place}	" "${ASKED}") ||
  fail "its link didn't offer the link key"
grep -qF "	-i	${places}/${place}/run	" <(grep "	worker@${place}	" "${ASKED}") ||
  fail "its run didn't offer the run key"
# Each goes by IAP to port 22 of its own VM, in the zone and project it was
# made in.
tunnel="start-iap-tunnel ${place} 22 --listen-on-stdin --project=made-up-project --zone=us-central1-b "
[[ "$(grep -cF "${tunnel}" <<<"${calls}")" = 2 && "$(grep -cF "${tunnel}" <<<"${started}")" = 2 ]] ||
  fail "its link or run tunnelled elsewhere than port 22 of ${place} in its zone and project"
# Each tunnel's gcloud says its errors alone, never the warning that
# names the account it acts as, which a joined window would show.
[[ "$(grep -cF "${tunnel}--verbosity=error" <<<"${calls}")" = 2 &&
  "$(grep -cF "${tunnel}--verbosity=error" <<<"${started}")" = 2 ]] ||
  fail "its link's or run's tunnel says gcloud's warnings, which a window joined to a session shows"
# The link and the runs each share one connection, so one tunnel: the
# link's as mycelium and the runs' as worker, never the one master, kept
# in a folder of this account's alone. Each call is only that master's
# client, at the place's socket, which names the master's own: bound at
# a socket named for its start, then l for a link's or else the
# account's letter, then the place. The master is started apart, kept
# ten minutes past the last call.
short=${place#made-gcp-machine-}
for account in mycelium worker; do
  socket=${state}/ssh/${short}-${account}
  mark=${account:0:1}
  [[ "${account}" != mycelium ]] || mark=l
  grep -qF "	-o	ControlMaster=no	-o	ControlPath=${socket}	" \
    <(grep "	${account}@${place}	" <<<"${calls}") ||
    fail "its ssh as ${account} shared no connection of its own"
  grep -qE "	-o	ControlMaster=yes	-o	ControlPath=${state}/ssh/[0-9a-f]+${mark}-${short}	-o	ControlPersist=10m	" \
    <(grep "	${account}@${place}" <<<"${started}") ||
    fail "its ssh as ${account} started no master of its own, kept ten minutes, at a socket named for its start"
  [[ "$(readlink "${socket}")" =~ ^[0-9a-f]+${mark}-${short}$ ]] ||
    fail "the place's socket for ${account} names no master of its own"
done
[[ "$(stat -c %a "${state}/ssh")" = 700 ]] || fail "its folder of ssh's masters is open to others"
chmod 0755 "${state}/ssh"
"${provider}" link --realm work "${place}" </dev/null 2>/dev/null &&
  fail "it shared ssh's masters through a folder open to others"
chmod 0700 "${state}/ssh"

# The host key the first link read is kept, whatever the VM says after.
kept=$(cat "${places}/${place}/known_hosts")
[[ "$(grep -c "^compute	instances	get-guest-attributes	.*--query-path=hostkeys/" "${ASKED}")" = 1 ]] ||
  fail "it read the host key again after the first link"
HOST_KEY=AAAAC3NzaC1lZDI1NTE5AAAAIACellsOwnHostKeyACellsOwnHostKeyACellsOwn \
  "${provider}" link --realm work "${place}" </dev/null || fail "its second link failed"
[[ "$(cat "${places}/${place}/known_hosts")" = "${kept}" ]] ||
  fail "it took a host key the VM published after its first link"

# A bulk stream goes as the link does, by the link's key to the mycelium
# account, compressed and with no terminal, and asks the far end of the
# stream there, so the bytes cross raw both ways.
: >"${ASKED}"
"${provider}" bulk --realm work "${place}" </dev/null || fail "its bulk stream failed"
bulk_call=$(grep "^ssh	" "${ASKED}" || true)
[[ "$(grep -c . <<<"${bulk_call}")" = 1 ]] || fail "its bulk stream sshed other than once: ${bulk_call}"
grep -q "^ssh	-F	/dev/null	-T	" <<<"${bulk_call}" ||
  fail "its bulk stream sshed with a terminal or an ssh config"
for option in "-i	${places}/${place}/key" "-o	Compression=yes" "-o	ClearAllForwardings=yes" \
  "-o	HostKeyAlias=${place}"; do
  grep -qF "	${option}	" <<<"${bulk_call}" || fail "its bulk stream sshed without ${option}"
done
grep -q "	mycelium@${place}	mycelium	bulk	--realm	work$" <<<"${bulk_call}" ||
  fail "its bulk stream didn't ask the mycelium account for its end of the stream"

# A call that finds a master answering starts none.
: >"${ASKED}"
"${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" ||
  fail "a link over a master failed"
! grep -q "^ssh-master	" "${ASKED}" || fail "a link started a master where one answered"
stages_were "${work}/said" 'a master answered' "${mastered}" ||
  fail "a link over a master didn't say its stages: $(cat "${work}/said")"
# Nor asks Compute Engine whether its VM is stopped or gone: a master
# that answers rides a path to the place that stands, and each such ask
# was a gcloud of its own, about 1.7 of a link's 2.5 CPU seconds at
# home, where a node starts a hundred links an hour (GEC99M 7b46bfcd).
! grep -q "^compute	instances	describe	${place}	" "${ASKED}" ||
  fail "a link over a master asked Compute Engine of its VM"
# It rides it once a word asked through it comes back from the place,
# here mycelium's refusal of a join of no session, the one word its key
# answers that runs nothing, and ends no master that answered. The word
# is given no way to dial but the master.
grep -qF "	-o	ProxyCommand=false	mycelium@${place}	mycelium --realm work attach a-reach-holds-no-session" \
  <(grep "^ssh-reach	" "${ASKED}") ||
  fail "a link rode a master without asking a word through it to the place"
! grep -q "^ssh-exit	" "${ASKED}" || fail "a link ended a master a word came back through"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null || fail "a run over a master failed"
grep -qF "	-o	ProxyCommand=false	worker@${place}	true" <(grep "^ssh-reach	" "${ASKED}") ||
  fail "a run rode a master without asking a word through it to the place"
# A master starts in a session of its own, so ending the process group
# of the call that started it, as a merge gate stopped mid-call or a
# Ctrl-C does, leaves the tunnel under it to every other call to the
# place. A master a call dials as it goes sits in that call's group, and
# its tunnel ends with it. The call runs in a session of its own, as the
# gate's call does, and waits once it's under way, so it's ended there.
rm "${state}/ssh/${place#made-gcp-machine-}-mycelium"
tunnels=${work}/tunnels
: >"${tunnels}"
: >"${ASKED}"
STAND_IN_TUNNELS=${tunnels} STAND_IN_CALL_HOLDS=60 setsid "${provider}" link --realm work "${place}" \
  </dev/null >/dev/null 2>&1 &
calling=$!
for _ in $(seq 100); do
  grep -q "^ssh	" "${ASKED}" && break
  # A call starts in a tenth of a second here; ten seconds is far past it.
  sleep 0.1
done
grep -q "^ssh	" "${ASKED}" || fail "a link to end mid-call never got under way"
kill -TERM -- "-${calling}"
wait "${calling}" || true
read -r tunnelling <"${tunnels}" || fail "a link that found no master started none"
# A tunnel signalled may not have ended yet as the call is reaped, so
# it's watched a while: one that ends at all ends in a moment, and one
# ended but not yet reaped is a zombie, still in /proc.
for _ in $(seq 20); do
  running=""
  read -r _ _ running _ 2>/dev/null <"/proc/${tunnelling}/stat" || true
  [[ -n "${running}" && "${running}" != Z ]] || break
  # Two seconds is far past a signalled sleep's end.
  sleep 0.1
done
kill "${tunnelling}" 2>/dev/null || true
[[ -n "${running}" && "${running}" != Z ]] ||
  fail "ending the call that started a master ended its tunnel, which every call to the place shares"
# Two calls at once, finding no master, start one between them, the
# second waiting while the first's dials, and then sharing it as its
# client, as the first does. No clock sets the overlap: the first's
# dial is held on a file, and let go only once the second has got as
# far as it can while that dial lasts, which is waiting on the first's
# turn or, where no turn is taken, dialling a master of its own.
socket=${state}/ssh/${place#made-gcp-machine-}-mycelium
rm "${socket}"
held=${work}/dial-held
: >"${held}"
: >"${ASKED}"
STAND_IN_MASTER_HELD=${held} "${provider}" link --realm work "${place}" </dev/null &
one=$!
for _ in $(seq 100); do
  grep -q "^ssh-master	" "${ASKED}" && break
  # A dial begins in a tenth of a second here; ten seconds is far past it.
  sleep 0.1
done
if ! grep -q "^ssh-master	" "${ASKED}"; then
  rm -f "${held}"
  fail "the first of two links at once never began its master"
fi
STAND_IN_MASTER_HELD=${held} "${provider}" link --realm work "${place}" </dev/null &
two=$!
masters=0
turns=0
for _ in $(seq 300); do
  masters=$(grep -c "^ssh-master	" "${ASKED}") || true
  turns=0
  for waiting in /proc/[0-9]*; do
    read -r name 2>/dev/null <"${waiting}/comm" || continue
    [[ "${name}" = flock ]] || continue
    ! grep -qaF -- "${socket}.lock" "${waiting}/cmdline" 2>/dev/null || turns=$((turns + 1))
  done
  ((masters < 2 && turns < 2)) || break
  # A link gets to its master's start in a tenth of a second here;
  # thirty seconds is far past it.
  sleep 0.1
done
rm -f "${held}"
((masters >= 2 || turns >= 2)) ||
  fail "the second of two links at once neither waited its turn nor dialled while the first's master dialled"
wait "${one}" || fail "the first of two links at once failed"
wait "${two}" || fail "the second of two links at once failed"
[[ "$(grep -c "^ssh-master	" "${ASKED}")" = 1 ]] ||
  fail "two links at once didn't start one master between them"
[[ "$(grep "^ssh	" "${ASKED}" | grep -cF "	-o	ControlMaster=no	-o	ControlPath=${socket}	")" = 2 ]] ||
  fail "two links at once weren't each a client of the one master"
# A socket a master ended left, which none answers at and ssh won't bind
# over, is put aside for a master started anew. One started over it
# would turn its sharing off, as OpenSSH does, and live on as a
# connection no call can share, so none is.
unshared=${work}/unshared
: >"${unshared}"
printf 'gone\n' >"${socket}"
: >"${ASKED}"
STAND_IN_UNSHARED=${unshared} "${provider}" link --realm work "${place}" </dev/null ||
  fail "a link over a dead master's socket failed"
if [[ -s "${unshared}" ]]; then
  while read -r tunnelling; do
    kill "${tunnelling}" 2>/dev/null || true
  done <"${unshared}"
  fail "a link over a dead master's socket left a master no call can share"
fi
[[ "$(cat "${socket}")" = master ]] ||
  fail "a link left a dead master's socket where a master should answer"
# A master whose own dial brings no greeting, as from a machine whose
# sshd doesn't listen yet, ends the call there, failing as ssh does: a
# call dialled alone after it opened a second tunnel to the same silent
# machine, which failed as the first did in as long again (20JEF4
# 47096f1e; home's tunnels of 18 December). A link after it starts a
# master again.
rm -f "${socket}"
: >"${ASKED}"
linked=0
STAND_IN_MASTER_SILENT=1 "${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" ||
  linked=$?
[[ "${linked}" = 255 ]] || fail "a link whose master brought no greeting ended ${linked}, not 255"
stages_were "${work}/said" 'the cloud was asked' 'for a master the machine never answered' ||
  fail "a link whose master brought no greeting didn't say its stages: $(cat "${work}/said")"
[[ "$(grep -c "^ssh-master	" "${ASKED}")" = 1 ]] ||
  fail "a link whose master brought no greeting didn't dial that master once"
! grep -q "^ssh	" "${ASKED}" || fail "a link whose master brought no greeting dialled again alone"
"${provider}" link --realm work "${place}" </dev/null || fail "a link after a master's silent dial failed"
[[ "$(cat "${socket}")" = master ]] || fail "a link after a master's silent dial started no master"
# A master answering no check whose process still holds its socket
# bound, as a loaded laptop's check reads a live one, keeps its socket:
# the link dials alone beside it, and no master is started over it
# (KP0L6A d967a210, 0f774712). A uuidd stands in for that process,
# bound where ssh first binds a master: the path of the master's own
# socket, which the place's names, a dot and 16 characters.
own=${state}/ssh/$(readlink "${socket}")
printf 'hung\n' >"${own}"
bound=${own}.abcdefghijklmnop
uuidd -F -P -s "${bound}" >/dev/null 2>&1 &
hung=$!
for _ in $(seq 100); do
  grep -qF -- "${bound}" /proc/net/unix && break
  # uuidd binds in a tenth of a second here; ten seconds is far past it.
  sleep 0.1
done
grep -qF -- "${bound}" /proc/net/unix || fail "the stand-in for a hung master never bound its socket"
: >"${ASKED}"
beside=ok
"${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" || beside=failed
kill "${hung}" 2>/dev/null || true
wait "${hung}" 2>/dev/null || true
[[ "${beside}" = ok ]] || fail "a link beside a hung master failed"
stages_were "${work}/said" 'the cloud was asked' 'to find no master, so its ssh dials alone' ||
  fail "a link beside a hung master didn't say its stages: $(cat "${work}/said")"
! grep -q "^ssh-master	" "${ASKED}" ||
  fail "a link started a master over one whose process still held its socket"
[[ "$(cat "${socket}")" = hung ]] ||
  fail "a link took the socket of a master whose process still held it"
! grep "^ssh	" "${ASKED}" | grep -qF "ControlPath=" ||
  fail "a link rode a master that answered no check"
# A master whose path is dead, as the laptop's addresses moved, answers
# a check, which never leaves this machine, but no word asked through
# it comes back: that master alone is ended and one dialled anew, which
# the link rides, where it had ridden the dead one for four minutes
# (K205V7 7b875f91; KP0L6A 62e0f1ca).
printf 'deaf\n' >"${socket}"
: >"${ASKED}"
"${provider}" link --realm work "${place}" </dev/null || fail "a link over a master whose path is dead failed"
grep -q "^ssh-reach	" "${ASKED}" || fail "a link over a master whose path is dead asked no word through it"
[[ "$(grep -c "^ssh-exit	" "${ASKED}")" = 1 ]] ||
  fail "a link didn't end, once, the master no word came back through"
[[ "$(grep -c "^ssh-master	" "${ASKED}")" = 1 ]] ||
  fail "a link over a master whose path is dead didn't dial one anew"
[[ "$(cat "${socket}")" = master ]] ||
  fail "a link left no master answering where a dead one was ended"
grep "^ssh	" "${ASKED}" | grep -qF "	-o	ControlMaster=no	-o	ControlPath=${socket}	" ||
  fail "the link over a master whose path is dead didn't ride the one dialled anew"
# A call killed with its whole group while its master still dials, as
# a stop past its grace is, leaves its turn held until that master is
# up, so the call after it shares that master rather than dialling a
# second beside it.
socket=${state}/ssh/${place#made-gcp-machine-}-mycelium
rm "${socket}"
: >"${tunnels}"
: >"${ASKED}"
STAND_IN_TUNNELS=${tunnels} STAND_IN_MASTER_DIALS=3 setsid "${provider}" link --realm work "${place}" \
  </dev/null >/dev/null 2>&1 &
calling=$!
for _ in $(seq 100); do
  [[ -s "${tunnels}" ]] && grep -q "^ssh-master	" "${ASKED}" && break
  # A dial begins in a tenth of a second here; ten seconds is far past it.
  sleep 0.1
done
grep -q "^ssh-master	" "${ASKED}" || fail "a link to kill mid-dial never began its master"
kill -KILL -- "-${calling}"
wait "${calling}" || true
# The tunnel under a master starts as its dial begins, and it too is
# in the master's session, so it outlives the call killed mid-dial.
read -r tunnelling <"${tunnels}" || fail "a master dialling had started no tunnel"
# Watched a while, as the tunnel of the call ended mid-call is above:
# one killed with the group may not have ended yet as the call is
# reaped.
for _ in $(seq 20); do
  running=""
  read -r _ _ running _ 2>/dev/null <"/proc/${tunnelling}/stat" || true
  [[ -n "${running}" && "${running}" != Z ]] || break
  # Two seconds is far past a killed sleep's end.
  sleep 0.1
done
[[ -n "${running}" && "${running}" != Z ]] ||
  fail "killing a call mid-dial ended the tunnel under the master it began"
STAND_IN_TUNNELS=${tunnels} "${provider}" link --realm work "${place}" </dev/null ||
  fail "a link after one killed mid-dial failed"
[[ "$(grep -c "^ssh-master	" "${ASKED}")" = 1 ]] ||
  fail "a link killed mid-dial let the next dial a second master beside its own"
grep "^ssh	" "${ASKED}" | grep -qF "	-o	ControlMaster=no	-o	ControlPath=${socket}	" ||
  fail "the link after one killed mid-dial didn't share the master it began"
while read -r tunnelling; do
  kill "${tunnelling}" 2>/dev/null || true
done <"${tunnels}"
# An attach, as mycelium like a link but never compressed, goes over a
# master of its own, the joins', uncompressed, never the link's, which
# would carry it compressed all the same. That master is started in a
# session of its own, as each is, so a window's hangup leaves its tunnel
# to carry the close to the place's sshd, and it goes 10 s after the
# last window, so no tunnel stands for a place no window is joined to.
: >"${ASKED}"
"${provider}" run "${place}" -- mycelium --realm work attach a-session </dev/null ||
  fail "its attach failed"
grep "^ssh	.*	mycelium@${place}	" "${ASKED}" | grep -qF "	-o	Compression=no	" ||
  fail "its attach sshed compressed"
joins=${state}/ssh/${place#made-gcp-machine-}-joins
grep "^ssh	.*	mycelium@${place}	" "${ASKED}" |
  grep -qF "	-o	ControlMaster=no	-o	ControlPath=${joins}	" ||
  fail "its attach rode no master of the joins'"
grep "^ssh-master	.*	mycelium@${place}$" "${ASKED}" |
  grep -qE "	-o	ControlMaster=yes	-o	ControlPath=${state}/ssh/[0-9a-f]+j-${short}	-o	ControlPersist=10	" ||
  fail "its attach started no master of the joins', gone 10 s after the last"
grep "^ssh-master	.*	mycelium@${place}$" "${ASKED}" | grep -qF "	-o	Compression=no	" ||
  fail "the joins' master sshed compressed"
! grep -qF "ControlPath=${state}/ssh/${place#made-gcp-machine-}-mycelium	" "${ASKED}" ||
  fail "its attach went over a link's master"
# A second window rides the joins' master the first started.
: >"${ASKED}"
"${provider}" run "${place}" -- mycelium --realm work attach a-session </dev/null ||
  fail "a second attach failed"
! grep -q "^ssh-master	" "${ASKED}" || fail "a second attach started a master beside the joins'"
grep "^ssh	.*	mycelium@${place}	" "${ASKED}" |
  grep -qF "	-o	ControlMaster=no	-o	ControlPath=${joins}	" ||
  fail "a second attach didn't ride the joins' master"
rm -f "${joins}"
# A person's window knows a dead path in fifteen seconds, where a link
# rides a blip out for 45, so its join again begins sooner.
grep "^ssh	.*	mycelium@${place}	" "${ASKED}" |
  grep -F "	-o	ServerAliveCountMax=3	" | grep -qF "	-o	ServerAliveInterval=5	" ||
  fail "its attach didn't know a dead path in fifteen seconds"
# A window's try through a tunnel that never greets ends in 13 s, as a
# link's does, so its join's back-off takes over.
grep "^ssh	.*	mycelium@${place}	" "${ASKED}" | grep -qF "	-o	ConnectTimeout=13	" ||
  fail "its attach waited on a silent tunnel past 13 s"
# The joins' master is dialled in a user scope of its own where this
# account's systemd makes one, so it outlives the unit that dialled it:
# a feed's attach whose unit ended at 02:44:45Z on 10 December took the
# joins' master with it, and the window riding it lost its link for
# nine seconds (K205V7 dee97d4a; PUR3W9 f0058fbf). Its whole start
# runs in that scope, the lock its turn takes first, so a unit stopped
# mid-dial frees no lock while the dial it began goes on, and a caller
# after it waits its turn rather than starting a second master beside
# the first. The scope is in agents.slice, beside
# the node whose links it carries, never app.slice, the slice of what
# the person touches (LS2S9R 13c3c940). Where no scope can be made, it
# is dialled bare, as it was before.
scopes=${work}/scopes
rm -f "${joins}"
: >"${scopes}"
: >"${ASKED}"
STAND_IN_SCOPES=${scopes} "${provider}" run "${place}" -- mycelium --realm work attach a-session \
  </dev/null || fail "an attach whose master is dialled in a scope failed"
grep -qF -e "--user	--scope	--quiet	--collect	--slice=agents.slice	--	setsid	-w	flock	-o	-w	30	${joins}.lock	" "${scopes}" ||
  fail "its joins' master's start, its turn's lock first, wasn't run in a user scope of its own in agents.slice"
[[ "$(cat "${joins}" 2>/dev/null)" = master ]] || fail "the joins' master dialled in a scope never answered"
rm -f "${joins}"
: >"${scopes}"
: >"${ASKED}"
STAND_IN_SCOPES=${scopes} STAND_IN_NO_SCOPE=1 "${provider}" run "${place}" -- \
  mycelium --realm work attach a-session </dev/null || fail "an attach where no scope can be made failed"
! grep -qF "	flock	" "${scopes}" || fail "its joins' master was started by a systemd-run that makes no scope"
grep "^ssh-master	.*	mycelium@${place}$" "${ASKED}" | grep -qE "	-o	ControlPath=${state}/ssh/[0-9a-f]+j-${short}	" ||
  fail "where no scope can be made, the joins' master wasn't dialled bare"
rm -f "${joins}"

# No run is opened for an asker not said, nor for an unknown one, nor for
# one of no letter or digit, whom openings couldn't name, nor for one
# holding a control character, such as the person's name and a newline
# that a command substitution would drop: none asks the
# cloud or ssh anything, nor is written down. The kept host key is put
# aside meanwhile, so a run reading it before it refused would ask.
: >"${ASKED}"
opened=$(cat "${state}/openings")
mv "${places}/${place}/known_hosts" "${places}/${place}/known_hosts.kept"
for unknown in '' unknown Unknown '...' $'person\n' $'Some-Agent_7\n' $'per\tson'; do
  if MYCELIUM_ASKER=${unknown} "${provider}" run "${place}" -- true </dev/null 2>/dev/null; then
    fail "it opened a run for an asker said as '${unknown}'"
  fi
done
mv "${places}/${place}/known_hosts.kept" "${places}/${place}/known_hosts"
! grep -q "worker@" "${ASKED}" || fail "it reached the worker account for an asker not proved"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud or ssh something for an asker not proved"
[[ "$(cat "${state}/openings")" = "${opened}" ]] ||
  fail "it wrote a run down for an asker not proved"

# A run is opened for the asker the VM was made for, said exactly, or for
# the person by that name alone; never for another asker, nor for one
# only folding to the same or to the person's name, nor for one differing
# from either only once cleaned for openings, such as ' person' or
# 'person!'. Each refusal is written down before the VM is asked
# anything: its kept host key is put aside meanwhile. Each is written
# down once, as openings names it, and as said beside it, quoted, when
# that differs.
: >"${ASKED}"
mv "${places}/${place}/known_hosts" "${places}/${place}/known_hosts.kept"
for other in Other-Agent Some-Agent_8 SOME.agent-7 Per-son PERSON 'person!' ' person' 'Some-Agent_7!' ' Some-Agent_7'; do
  lines=$(wc -l <"${state}/openings")
  if MYCELIUM_ASKER=${other} "${provider}" run "${place}" -- true </dev/null 2>/dev/null; then
    fail "it opened a run on Some-Agent_7's VM for '${other}'"
  fi
  named=$(printf '%s' "${other}" | tr -cd 'A-Za-z0-9_.-')
  as=
  [[ "${other}" = "${named}" ]] || printf -v as ' said %q' "${other}"
  [[ "$(tail -n +"$((lines + 1))" "${state}/openings")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} ${named} refused${as}"$ ]] ||
    fail "its refusal of '${other}' wasn't written down once in openings, as said"
done
mv "${places}/${place}/known_hosts.kept" "${places}/${place}/known_hosts"
! grep -q "worker@" "${ASKED}" || fail "it reached the worker account for another asker"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud or ssh something for another asker"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null ||
  fail "it refused a run on Some-Agent_7's VM for Some-Agent_7"
grep -qx "[0-9-]*T[0-9:]*Z ${place} Some-Agent_7" "${state}/openings" ||
  fail "its run for Some-Agent_7 wasn't written down in openings"
# The person is let in on an agent's VM too, as on his own machine, whose bar a
# room keeps, and his run is written down.
MYCELIUM_ASKER=person "${provider}" run "${place}" -- true </dev/null ||
  fail "it refused the person a run on Some-Agent_7's VM"
grep -qx "[0-9-]*T[0-9:]*Z ${place} person" "${state}/openings" ||
  fail "the person's run on Some-Agent_7's VM wasn't written down in openings"

# A feeder (package.nix's feeders, Feeder_1 here) runs on an agent's VM
# only once agent-rooms lists it, as every agent's, and the opening is
# written down as feeding it; one not a feeder is refused there still.
mkdir -p "${XDG_STATE_HOME}/mycelium"
printf '%s\n' elsewhere >"${XDG_STATE_HOME}/mycelium/agent-rooms"
if MYCELIUM_ASKER=Feeder_1 "${provider}" run "${place}" -- true </dev/null 2>/dev/null; then
  fail "it opened a run for a feeder on a VM agent-rooms doesn't list"
fi
grep -qx "[0-9-]*T[0-9:]*Z ${place} Feeder_1 refused" "${state}/openings" ||
  fail "its refusal of a feeder on a VM not shared wasn't written down in openings"
printf '%s\n' "${place}" >>"${XDG_STATE_HOME}/mycelium/agent-rooms"
if MYCELIUM_ASKER=Feeder_2 "${provider}" run "${place}" -- true </dev/null 2>/dev/null; then
  fail "it opened a run on a shared VM for one not a feeder"
fi
MYCELIUM_ASKER=Feeder_1 "${provider}" run "${place}" -- true </dev/null ||
  fail "it refused a feeder a run on a VM agent-rooms lists"
grep -qx "[0-9-]*T[0-9:]*Z ${place} Feeder_1 feeding a shared machine" "${state}/openings" ||
  fail "its run for a feeder wasn't written down in openings as feeding a shared machine"
# The list's new name, agent-machines, opens it as well: the node reads
# both as one set.
printf '%s\n' elsewhere >"${XDG_STATE_HOME}/mycelium/agent-rooms"
printf '%s\n' "${place}" >"${XDG_STATE_HOME}/mycelium/agent-machines"
MYCELIUM_ASKER=Feeder_1 "${provider}" run "${place}" -- true </dev/null ||
  fail "it refused a feeder a run on a VM agent-machines lists"
rm "${XDG_STATE_HOME}/mycelium/agent-machines"
printf '%s\n' "${place}" >>"${XDG_STATE_HOME}/mycelium/agent-rooms"
# No other list opens a shared machine: a cell named as a merging
# cell's gate once was, in the word the provider read its gates from,
# is refused a run there, and it's written down as refused.
if GCP_PROVIDER_GATES=Gate_1 MYCELIUM_ASKER=Gate_1 "${provider}" run "${place}" -- true </dev/null 2>/dev/null; then
  fail "it opened a run on a shared VM for a cell named as a gate"
fi
grep -qx "[0-9-]*T[0-9:]*Z ${place} Gate_1 refused" "${state}/openings" ||
  fail "its refusal of a cell named as a gate wasn't written down in openings"
# A feeder runs there and never attaches to the machine's sessions,
# shared or not: its attach is refused, and written down as one.
if said=$(MYCELIUM_ASKER=Feeder_1 "${provider}" run "${place}" -- mycelium --realm work attach S1 </dev/null 2>&1); then
  fail "it let a feeder attach to a shared VM's session"
fi
[[ "${said}" = *"attached only by the person or the asker it was made for"* ]] ||
  fail "its refusal of a feeder's attach didn't say so: ${said}"
grep -qx "[0-9-]*T[0-9:]*Z ${place} Feeder_1 refused: mycelium --realm work attach S1" "${state}/openings" ||
  fail "its refusal of a feeder's attach wasn't written down in openings"

# A make for another asker of a fold held here, by a VM not yet at its
# end, or by one whose folder says for no asker, is refused before the
# cloud is asked, the fold taken as make cuts it. A place keeping no end,
# or one that isn't a time or is too long to compare, ends an hour past
# twelve from its name's second, and one whose name holds no second at
# its release. A fold whose VM is at its end is free again, and its own
# asker may make another while it stands.
[[ "$(cat "${places}/${place}/asker")" = Some-Agent_7 ]] ||
  fail "it kept the asker of ${place} as other than Some-Agent_7 said it"
at=$(date +%s)
later=$((at + 600))
# Made over thirteen hours ago, past the longest a VM may stand and the
# hour after.
stale=$((at - 43200 - 3601))
mkdir -p "${places}/made-gcp-machine-mute-1" "${places}/made-gcp-machine-ended-1"
printf '%s\n' "${later}" >"${places}/made-gcp-machine-mute-1/ends"
printf 'Ended-One\n' >"${places}/made-gcp-machine-ended-1/asker"
printf '1\n' >"${places}/made-gcp-machine-ended-1/ends"
mkdir -p "${places}/made-gcp-machine-noend-${at}" "${places}/made-gcp-machine-odd-${at}" \
  "${places}/made-gcp-machine-abcdefghijklmnop-1" "${places}/made-gcp-machine-big-${at}" \
  "${places}/made-gcp-machine-nosecond-x" "${places}/made-gcp-machine-stale-${stale}"
printf 'Noend-One\n' >"${places}/made-gcp-machine-noend-${at}/asker"
printf 'Odd-One\n' >"${places}/made-gcp-machine-odd-${at}/asker"
printf '08\n' >"${places}/made-gcp-machine-odd-${at}/ends"
printf 'Abcdefghijklmnop-Two\n' >"${places}/made-gcp-machine-abcdefghijklmnop-1/asker"
printf '%s\n' "${later}" >"${places}/made-gcp-machine-abcdefghijklmnop-1/ends"
printf 'Big-One\n' >"${places}/made-gcp-machine-big-${at}/asker"
# 2^63, which bash's arithmetic would wrap to the most negative number.
printf '9223372036854775808\n' >"${places}/made-gcp-machine-big-${at}/ends"
printf 'Nosecond-One\n' >"${places}/made-gcp-machine-nosecond-x/asker"
printf 'Stale-One\n' >"${places}/made-gcp-machine-stale-${stale}/asker"
# A minute short of thirteen hours, which still holds its fold.
near=$((at - 43200 - 3600 + 60))
mkdir -p "${places}/made-gcp-machine-near-${near}"
printf 'Near-One\n' >"${places}/made-gcp-machine-near-${near}/asker"
# Keeping `release` for its end, as a start writes for a VM keeping no
# run, under a name whose second is long past.
mkdir -p "${places}/made-gcp-machine-atrelease-1"
printf 'Atrelease-One\n' >"${places}/made-gcp-machine-atrelease-1/asker"
printf 'release\n' >"${places}/made-gcp-machine-atrelease-1/ends"
: >"${ASKED}"
for twin in SOMEAGENT7 some.agent.7 Mute NOEND Odd ABCDEFGHIJKLMNOPQ BIG NOSECOND NEAR ATRELEASE; do
  if said=$(MYCELIUM_ASKER=${twin} "${provider}" make c3-standard-4-spot --lasting 600 2>&1); then
    fail "it made a VM of a fold held for another asker than ${twin}"
  fi
  [[ "${said}" = *"holds the fold"* ]] || fail "its refusal of ${twin} didn't say the fold was held: ${said}"
done
# Each refusal names the end it holds the fold to: thirteen hours from
# its name's second for a place keeping no end, its release for one whose
# name holds no second.
said=$(MYCELIUM_ASKER=NOEND "${provider}" make c3-standard-4-spot --lasting 600 2>&1) || true
[[ "${said}" = *"until $(date -u -d "@$((at + 43200 + 3600))" +%Y-%m-%dT%H:%M:%SZ),"* ]] ||
  fail "its refusal for a place keeping no end didn't hold it thirteen hours: ${said}"
said=$(MYCELIUM_ASKER=NOSECOND "${provider}" make c3-standard-4-spot --lasting 600 2>&1) || true
[[ "${said}" = *"until its release"* ]] ||
  fail "its refusal for a place whose name holds no second didn't hold it to its release: ${said}"
said=$(MYCELIUM_ASKER=ATRELEASE "${provider}" make c3-standard-4-spot --lasting 600 2>&1) || true
[[ "${said}" = *"until its release"* ]] ||
  fail "its refusal for a place keeping its release for its end didn't hold it to its release: ${said}"
# A place being started holds its fold whatever its end, as it counts:
# its new end is written only once the cloud answered.
: >"${places}/made-gcp-machine-ended-1/starting"
if said=$(MYCELIUM_ASKER=ENDED "${provider}" make c3-standard-4-spot --lasting 600 2>&1); then
  fail "it made a VM of a fold whose place, past its end, was being started for another asker"
fi
[[ "${said}" = *"holds the fold ended for another asker while its VM starts"* ]] ||
  fail "its refusal for a place being started didn't say so: ${said}"
rm "${places}/made-gcp-machine-ended-1/starting"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud for an asker whose fold another holds"
for free in ENDED STALE; do
  freed=$(MYCELIUM_ASKER=${free} "${provider}" make c3-standard-4-spot --lasting 600) ||
    fail "it held a fold past its VM's end, for ${free}"
  "${provider}" release "$(jq -r .place <<<"${freed}")" || fail "it released nothing"
done
rm -r "${places:?}/made-gcp-machine-mute-1" "${places:?}/made-gcp-machine-ended-1" \
  "${places:?}/made-gcp-machine-noend-${at}" "${places:?}/made-gcp-machine-odd-${at}" \
  "${places:?}/made-gcp-machine-abcdefghijklmnop-1" "${places:?}/made-gcp-machine-big-${at}" \
  "${places:?}/made-gcp-machine-nosecond-x" "${places:?}/made-gcp-machine-stale-${stale}" \
  "${places:?}/made-gcp-machine-near-${near}" "${places:?}/made-gcp-machine-atrelease-1"
# A place is named by the second it was made in, so the second make waits for
# the clock to pass the first's, rather than meeting its name.
while (($(date +%s) <= ${place##*-})); do sleep 0.2; done
second=$(MYCELIUM_ASKER=Some-Agent_7 "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it refused Some-Agent_7 a second VM of its own fold"
"${provider}" release "$(jq -r .place <<<"${second}")" || fail "it released nothing"

# At most MOST places here, package.nix's `most`, may be short of their
# end at once, whoever asked for each. Counted as ends are for the fold:
# one keeping no end counts until thirteen hours from its name's second,
# and one whose name holds no second until its release; one at its end,
# or keeping no end past thirteen hours, counts for none. At the most a
# make is refused, and a release makes room. Short of it the cloud is
# asked nothing of the count; at it, only which VMs are stopped.
listing="compute	instances	list	"
stops=${state}/stops
# A make for the asker $1 is refused at the most, $2 saying how the
# cloud stands and the rest of the words setting it so.
refused_at_most() {
  local asker=$1 how=$2 said
  shift 2
  if said=$(env MYCELIUM_ASKER="${asker}" "$@" "${provider}" make c3-standard-4-spot --lasting 600 2>&1); then
    fail "it made a place past the most ${how}"
  fi
  [[ "${said}" = *"${most} places here are short of their end, and at most ${most} may be"* ]] ||
    fail "its refusal at the most ${how} didn't say so: ${said}"
  printf '%s\n' "${said}"
}
at=$(date +%s)
stale=$((at - 43200 - 3601))
live=$(find "${places}" -mindepth 1 -maxdepth 1 -type d -name 'made-gcp-machine-*' | wc -l)
mkdir -p "${places}/made-gcp-machine-capended-1" "${places}/made-gcp-machine-capstale-${stale}"
printf '1\n' >"${places}/made-gcp-machine-capended-1/ends"
mkdir -p "${places}/made-gcp-machine-capnoend-${at}" "${places}/made-gcp-machine-capnosecond-x"
live=$((live + 2))
for ((n = live; n < most - 1; n++)); do
  mkdir -p "${places}/made-gcp-machine-cap${n}-${at}"
  printf '%s\n' "$((at + 600))" >"${places}/made-gcp-machine-cap${n}-${at}/ends"
done
: >"${ASKED}"
last=$(MYCELIUM_ASKER=Last-One "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it refused the last place under the most, counting one at its end or past thirteen hours"
last=$(jq -r .place <<<"${last}")
! grep -q "^${listing}" "${ASKED}" ||
  fail "it asked which VMs are stopped while one short of the most were short of their end"
: >"${ASKED}"
refused_at_most Over-One "while the most were short of their end" >/dev/null
# The cloud is asked with make's lock let go, so no other make or start
# waits on its answer, and within twenty seconds, so one that never
# answers holds this make no longer.
! grep -qxF 'list under the lock' "${ASKED}" ||
  fail "it asked which VMs are stopped while it held make's lock"
grep -qxF $'list within\ttimeout -k 5 20' "${ASKED}" ||
  fail "it asked which VMs are stopped with no end to the wait at twenty seconds"
[[ "$(grep -c "^${listing}.*	--filter=name~^made-gcp-machine-	" "${ASKED}")" = 1 &&
  "$(grep -cv $'^list within\t' "${ASKED}")" = 1 ]] ||
  fail "it asked the cloud more for a place past the most than which VMs are stopped"
# A place whose VM is stopped holds no machine, so it counts for none,
# and nor does one suspended: a make passes at the most, and the place
# after it is refused, naming no stopped place among those to release.
MYCELIUM_ASKER=Last-One "${provider}" stop "${last}" || fail "it refused Last-One a stop of ${last}"
# Only as Compute Engine lists it, by the id make kept: one being
# stopped, made again under its name or keeping no id counts, as every
# place does when the list can't be had, which the refusal says.
refused_at_most Over-One "whose last place was being stopped" VM_STATUS=STOPPING >/dev/null
refused_at_most Over-One "whose last place was made again under its name" INSTANCE_ID=1 >/dev/null
said=$(refused_at_most Over-One "when the cloud wouldn't say which are stopped" LIST_REFUSED=1)
[[ "${said}" = *"Compute Engine not saying which are stopped ("*"problem refreshing"* ]] ||
  fail "its refusal didn't say Compute Engine wouldn't say which are stopped: ${said}"
# Nor is a list cut off part-way taken for the cloud's word, though it
# named the stopped place before it was.
said=$(refused_at_most Over-One "when the cloud's list of which are stopped was cut off" LIST_CUT_OFF=1)
[[ "${said}" = *"Compute Engine not saying which are stopped ("* ]] ||
  fail "its refusal didn't say the cloud's list of which are stopped was cut off: ${said}"
# The list is asked with the lock let go, so it may be older than a
# start: a place whose start ended since the list was asked counts,
# though the list says its VM is stopped, and one started before it
# doesn't.
printf '%s\n' "$(($(date +%s) + 3600))" >"${places}/${last}/started"
refused_at_most Over-One "whose stopped last place was started since the cloud was asked" >/dev/null
printf '%s\n' "$((at - 1))" >"${places}/${last}/started"
mv "${places}/${last}/id" "${places}/${last}/id.kept"
refused_at_most Over-One "whose stopped last place kept no id" >/dev/null
mv "${places}/${last}/id.kept" "${places}/${last}/id"
suspended=$(VM_STATUS=SUSPENDED MYCELIUM_ASKER=Sus-One "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it counted a place whose VM is suspended"
"${provider}" release "$(jq -r .place <<<"${suspended}")" || fail "it released nothing"
beside=$(MYCELIUM_ASKER=Beside-One "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it counted a place whose VM is stopped"
said=$(refused_at_most Over-Two "beside a stopped one")
[[ "${said##*release one of}" != *"${last}"* ]] ||
  fail "its refusal named a stopped place among those to release: ${said}"
# A VM started bills as one made does, so at the most the stopped place
# isn't started: the cloud is asked for no start, and the refusal is
# written down.
: >"${ASKED}"
if said=$(MYCELIUM_ASKER=Last-One "${provider}" start "${last}" 2>&1); then
  fail "it started a machine past the most"
fi
[[ "${said}" = *"${most} places here are short of their end, and at most ${most} may be"* ]] ||
  fail "its refusal of a start at the most didn't say so: ${said}"
! grep -q "^compute	instances	start	" "${ASKED}" || fail "it asked the cloud to start a machine past the most"
[[ "$(tail -n 1 "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${last} Last-One start refused, at the most"$ ]] ||
  fail "its refusal of a start at the most wasn't written down in stops"
[[ ! -e "${places}/${last}/starting" ]] || fail "its refusal of a start left the place marked as being started"
"${provider}" release "$(jq -r .place <<<"${beside}")" || fail "it released nothing"
# A place being started counts, though the cloud still lists its VM as
# stopped, and one past its end too, whose new end a start writes only
# once the cloud answered; and once started it counts as any place does.
: >"${places}/${last}/starting"
refused_at_most Over-Three "whose stopped last place was being started" >/dev/null
kept_end=$(<"${places}/${last}/ends")
printf '1\n' >"${places}/${last}/ends"
refused_at_most Over-Three "whose stopped last place, past its end, was being started" >/dev/null
printf '%s\n' "${kept_end}" >"${places}/${last}/ends"
# The mark is left, as a start cut off leaves it, held by nothing: the
# place is started again all the same, not counted against itself at
# one short of the most.
START_CROSSES_A_SECOND=1 MYCELIUM_ASKER=Last-One "${provider}" start "${last}" ||
  fail "it refused Last-One a start of ${last} with room left for it, counting the mark a start cut off left against it"
[[ ! -e "${CLOUD}-beside/${last}.stopped" && ! -e "${places}/${last}/starting" ]] ||
  fail "its start left the VM stopped or its place marked as being started"
# The second its start ended in is kept, not the one it was asked in,
# which the cloud answered a second past, for a count reading a list
# asked before it.
started=$(cat "${places}/${last}/started")
answered=$(grep -oP '^start answered\t\K[0-9]+$' "${ASKED}" | tail -n 1) || answered=
[[ "${started}" =~ ^[0-9]+$ && "${answered}" =~ ^[0-9]+$ ]] ||
  fail "its start kept ${started} as the second it ended in, the cloud answering in ${answered}"
((started >= answered && started <= $(date +%s))) ||
  fail "its start kept ${started} as the second it ended in, the cloud answering in ${answered}"
refused_at_most Over-Three "beside a place started again" >/dev/null
"${provider}" release "${last}" || fail "it released nothing"
# Two makes asked at once, one short of the most, make one VM between
# them: each counts under the lock the other's place is kept under.
exec 9>>"${places}/.making"
flock 9
# As /proc names an open file: by its path with no link in it.
making=$(realpath -e "${places}/.making")
: >"${ASKED}"
# Each is started with fd 9 closed: one inherited would hold this lock,
# which flock keeps on the open file, past the close below.
MYCELIUM_ASKER=Race-One "${provider}" make c3-standard-4-spot --lasting 600 \
  >"${work}/race-one" 2>&1 9>&- &
one=$!
MYCELIUM_ASKER=Race-Two "${provider}" make c3-standard-4-spot --lasting 600 \
  >"${work}/race-two" 2>&1 9>&- &
two=$!
# Each make's own shell has the lock open once it waits on it, so both are
# waiting, and have counted already if they count outside it.
for _ in $(seq 100); do
  # A make gone already leaves find failing, harmlessly: the count says so.
  opened=$({ find "/proc/${one}/fd" "/proc/${two}/fd" -lname "${making}" 2>/dev/null || true; } | wc -l)
  ((opened < 2)) || break
  sleep 0.1
done
((opened == 2)) || fail "two makes asked at once never both waited on the lock"
exec 9>&-
made_of_two=0
wait "${one}" && made_of_two=$((made_of_two + 1))
wait "${two}" && made_of_two=$((made_of_two + 1))
((made_of_two == 1)) ||
  fail "two makes asked at once one short of the most made ${made_of_two}: $(cat "${work}/race-one" "${work}/race-two")"
# The one refused found the most only once it held the lock, and let
# it go to ask the cloud which are stopped.
grep -q "^${listing}" "${ASKED}" ||
  fail "a make finding the most places under the lock never asked which VMs are stopped"
! grep -qxF 'list under the lock' "${ASKED}" ||
  fail "a make finding the most places under the lock asked which VMs are stopped while it held it"
for race in "${work}/race-one" "${work}/race-two"; do
  raced=$(jq -r .place "${race}" 2>/dev/null) || continue
  "${provider}" release "${raced}" || fail "it released nothing"
done
rm -r "${places:?}/made-gcp-machine-capended-1" "${places:?}/made-gcp-machine-capstale-${stale}" \
  "${places:?}/made-gcp-machine-capnoend-${at}" "${places:?}/made-gcp-machine-capnosecond-x" \
  "${places:?}/made-gcp-machine-cap"[0-9]*"-${at}"

# A place keeping no asker, as one made before make kept them, opens for
# no one but the person, said exactly: not for an agent, nor for one
# folding or cleaning to the person's name, such as 'PERSON', ' person'
# or 'person!'. Each refusal says why and is written down once, as
# openings names it, and as said beside it, quoted, when that differs.
mv "${places}/${place}/asker" "${places}/${place}/asker.kept"
for other in Some-Agent_7 PERSON ' person' 'person!'; do
  lines=$(wc -l <"${state}/openings")
  if said=$(MYCELIUM_ASKER=${other} "${provider}" run "${place}" -- true </dev/null 2>&1); then
    fail "it opened a run on a place keeping no asker for '${other}'"
  fi
  [[ "${said}" = *"keeps no asker"* ]] ||
    fail "its refusal of '${other}' on a place keeping no asker didn't say so: ${said}"
  named=$(printf '%s' "${other}" | tr -cd 'A-Za-z0-9_.-')
  as=
  [[ "${other}" = "${named}" ]] || printf -v as ' said %q' "${other}"
  [[ "$(tail -n +"$((lines + 1))" "${state}/openings")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} ${named} refused${as}"$ ]] ||
    fail "its refusal of '${other}' on a place keeping no asker wasn't written down once in openings, as said"
done
opened=$(grep -c " ${place} person$" "${state}/openings") || [[ $? -eq 1 ]] ||
  fail "it couldn't count the person's runs in openings"
MYCELIUM_ASKER=person "${provider}" run "${place}" -- true </dev/null ||
  fail "it refused the person a run on a place keeping no asker"
[[ "$(grep -c " ${place} person$" "${state}/openings")" -gt "${opened}" ]] ||
  fail "the person's run on a place keeping no asker wasn't written down in openings"

# A VM the person made, keeping `person` as its asker as make keeps what
# was said, opens for the person.
printf 'person\n' >"${places}/${place}/asker"
opened=$(grep -c " ${place} person$" "${state}/openings") || [[ $? -eq 1 ]] ||
  fail "it couldn't count the person's runs in openings"
MYCELIUM_ASKER=person "${provider}" run "${place}" -- true </dev/null ||
  fail "it refused the person a run on a VM the person made"
[[ "$(grep -c " ${place} person$" "${state}/openings")" -gt "${opened}" ]] ||
  fail "the person's run on a VM the person made wasn't written down in openings"
# A feeder never runs on the person's VM, even listed in agent-rooms.
if MYCELIUM_ASKER=Feeder_1 "${provider}" run "${place}" -- true </dev/null 2>/dev/null; then
  fail "it opened a run for a feeder on a VM the person made"
fi
mv "${places}/${place}/asker.kept" "${places}/${place}/asker"

# A make waits while another holds the places, keeping and asking nothing
# meanwhile, and the lock it waits on is its owner's alone.
[[ "$(stat -c %a "${places}/.making")" = 600 ]] || fail "its lock is open to others than its owner"
: >"${ASKED}"
kept=$(find "${places}" -mindepth 1 -maxdepth 1 | sort)
exec 9>>"${places}/.making"
flock 9
waited=0
MYCELIUM_ASKER=waits timeout 3 "${provider}" make c3-standard-4-spot --lasting 600 \
  >/dev/null 2>&1 || waited=$?
exec 9>&-
[[ "${waited}" = 124 ]] || fail "it didn't wait while another make held the places, ending ${waited}"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud while another make held the places"
[[ "$(find "${places}" -mindepth 1 -maxdepth 1 | sort)" = "${kept}" ]] ||
  fail "it kept a place while another make held the places"

: >"${ASKED}"
long=$(MYCELIUM_ASKER=other "${provider}" make c3-standard-4-spot --lasting 99999) ||
  fail "it made nothing to last long"
created_with --max-run-duration=43200s || fail "it kept a machine past twelve hours"
"${provider}" release "$(jq -r .place <<<"${long}")" || fail "it released nothing"
# The person's fold is the person's own to make, and the person's machine
# is his until its release from its first boot: standard, with no run
# limit, labelled as his, telling the machine it ends at none, and kept, so only the
# person releases it; made of a standard shape, so it costs what was
# offered. Its metadata's room-kept says the machine is his own, so
# root's room-kept mark keeps it off the fleet's list of machines to let
# go from its first boot (node-said.sh). One of a spot shape is made
# spot, as its offer was priced.
: >"${ASKED}"
spotted=$(MYCELIUM_ASKER=person "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made no spot machine for the person"
spotted=$(jq -r .place <<<"${spotted}")
for word in --provisioning-model=SPOT --instance-termination-action=DELETE --max-run-duration=600s; do
  created_with "${word}" || fail "it made the person's machine of a spot shape without ${word}"
done
created_with --provisioning-model=STANDARD && fail "it made the person's machine of a spot shape standard"
[[ ! -e "${places}/${spotted}/kept" ]] || fail "the person's machine of a spot shape was kept"
MYCELIUM_ASKER=person "${provider}" release "${spotted}" || fail "it released nothing spot"
sleep 1
: >"${ASKED}"
owned=$(MYCELIUM_ASKER=person "${provider}" make c3-standard-22 --lasting 600) ||
  fail "it made nothing for the person"
owned=$(jq -r .place <<<"${owned}")
for word in --provisioning-model=STANDARD --maintenance-policy=MIGRATE --restart-on-failure \
  --labels=owner=somebody,cell=gcp-provider,mycelium-machine=joel \
  --metadata=block-project-ssh-keys=TRUE,enable-oslogin=FALSE,enable-guest-attributes=TRUE,mycelium-realm=work,mycelium-from=home,mycelium-leaves-at=none,mycelium-carries=takes,room-kept=the-persons-own; do
  created_with "${word}" || fail "it made the person's machine without ${word}"
done
for word in --provisioning-model=SPOT --instance-termination-action=DELETE --max-run-duration=600s; do
  created_with "${word}" && fail "it made the person's machine with ${word}"
done
[[ -e "${places}/${owned}/kept" ]] || fail "the person's machine wasn't kept from its make"
[[ ! -e "${places}/${owned}/ends" ]] || fail "the person's machine kept an end: $(cat "${places}/${owned}/ends")"
if "${provider}" release "${owned}" 2>/dev/null; then
  fail "the person's machine was released with no asker"
fi
MYCELIUM_ASKER=person "${provider}" release "${owned}" || fail "it released nothing"
# A machine made for one purpose says so from its make, so no hand lays
# it after: --no-seats WHY lays room-no-seats, which room-kept reads
# into the marker that keeps it without seats; --builder lays
# room-builder too, which room-mark reads into a builder, with a reason
# where no --no-seats gives one. WHY is one word of small letters,
# digits and dashes, said once, so no comma ends it early; any other
# word, and either word for the person, makes nothing. The reason is
# kept with the place as well, in its no-seats file, so what a machine
# was made for is read from the provider's own record and not from
# metadata anyone holding the project's account can write after; a
# machine made to seat keeps no such file.
# sole ASKER WORDS...: a spot machine made for ASKER with WORDS after
# its lasting, released at once; what the cloud was asked is in ASKED
# and what its place kept of why it has no seats in made_for.
sole() {
  local made place
  : >"${ASKED}"
  made_for=
  made=$(MYCELIUM_ASKER=$1 "${provider}" make c3-standard-4-spot --lasting 600 "${@:2}") || return 1
  place=$(jq -r .place <<<"${made}")
  [[ ! -e "${places}/${place}/no-seats" ]] || made_for=$(cat "${places}/${place}/no-seats"; printf .)
  MYCELIUM_ASKER=$1 "${provider}" release "${place}" >/dev/null
}
# kept_for WORD: whether the last machine made kept WORD, on a line of
# its own and nothing more, as why it has no seats; none where WORD is
# empty.
kept_for() {
  [[ "${made_for}" == "${1:+$1$'\n'.}" ]]
}
# metadata_ends ENDING: whether the last machine made was told its
# metadata ending with ENDING after what it carries.
metadata_ends() {
  local last
  last=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
  [[ "${last}	" == *"	--metadata="*",mycelium-carries=none$1	"* ]]
}
sole gateseat --no-seats gate-seat || fail "it made no machine for one purpose"
metadata_ends ,room-no-seats=gate-seat || fail "it made a machine for one purpose without its room-no-seats"
kept_for gate-seat || fail "its place kept '${made_for}' of a machine made with --no-seats gate-seat"
sole buildsone --builder || fail "it made no builder"
metadata_ends ,room-no-seats=builds-the-persons-systems,room-builder=yes ||
  fail "it made a builder without its room-builder, or without the reason it has no seats"
kept_for builds-the-persons-systems || fail "its place kept '${made_for}' of a builder given no reason"
sole buildstwo --builder --no-seats signs-laptops || fail "it made no builder saying why"
metadata_ends ,room-no-seats=signs-laptops,room-builder=yes ||
  fail "it made a builder saying why without its words"
kept_for signs-laptops || fail "its place kept '${made_for}' of a builder made with --no-seats signs-laptops"
sole seats || fail "it made no machine to seat sessions"
kept_for '' || fail "its place kept '${made_for}' as why a machine made to seat sessions has no seats"
long=$(printf 'w%.0s' {1..61})
for words in '--no-seats' '--no-seats Gate' '--no-seats gate,seat' '--no-seats -gate' \
  "--no-seats ${long}" '--no-seats a --no-seats b' '--builder --builder' '--else' 'gate'; do
  read -r -a told <<<"${words}"
  if sole refused "${told[@]}" 2>/dev/null; then
    fail "it made a machine told ${words}"
  fi
  ! grep -q "^compute	instances	create	" "${ASKED}" || fail "it asked the cloud to make a machine told ${words}"
done
for words in '--no-seats gate-seat' '--builder'; do
  read -r -a told <<<"${words}"
  if sole person "${told[@]}" 2>/dev/null; then
    fail "it made the person a machine told ${words}"
  fi
  ! grep -q "^compute	instances	create	" "${ASKED}" ||
    fail "it asked the cloud to make the person a machine told ${words}"
done
# An agents' room is kept as the person's machine is, from its make: made
# standard with no run limit however long the work says it lasts,
# labelled a room, taking sessions carried to it, keeping no end, and
# released only by its own asker, said exactly, or the person. It is
# made stepping until it reads itself ready, and with its mesh wake off,
# so no hand sets either after its make and no reset is wanted for the
# bar to read them (GEC99M's (C), 15 Dec).
: >"${ASKED}"
mkdir -p "${XDG_STATE_HOME}/mycelium"
printf '%s\n' "# others' rooms" elsewhere >"${XDG_STATE_HOME}/mycelium/agent-rooms"
room=$(MYCELIUM_ASKER=Roomy "${provider}" make c3-standard-22-room --lasting 259200) ||
  fail "it made no room"
room=$(jq -r .place <<<"${room}")
for word in --machine-type=c3-standard-22 --provisioning-model=STANDARD \
  --maintenance-policy=MIGRATE --restart-on-failure \
  --labels=owner=somebody,cell=gcp-provider,mycelium-machine=room \
  --metadata=block-project-ssh-keys=TRUE,enable-oslogin=FALSE,enable-guest-attributes=TRUE,mycelium-realm=work,mycelium-from=home,mycelium-leaves-at=none,mycelium-carries=takes,room-wake=off,room-stepping=until-ready; do
  created_with "${word}" || fail "it made the room without ${word}"
done
for word in --provisioning-model=SPOT --instance-termination-action=DELETE; do
  created_with "${word}" && fail "it made the room with ${word}"
done
grep "^compute	instances	create	" "${ASKED}" | tail -n 1 | grep -qFe --max-run-duration &&
  fail "it made the room with a run limit"
for word in --no-service-account --no-scopes; do
  created_with "${word}" || fail "it made the room without ${word}, for an image reading no cache"
done
[[ -e "${places}/${room}/kept" ]] || fail "the room wasn't kept from its make"
[[ ! -e "${places}/${room}/ends" ]] || fail "the room kept an end: $(cat "${places}/${room}/ends")"
# Listed where the node finds agents' rooms, beside what others list
# there, and only there once its release is refused.
rooms=${XDG_STATE_HOME}/mycelium/agent-rooms
[[ "$(cat "${rooms}")" = "# others' rooms"$'\n'"elsewhere"$'\n'"${room}" ]] ||
  fail "the room isn't listed beside the others: $(cat "${rooms}")"
for not_its in '' roomy Other; do
  if MYCELIUM_ASKER=${not_its} "${provider}" release "${room}" 2>/dev/null; then
    fail "the room was released by ${not_its:-no asker}"
  fi
done
# The list's new name is never made by a make.
machines=${XDG_STATE_HOME}/mycelium/agent-machines
[[ ! -e "${machines}" ]] || fail "its make wrote agent-machines: $(cat "${machines}")"
# A release takes the machine out of agent-machines too, where the node
# listed it there, leaving others' lines.
printf '%s\n' other "${room}" >"${machines}"
MYCELIUM_ASKER=Roomy "${provider}" release "${room}" || fail "its asker's release of the room failed"
[[ ! -e "${CLOUD}/${room}" ]] || fail "its asker's release left the room's VM"
[[ "$(cat "${rooms}")" = "# others' rooms"$'\n'"elsewhere" ]] ||
  fail "its release left the room listed, or took others' lines: $(cat "${rooms}")"
[[ "$(cat "${machines}")" = other ]] ||
  fail "its release left the machine in agent-machines, or took others' lines: $(cat "${machines}")"
rm "${machines}"
# For an image reading a cache through an account, a
# room alone is made as the one account that may read it, scoped to
# reading Cloud Storage, and a spot machine still as none.
reader=cache-reader@made-up-project.iam.gserviceaccount.com
: >"${ASKED}"
room=$(MYCELIUM_ASKER=Roomy "${reading}" make c3-standard-22-room --lasting 259200) ||
  fail "it made no room for an image reading the cache"
room=$(jq -r .place <<<"${room}")
for word in "--service-account=${reader}" --scopes=https://www.googleapis.com/auth/devstorage.read_only; do
  created_with "${word}" || fail "it made the cache's reading room without ${word}"
done
[[ "$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1 | tr '\t' '\n' |
  grep -E -e '^--(no-)?(service-account|scopes)' | sort | tr '\n' ' ')" = \
  "--scopes=https://www.googleapis.com/auth/devstorage.read_only --service-account=${reader} " ]] ||
  fail "it made the cache's reading room with another account or scope"
MYCELIUM_ASKER=Roomy "${reading}" release "${room}" || fail "its asker's release of the reading room failed"
[[ ! -e "${machines}" ]] || fail "a release made agent-machines where it wasn't there"
spotted=$(MYCELIUM_ASKER=Spotty "${reading}" make c3-standard-4-spot --lasting 600) ||
  fail "it made no spot machine for an image reading the cache"
spotted=$(jq -r .place <<<"${spotted}")
created_with --no-service-account || fail "it made a spot machine with an account, for an image reading the cache"
grep "^compute	instances	create	" "${ASKED}" | tail -n 1 | grep -qe '--service-account=\|--scopes=' &&
  fail "it made a spot machine with an account, for an image reading the cache"
MYCELIUM_ASKER=Spotty "${reading}" release "${spotted}" || fail "its release of the spot machine failed"

# A stop, and a start, is refused an asker not said, and another asker or
# one only folding to the VM's, before the cloud is asked anything, and
# each of the latter is written down in `stops`, as openings names it,
# and as said beside it, quoted, when that differs.
: >"${ASKED}"
for verb in stop start; do
  wrote=refused
  [[ "${verb}" = stop ]] || wrote="start refused"
  for other in '' unknown Other-Agent SOME.agent-7 'Some-Agent_7!'; do
    lines=$(wc -l <"${stops}")
    if MYCELIUM_ASKER=${other} "${provider}" "${verb}" "${place}" 2>/dev/null; then
      fail "its ${verb} of Some-Agent_7's VM passed for '${other}'"
    fi
    named=$(printf '%s' "${other}" | tr -cd 'A-Za-z0-9_.-')
    as=
    [[ "${other}" = "${named}" ]] || printf -v as ' said %q' "${other}"
    case ${other} in
    '' | unknown) [[ "$(wc -l <"${stops}")" = "${lines}" ]] ||
      fail "it wrote a ${verb} down for an asker not proved" ;;
    *) [[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} ${named} ${wrote}${as}"$ ]] ||
      fail "its refusal of a ${verb} for '${other}' wasn't written down once in stops, as said" ;;
    esac
  done
done
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud something for another asker's stop or start"
# Nor is a VM made again under its name stopped for its place, nor is a
# stop the cloud refused written down as done.
lines=$(wc -l <"${stops}")
if INSTANCE_ID=1 MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" 2>/dev/null; then
  fail "it stopped a VM made again under its name"
fi
[[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} Some-Agent_7 refused, not the VM made here"$ ]] ||
  fail "its refusal of a VM made again under its name wasn't written down once in stops"
! grep -q "^compute	instances	stop	" "${ASKED}" || fail "it asked to stop a VM made again under its name"
# A start cut off before it ended leaves its place marked as being
# started, which counts it whatever its end. A stop takes the mark
# away, its VM stopped; one the cloud refused keeps it.
lines=$(wc -l <"${stops}")
: >"${places}/${place}/starting"
if STOP_REFUSED=1 MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" 2>/dev/null; then
  fail "its stop passed though the cloud refused it"
fi
[[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} Some-Agent_7 stop failed"$ ]] ||
  fail "its stop the cloud refused wasn't written down once in stops as failed"
[[ -e "${places}/${place}/starting" ]] ||
  fail "its stop the cloud refused took away its place's mark of being started"
# Nor does a stop take away a mark a start still running holds, which
# that start takes away itself once it has kept how it ended; and a
# second start of the place is refused meanwhile, before the cloud is
# asked to start anything, and written down.
exec {held}>>"${places}/${place}/starting"
flock -n "${held}" || fail "the check couldn't hold the place's mark as a start does"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" || fail "it refused a stop of a VM being started"
[[ -e "${places}/${place}/starting" ]] ||
  fail "its stop took away the mark a start still running held"
: >"${ASKED}"
lines=$(wc -l <"${stops}")
if said=$(MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${place}" 2>&1); then
  fail "it started a VM a start still running was starting"
fi
[[ "${said}" = *"${place} is being started already"* ]] ||
  fail "its refusal of a second start didn't say the place is being started: ${said}"
! grep -q "^compute	instances	start	" "${ASKED}" || fail "it asked the cloud for a second start of a VM being started"
[[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} Some-Agent_7 start refused, being started"$ ]] ||
  fail "its refusal of a second start wasn't written down once in stops"
[[ -e "${places}/${place}/starting" ]] || fail "its refusal of a second start took away the first's mark"
exec {held}>&-
MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${place}" ||
  fail "it refused a start of a VM whose mark nothing held any longer"
# Nor does a stop take a mark away while a make or start holds make's
# lock, under which a start opens its mark and locks it, so no start
# is left holding a mark a stop took from under it: the mark stays
# for the next stop.
: >"${places}/${place}/starting"
exec {held}>>"${places}/.making"
flock -n "${held}" || fail "the check couldn't hold make's lock as a start does"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" ||
  fail "it refused a stop while a make or start held make's lock"
[[ -e "${places}/${place}/starting" ]] ||
  fail "its stop took a mark away while a make or start held make's lock"
exec {held}>&-
# The asker the VM was made for, and the person, each stop it in its zone
# and project, deleting nothing and keeping its place, and each stop is
# written down.
for asker in Some-Agent_7 person; do
  : >"${ASKED}"
  : >"${places}/${place}/starting"
  lines=$(wc -l <"${stops}")
  MYCELIUM_ASKER=${asker} "${provider}" stop "${place}" || fail "it refused ${asker} a stop of ${place}"
  [[ ! -e "${places}/${place}/starting" ]] ||
    fail "its stop for ${asker} left its place marked as being started"
  [[ "$(cat "${places}/${place}/stopped" 2>/dev/null)" = "$(<"${places}/${place}/id")" ]] ||
    fail "its stop for ${asker} didn't mark its place as stopped, by its VM's id"
  grep -qxF "$(printf 'compute\tinstances\tstop\t%s\t--project=made-up-project\t--zone=us-central1-b\t--discard-local-ssd=true\t--quiet\t--format=none' "${place}")" \
    "${ASKED}" || fail "its stop for ${asker} didn't stop ${place} in its zone and project"
  ! grep -q "delete" "${ASKED}" || fail "its stop for ${asker} deleted something"
  [[ -e "${CLOUD}/${place}" && -f "${places}/${place}/zone" ]] ||
    fail "its stop for ${asker} left no VM or no place"
  [[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} ${asker} stopped"$ ]] ||
    fail "its stop for ${asker} wasn't written down once in stops"
done
# A VM stopped or gone leaves no master that answers, since its path is
# dead, which a master knows in fifteen seconds; a link over one that
# answers asks the cloud nothing. So each case below that reads what
# the cloud says of a VM first lets the link's master to its place go,
# as that path would.
masterless() {
  rm -f "${state}/ssh/${1#made-gcp-machine-}-mycelium"
}
# A tunnel is ssh's dial or a master's; asking whether a master answers
# at its socket (ssh-check) opens none.
tunnel=$'^ssh(-master)?\t'
# A link to the VM stopped says it's stopped, in mycelium's words, and
# ends 69 before any tunnel is opened, never saying it's gone, so its
# node keeps it and what its lanes left there. It's read from what
# gcloud writes out alone, so the notice gcloud writes on its error
# output, which the stand-in writes before each describe, doesn't hide
# it. A first link says it too, with no host key kept yet, before the
# VM is asked for one it would never say.
for host_key in kept unread; do
  masterless "${place}"
  [[ "${host_key}" = kept ]] ||
    mv "${places}/${place}/known_hosts" "${places}/${place}/known_hosts.kept"
  : >"${ASKED}"
  linked=0
  "${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" || linked=$?
  [[ "${host_key}" = kept ]] ||
    mv -f "${places}/${place}/known_hosts.kept" "${places}/${place}/known_hosts"
  [[ "${linked}" = 69 ]] || fail "its link to a VM stopped ended ${linked}, not 69"
  [[ "$(<"${work}/said")" = "mycelium-stopped: ${place} is TERMINATED" ]] ||
    fail "its link to a VM stopped said other than that it's stopped: $(<"${work}/said")"
  ! grep -qE "${tunnel}" "${ASKED}" || fail "it opened a tunnel to a VM stopped"
  ! grep -qF get-guest-attributes "${ASKED}" || fail "it asked a VM stopped for its host key"
done
# One suspended is stopped too. It's asked of the cloud within half a
# minute, so a cloud that never answers can't keep a link from its
# tunnel, and with no input, so a gcloud that came to ask something
# couldn't read the link's own, which is given here.
: >"${ASKED}"
printf 'what mycelium sends down the link\n' >"${work}/link-in"
linked=0
masterless "${place}"
VM_STATUS=SUSPENDED "${provider}" link --realm work "${place}" <"${work}/link-in" 2>"${work}/said" ||
  linked=$?
grep -qxF $'describe within\ttimeout -k 5 30' "${ASKED}" ||
  fail "it asked whether a VM is stopped or gone with no end to the wait at half a minute"
! grep -qxF 'describe with input' "${ASKED}" ||
  fail "it left the gcloud asked whether a VM is stopped or gone the link's own input"
[[ "${linked}" = 69 ]] || fail "its link to a VM suspended ended ${linked}, not 69"
[[ "$(<"${work}/said")" = "mycelium-stopped: ${place} is SUSPENDED" ]] ||
  fail "its link to a VM suspended said other than that it's stopped: $(<"${work}/said")"
! grep -qE "${tunnel}" "${ASKED}" || fail "it opened a tunnel to a VM suspended"
# A burst room is stopped though it runs, since its node's account is
# expired and no link signs in there. The place was stopped above, so
# it's said to run here.
: >"${ASKED}"
linked=0
masterless "${place}"
VM_STATUS=RUNNING VM_BURST=1 "${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" || linked=$?
[[ "${linked}" = 69 ]] || fail "its link to a burst room ended ${linked}, not 69"
[[ "$(<"${work}/said")" = "mycelium-stopped: ${place} is a burst room, whose node takes no link" ]] ||
  fail "its link to a burst room said other than that it's stopped: $(<"${work}/said")"
! grep -qE "${tunnel}" "${ASKED}" || fail "it opened a tunnel to a burst room"
# One being stopped or suspended says nothing yet, since a spot VM taken
# back passes through STOPPING on its way to being deleted, and nor is a
# VM made again under its name said stopped for its place, nor one whose
# describe was cut off at its time, nor one running whose burst word is
# 0. Each such link goes on to its tunnel, as it did before it could ask.
for reads in VM_STATUS=STOPPING VM_STATUS=SUSPENDING INSTANCE_ID=1 DESCRIBE_TIMED_OUT=1 VM_BURST=0; do
  : >"${ASKED}"
  masterless "${place}"
  linked=0
  runs=
  [[ "${reads}" != VM_BURST=* ]] || runs=VM_STATUS=RUNNING
  env ${runs:+"${runs}"} "${reads}" "${provider}" link --realm work "${place}" </dev/null 2>"${work}/said" ||
    linked=$?
  ! grep -qF mycelium- "${work}/said" ||
    fail "it said a VM reading ${reads} gone or stopped: $(<"${work}/said")"
  [[ "${linked}" = 0 ]] ||
    fail "its link to a VM reading ${reads} ended ${linked}: $(<"${work}/said")"
  grep -q '^ssh' "${ASKED}" || fail "its link to a VM reading ${reads} opened no tunnel"
done
# A run or an attach to a VM a link or a stop read stopped is refused
# before any tunnel, in mycelium's words, ending 69: within a quarter
# hour of the read with nothing asked, and after it once the cloud
# says the VM is stopped still, the mark then written anew. One the
# cloud says runs goes on, and its mark goes.
masterless "${place}"
"${provider}" link --realm work "${place}" </dev/null 2>/dev/null || true
[[ "$(cat "${places}/${place}/stopped" 2>/dev/null)" = "$(<"${places}/${place}/id")" ]] ||
  fail "its link to a VM stopped left no mark naming the VM"
# An attach goes as the node's account, as mycelium asks it, with no
# asker said; a run says its asker.
for words in "MYCELIUM_ASKER=Some-Agent_7 true" "mycelium --realm work attach a-session"; do
  : >"${ASKED}"
  ran=0
  # shellcheck disable=SC2086 # the words are split as a caller gives them.
  if [[ "${words}" = MYCELIUM_ASKER=* ]]; then
    env "${words%% *}" "${provider}" run "${place}" -- ${words#* } </dev/null 2>"${work}/said" || ran=$?
  else
    "${provider}" run "${place}" -- ${words} </dev/null 2>"${work}/said" || ran=$?
  fi
  [[ "${ran}" = 69 ]] || fail "its run of ${words} to a VM read stopped ended ${ran}, not 69"
  grep -q "^mycelium-stopped: ${place} was read stopped at " "${work}/said" ||
    fail "its run of ${words} to a VM read stopped said other than that: $(<"${work}/said")"
  ! grep -qE "${tunnel}" "${ASKED}" || fail "its run of ${words} opened a tunnel to a VM read stopped"
  ! grep -q describe "${ASKED}" || fail "its run of ${words} asked the cloud of a VM read stopped a moment ago"
done
touch -d '20 minutes ago' "${places}/${place}/stopped"
: >"${ASKED}"
ran=0
MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null 2>"${work}/said" || ran=$?
[[ "${ran}" = 69 && "$(<"${work}/said")" = "mycelium-stopped: ${place} is TERMINATED" ]] ||
  fail "its run to a VM read stopped long ago and stopped still ended ${ran}: $(<"${work}/said")"
grep -q describe "${ASKED}" || fail "its run to a VM read stopped long ago didn't ask the cloud again"
! grep -qE "${tunnel}" "${ASKED}" || fail "its run opened a tunnel to a VM stopped still"
[[ -n "$(find "${places}/${place}/stopped" -mmin -1)" ]] ||
  fail "its run to a VM stopped still didn't write its mark anew"
# A mark dated ahead of now is taken as old, so the cloud is asked.
touch -d '20 minutes' "${places}/${place}/stopped"
: >"${ASKED}"
ran=0
MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null 2>"${work}/said" || ran=$?
[[ "${ran}" = 69 ]] || fail "its run to a VM whose mark is dated ahead ended ${ran}, not 69"
grep -q describe "${ASKED}" || fail "its run took a mark dated ahead of now as read a moment ago"
# A read of the VM stopped that was asked before a start ended marks
# nothing, so the start's runs aren't refused by a read it overtook.
rm "${places}/${place}/stopped"
printf '%s000000\n' "$(($(date +%s) + 60))" >"${places}/${place}/start-ended"
masterless "${place}"
"${provider}" link --realm work "${place}" </dev/null 2>/dev/null || true
[[ ! -e "${places}/${place}/stopped" ]] ||
  fail "its link's read of a VM stopped, asked before a start ended, marked it stopped"
rm "${places}/${place}/start-ended"
masterless "${place}"
"${provider}" link --realm work "${place}" </dev/null 2>/dev/null || true
[[ -e "${places}/${place}/stopped" ]] || fail "its link to a VM stopped after its last start left no mark"
touch -d '20 minutes ago' "${places}/${place}/stopped"
: >"${ASKED}"
VM_STATUS=RUNNING MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null ||
  fail "its run to a VM read stopped long ago that runs now failed"
[[ ! -e "${places}/${place}/stopped" ]] || fail "its run to a VM that runs again left its mark"
grep -q '^ssh' "${ASKED}" || fail "its run to a VM that runs again opened no tunnel"
# A place whose `tunnel` file says `iap-tunnel` is tunnelled by the
# light tunnel, in gcloud's own words, and taking the file away puts it
# back on gcloud.
printf 'iap-tunnel\n' >"${places}/${place}/tunnel"
: >"${ASKED}"
VM_STATUS=RUNNING MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null ||
  fail "its run over the light tunnel failed"
grep -q "^ssh	.*	-o	ProxyCommand=[^	]*/bin/iap-tunnel compute start-iap-tunnel ${place} 22 --listen-on-stdin --project=made-up-project --zone=us-central1-b --verbosity=error	" "${ASKED}" ||
  fail "a place whose tunnel file names the light tunnel wasn't tunnelled by it"
rm "${places}/${place}/tunnel"
: >"${ASKED}"
VM_STATUS=RUNNING MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null ||
  fail "its run over gcloud's tunnel failed"
grep -q "^ssh	.*	-o	ProxyCommand=[^	]*gcloud compute start-iap-tunnel ${place} 22 " "${ASKED}" ||
  fail "a place with no tunnel file wasn't tunnelled by gcloud"
! grep -q 'iap-tunnel compute' "${ASKED}" || fail "a place with no tunnel file was tunnelled by the light tunnel"
# The tunnels' files of the last three hours are kept past the newest
# 300, and older ones past those are swept, beside a call.
for n in $(seq 300); do : >"${state}/tunnels/fresh-${n}.log"; done
touch -d '2 hours ago' "${state}/tunnels/hours-1.log" "${state}/tunnels/hours-2.log"
touch -d '4 hours ago' "${state}/tunnels/older-1.log" "${state}/tunnels/older-2.log"
VM_STATUS=RUNNING MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null ||
  fail "its run beside a sweep failed"
for _ in $(seq 100); do
  [[ -e "${state}/tunnels/older-1.log" || -e "${state}/tunnels/older-2.log" ]] || break
  # The sweep runs beside the call, which waits on nothing of it, so it
  # is looked for each tenth of a second, for ten seconds at most.
  sleep 0.1
done
[[ ! -e "${state}/tunnels/older-1.log" && ! -e "${state}/tunnels/older-2.log" ]] ||
  fail "it kept tunnels' files of four hours ago past the newest 300"
[[ -e "${state}/tunnels/hours-1.log" && -e "${state}/tunnels/hours-2.log" ]] ||
  fail "it swept tunnels' files of the last three hours"
rm -f "${state}/tunnels/"fresh-*.log "${state}/tunnels/"hours-*.log
# Past the newest 3,000, none is kept, however new.
for n in $(seq 3100); do : >"${state}/tunnels/many-${n}.log"; done
VM_STATUS=RUNNING MYCELIUM_ASKER=Some-Agent_7 "${provider}" run "${place}" -- true </dev/null ||
  fail "its run beside a sweep of 3,100 failed"
kept=()
for _ in $(seq 100); do
  kept=("${state}/tunnels/"*.log)
  ((${#kept[@]} > 3001)) || break
  # As above, the sweep is looked for each tenth of a second, for ten
  # seconds at most.
  sleep 0.1
done
((${#kept[@]} <= 3001)) || fail "it kept ${#kept[@]} tunnels' files of the last three hours, past the newest 3,000"
rm -f "${state}/tunnels/"many-*.log
# What stops gained since its line $1, less the first, which must say
# the start of the place $2 was asked for $3: a start writes that down
# before it asks the cloud, so one cut off while the cloud answers,
# whose VM may bill, has left its line.
since_asked() {
  local said
  said=$(tail -n +"$(($1 + 1))" "${stops}")
  [[ "${said%%$'\n'*}" =~ ^[0-9-]+T[0-9:]+Z\ "$2 $3 start asked"$ && "${said}" = *$'\n'* ]] ||
    fail "the start of $2 for $3 wasn't written down in stops as asked, before how it ended: ${said}"
  printf '%s\n' "${said#*$'\n'}"
}
# Nor is a VM made again under its name started for its place, nor one
# Compute Engine doesn't describe as stopped, since one suspended is
# resumed and one running needs no start. A start the cloud refused,
# its VM stopped still, isn't written down as done. None leaves its
# place marked as being started, or writes its end anew.
printf '77\n' >"${places}/${place}/ends"
for reads in "INSTANCE_ID=1:start refused, not the VM made here" "VM_STATUS=RUNNING:start refused, RUNNING" \
  "VM_STATUS=SUSPENDED:start refused, SUSPENDED" "START_REFUSED=1:start failed"; do
  : >"${ASKED}"
  lines=$(wc -l <"${stops}")
  if env "${reads%%:*}" MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${place}" 2>/dev/null; then
    fail "its start passed with ${reads%%:*}"
  fi
  if [[ "${reads}" = START_REFUSED=* ]]; then
    said=$(since_asked "${lines}" "${place}" Some-Agent_7)
  else
    said=$(tail -n +"$((lines + 1))" "${stops}")
  fi
  [[ "${said}" =~ ^[0-9-]+T[0-9:]+Z\ "${place} Some-Agent_7 ${reads#*:}"$ ]] ||
    fail "its start with ${reads%%:*} wasn't written down once in stops as: ${reads#*:}"
  [[ "${reads}" = START_REFUSED=* ]] || ! grep -q "^compute	instances	start	" "${ASKED}" ||
    fail "it asked the cloud to start a VM with ${reads%%:*}"
  [[ -e "${CLOUD}-beside/${place}.stopped" && ! -e "${places}/${place}/starting" ]] ||
    fail "its start with ${reads%%:*} left the VM started or its place marked as being started"
  [[ "$(<"${places}/${place}/ends")" = 77 ]] || fail "its start with ${reads%%:*} wrote its place's end anew"
done
# The asker the VM was made for, and the person, each start it in its zone
# and project, making, stopping and deleting nothing, and each start is
# written down. Its place's end is written anew, the run the VM keeps
# past the start, since Compute Engine counts a run again from each one.
for asker in Some-Agent_7 person; do
  : >"${ASKED}"
  lines=$(wc -l <"${stops}")
  printf '1\n' >"${places}/${place}/ends"
  before=$(date +%s)
  RUNS_FOR=900 MYCELIUM_ASKER=${asker} "${provider}" start "${place}" || fail "it refused ${asker} a start of ${place}"
  grep -qxF "$(printf 'compute\tinstances\tstart\t%s\t--project=made-up-project\t--zone=us-central1-b\t--quiet\t--format=none' "${place}")" \
    "${ASKED}" || fail "its start for ${asker} didn't start ${place} in its zone and project"
  ! grep -qE "^compute	instances	(create|stop|delete)	" "${ASKED}" ||
    fail "its start for ${asker} made, stopped or deleted something"
  grep -qxF 'start of a place marked' "${ASKED}" ||
    fail "its start for ${asker} asked the cloud before its place was marked as being started"
  grep -qxF 'start of a place its start holds' "${ASKED}" ||
    fail "its start for ${asker} asked the cloud holding no lock on its place's mark"
  grep -qxF 'start of a place written down' "${ASKED}" ||
    fail "its start for ${asker} asked the cloud before it was written down in stops as asked"
  [[ ! -e "${CLOUD}-beside/${place}.stopped" && ! -e "${places}/${place}/starting" ]] ||
    fail "its start for ${asker} left the VM stopped or its place marked as being started"
  [[ ! -e "${places}/${place}/stopped" ]] || fail "its start for ${asker} left its place marked as stopped"
  ends=$(<"${places}/${place}/ends")
  after=$(date +%s)
  ((ends >= before + 900 && ends <= after + 900)) ||
    fail "its start for ${asker} kept the end ${ends}, not the run the VM keeps past the start"
  # The start is said once its boot says it answers, which the
  # stand-in's does at the first read after the start.
  [[ "$(since_asked "${lines}" "${place}" "${asker}" |
    sed -E 's/^[0-9-]+T[0-9:]+Z /T /; s/ [0-9]+\.[0-9]{3} s / N s /')" = "T ${place} ${asker} boot answered N s after the start was asked
T ${place} ${asker} started" ]] ||
    fail "its start for ${asker} wasn't written down once in stops, after its boot answered"
  MYCELIUM_ASKER=${asker} "${provider}" stop "${place}" || fail "it refused ${asker} a stop of a VM started again"
done
# A start the cloud failed, whose VM it doesn't describe as stopped
# after, as one whose answer was lost, may have left the VM billing: so
# it is kept as a start that went, its end written anew and its mark
# gone, and it fails, written down as failed with how the VM read.
lines=$(wc -l <"${stops}")
printf '1\n' >"${places}/${place}/ends"
rm -f "${places}/${place}/started"
before=$(date +%s)
if RUNS_FOR=900 START_ANSWER_LOST=1 MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${place}" 2>"${work}/said"; then
  fail "its start passed though the cloud failed it"
fi
[[ "$(<"${work}/said")" = *"whose VM is RUNNING after: it is kept as started"* ]] ||
  fail "its start the cloud failed, the VM running, didn't say it is kept as started: $(<"${work}/said")"
[[ "$(since_asked "${lines}" "${place}" Some-Agent_7)" =~ ^[0-9-]+T[0-9:]+Z\ "${place} Some-Agent_7 start failed, the VM RUNNING"$ ]] ||
  fail "its start the cloud failed, the VM running, wasn't written down once in stops as failed, the VM RUNNING"
ends=$(<"${places}/${place}/ends")
started=$(cat "${places}/${place}/started" 2>/dev/null) || started=0
((ends >= before + 900 && started >= before)) ||
  fail "its start the cloud failed, the VM running, kept the end ${ends} and the start ${started}, as of no start"
[[ ! -e "${places}/${place}/starting" ]] ||
  fail "its start the cloud failed, the VM running, left its place marked as being started"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" || fail "it refused a stop of a VM whose start failed"
# Nor is one whose VM the cloud won't describe after taken for stopped:
# it is kept as started too, and written down as failed, the VM
# undescribed.
lines=$(wc -l <"${stops}")
printf '1\n' >"${places}/${place}/ends"
rm -f "${places}/${place}/started"
if RUNS_FOR=900 START_ANSWER_LOST=undescribed MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${place}" 2>"${work}/said"; then
  fail "its start passed though the cloud failed it and wouldn't describe its VM after"
fi
rm -f "${CLOUD}-beside/${place}.undescribed"
[[ "$(<"${work}/said")" = *"whose VM is undescribed after: it is kept as started"* ]] ||
  fail "its start the cloud failed, the VM undescribed, didn't say it is kept as started: $(<"${work}/said")"
[[ "$(since_asked "${lines}" "${place}" Some-Agent_7)" =~ ^[0-9-]+T[0-9:]+Z\ "${place} Some-Agent_7 start failed, the VM undescribed"$ ]] ||
  fail "its start the cloud failed, the VM undescribed, wasn't written down once in stops as failed, the VM undescribed"
[[ "$(<"${places}/${place}/ends")" != 1 && -e "${places}/${place}/started" && ! -e "${places}/${place}/starting" ]] ||
  fail "its start the cloud failed, the VM undescribed, was kept as no start, or left its place marked as being started"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" || fail "it refused a stop of a VM whose failed start left it undescribed"
# Nor is a VM started whose fold another asker's place has come to hold:
# its place past its end freed the fold for another asker's make, and a
# start after one would stand two askers' VMs in the fold. Refused the
# VM's asker and the person alike, before the cloud is asked to start
# anything, and written down.
printf '1\n' >"${places}/${place}/ends"
twin=$(MYCELIUM_ASKER=SOME.agent-7 "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it held a fold past its VM's end, for SOME.agent-7"
twin=$(jq -r .place <<<"${twin}")
for asker in Some-Agent_7 person; do
  : >"${ASKED}"
  lines=$(wc -l <"${stops}")
  if said=$(MYCELIUM_ASKER=${asker} "${provider}" start "${place}" 2>&1); then
    fail "its start for ${asker} stood two askers' VMs in one fold"
  fi
  [[ "${said}" = *"${twin} holds the fold someagent7 for another asker"* ]] ||
    fail "its refusal of a start for ${asker} in a fold another asker holds didn't say so: ${said}"
  ! grep -q "^compute	instances	start	" "${ASKED}" ||
    fail "it asked the cloud to start a VM for ${asker} in a fold another asker holds"
  [[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${place} ${asker} start refused, its fold is another asker's"$ ]] ||
    fail "its refusal of a start for ${asker} in a fold another asker holds wasn't written down once in stops"
  [[ -e "${CLOUD}-beside/${place}.stopped" && ! -e "${places}/${place}/starting" ]] ||
    fail "its refused start for ${asker} left the VM started or its place marked as being started"
done
"${provider}" release "${twin}" || fail "it released nothing"
# A place keeping no asker holds its fold from every asker, and not from
# the person's start of it, which leaves the place itself out.
mv "${places}/${place}/asker" "${places}/${place}/asker.kept"
printf '%s\n' "$(($(date +%s) + 600))" >"${places}/${place}/ends"
MYCELIUM_ASKER=person "${provider}" start "${place}" ||
  fail "it refused the person a start of a place keeping no asker, short of its end"
mv "${places}/${place}/asker.kept" "${places}/${place}/asker"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${place}" || fail "it refused a stop of a VM started again"
# A VM keeping no run runs until it's stopped, so its place ends only at
# its release, whatever end it kept before: it holds its fold, and
# counts, until then.
printf '77\n' >"${places}/${place}/ends"
RUNS_FOR='' MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${place}" ||
  fail "it refused a start of a VM that keeps no run"
[[ "$(<"${places}/${place}/ends")" = release ]] ||
  fail "its start of a VM that keeps no run kept the end $(<"${places}/${place}/ends"), not its release"
said=$(MYCELIUM_ASKER=SOME.agent-7 "${provider}" make c3-standard-4-spot --lasting 600 2>&1) || true
[[ "${said}" = *"${place} holds the fold someagent7 for another asker until its release"* ]] ||
  fail "a VM started again that keeps no run didn't hold its fold until its release: ${said}"

# Refused before the cloud is asked anything, so a link that fails later,
# as every link does here, can't pass for a refusal.
: >"${ASKED}"
if "${provider}" link --realm personal "${place}" 2>/dev/null; then
  fail "it linked a machine of the realm personal"
fi
if "${provider}" bulk --realm personal "${place}" 2>/dev/null; then
  fail "it carried a bulk stream to a machine of the realm personal"
fi
[[ ! -s "${ASKED}" ]] || fail "it reached for a machine of the realm personal"

: >"${ASKED}"
"${provider}" release "${place}" || fail "its release failed"
[[ ! -e "${CLOUD}/${place}" ]] || fail "its release left the VM"
[[ ! -e "${places}/${place}" ]] || fail "its release left the place's folder"

# A place released is gone in mycelium's own words, so its node lets it go
# rather than dial it each minute; a name it never makes isn't, being
# misasked rather than gone. Neither reaches for the cloud.
: >"${ASKED}"
if "${provider}" link --realm work "${place}" </dev/null 2>"${work}/said"; then
  fail "it linked a place it had released"
fi
grep -qxF "mycelium-gone: gcp-provider released ${place}" "${work}/said" ||
  fail "its link to a place it released didn't say it's gone: $(<"${work}/said")"
if MYCELIUM_ASKER=other "${provider}" run "${place}" -- true </dev/null 2>"${work}/said"; then
  fail "it ran on a place it had released"
fi
grep -qxF "mycelium-gone: gcp-provider released ${place}" "${work}/said" ||
  fail "its run on a place it released didn't say it's gone: $(<"${work}/said")"
if "${provider}" link --realm work other-other-1 </dev/null 2>"${work}/said"; then
  fail "it linked a place of a name it never makes"
fi
! grep -q '^mycelium-gone:' "${work}/said" ||
  fail "it said a place of a name it never makes is gone"
[[ ! -s "${ASKED}" ]] || fail "it reached for a place it has no record of"

lost=$(MYCELIUM_ASKER=lost "${provider}" make c3-standard-4-spot --lasting 600)
lost=$(jq -r .place <<<"${lost}")
rm -r "${places:?}/${lost}"
# A folder gone with no release isn't taken for a place gone, so a node
# whose provider runs with its state folder elsewhere releases nothing.
: >"${ASKED}"
if "${provider}" link --realm work "${lost}" </dev/null 2>"${work}/said"; then
  fail "it linked a place whose folder is gone"
fi
! grep -q '^mycelium-gone:' "${work}/said" ||
  fail "it said a place whose folder is gone, unreleased, is gone"
[[ ! -s "${ASKED}" ]] || fail "it reached for a place whose folder is gone"
"${provider}" release "${lost}" || fail "its release of a forgotten place failed"
[[ ! -e "${CLOUD}/${lost}" ]] || fail "its release left a VM whose folder was gone"

# A place made under a name released in the same second is the new one,
# not the one released, so its node doesn't let it go at once. Each
# second's mark is laid ahead, so the make meets one whenever it runs.
at=$(date +%s)
mkdir -p "${state}/released"
for ((second = at; second <= at + 30; second++)); do
  : >"${state}/released/made-gcp-machine-reused-${second}"
done
reused=$(MYCELIUM_ASKER=reused "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made nothing under a name released in the same second"
reused=$(jq -r .place <<<"${reused}")
((${reused##*-} <= at + 30)) ||
  fail "its make took over thirty seconds, past the marks laid for it"
"${provider}" link --realm work "${reused}" </dev/null 2>"${work}/said" ||
  fail "it took a place made under a name released in the same second for gone"
"${provider}" release "${reused}" || fail "it released nothing"

# A delete said to fail that went through is a release done, as the
# list after it finds nothing: here the zone is listed twice, so the
# second delete finds nothing and fails.
twice=$(MYCELIUM_ASKER=twice "${provider}" make c3-standard-4-spot --lasting 600)
twice=$(jq -r .place <<<"${twice}")
zone=$(head -n 1 "${CLOUD}/${twice}")
printf '%s\n' "${zone}" >>"${CLOUD}/${twice}"
"${provider}" release "${twice}" 2>/dev/null ||
  fail "its release failed on a delete said to fail once the VM was gone"
[[ ! -e "${CLOUD}/${twice}" && ! -e "${places}/${twice}" ]] ||
  fail "its release left a VM or folder after a delete said to fail"

# A release cut off before its delete still says the place is gone, and
# asked again it finishes: here Compute Engine lists nothing while it's
# over quota, so the release never reaches its delete.
halted=$(MYCELIUM_ASKER=halted "${provider}" make c3-standard-4-spot --lasting 600)
halted=$(jq -r .place <<<"${halted}")
if LIST_REFUSED=1 "${provider}" release "${halted}" 2>/dev/null; then
  fail "its release went on past a list that failed"
fi
[[ -e "${CLOUD}/${halted}" ]] || fail "its release deleted a VM it couldn't list"
if "${provider}" link --realm work "${halted}" </dev/null 2>"${work}/said"; then
  fail "it linked a place whose release was cut off"
fi
grep -qxF "mycelium-gone: gcp-provider released ${halted}" "${work}/said" ||
  fail "its link to a place whose release was cut off didn't say it's gone: $(<"${work}/said")"
"${provider}" release "${halted}" || fail "its release, asked again, failed"
[[ ! -e "${places}/${halted}" ]] || fail "its release, asked again, left the place's folder"

# Two VMs of one name, in two zones, are each deleted.
twins=$(MYCELIUM_ASKER=twins "${provider}" make c3-standard-4-spot --lasting 600)
twins=$(jq -r .place <<<"${twins}")
printf 'us-central1-c\n' >>"${CLOUD}/${twins}"
"${provider}" release "${twins}" || fail "its release of twins failed"
[[ ! -e "${CLOUD}/${twins}" ]] || fail "its release left a VM of the name in another zone"

# A refusal other than stock isn't taken to the next zone, and the make
# leaves nothing behind.
: >"${ASKED}"
if MYCELIUM_ASKER=refused REFUSED=us-central1-a \
  "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
  fail "it made a machine where the cloud refused it"
fi
[[ "$(grep -c "^compute	instances	create	" "${ASKED}")" = 1 ]] ||
  fail "it took a refusal other than stock to the next zone"

# A create that failed after the cloud took it leaves no VM billing.
if MYCELIUM_ASKER=taken TAKEN=us-central1-a \
  "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
  fail "it said a create that failed was made"
fi
[[ -z "$(ls -A "${CLOUD}")" ]] || fail "a create that failed left a VM: $(ls "${CLOUD}")"
left=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
[[ -z "${left}" ]] || fail "a make that failed left its folder: ${left}"

# A create whose wait ran out while the cloud still made the VM, as a
# standard VM's can past the node's five minutes, is made, by the id the
# cloud says of it, and in the zone it was asked in alone.
: >"${ASKED}"
slow=$(MYCELIUM_ASKER=slow SLOW=us-central1-a \
  "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it failed a create still being made when its wait ran out"
slow=$(jq -r .place <<<"${slow}")
[[ "$(<"${CLOUD}/${slow}")" = us-central1-a ]] ||
  fail "a create still being made was taken to another zone: $(<"${CLOUD}/${slow}")"
[[ "$(<"${places}/${slow}/id")" = "$(printf '%s %s' "${slow}" us-central1-a | cksum | cut -d ' ' -f 1)" ]] ||
  fail "a create still being made kept an id the cloud never said"
"${provider}" release "${slow}" || fail "its release of a create still being made failed"
# One whose insert runs yet when first asked of is asked again, and made
# once it is said done.
slow=$(MYCELIUM_ASKER=slow SLOW=us-central1-a LATE_RUNNING=us-central1-a \
  "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it failed a create whose insert was still running when first asked of"
slow=$(jq -r .place <<<"${slow}")
[[ -e "${CLOUD}-beside/${slow}.insert-asked" ]] ||
  fail "a create still being made was never asked of its insert as it ran"
"${provider}" release "${slow}" || fail "its release of a create whose insert ran on failed"
# One whose insert can't be read, or never ends, is asked of until the
# make's own end: a-make-ends-its-waits-on-the-cloud-in-time.sh, which
# asks a provider whose waits are seconds long.
# Nor is one made whose insert ended with an error, as one over quota did once
# the cloud had listed the VM, which the make's failure names.
if said=$(MYCELIUM_ASKER=late SLOW=us-central1-a LATE_ERRED=us-central1-a \
  "${provider}" make c3-standard-4-spot --lasting 600 2>&1 >/dev/null); then
  fail "it said a create was made whose insert ended in error after its wait ran out"
fi
[[ "${said}" == *"last said DONE"*QUOTA_EXCEEDED* ]] ||
  fail "a make whose insert ended in error late failed without saying so: ${said}"
[[ -z "$(ls -A "${CLOUD}")" ]] || fail "a create whose insert ended in error late left a VM: $(ls "${CLOUD}")"
left=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
[[ -z "${left}" ]] || fail "a make whose insert ended in error late left its folder: ${left}"

# No VM is made of an image other than the one gcp-image's make logged by
# its id, nor of one it logged no id for: neither asks for a VM nor
# leaves a folder, and the image is described only once an id is logged.
# A VM whose boot disk isn't of that image, as of one replaced between
# the describe and the create, is deleted.
# A make of an image $3 is refused while gcp-image's make log holds the
# lines $2, the image described when $1 is `described`, and the cloud as
# the rest of the words say: neither a VM is asked for nor a folder left.
refused_image() {
  local described=$1 log=$2 what=$3
  shift 3
  mv "${state}/images.jsonl" "${state}/images.jsonl.kept"
  printf '%s\n' "${log}" >"${state}/images.jsonl"
  : >"${ASKED}"
  if env MYCELIUM_ASKER=imaged "$@" "${provider}" make c3-standard-4-spot --lasting 600 \
    2>/dev/null; then
    fail "it made a VM of an image ${what}"
  fi
  mv "${state}/images.jsonl.kept" "${state}/images.jsonl"
  if [[ "${described}" = described ]]; then
    grep -q "^compute	images	describe	" "${ASKED}" || fail "it never described an image ${what}"
  else
    ! grep -q "^compute	images	describe	" "${ASKED}" || fail "it described an image ${what}"
  fi
  ! grep -q "^compute	instances	create	" "${ASKED}" || fail "it asked for a VM of an image ${what}"
  left=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
  [[ -z "${left}" ]] || fail "a make of an image ${what} left its folder: ${left}"
}
no_id='{"image":"made-gcp-machine-node-standin","id":null}'
refused_image undescribed "${no_id}" "gcp-image's make logged no id for"
refused_image undescribed "${no_id}" "logged with no id and described with none" IMAGE_ID=
refused_image undescribed $'{"image":"made-gcp-machine-node-st\n[1]\n"torn"' \
  "logged only in lines torn or not objects"
refused_image described "${image_made}" "of an id other than the one logged" IMAGE_ID=999
refused_image described "${image_made}" "gcloud couldn't describe" IMAGE_ID=
# Nor of one whose disk is larger than the boot disk package.nix says,
# which Compute Engine would refuse only once the keys were made, or
# that says no size of it.
refused_image described "${image_made}" "whose disk is larger than its boot disk" IMAGE_GIB=101
refused_image described "${image_made}" "saying no size of its disk" IMAGE_GIB=
said=$(IMAGE_GIB=101 MYCELIUM_ASKER=imaged "${provider}" make c3-standard-4-spot --lasting 600 2>&1) || true
[[ "${said}" = *"disk is 101 GiB, more than the 100 package.nix says for a boot disk"* ]] ||
  fail "its refusal of an image larger than its boot disk didn't say so: ${said}"
# A line torn by a make cut off, or not an object, is passed over for the
# last one naming the image with an id.
printf '%s\n' '{"image":"made-gcp-machine-node-st' '[1]' >>"${state}/images.jsonl"
torn=$(MYCELIUM_ASKER=torn "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made nothing of a log ending in a torn line"
[[ "$(<"${places}/$(jq -r .place <<<"${torn}")/image")" = "made-gcp-machine-node-standin 4485624313914713517" ]] ||
  fail "its make's record didn't say the image taken by its id"
"${provider}" release "$(jq -r .place <<<"${torn}")" || fail "it released nothing"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":null}' "${image_made}" \
  >"${state}/images.jsonl"
: >"${ASKED}"
if MYCELIUM_ASKER=booted BOOTED_ID=999 \
  "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
  fail "it made a VM whose boot disk isn't of the image logged"
fi
grep -q "^compute	instances	create	" "${ASKED}" || fail "it never asked for the VM booted elsewhere"
[[ -z "$(ls -A "${CLOUD}")" ]] || fail "a VM booted elsewhere was left: $(ls "${CLOUD}")"
left=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
[[ -z "${left}" ]] || fail "a make refused for its image left its folder: ${left}"

# While no line names its own image, a make falls back to the newest
# node image logged with an id and a landed commit at or past the floor,
# the second such here, held to F18 as its own is, and says so on stderr
# and in the place's record; with none at or past the floor it refuses,
# naming the floor (HBZALA 87a28855). A line from no landed commit is
# passed over, as the image's make wrote before it held what it made to
# a landed line; an image logged again keeps the place of its first line;
# a name not of the node image's shape is never asked of; and a line
# naming its own image with no id refuses as before (HBZALA ca8fb19e).
landed_commit=0123456789abcdef0123456789abcdef01234567
logged_from() {
  printf '{"image":"%s","id":"%s","landed-from":"%s"}' "$1" "$2" "${3-${landed_commit}}"
}
older_id=2718281828459045235
older_line=$(logged_from made-gcp-machine-node-older "${older_id}")
first_line=$(logged_from made-gcp-machine-node-first 111)
mv "${state}/images.jsonl" "${state}/images.jsonl.kept"
printf '%s\n' "${first_line}" "${older_line}" \
  "$(logged_from made-gcp-machine-node-unlanded 5 '')" \
  '{"image":"made-gcp-machine-node-unlanded","id":"5"}' \
  "$(logged_from made-gcp-machine-node-unlanded 5 main)" >"${state}/images.jsonl"
: >"${ASKED}"
fell=$(BOOTED_ID=${older_id} MYCELIUM_ASKER=fell "${provider}" make c3-standard-4-spot --lasting 600 \
  2>"${work}/fell-said") ||
  fail "it made nothing while its image was logged nowhere and one past the floor was: $(<"${work}/fell-said")"
mv "${state}/images.jsonl.kept" "${state}/images.jsonl"
fell=$(jq -r .place <<<"${fell}")
created_with --image=made-gcp-machine-node-older ||
  fail "its fallback wasn't made of the newest image from a landed commit past the floor"
[[ "$(<"${places}/${fell}/image")" = "made-gcp-machine-node-older ${older_id} fallback-for made-gcp-machine-node-standin" ]] ||
  fail "its fallback's record didn't say the image taken, the one wanted and a fallback: $(<"${places}/${fell}/image")"
[[ "$(<"${work}/fell-said")" = *"made-gcp-machine-node-standin is logged nowhere, so ${fell} is made of made-gcp-machine-node-older, image ${older_id}, a fallback"* ]] ||
  fail "its fallback didn't say so: $(<"${work}/fell-said")"
"${provider}" release "${fell}" || fail "it released nothing of its fallback"
# Its own image logged with its id is made of, a newer one logged after
# it or not (1OGSE7 7dd1a92f).
mv "${state}/images.jsonl" "${state}/images.jsonl.kept"
printf '%s\n' "${first_line}" "${image_made}" "${older_line}" >"${state}/images.jsonl"
: >"${ASKED}"
own=$(MYCELIUM_ASKER=own "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null) ||
  fail "it made nothing of its own image logged with its id before a newer one"
mv "${state}/images.jsonl.kept" "${state}/images.jsonl"
created_with --image=made-gcp-machine-node-standin ||
  fail "it fell back while its own image was logged with its id"
"${provider}" release "$(jq -r .place <<<"${own}")" || fail "it released nothing of its own image"
# Each log below falls back to the older image alone, so a provider that
# takes any other line there asks of an image the stand-in has none of,
# or of the older one by an id it isn't, and makes nothing (1OGSE7
# 56f954b7, point 3).
fell_to_older() {
  local log=$1 what=$2 made
  mv "${state}/images.jsonl" "${state}/images.jsonl.kept"
  printf '%s\n' "${log}" >"${state}/images.jsonl"
  : >"${ASKED}"
  made=$(BOOTED_ID=${older_id} MYCELIUM_ASKER=fell "${provider}" make c3-standard-4-spot \
    --lasting 600 2>/dev/null) || made=''
  mv "${state}/images.jsonl.kept" "${state}/images.jsonl"
  [[ -n "${made}" ]] || fail "it made nothing of the older image, ${what}"
  created_with --image=made-gcp-machine-node-older ||
    fail "it fell back to another than the older image, ${what}"
  "${provider}" release "$(jq -r .place <<<"${made}")" ||
    fail "it released nothing of the older image, ${what}"
}
newer_line=$(logged_from made-gcp-machine-node-newer 7)
fell_to_older "${first_line}"$'\n'"${newer_line}"$'\n'"${older_line}"$'\n'"${newer_line}" \
  "its first line the newest, an older image logged again after it"
fell_to_older "${first_line}"$'\n'"$(logged_from made-gcp-machine-node-older 99)"$'\n'"${older_line}" \
  "logged twice, the last id the one it has"
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from made-gcp-machine-node-newer 7x)" \
  "a newer one logged with an id not all digits"
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from 'made-gcp-machine-node-x y' 5)" \
  "a newer one's name holding a blank"
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from made-gcp-machine-node-newer 7 "${landed_commit}a")" \
  "a newer one's landed commit a digit too long"
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from 'made-gcp-machine-node-newer ' 7)" \
  "a newer one's name ending in a blank"
# A name holding a line's end, as JSON's \n, would read as a line of its
# own, its number forged.
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from 'made-gcp-machine-node-newer\n9 7 made-gcp-machine-node-forged' 7)" \
  "a newer one's name holding a line's end and a line of its own"
# The older one's name again, ending in a line's end, a $ would pass:
# taken, it is asked of by an id it isn't (1OGSE7 5cb6cb01).
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from 'made-gcp-machine-node-older\n' 99)" \
  "the older one's name logged again ending in a line's end, by another id"
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from made-gcp-machine-node-newer x7)" \
  "a newer one logged with an id opening with a letter"
fell_to_older "${first_line}"$'\n'"${older_line}"$'\n'"$(logged_from made-gcp-machine-node-newer '7\n')" \
  "a newer one logged with an id ending in a line's end"
refused_image undescribed "${first_line}"$'\n'"${no_id}"$'\n'"${older_line}" \
  "logged with no id alone, one past the floor logged too"
refused_image undescribed "${first_line}"$'\n'"${image_made}"$'\n'$'{"image":"made-gcp-machine-node-standin","id":""}'$'\n'"${older_line}" \
  "logged last with an empty id, one past the floor logged too"
refused_image undescribed "${older_line}" "logged below the floor alone"
refused_image undescribed "${older_line}"$'\n'"${older_line}" \
  "logged below the floor and again after it"
refused_image undescribed "${first_line}"$'\n'"$(logged_from projects/other-project/global/images/evil "${older_id}")" \
  "past the floor of a name not the node image's shape"
refused_image undescribed "${first_line}"$'\n'"$(logged_from projects/other-project/global/images/made-gcp-machine-node-older "${older_id}")" \
  "past the floor of a name ending in the node image's shape"
refused_image undescribed "${first_line}"$'\n'"$(logged_from made-gcp-machine-node-older/x "${older_id}")" \
  "past the floor of a name opening with the node image's shape"
refused_image undescribed "${first_line}"$'\n''{"image":"made-gcp-machine-node-older","id":"2718281828459045235"}' \
  "past the floor from no landed commit"
refused_image described "${first_line}"$'\n'"${older_line}" \
  "fallen back to, of an id other than the one logged" OLDER_ID=999
refused_image described "${first_line}"$'\n'"${older_line}" \
  "fallen back to, whose disk is larger than its boot disk" IMAGE_GIB=101
mv "${state}/images.jsonl" "${state}/images.jsonl.kept"
printf '%s\n' "${older_line}" >"${state}/images.jsonl"
said=$(MYCELIUM_ASKER=floored "${provider}" make c3-standard-4-spot --lasting 600 2>&1) || true
mv "${state}/images.jsonl.kept" "${state}/images.jsonl"
[[ "${said}" = *"logged no id for made-gcp-machine-node-standin in "*", nor for any image at or past the floor 2: publish it again, logged there"* ]] ||
  fail "its refusal with nothing past the floor didn't name the floor: ${said}"

# A data disk is made of the snapshot data-snapshot names, by the id
# kept there alone, and never smaller than the snapshot's disk.
printf 'data-standin 7716453201188226150\n' >"${state}/data-snapshot"
data=$(MYCELIUM_ASKER=data "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made nothing with a data snapshot named"
data=$(jq -r .place <<<"${data}")
created_with "--create-disk=name=${data}-data,device-name=data,size=200GB,type=pd-balanced,auto-delete=yes,source-snapshot=data-standin" ||
  fail "it made no data disk of the snapshot named"
"${provider}" release "${data}" || fail "it released nothing made of the snapshot"
larger=$(MYCELIUM_ASKER=larger SNAPSHOT_GIB=250 "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made nothing of a data snapshot larger than its disk"
larger=$(jq -r .place <<<"${larger}")
created_with "--create-disk=name=${larger}-data,device-name=data,size=250GB,type=pd-balanced,auto-delete=yes,source-snapshot=data-standin" ||
  fail "it made a data disk smaller than its snapshot's"
"${provider}" release "${larger}" || fail "it released nothing made of the larger snapshot"
# Each refusal is for its own reason, said, so none passes by another.
said=${work}/data-said
refused_data() {
  local what=$1 reason=$2
  shift 2
  : >"${ASKED}"
  if env MYCELIUM_ASKER=datas "$@" "${provider}" make c3-standard-4-spot --lasting 600 \
    2>"${said}"; then
    fail "it made a VM of a data snapshot ${what}"
  fi
  grep -qF -- "${reason}" "${said}" ||
    fail "a make of a data snapshot ${what} was refused for another reason: $(<"${said}")"
  ! grep -q "^compute	instances	create	" "${ASKED}" ||
    fail "it asked for a VM of a data snapshot ${what}"
  left=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
  [[ -z "${left}" ]] || fail "a make of a data snapshot ${what} left its folder: ${left}"
}
refused_data "of an id other than the one kept" \
  "data-standin is snapshot 999: " SNAPSHOT_ID=999
refused_data "gcloud couldn't describe" "data-standin is snapshot unknown" SNAPSHOT_ID=
refused_data "saying no disk size" "data-standin says no size of its disk" SNAPSHOT_GIB=0
printf 'other 7716453201188226150\n' >"${state}/data-snapshot"
refused_data "named as one there's none of" "other is snapshot unknown"
for words in 'data-standin' 'data-standin,size=9000 7716453201188226150' \
  'Data-standin 7716453201188226150' ''; do
  printf '%s\n' "${words}" >"${state}/data-snapshot"
  refused_data "named as '${words}'" "names no snapshot and id"
done
: >"${state}/data-snapshot"
refused_data "in an empty file" "names no snapshot and id"
printf 'data-standin 7716453201188226150\ndata-other 1\n' >"${state}/data-snapshot"
refused_data "named on two lines" "holds more than NAME ID on one line"
# Nor is a VM kept whose data disk was made of a snapshot made again
# under the name after it was described.
printf 'data-standin 7716453201188226150\n' >"${state}/data-snapshot"
: >"${ASKED}"
if FILLED_ID=999 MYCELIUM_ASKER=datas "${provider}" make c3-standard-4-spot --lasting 600 \
  2>"${said}"; then
  fail "it made a VM whose data disk is of another snapshot"
fi
grep -qF "data disk is of snapshot 999, not the 7716453201188226150 kept" "${said}" ||
  fail "a VM whose data disk is of another snapshot was refused for another reason: $(<"${said}")"
grep -q "^compute	instances	create	" "${ASKED}" ||
  fail "it never asked for the VM whose data disk is of another snapshot"
[[ -z "$(ls -A "${CLOUD}")" ]] || fail "a VM of another snapshot was left: $(ls "${CLOUD}")"
left=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
[[ -z "${left}" ]] || fail "a make refused for its data disk left its folder: ${left}"
rm "${state}/data-snapshot"

# A host key is read only of the instance made here, asked by its id
# before and after the read, and only as one ed25519 key on one line;
# none other is kept, and known_hosts is written whole or not at all.
fresh=$(MYCELIUM_ASKER=fresh "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made nothing fresh"
fresh=$(jq -r .place <<<"${fresh}")
# Nor of one whose boot disk is another, made again, or was ever
# detached, as to be written elsewhere.
for remade in INSTANCE_ID=1 REMADE_AFTER_KEY=1 DISK_SOURCE=other DISK_ID=1 \
  DETACHED_AT=2026-11-22T10:00:00.000-08:00; do
  if env "${remade}" "${provider}" link --realm work "${fresh}" </dev/null 2>/dev/null; then
    fail "it linked a VM made again under its name, said by ${remade}"
  fi
  [[ ! -e "${places}/${fresh}/known_hosts" ]] ||
    fail "it kept the host key of a VM made again under its name, said by ${remade}"
done
for bad in $'AAAAC3NzaC1lZDI1NTE5AAAAIStandInHostKeyStandInHostKeyStandInHostKey1\nssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIStandInHostKeyStandInHostKeyStandInHostKey2' \
  'ssh-rsa AAAAC3NzaC1lZDI1NTE5AAAAIStandInHostKeyStandInHostKeyStandInHostKey1' \
  AAAAC3NzaC1lZDI1NTE5AAAAIStandInHostKey; do
  if HOST_KEY=${bad} "${provider}" link --realm work "${fresh}" </dev/null 2>/dev/null; then
    fail "it linked with the host key ${bad}"
  fi
  [[ ! -e "${places}/${fresh}/known_hosts" ]] || fail "it kept the host key ${bad}"
done
# One said whole, its kind before it, as a node that publishes its own
# key says it, is kept as it was said, with no kind written twice.
whole="ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI$(printf 'b%.0s' {1..43})"
HOST_KEY=${whole} "${provider}" link --realm work "${fresh}" </dev/null ||
  fail "its fresh link failed, on a host key said with its kind"
kept_whole=$(cut -d' ' -f2- "${places}/${fresh}/known_hosts")
[[ "${kept_whole}" = "${whole}" ]] ||
  fail "its fresh link didn't keep the host key said with its kind as it was said"
# A glob no file matches stays as it was written, which names nothing:
# the bash a check runs in has no compgen to ask.
partial=("${places}/${fresh}"/known_hosts.*)
[[ ! -e "${partial[0]}" ]] || fail "it left a known_hosts it wrote part of"

# A VM Compute Engine no longer has is said gone, in the words mycelium
# takes as its letting it go, and never when the cloud can't be asked or
# its zone isn't found, which is no word of the VM.
said=${work}/said
masterless "${fresh}"
DESCRIBE_REFUSED=1 "${provider}" link --realm work "${fresh}" </dev/null 2>"${said}" ||
  fail "a link whose describe was refused failed: $(<"${said}")"
! grep -qF mycelium- "${said}" || fail "it said a VM it couldn't describe gone or stopped"
masterless "${fresh}"
ZONE_UNKNOWN=1 "${provider}" link --realm work "${fresh}" </dev/null 2>"${said}" ||
  fail "a link whose zone wasn't found failed: $(<"${said}")"
! grep -qF mycelium- "${said}" || fail "it said a VM gone or stopped when its zone wasn't found"
# The words are the provider's alone: a VM saying either of itself on its
# link's error output is passed on as the far end's, marked where the
# word stands, so it's the far end's however a line's start is read:
# past a space, a carriage return or an escape, or within a line. Read
# through a pipe, which ends only once all of it is said. Every other
# line the far end says reaches the node as it was said, since mycelium
# reads ssh's refusals there: one holding a backslash, an empty one,
# and what it said last with no line's end. A line longer than is passed
# on at once is passed on in parts, each marked as any line is, none
# longer than the 4096 bytes mycelium keeps of a line, so none is cut
# there, and one of exactly that length leaves no empty line after it.
# The provider runs in a UTF-8 locale here, as a user's service does,
# where a line of three-byte characters is three times as long in bytes
# as it counts in characters, so a most counted in characters would
# pass on 6000 bytes as one line.
far_gone="mycelium-gone: ${fresh} no longer exists"
far_stopped="mycelium-stopped: ${fresh} is TERMINATED"
refused='mycelium@10.128.0.7: Permission denied (publickey).'
indented='  Connection closed by 10.128.0.7 port 22'
printf -v long '%*s' 5000 ''
long=${long// /x}
printf -v wide '%*s' 2000 ''
wide=${wide// /$'\xe2\x82\xac'}
backslashed='it said C:\new\table and a\ b'
cut_off='cut off mid-li'
far_says=(
  "${far_gone}" "${far_stopped}" "${refused}" "${indented}"
  " ${far_gone}" $'\r'"${far_stopped}" $'\e[0m'"${far_gone}" "a session said: ${far_stopped}"
  "${long:0:2048}" "${long:0:2048}${far_gone}" "${long:0:2040}${far_stopped}" "${long}${far_gone}"
  "${backslashed}" '' "${wide}"
)
said_far=$(LC_ALL=C.UTF-8 FAR_SAYS=$(printf '%s\n' "${far_says[@]}") FAR_SAYS_LAST=${cut_off} \
  "${provider}" link --realm work "${fresh}" 2>&1 >/dev/null </dev/null) ||
  fail "a link whose far end said it was gone failed: ${said_far}"
# Its own line of the dial's stages comes first, before ssh begins, and
# is no word of the far end's.
[[ "$(head -n 1 <<<"${said_far}")" = "gcp-provider: the link to ${fresh} took "* ]] ||
  fail "a link whose far end spoke didn't say its stages first: ${said_far}"
said_far=$(tail -n +2 <<<"${said_far}")
for line in "${refused}" "${indented}" "${backslashed}" "${cut_off}"; do
  grep -qxF -- "${line}" <<<"${said_far}" ||
    fail "it didn't pass on a far end's line unchanged: ${line@Q} in ${said_far@Q}"
done
! grep -q '^mycelium-' <<<"${said_far}" ||
  fail "it passed on the far end's word that the VM is gone or stopped as its own: ${said_far}"
for line in "${far_gone}" "${far_stopped}" " ${far_gone}" "a session said: ${far_stopped}"; do
  grep -qxF -- "${line/mycelium-/far: mycelium-}" <<<"${said_far}" ||
    fail "it didn't pass on what the far end said, marked as the far end's: ${line@Q}"
done
! grep -qP '(?<!far: )mycelium-(gone|stopped):' <<<"${said_far}" ||
  fail "it passed on the far end's word that the VM is gone or stopped unmarked within a line"
empty=$(grep -cx '' <<<"${said_far}" || true)
[[ "${empty}" -ge 1 ]] || fail "it dropped an empty line the far end said"
[[ "${empty}" = 1 ]] || fail "it passed on an empty line the far end never said"
while IFS= read -r line; do
  [[ "${#line}" -le 4096 ]] ||
    fail "it passed on a far end's line longer than mycelium keeps of one, of ${#line} bytes"
done <<<"${said_far}"
# Eleven short lines, one of them empty and one with no end, one of
# exactly the most passed on at once, two of two parts and two of three.
[[ "$(wc -l <<<"${said_far}")" = 22 ]] ||
  fail "it passed on the far end's 16 lines as $(wc -l <<<"${said_far}"), not 22"
# What passes the far end's words on holds no end of the link itself. It
# lives as long as anything holds ssh's error output, as the tunnel's
# helper may past ssh's end, which the stand-in ssh leaves a child doing
# until the fifo it's given is written. The far end's line is read first,
# so what passes it on is known to be running, and the link is waited
# for, so ssh is known to have ended: the link's output is then at its
# end, which a read that waits for nothing finds, unless something holds
# it still. The first read gives up after two minutes, far past any
# pass, so a far end's line held back until its output ends fails here,
# saying so, where it would otherwise never end.
mkfifo "${work}/lingers" "${work}/link-out" "${work}/link-said"
exec 5<>"${work}/lingers"
FAR_SAYS=lingering FAR_LINGERS="${work}/lingers" "${provider}" link --realm work "${fresh}" \
  </dev/null >"${work}/link-out" 2>"${work}/link-said" &
linking=$!
exec 3<"${work}/link-out" 4<"${work}/link-said"
IFS= read -r -t 120 heard <&4 || true
# The link's own line of its dial's stages comes before the far end's.
if [[ "${heard}" = "gcp-provider: the link to ${fresh} took "* ]]; then
  IFS= read -r -t 120 heard <&4 || true
fi
linked=0
wait "${linking}" || linked=$?
held=no
read -r -t 0 -u 3 || held=yes
printf '\n' >&5
cat <&4 >/dev/null
exec 3<&- 4<&- 5>&-
[[ "${linked}" = 0 && "${heard}" = lingering ]] ||
  fail "a link whose tunnel's helper outlasts ssh ended ${linked}, saying ${heard@Q}"
[[ "${held}" = no ]] ||
  fail "what passes on the far end's words held the link's output past ssh's end"
[[ "$(<"${places}/${fresh}/project")" = made-up-project ]] ||
  fail "it kept no project with its place"
rm "${CLOUD}/${fresh}"
# A place made in another project, or before its project was kept, isn't
# said gone for this project not finding it: a project changed in the
# package would otherwise say every live VM gone, and the node would
# release each. Its link goes on to its tunnel as any link that can't
# ask does, which the stand-in ssh lets through here.
mv "${places}/${fresh}/project" "${places}/${fresh}/project.kept"
printf 'another-project\n' >"${places}/${fresh}/project"
for whose in 'made in another project' 'whose place kept no project'; do
  : >"${ASKED}"
  masterless "${fresh}"
  linked=0
  "${provider}" link --realm work "${fresh}" </dev/null 2>"${said}" || linked=$?
  ! grep -qF mycelium- "${said}" || fail "it said gone or stopped a VM ${whose}"
  [[ "${linked}" = 0 ]] || fail "its link to a VM ${whose} ended ${linked}: $(<"${said}")"
  grep -q '^ssh' "${ASKED}" || fail "its link to a VM ${whose} opened no tunnel"
  rm -f "${places}/${fresh}/project"
done
mv "${places}/${fresh}/project.kept" "${places}/${fresh}/project"
# Said gone before its host key is asked for, so a VM taken back before
# its first link is let go too, which asking for its key would only call
# out of reach.
mv "${places}/${fresh}/known_hosts" "${places}/${fresh}/known_hosts.kept"
: >"${ASKED}"
masterless "${fresh}"
if "${provider}" link --realm work "${fresh}" </dev/null 2>"${said}"; then
  fail "it linked a VM Compute Engine no longer has"
fi
[[ "$(<"${said}")" = "mycelium-gone: ${fresh} no longer exists" ]] ||
  fail "a link to a VM Compute Engine no longer has said other than that it's gone: $(<"${said}")"
! grep -qE "${tunnel}" "${ASKED}" || fail "it opened a tunnel to a VM Compute Engine no longer has"
! grep -qF get-guest-attributes "${ASKED}" ||
  fail "it asked a VM Compute Engine no longer has for its host key"
"${provider}" release "${fresh}" || fail "it released nothing fresh"
# A place released is gone by its mark alone, even where Compute Engine
# can't be listed, since its release got as far as deleting.
if LIST_REFUSED=1 "${provider}" link --realm work "${fresh}" </dev/null 2>"${said}"; then
  fail "it linked a place released"
fi
[[ "$(<"${said}")" = "mycelium-gone: gcp-provider released ${fresh}" ]] ||
  fail "a link to a place released said other than that it's gone: $(<"${said}")"
# Nor is a place whose folder is gone said gone while Compute Engine
# still lists a VM of its name (F11).
held=$(MYCELIUM_ASKER=held "${provider}" make c3-standard-4-spot --lasting 600) ||
  fail "it made nothing to hold"
held=$(jq -r .place <<<"${held}")
mv "${places}/${held}" "${state}/held-away"
if "${provider}" link --realm work "${held}" </dev/null 2>"${said}"; then
  fail "it linked a place whose folder is gone"
fi
! grep -qF mycelium-gone "${said}" || fail "it said gone a VM Compute Engine still lists"
mv "${state}/held-away" "${places}/${held}"
"${provider}" release "${held}" || fail "it released nothing held"
[[ ! -e "${CLOUD}/${held}" ]] || fail "its release left the VM held"

# A name being made is never made again, whatever the cloud would say: the
# names of the next few seconds are each being made already. Each says it
# ended, so it counts for neither the fold nor the most, and only its name
# stands in the way.
start=$(date +%s)
for second in $(seq "${start}" "$((start + 30))"); do
  mkdir -p "${places}/made-gcp-machine-again-${second}"
  printf 'again\n' >"${places}/made-gcp-machine-again-${second}/asker"
  printf '1\n' >"${places}/made-gcp-machine-again-${second}/ends"
done
: >"${ASKED}"
if MYCELIUM_ASKER=again "${provider}" make c3-standard-4-spot --lasting 600 2>/dev/null; then
  fail "it made again a name being made already"
fi
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud for a name being made already"
rm -r "${places:?}"/made-gcp-machine-again-*

: >"${ASKED}"
if "${provider}" release another-host-1 2>/dev/null; then
  fail "it released a machine it never makes"
fi
[[ ! -s "${ASKED}" ]] || fail "it asked gcloud about a machine it never makes"
