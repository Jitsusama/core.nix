# shellcheck shell=bash # writeShellApplication gives it bash.
# shellcheck disable=SC2310 # each gcloud and out_of_stock in a test is asked for its answer: a refusal is read, not a fault to stop at.
# mycelium's provider of spot VMs in Compute Engine.
#
# Long because make, link, run and release each lean on the same
# settings, place folders and checks of the VM made (made, same_vm,
# host_key), which change together; keep, which changes for a reason of
# its own, lives in keep.sh, and list, which reads no place's folder,
# in list.sh.
#
# It's asked as mycelium's PROTOCOL.md says ("Offers" and making a
# machine):
#
#   gcp-provider offers
#   gcp-provider make SHAPE --lasting SECONDS     (MYCELIUM_ASKER said)
#     [--no-seats WHY] [--builder]                (a machine for one purpose)
#   gcp-provider link --realm REALM PLACE
#   gcp-provider bulk --realm REALM PLACE
#   gcp-provider run PLACE -- WORDS
#   gcp-provider release PLACE [--lines-lost]
#   gcp-provider stop PLACE                       (MYCELIUM_ASKER said)
#   gcp-provider start PLACE                      (MYCELIUM_ASKER said)
#   gcp-provider adopt-boot PLACE DISK-ID         (MYCELIUM_ASKER said)
#   gcp-provider let-read PLACE ASKER             (MYCELIUM_ASKER said)
#   gcp-provider read PLACE FROM                  (MYCELIUM_ASKER said)
#   gcp-provider unread PLACE FROM                (MYCELIUM_ASKER said)
#   gcp-provider keep PLACE --lasting 0           (the person alone; keep.sh)
#   gcp-provider list                             (every machine rented; list.sh)
#   gcp-provider list --mark WORD                 (MYCELIUM_ASKER said; the places that bear a mark)
#   gcp-provider masters PLACE                    (its ssh masters: account, start, age, link)
#
# Each machine is a spot VM booting the image package.nix names, whose node
# joins this machine's realm as a worker under the VM's own name, which is
# its place. It is named PREFIX-ASKER-TIME, PREFIX the words package.nix
# gives every machine's name to open with, so the account the provider acts
# as may be held to those names, labelled at insert, and deleted by Compute
# Engine at its
# end whatever happens here, and by `release`, which its node asks for
# once its work ends. It runs as no account, so nothing on it can take a
# token from the metadata server: cells run there, and the agents' account
# it once ran as could make and delete VMs. Its node's idle self-delete
# needs a token, so it does nothing on these machines, and the machine
# never stops itself, since a stopped VM may lose its end: only `stop`,
# asked here, stops one. Nothing of Joel's
# reaches it either: it has no public address, it carries the network tag
# package.nix names, which a firewall may hold it by, and
# the link reaches it over Google's IAP tunnel with a key made for that
# machine alone, whose private half stays here. Its host key is never taken
# on trust through the tunnel: the VM publishes it over Google's API,
# and it is read once, before any cell runs there, and
# kept. The exceptions are kept machines: the person's, and an agents'
# room (c3-standard-22-room), standard, with no end, released only by its
# own asker or the person. Each ssh forwards nothing, runs no local command and offers no
# agent, and each terminal opened by `run` is written down in `openings`,
# with the time, the VM and who asked, on ISXEG8's terms (aa732323,
# 6192d07b). package.nix puts the settings in place.
#
# What its offers and each made node declare is package.nix's to say: a
# reach no other machine of the realm declares has work that needs it,
# and may cost, placed only on a machine this provider makes (KP0L6A,
# 21 November), which is how a driver asks for one through the node. It
# says too that an agent's fenced run there, strict or fenced, goes only
# through pi's strict fence, with no builder, forge or secret.
# `run` is not such a run: it opens a shell as the VM's worker, outside
# pi's fence, which can run anything there but sudo, at a terminal, so
# it is opened only for the asker the VM was made for, or the person on
# any place, and written down.
# `stop` stops a place's VM and deletes nothing, keeping its disk and all
# it holds for a later look, since a release deletes the disk with the VM.
# It is mycelium's word for no node: it is asked of this program alone,
# by the asker the VM was made for or the person, and each stop and each
# refusal is written down in `stops`. A stopped VM may lose its end, since
# Compute Engine counts a run's duration again from each start, so only
# its release deletes it.
# `start` starts a place's stopped VM again, on the disk it kept, for
# the same askers, while room is left under the most, and is written
# down in `stops` as a stop is. Its end counts from the start, as
# Compute Engine counts it. It answers once the VM's boot says it
# answers, or four minutes after it was asked, so its node's first dial
# meets a machine that answers.
# `read` has a place read a stopped place's disks, as copies attached
# read-only, so what a stopped VM's lanes left is taken off it without
# starting it or touching its disks; `let-read` is how the stopped
# place's asker lets another asker's place read them, and `unread`
# deletes the copies. Each is written down in `stops` as well.
# `link`, `bulk` and `release` are asked by the node, which says no
# asker for them (PROTOCOL.md, "Offers"): its booking of each machine
# to the asker its make was told is what holds them, and a caller reaching this
# program directly isn't held by it (ISXEG8 98c311e4).
#
# Long because it is one program package.nix builds from one file: its
# ten words read the same settings and the same places, refuse by the
# same rules of who asked and which VM was made here, and a check hurries
# its waits by a text swap in this file.
set -euo pipefail
# Every shape below is held in C's order of letters, whatever locale the
# node that runs this was started in: under en_US.UTF-8, [a-z] takes in
# letters such as ö, and a name is held to these so it reaches gcloud,
# ssh and a machine's metadata as plain words.
LC_ALL=C

project=${GCP_PROVIDER_PROJECT:?package.nix names the project}
acts_as=${GCP_PROVIDER_ACTS_AS:?package.nix names the account the provider acts as}
zones=${GCP_PROVIDER_ZONES:?package.nix names the zones}
subnet=${GCP_PROVIDER_SUBNET:?package.nix names the subnet}
image=${GCP_PROVIDER_IMAGE:?package.nix names the image}
# The oldest image a make may fall back to while $image has no id
# logged, by its place among the images the image's make logged with an
# id and the commit it was landed from, the first being 1 (logged_image;
# HBZALA 87a28855).
floor=${GCP_PROVIDER_IMAGE_FLOOR:?package.nix names the oldest image a make falls back to}
[[ "${floor}" =~ ^[1-9][0-9]{0,5}$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_IMAGE_FLOOR is ${floor}, not the number of a logged image" >&2
  exit 1
}
labels=${GCP_PROVIDER_LABELS:?package.nix names the labels}
realm=${GCP_PROVIDER_REALM:?package.nix names the realm}
from=${GCP_PROVIDER_FROM:?package.nix names this machine}
declared=${GCP_PROVIDER_DECLARED:?package.nix names what a node declares}
tunnel_gcloud=${GCP_PROVIDER_TUNNEL_GCLOUD:-gcloud}
# The light tunnel, a program package.nix may name, which takes gcloud's
# own words and acts as the account gcloud impersonates. It holds the
# tunnel only to a place whose `tunnel` file says `iap-tunnel`, so it
# is tried on one place before the rest, and taking that file away
# puts the place back on gcloud at its next dial (G9XNTT 448b2913).
iap_tunnel=${GCP_PROVIDER_IAP_TUNNEL:-}
# The most places here that may be short of their end at once, for any
# askers, since each is a VM billing.
most=${GCP_PROVIDER_MOST:?package.nix names the most places}
[[ "${most}" =~ ^[1-9][0-9]{0,3}$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_MOST is ${most}, not a number of places" >&2
  exit 1
}
# The most sessions a machine made here holds, offered beside what its
# node declares, so the node asking makes another VM for a start past it
# rather than packing every session onto the first (KP0L6A e0a9fc78).
sessions=${GCP_PROVIDER_SESSIONS:?package.nix names the most sessions a machine holds}
[[ "${sessions}" =~ ^[1-9][0-9]{0,2}$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_SESSIONS is ${sessions}, not a number of sessions" >&2
  exit 1
}
# What every machine made here is named by, and the network tag each
# carries. The prefix is read into patterns as it stands, so it is held
# to the letters a VM's name takes and to ending at a hyphen.
prefix=${GCP_PROVIDER_PREFIX:?package.nix names what a machine name opens with}
[[ "${prefix}" =~ ^[a-z][a-z0-9-]{0,30}-$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_PREFIX is ${prefix}, not small letters, digits and hyphens ending at a hyphen" >&2
  exit 1
}
tag=${GCP_PROVIDER_TAG:?package.nix names the network tag}
# Under the folder of the account's state package.nix names: one the
# agents' fence empties for every fenced command (ISXEG8 631c936e) lets
# no agent read a VM's private keys.
state=${XDG_STATE_HOME:-${HOME}/.local/state}/${GCP_PROVIDER_STATE:?package.nix names the folder of its state}
places=${state}/places
# ssh's shared connections, beside the keys rather than in the runtime
# folder, which fenced agents see: a master's socket runs anything its
# account can on the VM, as the key does, so it is no easier to reach.
masters=${state}/ssh
# The tunnels' error output, a file a tunnel (kept_by).
tunnels=${state}/tunnels
keeping=
# A mark for each place released here, written before its release deletes
# anything and kept a day, past any VM's twelve hours.
released=${state}/released
openings=${state}/openings
stops=${state}/stops
# The log of the image's make, a line of JSON for each image it made or
# refused, where whatever publishes the image keeps it (ISXEG8's F18),
# and the name each line says the commit it was landed from by.
images=${state}/images.jsonl
landed_as=${GCP_PROVIDER_IMAGE_LANDED:?package.nix names what the log says a landed commit by}
# gcloud's file logs grew to 7 GiB on one machine by 18 November,
# none read.
export CLOUDSDK_CORE_DISABLE_FILE_LOGGING=1
# Every call acts as the agents' account, whoever runs the provider: a
# node's release ran as Joel on 30 November, and the project's calls are
# to be the agents', never his (M6HZ8T e70749e5, ISXEG8 0c1d65a1).
export CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT=${acts_as}
# On a machine with no login of gcloud's, as a room is, package.nix names
# the file that machine is fed an access token in, the person's, good for
# an hour and fed again before it ends. Every call starts from it as it
# reads at that call, and still acts as the agents' account: gcloud mints
# that account's token from it for the one call and writes none down, so
# the project's log tells the provider's calls from the person's (HBZALA
# 14136e23). None named leaves gcloud its own login.
token_file=${GCP_PROVIDER_TOKEN_FILE?package.nix names the file of the fed token, or says there is none}
[[ -z "${token_file}" ]] || export CLOUDSDK_AUTH_ACCESS_TOKEN_FILE=${token_file}
# Where the realm's necromass gatherer is linked, which a release runs
# before it deletes a VM (release), or nothing, where none is run.
gather=${GCP_PROVIDER_GATHER?package.nix names where the necromass gatherer is linked, or says there is none}

# Every call to the cloud ends within ten minutes, or the $within seconds
# its caller sets, so a node's make or release never hangs on one: a
# create cut off is deleted by its name, unless it's still being made.
#
# The account it acts as is named on every call, not only in the
# environment: on a room, gcloud is the token feed's stub, behind sudo,
# whose env_reset would drop CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT and
# leave the call as the feed's own account. The judge reads the flag as
# plain when written with = (HBZALA c79381be).
#
# The seconds one call has, and the second a make's asks after its own
# end are over by, are each set by the call or the make it bounds and by
# nothing else: read from whatever started this program, one could take
# a bound off and the other put words into a sum.
within=
settle_by=
gcloud() {
  local as=()
  if [[ -n "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT:-}" ]]; then
    as=("--impersonate-service-account=${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT}")
  fi
  timeout "${within:-600}" gcloud "${as[@]}" "$@"
}

# Each shape: its name, the machine type, its cores, its memory in GiB and
# its hourly cost in USD, at the spot list price in us-central1 rounded up,
# so the cost said is never below what it is: c3-standard-22 was 0.413 on
# 20 November, and C3 is priced by the core and the GiB alike. Each adds
# 0.05 for its two disks, 300 GiB of pd-balanced at 0.10 a GiB a month,
# 0.041 an hour. The standard ones, the person's and the room, are at the
# standard price, as keep.sh's kept_hourly says. The 96-core room is the
# shape every agents' room has been made as since 1 December, at the
# cost the provider those were made with said for it. The 88-core and
# 176-core C3 rooms are rooms as it is, of another series, where N2's
# quota is nearly spent (WCJQSG 31d58105): standard, at 4.4354 and
# 8.8708 an hour on 7 December, rounded up.
shapes=(
  "c3-standard-4-spot c3-standard-4 4 16 0.13"
  "c3-standard-8-spot c3-standard-8 8 32 0.21"
  "c3-standard-22-spot c3-standard-22 22 88 0.47"
  "c3-standard-22 c3-standard-22 22 88 1.16"
  "c3-standard-22-room c3-standard-22 22 88 1.16"
  "n2-standard-96-room n2-standard-96 96 384 4.70"
  "c3-standard-88-room c3-standard-88 88 352 4.49"
  "c3-standard-176-room c3-standard-176 176 704 8.93"
)
# The shapes offered, of those: only the 22 cores at the standard price
# is offered for the person's machine, which keep makes standard. An
# agent's make of it is still spot, whose cost is below the one said.
read -r -a offered <<<"${GCP_PROVIDER_OFFERED:?package.nix names the shapes offered}"
# One machine type is made, n2-standard-96 (Joel, 15 December: "they
# should all be the same types, with the same capabilities"; "one machine
# type"). Of the two that stood, a c3-standard-88 cost 1.68 times an
# n2-standard-96 for eight fewer cores. A c3 shape stays in the table so
# a list still prices the c3 machines that stand, stopped or running, but
# it is neither offered nor made. package.nix names the type, and only
# the provider's checks, whose stand-ins make the small c3 shapes, name
# none.
made_type=${GCP_PROVIDER_MACHINE_TYPE?package.nix names the one machine type made, or none for its checks}
# The boot disk's size in GiB and its kind, as package.nix says them: 100
# GiB of pd-balanced unless it says otherwise, room for a session's tree,
# a cargo target and a carried Nix closure beside the system and its
# store (1OGSE7, 23 November). Machines have been made and read with two
# kinds: on 1 December a pd-ssd disk of 1,000 GiB read a 75 GiB file in
# order at 733 MiB/s where pd-balanced disks of 400 read it at about
# 310, and a first checkout took as long on either. A size under the
# image's own disk makes nothing (logged_image). The cost an offer says
# is the machine's alone, as it was: its disk's is beside it.
disk_gib=${GCP_PROVIDER_DISK_GIB:?package.nix names the size of the boot disk}
# A whole number of GiB, as package.nix holds it too, since it's
# multiplied for an offer and said to the create: 65,536 is the largest
# disk Compute Engine makes.
[[ "${disk_gib}" =~ ^[1-9][0-9]{0,4}$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_DISK_GIB is ${disk_gib}, not a number of GiB" >&2
  exit 1
}
disk_type=${GCP_PROVIDER_DISK_TYPE:?package.nix names the kind of the boot disk}
# Each machine's second disk, its data disk, which the image mounts for
# worker: room for what is too large to fetch for each VM, as a
# repository's objects, a tree of them and a file cache (1OGSE7, 23
# November). package.nix names it: the VM's name and that name are the
# disk's, and the name alone is its device's. It's made with the VM and
# goes with it, of the snapshot the file NAME-snapshot names, so what it
# holds needn't be fetched for each VM, or blank (the image formats a
# blank one) while there's no such file. Its size in GiB and its kind
# are package.nix's, as the boot disk's are: the rooms of 3 December
# hold 1,000 of pd-ssd, for many sessions' trees and the read rate
# above. It's never smaller than the snapshot's own disk.
data_disk=${GCP_PROVIDER_DATA_DISK:?package.nix names the data disk}
[[ "${data_disk}" =~ ^[a-z][a-z0-9]{0,15}$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_DATA_DISK is ${data_disk}, not one short word of small letters and digits" >&2
  exit 1
}
data_gib=${GCP_PROVIDER_DATA_GIB:?package.nix names the size of the data disk}
[[ "${data_gib}" =~ ^[1-9][0-9]{0,4}$ ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_DATA_GIB is ${data_gib}, not a number of GiB" >&2
  exit 1
}
data_type=${GCP_PROVIDER_DATA_TYPE:?package.nix names the kind of the data disk}
# The script each machine made here runs as root at every boot, as
# Compute Engine's `startup-script`, where package.nix names one, or
# none: the rooms' own bar, which the provider that made them passed at
# each make and no image holds. A make looks for it before it keeps a
# place (make_machine), so one that can't be read makes nothing rather
# than a machine without it, and stops no link, run or release.
# package.nix says it on every build, blank where it names none, so a
# provider never takes one from whoever runs it.
room_bar=${GCP_PROVIDER_ROOM_BAR?package.nix names the startup script, or says there is none}
# The program run for each machine once its make has ended, where
# package.nix names one, or none: what the realm hands a machine that
# only a hand holding the cloud's account can lay, as a key wrapped to
# its own TPM, which it can do only once the machine has booted and
# said what to wrap to (after_make). Said on every build, blank where
# none is named, as the startup script is.
after_make=${GCP_PROVIDER_AFTER_MAKE?package.nix names the program run after each make, or says there is none}
# The program that says a token for the cloud's API, handed on to the
# program run after a make so it asks the cloud as the provider does.
api_token_program=${GCP_PROVIDER_API_TOKEN?package.nix names the token program, or says there is none}
# Files each machine made here is given as keys of its metadata, as
# KEY=FILE words with commas between, passed beside the startup script,
# where package.nix names any: what its image reads at its first boot,
# as a room's door, which no image holds either. Said on every build,
# blank where none is named, and looked for before a place is kept, as
# the startup script is. package.nix refuses a key the make writes
# itself, and a key or a file with a comma, `=` or space in it.
metadata_files=${GCP_PROVIDER_METADATA_FILES?package.nix names the files a make gives as metadata, or says there are none}
# The snapshot each machine's data disk is made of, as "NAME ID" on one
# line, kept by the hand that snapshotted the disk it was filled on, or
# no file. As with the image, it's taken only by the id kept: described
# before the create, and the disk made checked after it, so one deleted
# and made again under its name is never a VM's data. Whatever the
# filled disk held becomes every later VM's data disk, so it's filled by a
# VM of its own that runs no agent's session. A file that names no
# snapshot there by that id stops every make until it's put right or
# removed, which makes blank disks again.
data_snapshot=${state}/${data_disk}-snapshot
# Whether a make gives a machine its data disk by a clone of a disk
# the zone keeps filled of that snapshot, where package.nix says so,
# or blank: each zone a make lands in then keeps one such disk, of
# the data disk's size, which the realm pays for (clone_data).
data_clones=${GCP_PROVIDER_DATA_CLONES?package.nix says whether a make clones its data disk, or leaves it blank}
# The longest a machine lives, as Compute Engine's run duration holds it:
# twelve hours.
lasts=43200
# The longest a create is waited on. Mycelium's node waits five minutes
# for make's answer and then kills it (mycelium's MADE_WITHIN), which
# would leave its VM billing under a name nobody keeps, and a standard
# c3-standard-22 took 4 minutes 48 seconds to start in us-central1-a on
# 26 November. So the create's wait ends first, leaving the rest of the
# make its describes, and a VM still being made is taken as made.
create_within=120
# The longest a make waits for a VM to be made, counted from its start:
# the create's wait and each ask about one still being made end by it,
# and no zone is asked for a create after it. So a make that then fails
# has the last minute of the node's five to ask for the delete of what
# it asked for (unmake); the delete, once asked for, is Compute Engine's
# to finish, whatever becomes of the make. Without it a create waited on
# for its whole two minutes and asked about for two more left that
# delete seconds before the node's kill.
answer_within=240
# The seconds a make by the cloud's API waits for its insert to end
# before it answers with the VM the insert names, the insert running
# still, once the cloud says that VM's disks as made of the image and
# the data asked (insert_made). The cloud ended the inserts of the 22
# rooms home made on 17 and 18 December 1 min 36 s to 7 min 19 s after
# taking them, each filling its 1 TB data disk of the snapshot before
# its VM ran, 9 of them past the make's 240 s, which would have failed
# the make and deleted each; and home's node heard the make of one of
# them 139 s after it asked (GEC99M 826f526f). A refusal said in these
# seconds still ends the make, or tries the next zone: the project's
# refused inserts said a zone out of stock 4.4 s on and a quota run
# out 10 to 16 s on (10 December). One said later, as a zone out of
# stock was 3 min 42 s and 8 min 8 s into a fill (5 December), would
# have outrun the make's wait anyway; the place's first link reads it
# and says the place gone (host_key), so its node releases it.
insert_within=15
# The longest a place's first link waits on an insert its make left
# running before it asks the VM for its host key as of one made: past
# the 7 min 19 s the longest insert above took, and short of the
# fifteen minutes a node gives a first link (mycelium's
# UNHEARD_HELLO_WITHIN) with the five a host key is then waited on.
insert_runs_for=540
# The seconds between two asks about an insert a first link waits on.
insert_every=10
# The seconds between two asks about a create still being made.
ask_every=5
# The seconds a make gives a clone of its zone's filled disk, the ask
# and the wait on it together, before it fills from the snapshot
# instead: a clone took 6.1 s at home on 18 December (PUR3W9
# 336fe1d9), and each second waited past that is one the fill it
# falls back to, two minutes and more of the make's four, no longer
# has. A clone not had is deleted in twenty more at the most (unclone).
clone_within=25
# The seconds a make here leaves between two clones of one zone's
# filled disk: the cloud makes one clone of a disk in thirty seconds
# and ends a second as asked too soon, as it did one asked 1.06 s
# after another at home on 18 December (PUR3W9 336fe1d9). Ten more
# than the cloud's, since it isn't said whether its thirty count from
# a clone's ask or from its end, six seconds on. A provider of
# another cloud says that cloud's own.
clone_every=40
# The seconds past a make's own end by which its asks after that end are
# over, taken together: the two describes of a VM taken as made and, of
# a make that then fails, unmake's first list, twenty seconds each at
# the most. So the delete is asked for twenty seconds before the node's
# kill at the latest, where three waits of twenty after that end would
# ask for it at the kill.
settle_within=40
# The longest a start waits for its machine's boot to say it answers,
# counted from when the start was asked (boot_answers). Mycelium's node
# waits five minutes for a start's answer (STARTED_WITHIN), and a start
# by gcloud took 116 to 148 s to be answered on 1 December, so this
# leaves a minute of the five for the rest of the start.
boot_within=240
# The seconds between two reads of a boot's word: the cloud answers ten
# reads of one VM's guest attributes a minute at the most.
boot_every=7
# The longest gcloud is given to read a boot's word: under its own 600 s
# one read could hold a start past the five minutes mycelium gives it.
boot_read_within=20
# An agents' room is a machine kept for days, as the person's is, so the
# sessions carried to it outlive any twelve hours (WCJQSG b5f0e58a, after
# Joel's ruling of 25 November that cloud hosts live for days): its offer
# says it lives thirty days, so only work that says it lasts past twelve
# hours is passed the other offers for it, and it's tainted prefer_not,
# so work that says nothing of how long it lasts is never given one while
# a spot machine would take it.
room_lasts=2592000
room_taint='{"key": "kept-room", "effect": "prefer_not", "why": "a room is kept for days, billing standard until its release"}'
# Whether a room is made as the one account package.nix names, which may
# only read a cache its image mounts and whose token that image gives
# root alone, scoped to reading Cloud Storage; package.nix says, and
# nothing else is ever made with an account (ISXEG8 707e97e7).
room_reads_cache=${GCP_PROVIDER_ROOM_READS_CACHE:?package.nix says whether a room reads the cache}
# The cells that feed agents' shared machines, space-separated.
feeders=${GCP_PROVIDER_FEEDERS-}
room_account=${GCP_PROVIDER_ROOM_ACCOUNT?package.nix names the account a room reading the cache is made as, or says there is none}
[[ "${room_reads_cache}" != 1 || -n "${room_account}" ]] || {
  printf 'gcp-provider: %s\n' "GCP_PROVIDER_ROOM_READS_CACHE is 1 and GCP_PROVIDER_ROOM_ACCOUNT names no account to make a room as" >&2
  exit 1
}
# The end a kept machine says it leaves at, the person's from its make or
# its keep, which mycelium reads as none that any work outlasts. The
# machine itself is told none, so it declares no leave time and its node
# never hands its work over (node-said.sh; KP0L6A bff3e519).
kept_until=9999-01-01T00:00:00Z
kept_said=none
gib=1073741824

fail() {
  printf 'gcp-provider: %s\n' "$*" >&2
  exit 1
}

# Says a machine no longer exists in mycelium's own words, a line that
# starts `mycelium-gone:`, which alone lets the node let a machine go
# rather than dial it again each minute as one out of reach.
gone() {
  printf 'mycelium-gone: %s\n' "$*" >&2
  exit 1
}

# Says a machine exists but is stopped, in mycelium's own words, a line
# that starts `mycelium-stopped:`, which has the node keep it, never
# releasing it, since a stopped VM keeps the homes its lanes left, and
# stop dialling it until it's named afresh, since a dial before then
# only fails again. It ends 69, as a service unavailable, before any
# tunnel is opened to it.
stopped() {
  printf 'mycelium-stopped: %s\n' "$*" >&2
  exit 69
}

offers() {
  local line shape type cores memory hourly lives taints
  for line in "${shapes[@]}"; do
    read -r shape type cores memory hourly <<<"${line}"
    [[ " ${offered[*]} " = *" ${shape} "* ]] || continue
    [[ -z "${made_type}" || "${type}" = "${made_type}" ]] || continue
    lives=${lasts}
    taints=[]
    if is_room "${shape}"; then
      lives=${room_lasts}
      taints="[${room_taint}]"
    fi
    jq -nc --arg shape "${shape}" --argjson cores "${cores}" \
      --argjson memory "$((memory * gib))" --argjson disk "$((disk_gib * gib))" \
      --arg hourly "${hourly}" --argjson lasts "${lives}" --argjson taints "${taints}" \
      --slurpfile declared "${declared}" --argjson sessions "${sessions}" \
      '{shape: $shape,
        facts: {system: "linux", arch: "x86_64", cores: $cores, memory: $memory,
                disk: $disk, declared: $declared[0]},
        costs: {hourly: $hourly, currency: "USD"}, lasts: $lasts}
        | .facts.declared.sessions_at_most = $sessions
        | .facts.declared.taints += $taints'
  done
}

# Whether the shape $1 is an agents' room's.
is_room() {
  [[ "$1" = *-room ]]
}

# Where the node finds the rooms agents' sessions go to, one machine's
# name a line (KP0L6A 75b06c6a), until it counts a room it made from the
# make itself. A room made here is listed once made, and a place released
# here leaves the list; any other line, as S99IA2 keeps there, stays.
agent_rooms=${XDG_STATE_HOME:-${HOME}/.local/state}/mycelium/agent-rooms
# The list's new name, which the node reads beside the old as one set
# (PLS8QX 344f401b; KP0L6A 107372e1): a machine named in either is the
# agents'. Nothing here writes a machine into it, and it is never made
# here; a release takes its machine out of it where it stands, so a
# name the node wrote there doesn't outlive its machine.
agent_machines=${agent_rooms%/*}/agent-machines

# Lists the machine $1 in agent_rooms, or with $2 gone, takes it out of
# agent_rooms and of agent_machines where that stands.
rooms_say() {
  local name=$1 how=${2:-made}
  lists_say "${agent_rooms}" "${name}" "${how}"
  [[ "${how}" != gone || ! -e "${agent_machines}" ]] || lists_say "${agent_machines}" "${name}" gone
}

# Lists the machine $2 in the list $1, or with $3 gone, takes it out:
# the whole list is written beside it and renamed over it, one writer at
# a time under the list's own lock, so the node never reads half of one.
lists_say() {
  local list=$1 name=$2 how=${3:-made} held new line
  mkdir -p "${list%/*}"
  : >>"${list}"
  exec {held}>>"${list}.lock"
  flock -w 30 "${held}" || fail "another make or release held ${list}.lock for 30 seconds"
  new=$(mktemp "${list}.XXXXXX")
  while IFS= read -r line || [[ -n "${line}" ]]; do
    [[ "${line}" = "${name}" ]] || printf '%s\n' "${line}"
  done <"${list}" >"${new}"
  [[ "${how}" = gone ]] || printf '%s\n' "${name}" >>"${new}"
  chmod 0644 "${new}"
  mv "${new}" "${list}"
  exec {held}>&-
}

# The machine type of the shape $1, or nothing for one not offered.
machine_type() {
  local line shape type rest
  for line in "${shapes[@]}"; do
    read -r shape type rest <<<"${line}"
    [[ "${shape}" = "$1" ]] && printf '%s\n' "${type}"
  done
  return 0
}

# Who asks, as mycelium says it in MYCELIUM_ASKER. Every machine here
# costs and a run's shell is an account on one, so who asks is said or
# nothing is done: a node older than this one doesn't say, and an agent no
# session is proved for is unknown, in any case or punctuation.
asker_said() {
  local asker=${MYCELIUM_ASKER:-} folded
  [[ -n "${asker}" ]] || fail "nothing is done for an asker that isn't said"
  # Its callers read it through a command substitution, which drops a
  # trailing newline, so 'person' and a newline would otherwise be taken
  # for the person.
  [[ "${asker}" != *[[:cntrl:]]* ]] || fail "nothing is done for an asker holding a control character"
  folded=$(printf '%s' "${asker}" | tr '[:upper:]' '[:lower:]' | tr -cd 'a-z0-9')
  [[ "${folded}" != unknown ]] || fail "nothing is done for an unknown asker"
  printf '%s\n' "${asker}"
}

# Sets `place_ends` to the second the place whose folder is $1 ends at, or
# to nothing for one that
# ends only at its release. A place keeping no end, as one made before
# ends were kept or by a make cut off before it kept one, or keeping one
# that isn't a time or is too long to compare, ends an hour past the
# longest a VM made at its name's second may stand; one whose name holds
# no second ends at its release, as does one keeping `release` for its
# end, which a start writes for a VM that keeps no run, and as one the
# person kept does (keep.sh). It is set rather than said, and the file
# read by the shell itself, so that a count of every place here starts
# no process for each: at 137 places, on 18 December, a start spent
# 1.3 s starting four hundred of them before the cloud heard it.
place_ends=
place_end() {
  local ends made_at
  place_ends=
  [[ ! -e "$1/kept" ]] || return 0
  { ends=$(<"$1/ends"); } 2>/dev/null || ends=
  [[ "${ends}" != release ]] || return 0
  if [[ ! "${ends}" =~ ^[1-9][0-9]{0,17}$ ]]; then
    made_at=${1##*-}
    [[ "${made_at}" =~ ^[1-9][0-9]{0,11}$ ]] || return 0
    ends=$((made_at + lasts + 3600))
  fi
  place_ends=${ends}
}

# A VM's name keeps only its asker's fold, so two askers of one fold
# would name their VMs alike (ISXEG8 37eef9d4). So make refuses the fold
# $1 for the asker said as $2 at $3 while a place here of that fold, not
# yet at its end, was made for another asker, or says for none; one
# marked `starting` holds its fold whatever its end, as it counts. A
# start asks the same of its place's fold and asker, the place itself,
# $4, left out: a place past its end frees its fold for another asker's
# make, so starting its VM after one would stand two askers' VMs in the
# fold.
fold_is_theirs() {
  local fold=$1 said=$2 now=$3 but=${4:-} each ends until
  for each in "${places}/${prefix}${fold}-"*; do
    [[ -d "${each}" && "${each##*/}" != "${but}" ]] || continue
    [[ ! -f "${each}/asker" || "$(<"${each}/asker")" != "${said}" ]] || continue
    place_end "${each}"
    ends=${place_ends}
    [[ -n "${ends}" ]] ||
      fail "${each##*/} holds the fold ${fold} for another asker until its release, keeping no end"
    [[ ! -e "${each}/starting" ]] ||
      fail "${each##*/} holds the fold ${fold} for another asker while its VM starts"
    [[ "${ends}" -gt "${now}" ]] || continue
    until=$(date -u -d "@${ends}" +%Y-%m-%dT%H:%M:%SZ 2>/dev/null) || until="second ${ends}"
    fail "${each##*/} holds the fold ${fold} for another asker until ${until}, or its release"
  done
}

# The places here short of their end at $1, one a line, a place ending
# only at its release among them, and one marked `starting` whatever its
# end: a start writes its place's new end only once the cloud answered,
# so a place past its end would else count for nothing while its VM
# starts, and for good if its start was cut off there.
live_places() {
  local now=$1 each ends
  for each in "${places}/${prefix}"*; do
    [[ -d "${each}" ]] || continue
    place_end "${each}"
    ends=${place_ends}
    [[ -e "${each}/starting" ]] || [[ -z "${ends}" || "${ends}" -gt "${now}" ]] || continue
    printf '%s\n' "${each##*/}"
  done
}

# What Compute Engine last listed of the VMs here, a line each of name,
# status and id; what a refusal says when the list couldn't be had; and
# the second it was asked in, none until it's asked. And how the count
# came by it, for a start's line in `stops`: `fresh`, asked by this
# verb of the cloud's API, `fresh by gcloud`, asked by it of gcloud,
# or `kept N s`, read from the list kept N seconds before.
listed=
unasked=
asked_at=
listed_from=

# The list of the VMs here that a start or a stop last had of the
# cloud's API, the second it was asked in and then a line a VM, and
# the seconds it is read for. The cloud takes 1.2 to 1.7 s to answer
# that list, however it is asked (18 December), which is more than all
# else a start by the API waits on before the cloud hears it. So a
# start alone, which sets reads_kept, may count by a list asked up to
# ten minutes before (GEC99M d4e6b9e5): a make asks a fresh one
# always, of the API beside its own reads where it has that road, and
# so does a start that had none kept in those minutes.
# What the provider itself did since still counts as it does by a
# fresh list: a place it started since is marked or keeps the
# second it started in, one stopped since counts as running still, and
# a new place is in no list. Only a stopped VM started by another hand
# than `start` is missed for those minutes, as it already is between
# two counts. A count by it that finds no room refuses nothing: a
# fresh list is asked then, and the places counted again.
kept_list=${places}/.listed
list_keeps=600
reads_kept=

# Takes for the count a list said as the second it was asked in and
# then a line a VM.
takes_list() {
  asked_at=${1%%$'\n'*}
  listed=
  [[ "$1" != *$'\n'* ]] || listed=${1#*$'\n'}
}

# Takes the kept list for the count where it was asked within the last
# $list_keeps seconds. Fails where none is kept, or one older, torn or
# of a second yet to come, which it takes away.
reads_kept_list() {
  local had now age
  { had=$(<"${kept_list}"); } 2>/dev/null || return 1
  [[ "${had%%$'\n'*}" =~ ^[1-9][0-9]{0,17}$ ]] || return 1
  printf -v now '%(%s)T' -1
  age=$((now - ${had%%$'\n'*}))
  # One of a second yet to come, as a clock set back leaves, goes:
  # left, it would be read as young once the clock reached it, where
  # no verb had a list of the API to keep over it meanwhile.
  ((age >= 0)) || rm -f "${kept_list}"
  ((age >= 0 && age <= list_keeps)) || return 1
  takes_list "${had}"
  unasked=
  listed_from="kept ${age} s"
}

# Asks Compute Engine, in one list and within twenty seconds, which VMs
# here are stopped: a cloud that never answers holds a make or a start
# no longer than that, and what it leaves unsaid counts every place. A
# start or a make that had the list of the cloud's API beside its
# reads (api.sh) counts by that, and keeps it; a start that had none
# there counts by the kept list while it is read, which no make
# reads. None of those starts gcloud.
ask_stopped() {
  local answer had
  if had=$(api_lists); then
    takes_list "${had}"
    unasked=
    listed_from=fresh
    keep_listed
    return 0
  fi
  [[ -z "${reads_kept}" ]] || ! reads_kept_list || return 0
  listed_from='fresh by gcloud'
  answer=$(mktemp)
  asked_at=$(date +%s)
  unasked=
  # timeout runs the program, not the function above, whose ten minutes
  # are far past what a make at the most should wait to be refused.
  listed=$(timeout -k 5 20 gcloud compute instances list --project="${project}" \
    --filter="name~^${prefix}" --format='value(name,status,id)' 2>"${answer}") || {
    unasked=", Compute Engine not saying which are stopped ($(tr '\n' ' ' <"${answer}"))"
    listed=
  }
  rm -f "${answer}"
}

# Waits thirty seconds for make's lock, open as `lock`.
lock_places() {
  flock -w 30 "${lock}" || fail "another make or start held ${places}/.making for 30 seconds"
}

# Holds the places for the make or start asked at $1, by make's lock,
# left open as `lock` for its caller to let go: one make or start at a
# time counts the places and keeps its own. Once the places alone reach
# the most, the cloud is asked which VMs are stopped, with the lock let
# go for as long as it takes to answer and taken again after, so no
# other make or start waits on the cloud's answer: the lock is held
# only while this machine's own folders are read and written, and its
# thirty seconds outlast any number of makes asked at once. Short of
# the most the cloud is asked nothing.
hold_places() {
  local now=$1 live
  (umask 077 && : >>"${places}/.making")
  exec {lock}>>"${places}/.making"
  lock_places
  live=$(live_places "${now}" | wc -l)
  ((live >= most)) || return 0
  flock -u "${lock}"
  ask_stopped
  lock_places
}

# Every place here costs until its end, and any session may ask for one,
# so make refuses at $1 once `most` places, made for any askers, are short
# of their end, a place ending only at its release among them. One whose
# VM is stopped bills no cores, and `stop` keeps it for a later look, so
# it isn't counted: a place whose VM Compute Engine listed as TERMINATED
# or SUSPENDED, the instance made here by the id make kept, when
# hold_places asked it, which it does only once the places alone reach
# the most: short of it nothing is listed and every place counts, to
# fewer than the most. A place the list doesn't name counts, as one
# still being made does; so does one being stopped, one made again under
# its name, one keeping no id, and every one when the list couldn't be
# had, which the refusal says. The list was asked with the lock let go,
# so it may be older than a start: a place a start has marked `starting`
# counts, whose VM the list may still say is stopped, and so does one
# whose start ended in or after the second the list was asked in, as
# `started` keeps it. Counted under make's lock, so two makes, or a make
# and a start, can't both pass at one short of it. The count is read as
# a make or a start asks and kept by nothing after: a stopped VM started
# by another hand than `start` runs past the most until the next make
# counts it, and a stopped place's disks bill on, bounded by no count
# here. A start leaves the place it starts, $2, out of the count: its
# VM is stopped, so a mark a start cut off left there would else count
# the place against itself, refusing it one short of the most.
room_is_left() {
  local now=$1 but=${2:-} each live name status id kept started billing=()
  local -A rests=()
  live=$(live_places "${now}")
  while IFS=$'\t' read -r name status id; do
    [[ "${status}" =~ ^(TERMINATED|SUSPENDED)$ ]] || continue
    # Read by the shell itself: a process each, of a hundred VMs listed,
    # is seconds a start waits.
    { kept=$(<"${places}/${name}/id"); } 2>/dev/null || kept=
    { started=$(<"${places}/${name}/started"); } 2>/dev/null || started=
    [[ "${started}" =~ ^[1-9][0-9]{0,17}$ ]] || started=0
    [[ "${id}" != "${kept}" || -e "${places}/${name}/starting" ]] ||
      ((started >= asked_at)) || rests[${name}]=1
  done <<<"${listed}"
  while IFS= read -r each; do
    [[ -n "${each}" && "${each}" != "${but}" && -z "${rests[${each}]:-}" ]] || continue
    billing+=("${each}")
  done <<<"${live}"
  ((${#billing[@]} < most)) ||
    fail "${#billing[@]} places here are short of their end, and at most ${most} may be${unasked}: release one of ${billing[*]}"
}

# What the log says of $image's id, a line for each line naming it: the
# id as JSON when it's a string, else `-`. A line torn by a make cut off,
# or not an object, is passed over rather than taken for the log's end.
image_ids() {
  [[ -f "${images}" ]] || return 0
  jq -Rr --arg image "${image}" 'fromjson? | select(type == "object")
    | select(.image == $image)
    | if (.id | type) == "string" then .id | tojson else "-" end' "${images}"
}

# The images the image's make logged with an id and the landed commit it
# was made from, oldest first, a line of NUMBER ID IMAGE each, NUMBER the
# place among them, from 1, of the first line naming that image, so an
# old image logged again keeps its old number. A line torn by a make cut
# off, not an object, whose id isn't digits, or with no whole landed
# commit (one made before the make held what it was made from to a
# landed line) is passed over rather than taken for the log's end, and numbers
# none; so is one whose name holds a blank, a line's end or anything
# else unprintable, so no name reads as a line of its own. Each is
# matched whole, by \A and \z, since jq's $ passes a last line's end.
logged_images() {
  [[ -f "${images}" ]] || return 0
  jq -nRr --arg landed "${landed_as}" '[inputs | fromjson? | select(type == "object")
    | select((.image | type) == "string" and (.id | type) == "string")
    | select((.[$landed] | type) == "string")
    | select((.id | test("\\A[0-9]+\\z")) and (.[$landed] | test("\\A[0-9a-f]{40}\\z")))
    | select(.image | test("\\A[!-~]+\\z"))]
    | . as $lines
    | reduce range(length) as $at ({};
        if has($lines[$at].image) then . else .[$lines[$at].image] = $at + 1 end)
    | . as $first | $lines[] | "\($first[.image]) \(.id) \(.image)"' "${images}"
}

# The image a make boots, said as its id and its name: its own image
# $image by the last id logged for it, or, while no line names it, the
# newest node image logged from a landed commit at or past $floor, the one
# of the highest number, whose name is of the node image's own shape
# (HBZALA ca8fb19e). So a node change landed before its image is
# published refuses no make: whatever a running room catches up on live
# (the door, the takes) a room made then gets too, and what is baked at
# boot it lacks until that image is published (HBZALA 87a28855, row
# R-room-made-from-an-older-image-in-the-gap). A change
# that mustn't be skipped raises the floor in its own commit. The image
# taken is the one gcp-image made, by the id its make logged, so one
# deleted and made again under its name by anyone holding the project's
# account is booted by no VM (ISXEG8's F18). image_logged says which,
# from the log alone; logged_image holds it to what the cloud says of
# that name now, by its API where this make read the image there
# (api.sh's api_reads_make) and by gcloud else.
image_logged() {
  local logged taken listed number name id best named
  named=$(image_ids) || named=
  taken=${image} logged='' number='' best=0
  if [[ -n "${named}" ]]; then
    logged=$(grep -vx -- - <<<"${named}" | tail -n 1) || logged=''
    [[ "${logged}" =~ ^\"[0-9]+\"$ ]] ||
      fail "gcp-image's make logged no id for ${image} in ${images}: publish it again, logged there"
    logged=${logged//\"/}
  else
    listed=$(logged_images) || listed=
    while read -r number id name; do
      [[ "${number}" =~ ^[0-9]+$ ]] || continue
      ((number >= floor && number >= best)) || continue
      [[ "${name}" =~ ^${prefix}node-[a-z0-9]+$ ]] || continue
      taken=${name} logged=${id} best=${number}
    done <<<"${listed}"
    [[ -n "${logged}" ]] ||
      fail "gcp-image's make logged no id for ${image} in ${images}, nor for any image at or past the floor ${floor}: publish it again, logged there"
  fi
  [[ "${logged}" =~ ^[0-9]+$ ]] ||
    fail "gcp-image's make logged no id for ${image} in ${images}: publish it again, logged there"
  printf '%s %s\n' "${logged}" "${taken}"
}
logged_image() {
  local chosen logged taken described size answer
  chosen=$(image_logged) || return 1
  read -r logged taken <<<"${chosen}"
  if api_read image "${taken}"; then
    described=$(api_says image) || described=
    read -r described size <<<"${described}" || true
    [[ "${described}" = "${logged}" ]] ||
      fail "${taken} is image ${described:-unknown} by the cloud's API, not the ${logged} gcp-image's make logged"
  else
    answer=$(mktemp)
    described=$(gcloud compute images describe "${taken}" --project="${project}" \
      --format='value(id,diskSizeGb)' 2>"${answer}") || described=
    read -r described size <<<"${described}" || true
    [[ "${described}" = "${logged}" ]] || {
      described="${described:-unknown}: $(tr '\n' ' ' <"${answer}")"
      rm -f "${answer}"
      fail "${taken} is image ${described}, not the ${logged} gcp-image's make logged"
    }
    rm -f "${answer}"
  fi
  # Compute Engine refuses a boot disk smaller than its image only at the
  # create, once the make's keys are made, so it's refused here, in words
  # that name the setting.
  [[ "${size:-}" =~ ^[1-9][0-9]*$ ]] || fail "${taken} says no size of its disk"
  [[ "${size}" -le "${disk_gib}" ]] ||
    fail "${taken}'s disk is ${size} GiB, more than the ${disk_gib} package.nix says for a boot disk"
  printf '%s %s\n' "${logged}" "${taken}"
}

# The data disk made with the VM $1, said as the id of the snapshot it's
# made of, or none, then its words: of the snapshot the kept file
# names, by the id kept there and at least the size of the snapshot's
# disk, or blank where there's no such file. A file of anything but one
# NAME ID line, or a snapshot kept by another id or no longer there,
# makes nothing.
data_disk_words() {
  local name=$1 gib=${data_gib} line snapshot kept described size answer
  if [[ ! -e "${data_snapshot}" ]]; then
    printf 'none %s\n' "--create-disk=name=${name}-${data_disk},device-name=${data_disk},size=${gib}GB,type=${data_type},auto-delete=yes"
    return 0
  fi
  line=$(<"${data_snapshot}")
  [[ "${line}" != *$'\n'* ]] || fail "${data_snapshot} holds more than NAME ID on one line"
  read -r snapshot kept <<<"${line}" || true
  [[ "${snapshot:-}" =~ ^[a-z]([-a-z0-9]{0,61}[a-z0-9])?$ && "${kept:-}" =~ ^[0-9]+$ ]] ||
    fail "${data_snapshot} names no snapshot and id, as NAME ID on one line"
  # Described by the cloud's API where this make read the snapshot
  # there (api.sh's api_reads_make), and by gcloud else.
  if api_read snapshot "${snapshot}"; then
    described=$(api_says snapshot) || described=
    read -r described size <<<"${described}" || true
    [[ "${described}" = "${kept}" ]] ||
      fail "${snapshot} is snapshot ${described:-unknown} by the cloud's API, not the ${kept} kept"
  else
    answer=$(mktemp)
    described=$(gcloud compute snapshots describe "${snapshot}" --project="${project}" \
      --format='value(id,diskSizeGb)' 2>"${answer}") || described=
    read -r described size <<<"${described}" || true
    [[ "${described}" = "${kept}" ]] || {
      described="${described:-unknown}: $(tr '\n' ' ' <"${answer}")"
      rm -f "${answer}"
      fail "${snapshot} is snapshot ${described}, not the ${kept} kept"
    }
    rm -f "${answer}"
  fi
  [[ "${size:-}" =~ ^[1-9][0-9]*$ ]] || fail "${snapshot} says no size of its disk"
  [[ "${size}" -le "${gib}" ]] || gib=${size}
  printf '%s %s\n' "${kept}" "--create-disk=name=${name}-${data_disk},device-name=${data_disk},size=${gib}GB,type=${data_type},auto-delete=yes,source-snapshot=${snapshot}"
}

# Asks the cloud's API, where package.nix names a token program, what
# the make of $1 at the second $4 asks of the cloud before its create,
# in one curl and before make's lock is taken, so no make waits on it:
# the image it would boot and the snapshot its data disk would be
# filled of, as the log and the kept file name them, and, where the
# places alone reach the most, the VMs here. Each is judged where it
# always was, by logged_image, data_disk_words and the count, so a
# make refused is refused in the order and the words it was; what the
# API didn't answer those ask of gcloud as they stood, and a line in
# `stops` says why, $2 the asker and $3 what it said where that
# differs.
make_reads() {
  local name=$1 asker=$2 now=$4 at as chosen taken='' line='' snapshot='' filled=''
  as=$3
  api_road || return 0
  chosen=$(image_logged 2>/dev/null) || chosen=
  [[ -z "${chosen}" ]] || taken=${chosen#* }
  [[ ! -e "${data_snapshot}" ]] || { line=$(<"${data_snapshot}"); } 2>/dev/null || line=
  [[ "${line}" = *$'\n'* ]] || read -r snapshot _ <<<"${line}" || true
  lists_matter "${now}"
  # Each zone a make may land in is asked for the disks kept filled
  # there: for clone_data to clone one, and for drop_filled to delete
  # those no make here clones, which is each of them where this
  # provider clones none.
  filled=${prefix}${data_disk}-filled-
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  api_reads_make "${now}" "${taken}" "${snapshot}" "${filled}" "${zones}" "${zones_here[@]}" || {
    printf '%s %s %s make goes by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_left}" "${as}" >>"${stops}"
    return 0
  }
  [[ -z "${api_left}" ]] ||
    printf '%s %s %s make reads by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_left}" "${as}" >>"${stops}"
  [[ -z "${api_unlisted}" ]] ||
    printf '%s %s %s make counts by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_unlisted}" "${as}" >>"${stops}"
}

# A VM's data disk filled of a snapshot is filled by the cloud inside
# the VM's insert, before it boots: 200.4 s for the 200 GB one at home
# on 18 December, where a clone of a disk already filled took 6.1 s
# (PUR3W9 06a6b91a). So each zone keeps one disk filled of the kept
# snapshot, named for the snapshot's id, and a make clones it: the one
# road of three a provider may give a machine its data by, a fill, a
# clone or a disk kept in stock, and which one a place got is kept in
# its `data` file (GEC99M 844b536c, 56b465dc). The filled disk costs
# its 200 GB in each zone a make has landed in, and no make waits on
# it: where a zone has none that is ready, the make fills from the
# snapshot as it always did and, once its VM is made there, asks the
# cloud for the filled disk, for the next make there. It is taken by
# its name, its id and the id
# of the snapshot it says it was filled of, as the snapshot is taken
# by its id, and a clone is checked after the create as a fill is. A
# snapshot can't be written and a disk can, by whoever may attach it,
# so it is taken only where the cloud says no VM holds it or ever
# did: one never attached says no time it was, as the one at home
# does, cloned twice (PUR3W9 0eddae48). The cloud makes one clone of
# a disk in thirty seconds, and ends a second asked sooner two seconds
# on with RESOURCE_OPERATION_RATE_EXCEEDED and no disk made (PUR3W9
# 336fe1d9): that make fills, as any whose clone isn't had does, since
# the half minute's wait would come out of the four minutes its fill
# may need. A make asks for a clone in one zone, so one not had costs
# its seconds once, and the zones after fill. Every make deletes,
# once its VM is made and in each zone
# it read, the filled disks
# no make here would clone, so a zone keeps one and a provider that
# clones no longer keeps none: one named for another snapshot's id,
# as a snapshot kept anew leaves the old one's, and one of the kept
# name that isn't what a make here would have asked for, by its
# snapshot, its kind or its size, that a VM holds or held, or whose
# fill the cloud failed. So the providers of one project and prefix
# keep one snapshot, size and kind between them, or each deletes the
# other's disk. Both asks come after the VM and end inside ten
# seconds, so no make waits on either for its create, and a refusal
# of either is said in `stops`, since a zone that keeps filling is
# otherwise given no reason.
# All of it is by the cloud's API: a make clones only where
# package.nix says so and names a token program, and with the first
# left out every make fills and the disks once kept are deleted.

# The name of the disk kept filled of the snapshot of id $1.
filled_name() {
  printf '%s%s-filled-%s\n' "${prefix}" "${data_disk}" "$1"
}

# A line in `stops` of the make of $1 for $2, said as $3: the words $4.
make_says() {
  local at
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  printf '%s %s %s %s%s\n' "${at}" "$1" "$2" "$4" "$3" >>"${stops}"
}

# Reads the disks the cloud listed as kept filled in a zone, on its
# input, $2 being the kept snapshot's disk's name, $3 that snapshot's
# id and $4 the data disk's GiB. A disk is `good` where a make here
# clones it: ready, of that name, snapshot and the data disk's kind,
# no larger, and held by no VM now or ever. One is `coming` where the
# cloud is still making one of that name, of which it may not yet say
# all that `good` asks. Asked for `source` as $1 it says the id of the
# good one, or nothing; asked for `stale`, the name of each that is
# neither and that the cloud isn't deleting already.
filled_says() {
  jq -r --arg name "$2" --arg kept "$3" --argjson gib "$4" --arg type "/diskTypes/${data_type}" \
    'def good: .name == $name and .status == "READY" and .sourceSnapshotId == $kept
      and ((.type // "") | endswith($type)) and ((.sizeGb // "0" | tonumber) <= $gib)
      and (.lastAttachTimestamp // "") == "" and ((.users // []) | length) == 0;
    def coming: .name == $name and (.status == "CREATING" or .status == "RESTORING");
    if $ARGS.positional[0] == "source" then [(.items // [])[] | select(good)][0].id // ""
    else (.items // [])[] | select(.status != "DELETING" and (good or coming | not)) | .name // empty
    end' --args "$1"
}

# Asks the cloud, waiting on nothing, to delete in each zone this make
# read the disks kept filled there that no make here would clone, the
# kept snapshot's id being $1 and the data disk's GiB $2, or $1 empty
# where a make here clones none and so each is one: all but the kept
# snapshot's own that is good to clone, or that the cloud is making
# still. Only a name a filled disk is given here is deleted, whatever
# else the cloud's filter let through, and one the cloud is deleting
# already is left to it. No ask starts past the second $3, and what
# is left then is the next make's. Says in `dropped_said` which it
# asked the delete of, and which the cloud wouldn't delete and why, a
# line in `stops` its caller's to write: one that stands so is cloned
# by no make, and each make after says it again.
dropped_said=
drop_filled() {
  local kept=$1 gib=${2:-0} by=$3 zone had stale each name='' now left
  dropped_said=
  [[ -z "${kept}" ]] || name=$(filled_name "${kept}")
  for zone in ${zones}; do
    had=$(api_filled_in "${zone}") || continue
    stale=$(filled_says stale "${name}" "${kept}" "${gib}" <<<"${had}" 2>/dev/null) || continue
    while IFS= read -r each; do
      [[ "${each}" =~ ^"${prefix}${data_disk}"-filled-[0-9]+$ ]] || continue
      now=$(date +%s)
      ((now < by)) || return 0
      left=$(wait_left 5 "${by}")
      if api_posts "${zone}" "disks/${each}?prettyPrint=false" "the delete of ${each}" --max-time "${left}" \
        --request DELETE 2>/dev/null; then
        dropped_said+=", ${each} in ${zone}"
      else
        dropped_said+=", ${each} in ${zone} not deleted (${api_left})"
      fi
    done <<<"${stale}"
  done
}

# The provider's labels as JSON, for a disk asked of the cloud's API
# to carry as the VMs made here do: a disk no VM holds, a filled one
# or a clone a make was killed before attaching, is then found by
# them.
labels_json() {
  jq -Rc 'split(",") | map(select(test("=")) | capture("^(?<key>[^=]+)=(?<value>.*)$")) | from_entries' \
    <<<"${labels}" 2>/dev/null || printf '{}\n'
}

# Asks the cloud, waiting on nothing, to keep in the zone $1 a disk of
# $4 GiB filled of the snapshot named $2 of id $3, where the zone was
# read and holds none of that name: one of the name that no make
# clones is asked deleted by drop_filled, and the make after this
# one asks for it anew. The ask ends by the second $5. Says in
# `filled_said` what it asked for, or that the cloud didn't take the
# ask and why, a line in `stops` its caller's to write.
filled_said=
keep_filled() {
  local zone=$1 snapshot=$2 kept=$3 gib=$4 by=$5 filled body pairs had left
  filled_said=
  had=$(api_filled_in "${zone}") || return 0
  filled=$(filled_name "${kept}")
  ! jq -e --arg name "${filled}" 'any((.items // [])[]; .name == $name)' <<<"${had}" >/dev/null 2>&1 ||
    return 0
  pairs=$(labels_json)
  body=$(jq -nc --arg name "${filled}" --arg from "projects/${project}/global/snapshots/${snapshot}" \
    --arg gib "${gib}" --arg type "projects/${project}/zones/${zone}/diskTypes/${data_type}" \
    --argjson labels "${pairs}" \
    '{name: $name, sourceSnapshot: $from, sizeGb: $gib, type: $type, labels: $labels}') || return 0
  left=$(wait_left 5 "${by}")
  if api_posts "${zone}" "disks?prettyPrint=false" "the fill of ${filled}" --max-time "${left}" \
    --data "${body}" 2>/dev/null; then
    filled_said=", ${filled} asked for"
  else
    filled_said=", ${filled} not asked for (${api_left})"
  fi
}

# Takes for this make the turn to clone a filled disk in the first of
# the zones named that no make here took inside the last clone_every
# seconds, and names that zone in `turn_of`, so makes asked at once
# each take another zone's disk and none asks the cloud for a clone
# it would end as asked too soon. The second each zone was last taken
# in is kept in one file beside the places, read and written under a
# lock of its own, held for no ask of the cloud. A second later than
# now, as a clock set back leaves, is no turn taken. Fails with 1
# where every zone named was taken inside that time, and with 2 where
# the file can't be held, which says nothing of the zones.
takes_turn() {
  local turns=${places}/.cloned held zone at now each took=''
  local -A last=()
  (umask 077 && : >>"${turns}") 2>/dev/null || return 2
  exec {held}<"${turns}" || return 2
  flock -w 5 "${held}" || {
    exec {held}<&-
    return 2
  }
  while read -r zone at; do
    [[ ! "${at}" =~ ^[0-9]+$ ]] || last[${zone}]=${at}
  done <"${turns}"
  now=$(date +%s)
  for zone in "$@"; do
    at=${last[${zone}]:-0}
    ((at <= now && now - at < clone_every)) || {
      took=${zone}
      break
    }
  done
  if [[ -n "${took}" ]]; then
    last[${took}]=${now}
    for each in "${!last[@]}"; do
      printf '%s %s\n' "${each}" "${last[${each}]}"
    done >"${turns}"
    turn_of=${took}
  fi
  exec {held}<&-
  [[ -n "${took}" ]]
}

# Puts first, of the zones this make asks in turn (todo), the one
# whose turn it takes: the first that keeps a filled disk good to
# clone, of the snapshot of id $1 and of $2 GiB, and that no make
# here took inside clone_every seconds. Where none is such, the first
# no make took in that time, which keeps no such disk: this make
# fills there, and the zone is asked to keep one filled, for the
# makes after. So four makes asked at once land in four zones, each
# with a clone once each zone keeps its disk (GEC99M 422fae8c). The
# order stands where every zone was taken, and the make fills, as a
# second clone of one disk inside those seconds would have had to.
turn_first() {
  local kept=$1 gib=$2 zone had source filled good=() rest=()
  filled=$(filled_name "${kept}")
  for zone in "${todo[@]}"; do
    had=$(api_filled_in "${zone}") || continue
    source=$(filled_says source "${filled}" "${kept}" "${gib}" <<<"${had}" 2>/dev/null) || continue
    [[ ! "${source}" =~ ^[0-9]+$ ]] || good+=("${zone}")
  done
  { ((${#good[@]} > 0)) && takes_turn "${good[@]}"; } || takes_turn "${todo[@]}" || return 0
  for zone in "${todo[@]}"; do
    [[ "${zone}" = "${turn_of}" ]] || rest+=("${zone}")
  done
  todo=("${turn_of}" "${rest[@]}")
}

# Gives the VM $1 its data disk in the zone $2 by a clone of the disk
# kept filled there of the snapshot of id $3, of $4 GiB: sets
# `cloned_of` to the filled disk's id once the clone is made, for the
# create to attach and the make to check. Fails, saying why in
# `clone_left`, where the zone holds no such disk that is good to
# clone (filled_says), a make here took the zone's turn inside
# clone_every seconds (takes_turn), this make's own turn being the
# one it took before its zones were tried or takes here, in a zone
# come to after, or the cloud doesn't make the clone inside
# clone_within seconds, its ask and the wait on it both ending by
# then and by the make's own end: the make then fills from the
# snapshot. A clone asked for and not known to be refused may stand,
# so it is deleted before the fill is asked under its name, $5 and $6
# being the asker and what it said, for unclone's line. Where the
# clone's delete isn't known to have gone, this fails with 2, and the
# make asks no create in the zone for now, whose fill the cloud would
# refuse for the name. One case fills all the same: the clone's ask
# and its delete both got no answer at all, since an API that has
# stopped answering made no clone, most likely, and gcloud may still
# make the VM, as it did before a make cloned. Sets `clone_asked`
# once the cloud is asked for a clone, had or not: a make asks for
# one in one zone, so the seconds a clone not had costs are spent
# once.
clone_left=
clone_asked=
clone_data() {
  local name=$1 zone=$2 kept=$3 gib=$4 filled source body ended=0 left why had by pairs turn=0
  cloned_of=
  clone_asked=
  clone_left="the zone's filled disks weren't read"
  had=$(api_filled_in "${zone}") || return 1
  filled=$(filled_name "${kept}")
  source=$(filled_says source "${filled}" "${kept}" "${gib}" <<<"${had}" 2>/dev/null) || source=
  clone_left="${zone} keeps no disk ready that is filled of snapshot ${kept}"
  [[ "${source}" =~ ^[0-9]+$ ]] || return 1
  # A turn that can't be read is no turn taken: the clone is asked
  # for, as it was before makes took turns, and the cloud's own
  # refusal of one asked too soon leaves the make to fill.
  clone_left="a make here took ${zone}'s filled disk inside the last ${clone_every} s"
  [[ "${turn_of}" = "${zone}" ]] || takes_turn "${zone}" || turn=$?
  [[ "${turn}" != 1 ]] || return 1
  pairs=$(labels_json)
  body=$(jq -nc --arg name "${name}-${data_disk}" --arg gib "${gib}" \
    --arg from "projects/${project}/zones/${zone}/disks/${filled}" \
    --arg type "projects/${project}/zones/${zone}/diskTypes/${data_type}" --argjson labels "${pairs}" \
    '{name: $name, sourceDisk: $from, sizeGb: $gib, type: $type, labels: $labels}') || return 1
  by=$(date +%s)
  by=$((by + clone_within))
  ((by <= make_by)) || by=${make_by}
  # Written down before it is asked, as each create is, so a make
  # killed before its create takes the clone leaves the disk's name
  # and zone in its folder for a hand to find.
  printf '%s %s clone\n' "${name}-${data_disk}" "${zone}" >>"${dir}/asked"
  clone_asked=yes
  left=$(wait_left 10 "${by}")
  api_posts "${zone}" "disks?prettyPrint=false" "the clone of ${filled}" --max-time "${left}" \
    --data "${body}" 2>/dev/null || {
    clone_left=${api_left}
    unclone "${name}" "${zone}" "$5" "$6" || [[ -n "${unheard}" ]] || return 2
    return 1
  }
  # What the cloud says of a clone it took and then failed goes to
  # the error output, read here for the line in `stops`.
  left=$(wait_left "${clone_within}" "${by}")
  within=${left} api_waits "${zone}" "the clone of ${filled}" 2>"${dir}/clone-said" || ended=$?
  if [[ "${ended}" = 0 ]]; then
    rm -f "${dir}/clone-said"
    cloned_of=${source}
    return 0
  fi
  { why=$(<"${dir}/clone-said"); } 2>/dev/null || why=
  rm -f "${dir}/clone-said"
  why=$(api_line "${why#gcp-provider: }")
  clone_left=${api_left:-${why:-the cloud ended the clone of ${filled} with an error}}
  unclone "${name}" "${zone}" "$5" "$6" || return 2
  return 1
}

# Deletes the clone made for the VM $1 in the zone $2, its ask and
# the wait for it to go ten seconds each at the most, so a create that
# didn't take it leaves no disk billing under its name, and a fill
# asked next finds the name free. A clone attached to a VM goes with
# the VM and is none of this: a make that fails deletes its VM first
# (unmake), and the cloud then says there is no such disk. Where the
# cloud says neither that it went nor that there is none, this fails,
# and the make says so on its error output and in `stops`, for $3
# said as $4, since nothing else here asks after a disk no VM holds,
# and it would bill on unseen. Sets `unheard` where the delete's ask
# got no answer at all, which says nothing of whether a clone stands.
unheard=
unclone() {
  local name=$1 zone=$2 why
  unheard=
  if api_posts "${zone}" "disks/${name}-${data_disk}?prettyPrint=false" "the delete of ${name}'s clone" \
    --max-time 10 --request DELETE 2>/dev/null; then
    # What the cloud says of a delete it took and then failed goes
    # to the error output, read here for the line in `stops`.
    if within=10 api_waits "${zone}" "the delete of ${name}'s clone" 2>"${dir}/unclone-said"; then
      rm -f "${dir}/unclone-said"
      return 0
    fi
    { why=$(<"${dir}/unclone-said"); } 2>/dev/null || why=
    rm -f "${dir}/unclone-said"
    why=$(api_line "${why#gcp-provider: }")
    why=${api_left:-${why:-the cloud ended its delete with an error}}
  else
    [[ "${api_left}" != "the cloud's API answered 404 to "* ]] || return 0
    [[ "${api_left}" != "the cloud's API answered 000 to "* ]] || unheard=yes
    why=${api_left}
  fi
  make_says "${name}" "$3" "$4" "make may have left ${name}-${data_disk} in ${zone}, a clone no VM holds: ${why}"
  echo "${name}-${data_disk} may still stand in ${zone}, a clone no VM holds: ${why}" >&2
  return 1
}

# Asks once more for the delete of the clone made for the VM $1 in
# each zone named after $3, where the first ask wasn't known to have
# gone: the cloud may refuse the delete of a disk it is still making,
# and by the make's end, a create later, it has made it. Only a zone
# whose create made no data disk of the name is given: one skipped,
# or one out of stock, whose create would have attached the clone. One that
# goes now is said in `stops`, for $2 said as $3, after the line that
# said it may be left; one that doesn't is said again. None is asked
# where the twenty seconds a delete may take would run past the end
# the make's last asks have (settle_by), short of the node's kill.
restray() {
  local name=$1 by=$2 as=$3 zone now
  shift 3
  for zone in "$@"; do
    now=$(date +%s)
    ((now + 20 <= settle_by)) || return 0
    ! unclone "${name}" "${zone}" "${by}" "${as}" ||
      make_says "${name}" "${by}" "${as}" "make left no ${name}-${data_disk} in ${zone} after all, deleted at its second ask"
  done
}

make_machine() {
  local shape=${1:-} seconds type said asker name dir now until leaves_said zone answer lock created made_id
  local logged taken booted disk_id data data_kept filled tried=() scheduling made_labels carries account
  local make_by settle_by left asked=() began=${EPOCHREALTIME} by as at data_named='' cloned_of='' data_at
  local data_fill data_of took the_filled clones_of='' cloned tidy_by unmade strays=()
  local todo=() nth=0 first spent='' again='' skipped_at=0 filled_over turn_of='' words=() running
  as=
  make_by=$(date +%s)
  make_by=$((make_by + answer_within))
  settle_by=$((make_by + settle_within))
  [[ "${2:-}" = --lasting ]] || fail "make takes SHAPE --lasting SECONDS"
  seconds=${3:-}
  said=$(asker_said)
  asker=${said}
  type=$(machine_type "${shape}")
  [[ -n "${type}" ]] || fail "${shape} isn't a shape offered here"
  [[ -z "${made_type}" || "${type}" = "${made_type}" ]] ||
    fail "${shape} is a ${type}, and machines are made of one type, ${made_type}, so none is made"
  # A room is made only where it's offered: it's standard and kept for
  # weeks, and the 96-core one costs four times the 22-core one, so a
  # build that doesn't offer one makes none for whoever knows its name.
  # The other shapes are made by name as they were, the person's among
  # them, which no build for agents offers.
  ! is_room "${shape}" || [[ " ${offered[*]} " = *" ${shape} "* ]] ||
    fail "${shape} is a room this provider doesn't offer, so none is made"
  [[ "${seconds}" =~ ^[1-9][0-9]*$ ]] || fail "${seconds} isn't a number of seconds"
  # A machine made for one purpose says so from its make, so no hand
  # lays it after and none forgets it (GEC99M, 15 December): --no-seats
  # WHY lays room-no-seats, which the made machine reads into the marker
  # that keeps it without seats and off the fleet's list of machines to
  # let go; --builder lays room-builder too, which the made machine
  # reads into a builder of the person's systems, and gives the reason
  # where no --no-seats does. Both are its image's to read. WHY
  # is one word of small letters, digits and dashes, so no comma ends
  # it early in --metadata. The person's own machines take neither:
  # they seat his sessions.
  local no_seats='' builder=''
  shift 3
  while (($# > 0)); do
    case $1 in
    --no-seats)
      [[ -z "${no_seats}" && "${2:-}" =~ ^[a-z0-9][a-z0-9-]{0,59}$ ]] ||
        fail "--no-seats takes one word of why, of small letters, digits and dashes, once"
      no_seats=$2
      shift 2
      ;;
    --builder)
      [[ -z "${builder}" ]] || fail "--builder is said once"
      builder=yes
      shift
      ;;
    *) fail "make takes SHAPE --lasting SECONDS, then --no-seats WHY or --builder" ;;
    esac
  done
  [[ "${said}" != person || -z "${no_seats}${builder}" ]] ||
    fail "the person's machines seat his sessions, so none is made without seats or as a builder"
  [[ -z "${builder}" || -n "${no_seats}" ]] || no_seats=builds-the-persons-systems
  # A comma would end the file's name where gcloud reads the next key.
  [[ -z "${room_bar}" || (-f "${room_bar}" && -r "${room_bar}" && "${room_bar}" != *,*) ]] ||
    fail "${room_bar} is no file to read as the startup script package.nix names, so nothing is made"
  local -a given=()
  local each
  IFS=, read -r -a given <<<"${metadata_files}"
  for each in "${given[@]}"; do
    [[ -f "${each#*=}" && -r "${each#*=}" ]] ||
      fail "${each#*=} is no file to read as the metadata ${each%%=*} package.nix names, so nothing is made"
  done
  if is_room "${shape}"; then
    [[ "${seconds}" -le "${room_lasts}" ]] || seconds=${room_lasts}
  else
    [[ "${seconds}" -le "${lasts}" ]] || seconds=${lasts}
  fi
  asker=$(printf '%s' "${asker}" | tr '[:upper:]' '[:lower:]' | tr -cd 'a-z0-9' | cut -c1-16)
  # An asker of no letters or digits would name a VM that link and
  # release refuse, which would bill until its end.
  [[ -n "${asker}" ]] || fail "nothing is made for an asker with no letter or digit"
  # The person's fold is the person's: another asker of it would hold it
  # from the person's own makes until its VM's end.
  [[ "${asker}" != person || "${said}" = person ]] ||
    fail "nothing is made for ${said}, which folds to the person's name"
  now=$(date +%s)
  name=${prefix}${asker}-${now}
  until=$(date -u -d "@$((now + seconds))" +%Y-%m-%dT%H:%M:%SZ)
  # An agent's machine is spot, which Compute Engine deletes at its end.
  # The person's is his until its release, as keep makes one (keep.sh),
  # from its first boot (WCJQSG 45e560cd): standard, with no run limit,
  # labelled as his, and answering that it ends in 9999. Only a standard shape's
  # is: one of a spot shape is made spot, as an agent's is, since the node
  # books what the offer said it costs, and a standard VM of a spot
  # shape's would cost more than that; keep makes it his later.
  scheduling=(--provisioning-model=SPOT --instance-termination-action=DELETE
    "--max-run-duration=${seconds}s" --maintenance-policy=TERMINATE --no-restart-on-failure)
  # The person's alone takes sessions carried from his own machines, with
  # their quests (WCJQSG b6f6c2f5); an agent's spot VM, gone at its end,
  # takes none. node-said declares what this says (node-said.sh).
  made_labels=${labels}
  carries=none
  room_words=
  account=(--no-service-account --no-scopes)
  if [[ "${said}" = person && "${shape}" != *-spot ]]; then
    scheduling=(--provisioning-model=STANDARD --maintenance-policy=MIGRATE --restart-on-failure)
    made_labels=${labels},mycelium-machine=joel
    until=${kept_until}
    carries=takes
    # Kept from its first boot by root's room-kept mark, which node-said
    # lays from this key, so the fleet's reading never names it the one
    # to go, whether it was made anew or never let go.
    room_words=,room-kept=the-persons-own
  elif is_room "${shape}"; then
    # An agents' room is kept as the person's is, labelled a room, and
    # takes the sessions carried to it; only its asker or the person
    # releases it (release).
    scheduling=(--provisioning-model=STANDARD --maintenance-policy=MIGRATE --restart-on-failure)
    made_labels=${labels},mycelium-machine=room
    until=${kept_until}
    carries=takes
    # A room comes up stepping, placed on by nothing, until its bar reads
    # it ready of itself and lifts that, and with its mesh wake off: both
    # are read by the bar at its first boot, so no hand sets them after
    # the make and no reset follows it (GEC99M's (C), 15 Dec).
    room_words=,room-wake=off,room-stepping=until-ready
    [[ "${room_reads_cache}" != 1 ]] ||
      account=("--service-account=${room_account}" --scopes=https://www.googleapis.com/auth/devstorage.read_only)
  fi
  [[ -z "${no_seats}" ]] || room_words+=",room-no-seats=${no_seats}"
  [[ -z "${builder}" ]] || room_words+=",room-builder=yes"
  dir=${places}/${name}
  mkdir -p "${places}"
  # Its asker as `stops` says one, and what it said where that differs,
  # as a start's lines say theirs.
  by=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  [[ "${said}" = "${by}" ]] || printf -v as ' said %q' "${said:0:256}"
  make_reads "${name}" "${by}" "${as}" "${now}"
  # Mycelium asks for makes at once, so two askers of one fold would each
  # pass the check before either was kept (ISXEG8 63a559fd): one make at a
  # time holds the places from the check until its own keeps its asker and
  # end. The lock goes with the make holding it, however that ends.
  hold_places "${now}"
  fold_is_theirs "${asker}" "${said}" "${now}"
  room_is_left "${now}"
  # Made once: a second make by the same asker in the same second is
  # refused rather than sharing the first one's name, keys and VM.
  mkdir -m 700 "${dir}" 2>/dev/null || fail "${name} is being made already"
  # The name is this make's now, so a mark kept from a place of it released
  # in this same second goes, and the new place isn't taken for gone.
  rm -f "${released:?}/${name}"
  printf '%s\n' "${said}" >"${dir}/asker"
  leaves_said=${until}
  [[ "${until}" != "${kept_until}" ]] || {
    : >"${dir}/kept"
    leaves_said=${kept_said}
  }
  ! is_room "${shape}" || : >"${dir}/room"
  # What the machine was made for is kept here too, as the make was
  # told it, and never read back from the cloud: an instance's metadata
  # is written by whoever holds the project's account, a machine made
  # to seat sessions among them, so only this record says which
  # machines this provider made without seats, to whoever must tell
  # one from a machine that says so of itself. A machine made to seat
  # keeps none.
  [[ -z "${no_seats}" ]] || printf '%s\n' "${no_seats}" >"${dir}/no-seats"
  # Until the create says when it began, the end is taken an hour late,
  # as a place keeping none is, since the VM's end counts from then. The
  # person's keeps none, since it ends only at his release, and an end
  # written there would read as one to whoever looked (WCJQSG 87a9f60c).
  [[ -e "${dir}/kept" ]] || printf '%s\n' "$((now + seconds + 3600))" >"${dir}/ends"
  exec {lock}>&-
  # Asked once the lock is let go, so no make waits on another's describe;
  # a refusal, however it comes, leaves no folder holding the fold.
  logged=$(logged_image) || {
    rm -rf "${dir}"
    exit 1
  }
  read -r logged taken <<<"${logged}"
  # The image taken is kept with the place, and a fallback said, so a
  # later read tells which rooms booted an older image than the one
  # wanted.
  if [[ "${taken}" = "${image}" ]]; then
    printf '%s %s\n' "${taken}" "${logged}" >"${dir}/image"
  else
    printf '%s %s fallback-for %s\n' "${taken}" "${logged}" "${image}" >"${dir}/image"
    printf 'gcp-provider: %s\n' "${image} is logged nowhere, so ${name} is made of ${taken}, image ${logged}, a fallback" >&2
  fi
  data=$(data_disk_words "${name}") || {
    rm -rf "${dir}"
    exit 1
  }
  read -r data_kept data <<<"${data}"
  # The size its data disk is made at and the snapshot it is filled
  # of, as data_disk_words said both in gcloud's words.
  data_at=${data#*,size=}
  data_at=${data_at%%GB*}
  data_of=${data##*,source-snapshot=}
  # The data disk the VM is made with, which a create still running
  # is read for too (insert_made).
  [[ "${data_kept}" = none ]] || data_named=${name}-${data_disk}
  # One key for the link, pinned there to the link alone, and one for
  # `run`, for an account that may run anything but sudo.
  ssh-keygen -q -t ed25519 -N '' -C "${from}-links-${name}" -f "${dir}/key"
  ssh-keygen -q -t ed25519 -N '' -C "${from}-runs-${name}" -f "${dir}/run"
  # The snapshot a make here clones a filled disk of, where it clones.
  [[ "${data_kept}" = none || -z "${data_clones}" ]] || ! api_road || clones_of=${data_kept}
  # The first zone with spot in stock; each one out of it is tried in turn.
  # Any other refusal ends the make, since the next zone would only meet it
  # again, and a create that failed after Compute Engine took it, as a
  # timeout can, would leave a VM billing under the name: so whatever
  # holds the name is deleted before the make fails. A create still
  # waited on at the end of its wait is taken as made once the cloud says
  # its id (still_making). Each is a Shielded VM
  # with its vTPM and integrity monitoring on, its boot measured; secure
  # boot stays off, since the image's grub and kernel are signed by no key
  # the firmware trusts, until a signed boot such as lanzaboote's is made
  # (ISXEG8's R-cloud-no-secure-boot).
  # A zone skipped for a clone that may still stand in it is come
  # back to once the others are tried: by then the cloud has made the
  # disk it may have refused to delete while making, so its delete is
  # asked again and, once it goes, the zone filled in. So a slow clone
  # in the one zone with stock fails no make a fill would have made.
  read -ra todo <<<"${zones//$'\n'/ }"
  # A make that clones takes its turn at a zone's filled disk first,
  # and asks that zone before the others.
  if [[ -n "${clones_of}" ]]; then
    zone=${todo[0]}
    turn_first "${clones_of}" "${data_at}"
    [[ "${todo[0]}" = "${zone}" ]] || make_says "${name}" "${by}" "${as}" \
      "make asks ${todo[0]} first: each zone before it keeps no filled disk ready, or one a make here took inside ${clone_every} s"
  fi
  first=${#todo[@]}
  while ((nth < ${#todo[@]})); do
    zone=${todo[nth]}
    nth=$((nth + 1))
    # A zone asked once the make's time is out could only be cut off,
    # leaving a VM to delete, so it isn't asked, and the failure says so.
    now=$(date +%s)
    ((now < make_by)) || {
      tried+=("${zone}: not asked, the ${answer_within} s a make has for the cloud having run out")
      break
    }
    # Each create is written down before it is asked, and its insert
    # once read (still_making), so a make killed at any point, as a
    # node's kill cuts one whose delete is still asked, leaves in its
    # folder the VM's name, its zone and its insert for a hand to find
    # (KP0L6A a653d002). The answer is no place for it: each create's
    # own words write that file afresh.
    printf '%s %s\n' "${name}" "${zone}" >>"${dir}/asked"
    asked+=("${zone}")
    # Its data disk is a clone of the zone's filled disk where there is
    # one, which the create then attaches, and else filled of the
    # snapshot inside the create, as it always was; either way the
    # zone is asked to keep the one filled disk it should.
    data_fill=${data}
    cloned_of=
    filled_over=
    if [[ "${zone}" = "${again}" ]] && ((nth > first)); then
      again=
      # The second ask comes a clone's own seconds after the first,
      # where the make has them: asked at once, as where the zone
      # skipped is the last tried, it would meet the refusal the first
      # met, of a disk the cloud is making still.
      now=$(date +%s)
      left=$((skipped_at + clone_within - now))
      ((left <= 0 || now + left + 20 >= make_by)) ||
        sleep "${left}" # a clone's seconds, for the cloud to end it
      unclone "${name}" "${zone}" "${by}" "${as}" || {
        tried+=("${zone}: not asked again, ${name}-${data_disk} may still stand there")
        continue
      }
      make_says "${name}" "${by}" "${as}" \
        "make left no ${name}-${data_disk} in ${zone} after all, deleted at its second ask"
    fi
    if [[ -n "${clones_of}" && -z "${spent}" ]]; then
      cloned=0
      clone_data "${name}" "${zone}" "${data_kept}" "${data_at}" "${by}" "${as}" || cloned=$?
      # A clone asked for and not had has cost this make its seconds,
      # so the zones after fill: a cloud slow to clone in each would
      # else take the make's whole time and make nothing.
      [[ "${cloned}" = 0 || -z "${clone_asked}" ]] || spent=yes
      # One asked for whose end and whose delete went unheard is
      # filled over, and may stand all the same.
      [[ "${cloned}" != 1 || -z "${clone_asked}" ]] || filled_over=${zone}
      # A clone that may still stand holds the name the fill's disk
      # would take, so this zone is asked for no create until the
      # others are tried.
      [[ "${cloned}" != 2 ]] || {
        tried+=("${zone}: not asked, ${name}-${data_disk} may still stand there, ${clone_left}")
        again=${zone}
        skipped_at=$(date +%s)
        todo+=("${zone}")
        continue
      }
      if [[ "${cloned}" = 0 ]]; then
        data_fill="--disk=name=${name}-${data_disk},device-name=${data_disk},auto-delete=yes"
        clone_left=
      fi
      [[ -z "${clone_left}" ]] ||
        make_says "${name}" "${by}" "${as}" "make fills its data disk of the snapshot, ${clone_left}"
    elif [[ -n "${clones_of}" ]]; then
      make_says "${name}" "${by}" "${as}" \
        "make fills its data disk of the snapshot, the clone this make asked for wasn't had"
    fi
    # How long the make took to ask its create is written down where
    # the API road is, as a start's is, with which list it counted by
    # and whether its data disk is a clone.
    took=$(api_since "${began}")
    ! api_road ||
      make_says "${name}" "${by}" "${as}" \
        "make asked its create in ${zone} ${took} s after it was asked${listed_from:+, list ${listed_from}}${cloned_of:+, data cloned}"
    # What the VM is made as, in the words gcloud's create takes: the
    # cloud's API is asked by the body they translate to (api.sh's
    # api_body), so one list says it for either road.
    words=(
      --machine-type="${type}"
      "${scheduling[@]}" --no-address --subnet="${subnet}" --tags="${tag}"
      --shielded-vtpm --shielded-integrity-monitoring --no-shielded-secure-boot
      --enable-nested-virtualization
      --image="${taken}" --image-project="${project}"
      --boot-disk-size="${disk_gib}GB" --boot-disk-type="${disk_type}"
      "${data_fill}"
      "${account[@]}"
      "--labels=${made_labels}"
      "--metadata=block-project-ssh-keys=TRUE,enable-oslogin=FALSE,enable-guest-attributes=TRUE,mycelium-realm=${realm},mycelium-from=${from},mycelium-leaves-at=${leaves_said},mycelium-carries=${carries}${room_words}"
      "--metadata-from-file=mycelium-link-key=${dir}/key.pub,mycelium-run-key=${dir}/run.pub${room_bar:+,startup-script=${room_bar}}${metadata_files:+,${metadata_files}}"
    )
    if made_id=$(asks_create "${name}" "${zone}" "${words[@]}"); then
      # Its end counts from now, the create, not from before the wait.
      created=$(date +%s)
      [[ -e "${dir}/kept" ]] || printf '%s\n' "$((created + seconds))" >"${dir}/ends"
      # Kept, with its boot disk's, so its host key is read of this VM
      # and disk alone, never of one made again under its name (ISXEG8's
      # F17); and its boot disk is checked as made from the image just
      # described, which may have been replaced since: Compute Engine
      # takes an image by its name alone, so one booted of another is
      # found here and deleted.
      # Both disks are read in one curl where this make has a token
      # of the cloud's API, and by gcloud, one call each, where it
      # has none or the API didn't answer for one.
      left=$(wait_left 20 "${settle_by}")
      api_reads_made "${name}" "${zone}" "${data_named}" "${left}"
      [[ -z "${api_left}" ]] || {
        at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
        printf '%s %s %s make reads its disks by gcloud, %s%s\n' "${at}" "${name}" "${by}" "${api_left}" \
          "${as}" >>"${stops}"
      }
      if api_read boot "${name}"; then
        answer=$(api_says boot) || answer=
      else
        left=$(wait_left 20 "${settle_by}")
        answer=$(within=${left} gcloud compute disks describe "${name}" --project="${project}" \
          --zone="${zone}" --format='value(sourceImageId,id)' 2>/dev/null) || answer=
      fi
      read -r booted disk_id <<<"${answer}" || true
      if [[ ! "${made_id}" =~ ^[0-9]+$ || ! "${disk_id}" =~ ^[0-9]+$ ||
        "${booted}" != "${logged}" ]]; then
        unmake "${name}" "${asked[@]}"
        rm -rf "${dir}"
        fail "${name}, instance ${made_id:-unknown}, booted image ${booted:-unknown}, not ${logged}"
      fi
      # Its data disk is checked the same way, as made from the snapshot
      # by the id kept, since Compute Engine takes a snapshot by its name
      # alone and one made again under it since data_disk_words asked would
      # be this VM's data. It goes with the VM.
      if [[ "${data_kept}" != none && -n "${cloned_of}" ]]; then
        # A clone is checked as a fill is: as made of the filled disk
        # by the id read before it was cloned, which was itself filled
        # of the snapshot by the id kept.
        if api_read data "${data_named}"; then
          filled=$(api_says cloned) || filled=
        else
          left=$(wait_left 20 "${settle_by}")
          filled=$(within=${left} gcloud compute disks describe "${name}-${data_disk}" --project="${project}" \
            --zone="${zone}" --format='value(sourceDiskId)' 2>/dev/null) || filled=
        fi
        if [[ "${filled}" != "${cloned_of}" ]]; then
          unmake "${name}" "${asked[@]}"
          rm -rf "${dir}"
          fail "${name}'s data disk is a clone of disk ${filled:-unknown}, not of the ${cloned_of} kept filled in ${zone}"
        fi
        the_filled=$(filled_name "${data_kept}")
        printf 'clone %s %s\n' "${the_filled}" "${cloned_of}" >"${dir}/data"
      elif [[ "${data_kept}" != none ]]; then
        if api_read data "${data_named}"; then
          filled=$(api_says filled) || filled=
        else
          left=$(wait_left 20 "${settle_by}")
          filled=$(within=${left} gcloud compute disks describe "${name}-${data_disk}" --project="${project}" \
            --zone="${zone}" --format='value(sourceSnapshotId)' 2>/dev/null) || filled=
        fi
        if [[ "${filled}" != "${data_kept}" ]]; then
          unmake "${name}" "${asked[@]}"
          rm -rf "${dir}"
          fail "${name}'s data disk is of snapshot ${filled:-unknown}, not the ${data_kept} kept"
        fi
        printf 'fill %s %s\n' "${data_of}" "${data_kept}" >"${dir}/data"
      fi
      printf '%s\n' "${made_id}" >"${dir}/id"
      printf '%s\n' "${disk_id}" >"${dir}/disk"
      rm -f "${dir}/answer" "${dir}/asked"
      printf '%s\n' "${project}" >"${dir}/project"
      printf '%s\n' "${zone}" >"${dir}/zone"
      [[ ! -e "${dir}/room" ]] || rooms_say "${name}"
      # The VM made, the zones it read are kept to the filled disks
      # a make here would clone: each of the rest asked deleted, all
      # of them where a make here clones none, so one in a zone no
      # make lands in any longer doesn't bill on; and the zone it
      # landed in asked for the one it should keep. After the VM, so
      # no make waits on it for its create, and inside ten seconds
      # and the make's asks after its own end.
      filled_said=
      restray "${name}" "${by}" "${as}" ${again:+"${again}"} "${strays[@]}"
      if api_road; then
        tidy_by=$(date +%s)
        tidy_by=$((tidy_by + 10))
        ((tidy_by <= settle_by)) || tidy_by=${settle_by}
        drop_filled "${clones_of}" "${data_at}" "${tidy_by}"
        [[ -z "${dropped_said}" ]] ||
          make_says "${name}" "${by}" "${as}" "make deletes the filled disks no make here clones${dropped_said}"
        [[ -z "${clones_of}" ]] ||
          keep_filled "${zone}" "${data_of}" "${data_kept}" "${data_at}" "${tidy_by}"
      fi
      took=$(api_since "${began}")
      running=
      [[ ! -s "${dir}/insert" ]] || running=", its insert running still"
      ! api_road ||
        make_says "${name}" "${by}" "${as}" "made in ${zone} ${took} s after it was asked${filled_said}${running}"
      after_make "${name}" "${zone}" "${made_id}" "${by}" "${as}"
      jq -nc --arg place "${name}" --arg until "${until}" \
        '{place: $place, machine: $place, until: $until}'
      return 0
    fi
    answer=$(cat "${dir}/answer")
    tried+=("${zone}: ${answer//$'\n'/ }")
    # A fill refused for its disk's name, in the zone whose clone this
    # make filled over, says the clone stands after all. The cloud
    # made no VM of such a create, so the next zone is tried, as past
    # one out of stock, and the clone asked after at the make's end.
    if [[ "${filled_over}" = "${zone}" && "${answer}" = *"/disks/${name}-${data_disk}' already exists"* ]]; then
      strays+=("${zone}")
      continue
    fi
    out_of_stock "${answer}" || break
    # A zone out of stock made no VM, so the clone made there is no
    # VM's to go with: deleted here, before another zone is asked.
    [[ -z "${cloned_of}" ]] || unclone "${name}" "${zone}" "${by}" "${as}" || strays+=("${zone}")
    cloned_of=
  done
  # A create that failed any other way may have made a VM that took
  # the clone, which goes with it at its delete: so the clone is
  # asked after only once unmake has ended, where the cloud says of
  # one a VM held that there is none, and nothing of it is written.
  # unmake ends the program where the VM may still stand, so it runs
  # in a shell of its own, and the clone is asked after either way.
  unmade=0
  (unmake "${name}" "${asked[@]}") || unmade=$?
  [[ -z "${cloned_of}" ]] || unclone "${name}" "${zone}" "${by}" "${as}" || true
  restray "${name}" "${by}" "${as}" ${again:+"${again}"} "${strays[@]}"
  [[ "${unmade}" = 0 ]] || exit "${unmade}"
  rm -rf "${dir}"
  fail "${name} was made in no zone: ${tried[*]}"
}

# Starts the program package.nix names to run after each make, for the
# VM $1 made in zone $2 as instance $3, for $4 said as $5: `PROGRAM
# PLACE ZONE ID`, as a user unit of its own, gcp-provider-after-PLACE,
# in background.slice, cut off after an hour. A unit of its own, not
# a child of this make, so the make answers its node as soon as its VM
# stands and the program goes on to wait for the machine to boot,
# whatever ends the make's own process; and asked with --no-block, so
# not even the unit's start is waited on. The unit starts with the user
# manager's environment, so it is given this make's path and the
# provider's project, account, token program and fed token file, by
# which it may ask the cloud as the make did. Where no unit can be
# started, as with no user manager to ask, nothing is run in its
# place: a line in `stops` says so, and the make stands, since what
# the program lays only adds to a machine already made.
after_make() {
  local name=$1 zone=$2 id=$3 by=$4 as=$5
  [[ -n "${after_make}" ]] || return 0
  if command -v systemd-run >/dev/null 2>&1 &&
    timeout -k 1 10 systemd-run --user --quiet --collect --no-block \
      --unit="gcp-provider-after-${name}" --slice=background.slice \
      --property=RuntimeMaxSec=3600 \
      --setenv=PATH="${PATH}" --setenv=HOME="${HOME}" \
      --setenv=GCP_PROVIDER_PROJECT="${project}" --setenv=GCP_PROVIDER_ACTS_AS="${acts_as}" \
      --setenv=GCP_PROVIDER_API_TOKEN="${api_token_program}" --setenv=GCP_PROVIDER_TOKEN_FILE="${token_file}" \
      -- "${after_make}" "${name}" "${zone}" "${id}" </dev/null >/dev/null 2>&1; then
    make_says "${name}" "${by}" "${as}" "make started gcp-provider-after-${name}"
  else
    make_says "${name}" "${by}" "${as}" "make started nothing after it: no unit gcp-provider-after-${name} could be started"
  fi
}

# Asks the cloud to create the VM $1 in zone $2, made as the words
# after them say in gcloud's own, waits the create out and says the
# VM's id. By the cloud's API where this make was said a token: one
# POST of the body those words translate to and one
# wait the cloud holds open until the insert ends, where gcloud is a
# Python process of three to four seconds before the cloud hears
# anything, asking after the insert again and again (GEC99M d760df82:
# 68.7 and 110.4 CPU s a make at home). The insert is written in the
# place's folder once the cloud names it, as still_making writes
# one, and waited on for insert_within seconds: one running still
# then whose VM the cloud says made of what was asked (insert_made)
# is that VM, the insert kept in the place's `insert` for its first
# link to read the end of (host_key); any other is waited on to the
# make's own end. One the cloud ends with
# an error is its refusal, written in the place's `answer` as
# gcloud's is, for the zone's stock to be read of. What the API
# doesn't take goes to gcloud, as it always was, with why in
# `stops`: words the body isn't made of, or an ask it answers with
# no insert, as a body it refuses, which gcloud then makes or is
# refused in its own words. Only a plain refusal, a 4xx, says the
# cloud made nothing of the ask: one that got no answer at all, a
# fault of the cloud's (5xx) or an answer that is no insert may
# have been taken all the same, and a second create of the name
# would be refused and the VM deleted with the make. So gcloud is
# then asked after the VM first, as after one whose wait ran out
# (still_making), and for the create only where no insert of the
# name is found there: one found that didn't end done is the
# create's refusal, as it is after gcloud's own; and where gcloud's
# create is then refused for the name, the VM is asked after once
# more. A wait the API refuses with time left is gcloud's too. The
# body is curl's on a descriptor of its own, its input being the
# token's config: a
# startup script is larger than a word of a command may be, and a
# file would lie where another process of the account's could
# write the VM's startup script (HBZALA bc54843e).
asks_create() {
  local name=$1 zone=$2 id left op ended=0 why now body maybe=''
  local outright="^the cloud's API answered 4(0[0-79]|[1-9][0-9]) to "
  shift 2
  if api_open; then
    left=$(wait_left 30)
    # What a zone before this one answered is none of this create's:
    # still_making adds to the file, and the make reads a zone out
    # of stock of it.
    : >"${dir}/answer"
    if ! body=$(api_body "${name}" "${zone}" "$@" 2>>"${dir}/answer"); then
      why=$(<"${dir}/answer")
      why=$(api_line "${why#jq: error (at <unknown>): }")
      why="the API's create isn't made of its words (${why:-nothing said of why})"
    elif ! api_posts "${zone}" "instances?prettyPrint=false" "the create of ${name}" --max-time "${left}" \
      --data-binary @/dev/fd/3 2>/dev/null 3< <(printf '%s' "${body}" || true); then
      why=${api_left}
      [[ "${why}" =~ ${outright} ]] || {
        make_says "${name}" "${by}" "${as}" "make asks after its create by gcloud, ${why}"
        ! id=$(still_making 124 "${name}" "${zone}") || {
          printf '%s\n' "${id}"
          return 0
        }
        ! grep -qs -- "^${name} ${zone} " "${dir}/asked" || return 1
        maybe=yes
      }
    else
      op=$(api_did name) || op=
      [[ "${op}" =~ ^[A-Za-z0-9._-]{1,128}$ ]] || op=unnamed
      printf '%s %s %s\n' "${name}" "${zone}" "${op}" >>"${dir}/asked"
      left=$(wait_left "${insert_within}")
      within=${left} api_waits "${zone}" "the create of ${name}" 2>"${dir}/answer" || ended=$?
      if [[ "${ended}" = 1 && "${api_left}" = "the cloud's API said no end of the create of ${name} in time" ]]; then
        if insert_made "${name}" "${zone}"; then
          printf '%s\n' "${op}" >"${dir}/insert"
          api_did target
          return 0
        fi
        # A VM the cloud doesn't say whole yet is waited on as
        # every insert was, to the make's own end.
        ended=0
        left=$(wait_left "${answer_within}")
        within=${left} api_waits "${zone}" "the create of ${name}" 2>"${dir}/answer" || ended=$?
      fi
      if [[ "${ended}" = 0 ]]; then
        id=$(api_did target) || id=
        # An insert that says no id of what it made, which none has
        # been seen to, is asked for it: the make deletes a VM it
        # has no id of.
        [[ "${id}" =~ ^[0-9]+$ ]] || {
          left=$(wait_left 20)
          id=$(within=${left} gcloud compute instances describe "${name}" --project="${project}" \
            --zone="${zone}" --format='value(id)' 2>/dev/null) || id=
        }
        printf '%s\n' "${id}"
        return 0
      fi
      if [[ "${ended}" = 2 ]]; then
        why=$(<"${dir}/answer")
        printf '%s\n' "${why#gcp-provider: }" >"${dir}/answer"
        return 1
      fi
      now=$(date +%s)
      ((now + ask_every < make_by)) || {
        printf '%s\n' "${name}'s insert ${op} was last said unread: ${api_left}" >"${dir}/answer"
        return 1
      }
      why=${api_left}
      make_says "${name}" "${by}" "${as}" "make waits its create out by gcloud, ${why}"
      if id=$(still_making 124 "${name}" "${zone}"); then
        printf '%s\n' "${id}"
        return 0
      fi
      # Where gcloud finds no VM to wait on either, as of an insert
      # the cloud ended with an error, the make's refusal says the
      # wait that wasn't had rather than nothing.
      [[ -s "${dir}/answer" ]] ||
        printf '%s\n' "${name}'s insert ${op} was waited on by neither road: ${why}" >"${dir}/answer"
      return 1
    fi
    make_says "${name}" "${by}" "${as}" "make asks its create by gcloud, ${why}"
  fi
  left=$(wait_left "${create_within}")
  id=$(within=${left} gcloud compute instances create "${name}" --project="${project}" --zone="${zone}" \
    "$@" --quiet --format='value(id)' 2>"${dir}/answer") ||
    id=$(still_making "$?" "${name}" "${zone}") || {
    # A create refused because the name is taken, after an ask of
    # the API's that may have been taken and wasn't found when asked
    # after, as where that describe was cut off: the VM is that
    # ask's, so it is asked after once more, not deleted as refused.
    if [[ -z "${maybe}" ]] || ! grep -qs 'already exists' "${dir}/answer"; then
      return 1
    fi
    id=$(still_making 124 "${name}" "${zone}") || return 1
  }
  printf '%s\n' "${id}"
}

# Whether the insert in api_op, of the VM $1 in zone $2, running still,
# has made that VM as far as a make reads it: it names the VM's id, and
# the cloud's API says, in one curl, the boot disk's image and id and,
# where the make has a data disk, the snapshot or the disk it was made
# of. Where the cloud says those before the insert ends, the make
# needn't wait for a fill of the data disk to end. Whether what they
# are made of is what was asked is the make's to judge after, as of
# an insert that ended. A disk not said, or a read not answered, is
# no VM made yet, and the insert is waited on as it always was.
insert_made() {
  local name=$1 zone=$2 image id left made_of
  id=$(api_did target) || id=
  [[ "${id}" =~ ^[0-9]+$ ]] || return 1
  left=$(wait_left 10)
  api_reads_made "${name}" "${zone}" "${data_named}" "${left}"
  [[ -z "${api_left}" ]] || return 1
  api_read boot "${name}" || return 1
  read -r image id < <(api_says boot || true) || true
  [[ "${image}" =~ ^[0-9]+$ && "${id}" =~ ^[0-9]+$ ]] || return 1
  [[ -n "${data_named}" ]] || return 0
  made_of=$(api_says filled) || made_of=
  [[ -n "${made_of}" ]] || made_of=$(api_says cloned) || made_of=
  [[ -n "${made_of}" ]]
}

# The seconds a wait of $1 may take and still end by $2, the make's own
# end (make_by) where none is given, a second at the least, which a call
# that late still gets.
wait_left() {
  local wanted=$1 by=${2:-${make_by}} now left
  now=$(date +%s)
  left=$((by - now))
  ((left < wanted)) || left=${wanted}
  ((left >= 1)) || left=1
  printf '%s\n' "${left}"
}

# The id of the VM $2 in zone $3 when its create ended $1, as one cut off
# by the end of its own wait does, the cloud says the VM is there, and
# its insert then ends done and without error, asked of every five
# seconds until the make's own end, which with a create waited on for
# its whole two minutes is about as long again, since gcloud
# has no wait for a Compute Engine operation: Compute Engine carries on
# with a create that gcloud stopped waiting on, and says the VM's id
# while that create may yet fail, as one over quota did, the make
# answered as done 81 s before (…1796023620, 30 November). An ask the
# cloud refuses or never answers says nothing of the insert, so it is
# asked again as one still running is, and what the insert was last
# said to be stands: the last ask, the likeliest to be cut off, doesn't
# turn an insert that runs yet into one never read. No ask starts once
# another wait between asks would pass that end. Anything
# else is no id, an insert still running at that end and one that can't
# be read by then among them, and the make goes on as for a create
# refused.
still_making() {
  local ended=$1 name=$2 zone=$3 id op state said now left
  [[ "${ended}" = 124 ]] || return 1
  left=$(wait_left 20)
  id=$(within=${left} gcloud compute instances describe "${name}" --project="${project}" --zone="${zone}" \
    --format='value(id)' 2>/dev/null) || return 1
  left=$(wait_left 20)
  op=$(within=${left} gcloud compute operations list --project="${project}" --zones="${zone}" \
    --filter="operationType=insert AND targetLink~/instances/${name}\$" \
    --sort-by=~insertTime --limit=1 --format='value(name)' 2>/dev/null) || return 1
  [[ -n "${op}" ]] || return 1
  printf '%s %s %s\n' "${name}" "${zone}" "${op}" >>"${dir}/asked"
  state=
  while :; do
    left=$(wait_left 20)
    said=$(within=${left} gcloud compute operations describe "${op}" --project="${project}" \
      --zone="${zone}" --format='value(status,error.errors[0].code)' 2>>"${dir}/answer") || said=${state}
    # Its status and its error's code, a tab between, which gcloud says
    # after the status of one with no error too.
    state=${said%$'\t'}
    [[ "${state}" != DONE* ]] || break
    now=$(date +%s)
    ((now + ask_every < make_by)) || break
    # An insert takes seconds to minutes and says nothing as it ends, so
    # it is asked again, as a host key is.
    sleep "${ask_every}"
  done
  [[ "${state}" = DONE ]] || {
    printf '%s\n' "${name}'s insert ${op} was last said ${state:-unread}" >>"${dir}/answer"
    return 1
  }
  printf '%s\n' "${id}"
}

# Whether Compute Engine's refusal $1 says the zone is out of spot stock,
# which another zone may not be.
out_of_stock() {
  [[ "$1" = *ZONE_RESOURCE_POOL_EXHAUSTED* ]] || [[ "$1" = *STOCKOUT* ]] ||
    [[ "$1" = *"does not have enough resources available"* ]]
}

# Deletes every VM named $1, in each zone that lists one, so no VM of the
# name is left billing: two, after a create that timed out was asked again
# elsewhere, or one Compute Engine took after saying it failed. It is
# listed again after: a delete said to fail may have gone through, and
# a list that fails is never read as none, so a VM still listed, or not
# listable, is said and its release fails, to be asked again, rather
# than billing on unseen. The first list ends within twenty seconds,
# and in a make by the end its asks after its own have (settle_by), so
# the delete is asked for before the node's kill; a make's list after
# the delete has the same end, so a make that fails says so itself
# rather than being killed still listing. The first list cut off or
# refused says nothing of where the VM is: a make names the zones it
# asked for a create, $2 on, and the delete is asked of each of those,
# so a slow list doesn't leave its VM with no delete asked for, the
# last asked first: the zones before it said they were out of stock
# and hold nothing, so a delete that stalls in one of them can't keep
# the one zone that may hold the VM waiting past the node's kill. With
# no zone named, as a release has none, it fails saying so.
unmake() {
  local name=$1 listed zone left=20 after=
  shift
  [[ -z "${settle_by:-}" ]] || left=$(wait_left 20 "${settle_by}")
  listed=$(within=${left} gcloud compute instances list --project="${project}" \
    --filter="name=${name}" --format='value(zone.basename())') || {
    (($# > 0)) || fail "${name} can't be listed, so it may still run: release it again"
    listed=
    for zone in "$@"; do listed="${zone} ${listed}"; done
    echo "${name} can't be listed, so its delete is asked of each zone its make asked, the last first: ${listed% }" >&2
  }
  for zone in ${listed}; do
    gcloud compute instances delete "${name}" --project="${project}" --zone="${zone}" \
      --quiet --format=none || echo "${name}'s delete in ${zone} said it failed" >&2
  done
  [[ -z "${settle_by:-}" ]] || after=$(wait_left 20 "${settle_by}")
  listed=$(within=${after} gcloud compute instances list --project="${project}" \
    --filter="name=${name}" --format='value(zone.basename())') ||
    fail "${name} can't be listed after its delete, so it may still run: release it again"
  [[ -z "${listed}" ]] || fail "${name} is still listed in ${listed//$'\n'/ } after its delete: release it again"
}

# The place $1's folder, once it's one made here. One released here is
# gone, however far its release got, so its node lets it go. One with no
# folder and no mark of its release isn't called gone: a state folder
# moved or hidden from this run, or a place still being made, reads as
# out of reach, so its node never lets go of, and so releases, a VM that
# may still run.
made() {
  [[ "$1" =~ ^${prefix}[a-z0-9]+-[0-9]+$ ]] || fail "$1 isn't a place made here"
  [[ ! -e "${released}/$1" ]] || gone "gcp-provider released $1"
  [[ -f "${places}/$1/zone" ]] || fail "$1 isn't a place made here"
  printf '%s\n' "${places}/$1"
}

# Tells this machine's node what was done to the place $1 here, $2
# being stopped, started or released, by `mycelium made` in the one
# shape it teaches for every place, the place after `--` (KP0L6A
# 90a2c022), with $3 as
# who did it: the provider's own words and the asker's, one line of
# at most 200 characters. So the node hears it as it happens, rather
# than at its next dial of the place, which may be no sooner than its
# next start (FCF1K1's core#11494; KP0L6A ee980e03). Each saying is
# cut off at five seconds. One the node answered nothing whole to,
# which mycelium ends 75, is said once more at once and never again;
# one it refused, which ends 1, or any other end is said here on the
# error output and not again (KP0L6A 6eabec30). The act stands
# whatever the node says: what it isn't told it hears at its next
# dial, as before. Where no mycelium is on the path, as a node of
# its own ran none, nothing is said.
node_hears() {
  local place=$1 word=$2 by=$3 tries ended
  command -v mycelium >/dev/null || return 0
  for tries in first again; do
    ended=0
    timeout 5 mycelium --realm "${realm}" made --by "${by:0:200}" -- "${place}" "${word}" \
      </dev/null >&2 || ended=$?
    [[ "${ended}" = 75 && "${tries}" = first ]] || break
  done
  [[ "${ended}" = 0 ]] ||
    printf 'gcp-provider: the node may not know %s is %s (mycelium made ended %s): it hears so at its next dial\n' \
      "${place}" "${word}" "${ended}" >&2
}

# Marks the place $1 released, and drops marks over a day old.
mark_released() {
  mkdir -p "${released}"
  : >"${released}/$1"
  find "${released}" -type f -mmin +1440 -delete
}

# Waits for the VM at place $1, in folder $2, to publish its host key,
# and writes it to known_hosts there, once the insert its make left
# running has ended (insert_ends). A VM gone is said at once. The key
# is read once, at the first link, before any cell runs there, and kept:
# any process on the VM may write its guest attributes, so a key read
# later could be a cell's, and a VM made again under the same name by
# anyone holding the agents' account is refused by the one kept. It is
# read only of the instance made here, by the ids make kept of it and its
# boot disk, asked before and after the read: an id is never reused, so
# the same ids at both ends, the disk never detached, are the one VM as
# made (ISXEG8's F17). It must be one ed25519 key on one line (F22), and
# known_hosts is written whole or not at all (F31).
host_key() {
  local name=$1 dir=$2 zone key new
  [[ ! -s "${dir}/known_hosts" ]] || return 0
  zone=$(<"${dir}/zone")
  [[ -s "${dir}/id" && -s "${dir}/disk" ]] ||
    fail "${name} keeps no instance or disk id, so no host key is its own"
  insert_ends "${name}" "${dir}" "${zone}"
  for _ in $(seq 60); do
    same_vm "${name}" "${dir}" "${zone}"
    key=$(gcloud compute instances get-guest-attributes "${name}" --project="${project}" \
      --zone="${zone}" --query-path=hostkeys/ssh-ed25519 --format='value(value)' 2>/dev/null || true)
    [[ -z "${key}" ]] || break
    sleep 5
  done
  [[ -n "${key}" ]] || fail "${name} never said its host key"
  # Asked again after the read, so the key is of the instance made here.
  same_vm "${name}" "${dir}" "${zone}"
  case ${key} in ssh-ed25519\ *) ;; *) key="ssh-ed25519 ${key}" ;; esac
  [[ "${key}" =~ ^ssh-ed25519\ AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}$ ]] ||
    fail "${name} said a host key that isn't one ed25519 key on one line"
  new=$(mktemp "${dir}/known_hosts.XXXXXX")
  printf '%s %s\n' "${name}" "${key}" >"${new}"
  mv -f "${new}" "${dir}/known_hosts"
}

# The boot's word of the VM named $1 in zone $2, kept in boot_word: the
# id its last boot said it answers by, as gcp-node's boot-answers-said
# says it last at each boot, or nothing where it said none, said what
# is no boot's id, or the cloud didn't answer. Read by the API where
# this verb read the VM by it and the API hasn't failed such a read,
# and else by gcloud, given $3 seconds or `boot_read_within`, the
# fewer. Once the API fails a read, boot_by says so and the reads after
# go by gcloud alone, so no read but that one asks both roads, each
# counting against the ten a minute the cloud answers.
boot_word=
boot_by=
boot_said() {
  local name=$1 zone=$2 within=${boot_read_within} left=${3:-}
  [[ -z "${left}" ]] || ((left >= within)) || within=${left}
  ((within > 0)) || within=1
  boot_word=
  if [[ -z "${boot_by}" ]] && api_open && [[ "${api_of}" = "${name}" ]]; then
    if boot_word=$(api_boot_said "${name}" "${zone}"); then
      boot_shaped
      return 0
    fi
    boot_by=gcloud
  fi
  # By the gcloud above, which names the account it acts as and is
  # bounded by `within`, this one's.
  boot_word=$(gcloud compute instances get-guest-attributes "${name}" \
    --project="${project}" --zone="${zone}" --query-path=room/boot \
    --format='value(value)' 2>/dev/null) || boot_word=
  boot_shaped
}

# Empties boot_word where it isn't a boot's id, as a process on the VM
# could write anything there.
boot_shaped() {
  [[ "${boot_word}" =~ ^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$ ]] || boot_word=
}

# Whether the start of the place in folder $1, which wrote $2 to its
# `start-ended`, was overtaken since: its folder gone, the place marked
# released, which a release does before it deletes anything, marked
# stopped, or started again, which writes `start-ended` anew.
start_overtaken() {
  local dir=$1 mine=$2 ended
  [[ -d "${dir}" && ! -e "${released}/${dir##*/}" && ! -e "${dir}/stopped" ]] || return 0
  ended=$(cat "${dir}/start-ended" 2>/dev/null) || ended=
  [[ "${ended}" != "${mine}" ]]
}

# Waits for the VM named $1 in zone $2, which the cloud has started, to
# say its boot answers, by a boot's word other than $3, the one it said
# before the start was asked: a boot's id is new at every boot, so the
# word of the boot before, which the cloud may keep while the VM is
# stopped, never passes for this one's. Read every `boot_every` seconds
# until `boot_within` seconds after $4, the time the start was asked,
# and once at least, each read given no more than the time left. Says
# how many seconds after that the word came; fails where none came in
# time, or at once, with 2, once the start, which wrote $6 to its
# place's `start-ended` in folder $5, is overtaken (start_overtaken),
# since nothing it would say then is for the node. The word is no proof
# of whose machine it is, as the host key is: it only says when to
# dial, and a word forged by a process on the VM can only have it
# dialled sooner.
boot_answers() {
  local name=$1 zone=$2 before=$3 since=$4 dir=$5 mine=$6 now gone
  while :; do
    ! start_overtaken "${dir}" "${mine}" || return 2
    printf -v now '%(%s)T' -1
    boot_said "${name}" "${zone}" "$((${since%.*} + boot_within - now))"
    if [[ -n "${boot_word}" && "${boot_word}" != "${before}" ]]; then
      # In milliseconds, of the microseconds each time is read in.
      gone=$(((${EPOCHREALTIME//[!0-9]/} - ${since//[!0-9]/}) / 1000))
      printf '%d.%03d' "$((gone / 1000))" "$((gone % 1000))"
      return 0
    fi
    printf -v now '%(%s)T' -1
    ((now + boot_every < ${since%.*} + boot_within)) || return 1
    sleep "${boot_every}"
  done
}

# Waits on the insert a make answered before its end, which the place
# in folder $2 keeps in `insert`, for at most insert_runs_for seconds,
# asking gcloud after it every insert_every. One done with no error is
# taken from the folder, and the VM is then as one a make waited out.
# One done with an error made no VM, or one the cloud is taking back,
# so the place is said gone, in mycelium's words, and its node releases
# it, which deletes whatever the insert left. One running still at the
# end, or never read, is left for a link still to read the key, and the
# host key is asked as of a VM made: the key of a VM that never booted
# is never said, so nothing is let in by it, and a key said is of a VM
# booted, whose insert ended done, so a link that has it asks no more.
insert_ends() {
  local name=$1 dir=$2 zone=$3 op said status code by now
  [[ -s "${dir}/insert" ]] || return 0
  op=$(<"${dir}/insert")
  [[ "${op}" =~ ^[A-Za-z0-9._-]{1,128}$ ]] || return 0
  by=$(date +%s)
  by=$((by + insert_runs_for))
  while :; do
    if said=$(within=20 gcloud compute operations describe "${op}" --project="${project}" \
      --zone="${zone}" --format='value(status,error.errors[0].code)' 2>/dev/null); then
      IFS=$'\t' read -r status code <<<"${said}" || true
      if [[ "${status}" = DONE ]]; then
        [[ -z "${code}" ]] || gone "${name}'s insert ${op} ended with ${code}, so its VM was never made"
        rm -f "${dir}/insert"
        return 0
      fi
    fi
    now=$(date +%s)
    ((now + insert_every < by)) || return 0
    sleep "${insert_every}"
  done
}

# The place whose VM and boot disk a start or a stop read by the
# cloud's API (api.sh's api_reads, which keeps what it said of each);
# none where it wasn't read. And why that road was last left, for the
# verb's line in `stops`; nothing where there is none here. And why a
# list asked of the API beside those reads wasn't had, and the zones
# such a list is asked of (api.sh's lists_matter).
api_of=
api_left=
api_unlisted=
zones_here=()

# Whether the VM named $1, in folder $2 and zone $3, is still the instance
# made here, by the id make kept, booting the disk made with it, which was
# never detached: one gone, made again, or whose disk was swapped or
# taken away to be written elsewhere, is said at once. A boot disk the
# place's asker adopted (adopt_boot) stands in for the one made, by the
# name and id its record keeps, attached when the record says and
# detached since by no hand: any later attach or detach is refused as a
# swap no record names is. Where its verb read the VM and its disk by
# the cloud's API (api.sh's api_reads), a start's or a stop's, what the
# API said of both is judged, by the same rules, and gcloud isn't asked.
same_vm() {
  local name=$1 dir=$2 zone=$3 answer now source disk detached said
  local boot=${name} kept_disk attached='' attach by_api=
  [[ "${api_of}" != "${name}" ]] || by_api=yes
  kept_disk=$(<"${dir}/disk")
  if [[ -e "${dir}/boot" ]]; then
    { read -r boot && read -r kept_disk && read -r attached; } <"${dir}/boot" ||
      fail "${name}'s adopted boot disk is kept torn, so whether it's the VM made here is unknown"
    named_for "${name}" "${boot}" && [[ "${kept_disk}" =~ ^[0-9]+$ && -n "${attached}" ]] ||
      fail "${name}'s adopted boot disk is kept torn, so whether it's the VM made here is unknown"
  fi
  if [[ -n "${by_api}" ]]; then
    IFS='|' read -r now source < <(api_says vm || true) || true
    IFS='|' read -r disk attach detached < <(api_says disk || true) || true
  else
    said=$(mktemp)
    # Gone only when Compute Engine says it found no instance of the name;
    # any other failure to ask is said as that, never as gone.
    if ! answer=$(gcloud compute instances describe "${name}" --project="${project}" \
      --zone="${zone}" --format='value(id,disks[0].source)' 2>"${said}"); then
      answer=$(<"${said}")
      rm -f "${said}"
      [[ "${answer}" != *"/zones/${zone}/instances/${name}' was not found"* ]] ||
        fail "${name} is gone"
      fail "${name} can't be asked after, so whether it's the VM made here is unknown: ${answer//$'\n'/ }"
    fi
    rm -f "${said}"
    read -r now source <<<"${answer}" || true
  fi
  [[ "${now}" = "$(<"${dir}/id")" ]] ||
    fail "${name} is instance ${now}, not the $(<"${dir}/id") made here"
  # By its whole address, so a regional disk of the name is never taken
  # for the zonal one.
  [[ "${source}" = */zones/"${zone}"/disks/"${boot}" ]] ||
    fail "${name} boots the disk ${source:-none}, not its own"
  if [[ -z "${attached}" ]]; then
    if [[ -z "${by_api}" ]]; then
      answer=$(gcloud compute disks describe "${name}" --project="${project}" --zone="${zone}" \
        --format='value(id,lastDetachTimestamp)' 2>/dev/null) || fail "${name}'s disk is gone"
      read -r disk detached <<<"${answer}" || true
    fi
    [[ "${disk}" = "${kept_disk}" && -z "${detached}" ]] ||
      fail "${name}'s disk is ${disk:-none}, detached ${detached:-never}, not the ${kept_disk} made"
    return 0
  fi
  if [[ -z "${by_api}" ]]; then
    answer=$(gcloud compute disks describe "${boot}" --project="${project}" --zone="${zone}" \
      --format='value(id,lastAttachTimestamp,lastDetachTimestamp)' 2>/dev/null) ||
      fail "${name}'s adopted disk ${boot} is gone"
    read -r disk attach detached <<<"${answer}" || true
  fi
  if [[ "${disk}" != "${kept_disk}" || "${attach}" != "${attached}" ]] || ! before "${detached}" "${attached}"; then
    fail "${name}'s disk is ${disk:-none}, attached ${attach:-never}, detached ${detached:-never}, not the ${kept_disk} adopted as attached ${attached}"
  fi
}

# Whether the disk $2 is named for the place $1 as a read copies a
# place's disks: the place's own name, or it and one word, but never a
# name ending -read, which a read keeps for its copies (read_place).
named_for() {
  [[ ("$2" = "$1" || "$2" =~ ^$1-[a-z0-9]+$) && "$2" != *-read ]]
}

# Whether the cloud's time $1 is none, or earlier than its time $2.
before() {
  local first second
  [[ -n "$1" ]] || return 0
  first=$(date -d "$1" +%s%3N 2>/dev/null) || return 1
  second=$(date -d "$2" +%s%3N 2>/dev/null) || return 1
  ((first < second))
}

# Adopts as the place $1's boot disk the disk of the id $2 attached to it
# as boot, for the asker $1 was made for, said exactly as then, or the
# person: a boot disk swapped onto its stopped VM by another hand than
# make's, which same_vm refuses, is taken only by its numeric id as the
# asker names it, never by a name or label anyone holding the project's
# account could write (HBZALA a142e587). The instance must be the one
# kept and stopped, the disk attached to it alone, as its boot disk, under
# the device name made, in its zone, attached since it was last detached,
# and kept for no other place here. Either it is the disk make made, the
# way back, or it is made from an image gcp-image's make logged, by that
# image's id, labelled a swap's for this room. Nothing is started or fed.
# The record, the disk's name and id and when it was attached, with the
# name and id it stands in for, is written whole beside and moved into
# place, and one line in `stops` names both; a disk adopted already, as
# the record keeps it, writes nothing. Each refusal is written down too.
# Every boot disk the place has booted, by name and id, is kept in
# `boots` before the record moves, and only ever added to, so a release
# deletes each however many swaps stood between (drop_boots).
adopt_boot() {
  local name=${1:-} want=${2:-} dir zone at said asker kept as vm disk boot was was_id other new
  local detach ids kept_by_other
  said=$(asker_said)
  dir=$(made "${name}")
  zone=$(<"${dir}/zone")
  [[ "${want}" =~ ^[1-9][0-9]{0,19}$ ]] || fail "a boot disk is adopted by its numeric id, not '${want}'"
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "no disk is adopted for an asker with no letter or digit"
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  refused() {
    printf '%s %s %s adopt of disk %s refused, %s%s\n' "${at}" "${name}" "${asker}" "${want}" "$1" "${as}" >>"${stops}"
    fail "${name} adopts no disk ${want}: $1"
  }
  [[ "${said}" = person || "${said}" = "${kept}" ]] ||
    refused "it was made for another asker"
  vm=$(gcloud compute instances describe "${name}" --project="${project}" --zone="${zone}" \
    --format=json 2>/dev/null) || refused "the cloud wouldn't describe it"
  jq -e --arg id "$(<"${dir}/id")" '.id == $id' <<<"${vm}" >/dev/null 2>&1 ||
    refused "it is not the instance made here"
  jq -e '.status == "TERMINATED"' <<<"${vm}" >/dev/null 2>&1 || refused "it is not stopped"
  # The boot disk by its whole address, zonal and in the place's zone,
  # so a regional disk of the same name is never taken for it; and named
  # for the place, as a read copies a place's disks by name.
  boot=$(jq -r --arg zone "${zone}" '.disks[0] | select(.boot == true and .deviceName == "persistent-disk-0")
    | .source | capture("/zones/(?<zone>[^/]+)/disks/(?<disk>[^/]+)$")
    | select(.zone == $zone) | .disk' <<<"${vm}" 2>/dev/null) || boot=
  named_for "${name}" "${boot}" ||
    refused "it boots no disk of ours as persistent-disk-0"
  disk=$(gcloud compute disks describe "${boot}" --project="${project}" --zone="${zone}" \
    --format=json 2>/dev/null) || refused "the cloud wouldn't describe ${boot}"
  jq -e --arg id "${want}" --arg zone "${zone}" --arg vm "${name}" '.id == $id
    and (.zone | split("/") | last) == $zone
    and ((.users // []) | map(split("/") | last)) == [$vm]
    and (.lastAttachTimestamp | type) == "string"' <<<"${disk}" >/dev/null 2>&1 ||
    refused "${boot} is not the disk ${want} attached to it alone, in its zone"
  new=$(jq -r .lastAttachTimestamp <<<"${disk}")
  detach=$(jq -r '.lastDetachTimestamp // ""' <<<"${disk}")
  before "${detach}" "${new}" ||
    refused "${boot} was detached since it was attached"
  if ! [[ "${boot}" = "${name}" && "${want}" = "$(<"${dir}/disk")" ]]; then
    # Not the disk make made: one made from a logged image, by its id,
    # and labelled as a swap's for this room, which only says it's sane.
    ids=$(jq -nR '[inputs | fromjson? | select(type == "object")
      | .id | select(type == "string" and test("\\A[0-9]+\\z"))]' "${images}" 2>/dev/null) || ids='[]'
    jq -e --argjson ids "${ids}" \
      '(.sourceImageId | type) == "string" and (.sourceImageId as $i | $ids | index($i))' \
      <<<"${disk}" >/dev/null 2>&1 || refused "${boot} is made from no image gcp-image's make logged"
    jq -e --arg room "${name##*-}" '.labels.purpose == "boot-swap" and .labels.room == $room' \
      <<<"${disk}" >/dev/null 2>&1 || refused "${boot} isn't labelled a swap's for this room"
  fi
  for other in "${places}"/*/; do
    other=${other%/}
    [[ "${other}" != "${dir}" && -f "${other}/zone" ]] || continue
    kept_by_other=$(cat "${other}/disk" 2>/dev/null) || kept_by_other=
    [[ "${kept_by_other}" != "${want}" ]] || refused "the disk is kept for ${other##*/}"
    kept_by_other=$(sed -n 2p "${other}/boot" 2>/dev/null) || kept_by_other=
    [[ "${kept_by_other}" != "${want}" ]] || refused "the disk is kept for ${other##*/}"
    ! grep -qE " ${want}\$" "${other}/boots" 2>/dev/null || refused "the disk is kept for ${other##*/}"
  done
  was=${name} was_id=$(<"${dir}/disk")
  if [[ -e "${dir}/boot" ]]; then
    if [[ "$(<"${dir}/boot")" = "$(printf '%s\n%s\n%s' "${boot}" "${want}" "${new}")"* ]]; then
      printf '%s adopts %s already\n' "${name}" "${boot}"
      return 0
    fi
    { read -r was && read -r was_id; } <"${dir}/boot" || refused "its adopted boot disk is kept torn"
  fi
  other=$(mktemp "${dir}/boots.XXXXXX")
  { cat "${dir}/boots" 2>/dev/null || true; printf '%s %s\n%s %s\n' "${was}" "${was_id}" "${boot}" "${want}"; } |
    sort -u >"${other}"
  mv -f "${other}" "${dir}/boots"
  other=$(mktemp "${dir}/boot.XXXXXX")
  printf '%s\n%s\n%s\n%s\n%s\n' "${boot}" "${want}" "${new}" "${was}" "${was_id}" >"${other}"
  mv -f "${other}" "${dir}/boot"
  printf '%s %s %s adopted boot %s %s, was %s %s%s\n' "${at}" "${name}" "${asker}" "${boot}" "${want}" \
    "${was}" "${was_id}" "${as}" >>"${stops}"
  printf '%s adopts %s %s, was %s %s\n' "${name}" "${boot}" "${want}" "${was}" "${was_id}"
}

# ssh to the VM at place $1, in folder $2, as account $3, with key $4,
# asking the rest of the words, with a terminal when $5 is -t and none
# when it's -T, compressing when $6 is yes and not when it's no. A link
# compresses, since its presences and messages cross the person's own
# upload, and compressed they cross in about seven-tenths of the bytes.
# A run never does: its stdin can carry a key or a token, and what an
# asker sends beside it could read that out of the tunnel's packet
# lengths (ISXEG8's R-run-compression-key-oracle). Nothing here can tell
# which runs carry one, so none compresses.
reach() {
  local name=$1 dir=$2 user=$3 key=$4 terminal=$5 compression=$6 zone pinned every=15
  shift 6
  zone=$(<"${dir}/zone")
  # An attach, as mycelium never compressed, is a person's window on a
  # session, over the joins' master below or, where none starts, dialled
  # alone, so it knows a dead path in fifteen seconds, three asks five
  # apart, and its join again can begin then rather than at a link's
  # 45 s (KP0L6A 130c93ce). A link dialled alone keeps its own 45 s,
  # which a blip of the path rides out; one riding a master ends with
  # the master, at its fifteen seconds (master_start).
  [[ "${user}" != mycelium || "${compression}" = yes ]] || every=5
  # No pinned option ends a line, so each is followed by a space. A path
  # gone dead, as when the laptop leaves its dock and changes address,
  # ends ssh dialled alone after three unanswered asks fifteen seconds
  # apart, so the node redials within 45 s rather than four minutes; the
  # master is started with these options too, but knows a dead path in
  # fifteen seconds, and a dial asks a word through it (mastered).
  # The tunnel's gcloud is asked for its errors alone: at a warning it
  # says, each time, that it acts as the account it was told to, a line a
  # window joined to a session drew above the session (WCJQSG ad5ad6d5).
  # Where its error output goes to a kept file, which no window draws,
  # the tunnel's bash asks for its info instead (tunnel_keeps).
  # A tunnel that brings no greeting from the VM's sshd in 13 s is given
  # up, so a try through a silent path ends in seconds and the node's
  # back-off, a second doubling to thirty, takes over. 13 is twice the
  # slowest stretch read from a tunnel's start to its link up, 6.11 s,
  # while sixty links dialled at once at home's restart of 9 December
  # 20:56Z (KP0L6A 09d9be66): a bound that ended slow but living dials
  # would have each try again and make its own herd. It bounds only the
  # wait for the greeting (OpenSSH's ConnectTimeout, read by a run of
  # OpenSSH 10.6p1): a sshd that greets and then stalls before a session
  # opens is not ended by it, and nothing here bounds that stretch.
  kept_by "${name}"
  local through=${tunnel_gcloud} way=''
  [[ ! -s "${dir}/tunnel" ]] || way=$(<"${dir}/tunnel")
  [[ -z "${iap_tunnel}" || "${way}" != iap-tunnel ]] || through=${iap_tunnel}
  pinned=(-o IdentitiesOnly=yes -o IdentityAgent=none -o ClearAllForwardings=yes -i "${key}"
    -o ForwardAgent=no -o ForwardX11=no -o PermitLocalCommand=no -o ServerAliveCountMax=3
    -o BatchMode=yes -o StrictHostKeyChecking=yes -o HostKeyAlias="${name}"
    -o GlobalKnownHostsFile=/dev/null -o UserKnownHostsFile="${dir}/known_hosts"
    -o ServerAliveInterval="${every}" -o Compression="${compression}" -o ConnectTimeout=13
    -o ProxyCommand="${keeping}${through} compute start-iap-tunnel ${name} 22 --listen-on-stdin --project=${project} --zone=${zone} --verbosity=error")
  # mycelium's master is a link's, which compresses. An attach, as
  # mycelium too, is a terminal that never compresses, and over a link's
  # master would be carried compressed all the same, so it goes over a
  # master of its own, the joins', uncompressed. A window's close then
  # crosses as that master's own word, which the place's sshd ends the
  # session's terminal at: an attach dialled alone had its tunnel in the
  # window's process group, which the window's hangup ended before ssh's
  # goodbye crossed, and IAP closed nothing to sshd, which held the
  # session 75 s, until its client-alive asks ran out (K205V7 229f0030,
  # KP0L6A 47ffc431). The joins' master goes 10 s after its last window,
  # so no tunnel stands for a place no window is joined to, and a window
  # rejoining at once finds it; a link's and the runs' keep ten minutes.
  # A link, as mycelium compressed, is given a master of its own where
  # the place's newest is past five hours, so its tunnel is at most
  # that much older than the link and the node plans by the link's own
  # age: IAP ends a tunnel at its twelfth hour, and every link riding it
  # with it (K205V7 752d7215; PUR3W9 4e02f08e), so a link moves itself
  # before then (20JEF4 d0e8b381), five and a half hours old and at most
  # 66 minutes on, its tunnel then eleven hours 36 minutes at most. Five
  # hours rather than every time, so a link that comes up and falls again
  # rides the one master (KP0L6A 3aa97734), and rather than half an hour,
  # so a link begun again for its far end's newer build does too: 38 of
  # the 70 tunnels home opened in an hour were masters made for such a
  # link, a gcloud each (GEC99M 1fc3502b). A link the node hands on is
  # past five and a half hours, so its successor is given a master of
  # its own. Any other call rides the newest unless it is past eleven
  # hours, so none begins on a tunnel in its last hour (KP0L6A 6e1092d5).
  local rides=${user} persist=10m fresh=39600 tag=''
  if [[ "${user}" = mycelium && "${compression}" != yes ]]; then
    rides=joins
    persist=10
  elif [[ "${user}" = mycelium ]]; then
    fresh=18000
    tag=l
  fi
  shared "${name}" "${rides}"
  # A master that can't be had is dialled around alone, as a hung one
  # is, but one whose own dial the machine never answered ends the call
  # as ssh does: a dial alone after it opened a second tunnel to the
  # same silent machine, failing as the first did in as long again
  # (20JEF4 47096f1e).
  # A link or a bulk stream, which `carried` times, says its stages
  # here, the master's last: ridden it takes a word's round trip, and
  # dialled it holds the tunnel's gcloud, its WebSocket and ssh's
  # greeting, key exchange and sign-in. What follows, from ssh's begin
  # to the far end's first line, the node's journal times itself.
  local mastering=0 had='to find no master, so its ssh dials alone'
  if ((${#sharing[@]} > 0)); then
    mastered "${persist}" "${fresh}" "${tag}" "${user}@${name}" "${pinned[@]}" || mastering=$?
    ((mastering != 0)) || had='to have its master; its ssh begins now'
    ((mastering != 4)) || had='for a master the machine never answered'
  fi
  if [[ -n "${staged:-}" ]]; then
    lapsed
    echo "gcp-provider: ${staged}, ${lap} s ${had}" >&2
  fi
  if ((${#sharing[@]} > 0)); then
    if ((mastering == 4)); then
      echo "gcp-provider: ${name} didn't answer the dial of its master, so it isn't dialled again alone" >&2
      exit 255
    fi
    ((mastering == 0)) || sharing=()
  fi
  exec ssh -F /dev/null "${terminal}" "${pinned[@]}" "${sharing[@]}" "${user}@${name}" "$@"
}

# Sets `keeping` to the words before the tunnel's gcloud that keep what
# it says on its error output in a file of its own in `tunnels`, named
# for the place, the UTC second and this process, so a tunnel cut leaves
# its last words: seven times on 8 December a cluster of tunnels was cut
# at once and none kept why (KP0L6A 5c1a8b43). The file is opened by
# the tunnel alone, so a call riding a master's tunnel writes none.
# Keeping never costs a tunnel: a folder that is a link, anyone else's
# or can't be made keeps nothing, and a file that can't be opened leaves
# the error output where it was. Every file of the last three hours is
# kept, and of the rest of the last day the newest 300, swept beside the
# call, which waits on nothing of it: kept by count alone, a wave of
# dials to stopped rooms swept a link drop's files away within fifteen
# minutes of it, before anyone read them (9R6RA6 59e9422a).
#
# A kept file opens with a line saying the tunnel's start and ends with
# one saying its exit status and when, so a file shows whether its
# tunnel ended and how, not only what it said (KP0L6A 853b9745).
# Between them gcloud says its info, not its errors alone: each
# WebSocket it connects, reconnects and closes, and why one failed.
# Nine tunnels cut together on 11 December each kept only their last
# reconnect's failure, not what closed their WebSocket first or whether
# the token that reconnect asked with was refused (PUR3W9 efada31c;
# 20JEF4 e5a1c593). Info, not gcloud's file log, since that is written
# under gcloud's configuration folder, beside its token store, and info
# rather than debug, since gcloud 582 logs each frame a tunnel carries
# at debug alone (iap_tunnel_websocket_helper.py). For
# that the tunnel's bash waits on gcloud rather than becoming it, so it
# passes on a hangup, a term or an interrupt, the ways ssh ends its
# proxy, and gcloud ends with it as when it was exec'd. Neither line
# holds a %, which ssh would expand in a ProxyCommand, so each says
# its time by date's -I.
kept_by() {
  local file
  keeping=
  kept_file "${1#"${prefix}"}" || return 0
  file=${kept_path}
  # shellcheck disable=SC2016 # the tunnel's own bash expands these.
  keeping="${BASH} -c '${tunnel_keeps}' ${file} "
  sweep_tunnels </dev/null >/dev/null 2>&1 &
}

# Sets `kept_path` to a new file's path in `tunnels` for $1, named for it,
# the UTC second and this process, and fails, leaving it empty, where
# the folder is a link, anyone else's or can't be made, or the name
# holds a character ssh or a shell would read as more than a name.
kept_file() {
  kept_path=
  [[ -e "${tunnels}" || -L "${tunnels}" ]] || mkdir -m 0700 "${tunnels}" 2>/dev/null || true
  [[ ! -L "${tunnels}" && -d "${tunnels}" && -O "${tunnels}" && -w "${tunnels}" ]] || return 1
  local stamp
  stamp=$(date -u +%Y%m%dT%H%M%SZ)
  [[ "${tunnels}/$1-${stamp}-$$.log" =~ ^[A-Za-z0-9/._-]+$ ]] || return 1
  kept_path=${BASH_REMATCH[0]}
}

# The tunnel's bash, given the kept file as $0 and gcloud's words
# after: its start line, its error output to the file where the file
# opens, gcloud waited on with its input its own and the three signals
# passed on, then the end line. An interrupt goes on as a term, since a
# job this bash starts with & ignores an interrupt. Where the file
# opens, a last word --verbosity=error becomes --verbosity=info, so
# only a file reads gcloud's info. A file that won't open keeps
# nothing, adds no line to the error output and changes no word.
# shellcheck disable=SC2016 # the tunnel's own bash expands these.
tunnel_keeps='k=; { echo "start $(date -u -Iseconds)" >>"$0"; } 2>/dev/null && exec 2>>"$0" && k=1; [ -z "$k" ] || [ "${@: -1}" != --verbosity=error ] || set -- "${@:1:$#-1}" --verbosity=info; "$@" <&0 & c=$!; trap "kill -HUP $c 2>/dev/null" HUP; trap "kill -TERM $c 2>/dev/null" TERM; trap "kill -TERM $c 2>/dev/null" INT; wait $c; rc=$?; while kill -0 $c 2>/dev/null; do wait $c; rc=$?; done; [ -z "$k" ] || echo "end rc $rc $(date -u -Iseconds)" >&2; exit $rc'

# Deletes the tunnels' files not written in a day, those past the
# newest 300 not written in three hours, and all past the newest 3,000,
# so a herd of dials can't fill the state disk (HBZALA fc68b3e8). A file
# a process still holds open is never deleted, nor counted among the
# 300: a tunnel's bash and its gcloud hold its file, and a master its
# own, for as long as they live, and a tunnel writes last as it starts,
# so one standing for hours was swept while it stood and its last words
# went with it (20JEF4 c8fa78ea). Nor is a file that says how its
# WebSocket closed, or an error, swept before its day or counted among
# the 300: nine tunnels reset together one night had their files
# swept within hours, under a morning's dials, before anyone read why
# (JS1WM0 51cdbbca). Such files still count to the 3,000.
# Where no /proc lists what is open, as on a Mac, every file is swept
# as before.
# One sweep runs at a time, so a herd of dials reads /proc once rather
# than once a dial; one that finds another under way leaves it to that.
sweep_tunnels() {
  local open told
  if command -v flock >/dev/null 2>&1; then
    { exec 9>>"${tunnels}/.sweeping" && flock -n 9; } 2>/dev/null || return 0
  fi
  open=$(open_tunnel_files)
  # Named as find names them, the folder's path then the file's.
  told=$(grep -l -s -E 'Close message|^ERROR:' -- "${tunnels}"/*.log) || told=
  # -H follows the folder named, where it is a link, and no link in it.
  find -H "${tunnels}" -maxdepth 1 -type f -name '*.log' -mmin +1440 -printf '%p\n' 2>/dev/null |
    awk -v open="${open}" 'BEGIN { n = split(open, o, "\n"); for (i = 1; i <= n; i++) held[o[i]] } !($0 in held)' |
    xargs -r -d '\n' rm -f -- 2>/dev/null || true
  find -H "${tunnels}" -maxdepth 1 -type f -name '*.log' -printf '%T@ %p\n' 2>/dev/null |
    sort -rn | awk -v open="${open}" -v told="${told}" -v before="$(($(date +%s) - 10800))" '
      BEGIN {
        n = split(open, o, "\n"); for (i = 1; i <= n; i++) held[o[i]]
        n = split(told, s, "\n"); for (i = 1; i <= n; i++) says[s[i]]
      }
      { t = $1; sub(/^[^ ]+ /, "") }
      $0 in held { next }
      { ++all }
      $0 in says { if (all > 3000) print; next }
      ++kept > 300 && (all > 3000 || t < before) { print }' |
    xargs -r -d '\n' rm -f -- 2>/dev/null || true
}

# The paths of the tunnels' files any process this account can read
# holds open, one to a line.
open_tunnel_files() {
  local real
  [[ -d /proc/self/fd ]] || return 0
  # The kernel names an open file by where it lies, so a state folder
  # reached through a link is matched there and said by the sweep's name.
  real=$(cd -P -- "${tunnels}" 2>/dev/null && pwd) || return 0
  # Another account's processes can't be read, and find says so in its
  # status; what it could read stands.
  { find /proc/[0-9]*/fd -maxdepth 1 -lname "${real}/*.log" -printf '%l\n' 2>/dev/null || true; } |
    awk -v folder="${tunnels}" '{ sub(/.*\//, ""); print folder "/" $0 }' | sort -u
}

# Starts the master that `sharing` names for the account and place $2,
# with the ssh options after, kept $1 past its last call (ssh's
# ControlPersist), unless one answers at its socket already,
# and fails when none could be started. It starts in a session of its
# own, with nothing of the caller's open, as its tunnel's gcloud does
# under it: a master a call had dialled as it went sat in that call's
# process group, so whatever ended that group, a merge gate stopped
# mid-call or a Ctrl-C, ended the one tunnel every other call to the
# place shared (1OGSE7's round on the change that made it so). It outlives the
# call's process group, and the call's unit too where it is dialled in a
# user scope of its own (own_scope); dialled bare, a master started
# inside a systemd unit ends when that unit stops, whatever its session.
# A master answering no check in its ten seconds whose process still
# holds its socket is left as it is, socket and all, to whoever rides
# it, and the call dials alone beside it: a slow machine's check reads
# the same as a hung master's, and a master replaced there cut every
# call riding it (9R6RA6 6f12585f; KP0L6A d967a210, 0f774712). Only a
# socket no process holds is one left by a master ended, put aside for
# a master dialled anew.
#
# Starts take turns, so two calls at once dial one master, and the turn
# is held in that session too, by a flock the call only waits on, until
# the dial has ended and a check last says whether a master answers. A
# call ended mid-dial, even killed with its whole group, so leaves the
# lock held until the master it began is up or given up, and the call
# after it finds that master rather than dialling a second beside it,
# one that would lose the socket and live on unshared, kept by nothing
# (a review's finding). flock closes the lock to the dial, which
# must not hold it as long as the master lives. A socket no master
# answers at is one left by a master ended, which ssh won't bind over.
# Each step is bounded: a check talks to the master alone, a word asked
# through it waits six seconds at most, and no dial runs past a minute.
# A master that can't start is no error: the call dials alone, as it did
# before masters were shared.
#
# A master whose path has gone dead still answers a check, which never
# leaves this machine: on 9 December, as the laptop's addresses moved,
# 27 of 56 links rode such masters for 220 to 248 s (K205V7 7b875f91).
# So a master that answers is asked one word through to the place, and
# one no word comes back from in its six seconds is ended, that master
# alone, and one dialled anew (KP0L6A 62e0f1ca). Nothing else ends a
# master: no sweep, no timer, and never one a word came back from. A
# master knows a dead path itself in fifteen seconds, three asks five
# apart, where a call dialled alone keeps the pinned 45 s, which a
# blip rides out; the first value ssh is given for an option is the one
# it keeps.
#
# How many start at once: one master to a place and account at a time,
# by the turn, so three to a place at most, the link's, the runs' and,
# while a window is joined there, the joins', and across places only as
# many as the node redials together, each one tunnel. Every window
# joined to a place rides its one joins' master, so that master's end
# ends each of their joins at once; each joins again by its own
# back-off, and those that find no master take this turn, so the first
# dials one master and the rest ride it, never a dial each at the
# place's sshd. Only where a master holds its socket but answers no
# check does each window dial alone beside it, as every call does. A word asked starts no tunnel, since ssh is given no way to
# dial but the master. Each master is one connection at the place's
# sshd, so one of its MaxStartups as it signs in, and sshd lifts its
# per-source penalty for IAP's range, which every master comes from
# (the image is told that range).
mastered() {
  local socket=${sharing[-1]#ControlPath=} word=true persist=$1 fresh=$2 tag=$3
  shift 3
  # The master's own words, ssh's on why it ended, go to a kept file of
  # their own beside its tunnel's: started with -f, ssh sends its error
  # output nowhere once it stands, and ten masters ended at once on 12
  # December saying nothing (20JEF4 c8fa78ea; KP0L6A 28cb4922). Where no
  # file can be kept, the master is dialled as before.
  kept_file "${socket##*/}-master" || kept_path=
  # The line saying a master was ended here goes to the caller's error
  # output, where a node reads it beside the link it dials, but never
  # to a terminal, where it would draw above a joined session
  # (WCJQSG ad5ad6d5). The error output is passed on as it is, not
  # opened again by its name, which a socket, as a journal's is, refuses.
  # mycelium's key runs nothing but a link or a join, so its word is a
  # join of a session no place holds, refused there unrecorded.
  [[ "${1%%@*}" != mycelium ]] || word="mycelium --realm ${realm} attach a-reach-holds-no-session"
  (
    export -f answers held master_start reaches master_age master_bound
    [[ ! -t 2 ]] || exec 2>/dev/null
    # The whole start runs in one scope, its turn's lock first, so a unit
    # stopped mid-dial frees no lock while the dial it began goes on
    # (a review's finding): the next caller waits its turn and finds the
    # master that dial makes, never starting a second beside it.
    # shellcheck disable=SC2016 # master_start's words, for the bash flock runs.
    own_scope setsid -w flock -o -w 30 "${socket}.lock" "${BASH}" -c 'master_start "$@"' master_start \
      "${socket}" "${word}" "${persist}" "${kept_path}" "${fresh}" "${tag}" "$@" </dev/null >/dev/null
  )
}

# The start `mastered` takes its turn for: a master for the account and
# place $7, with the ssh options after, kept $3 past its last call,
# unless the newest at the socket $1 answers, is younger than $5
# seconds and the word $2 asked through it comes back. A master dialled
# says its own words in the file $4, where one is named. A master ended
# here for its silence is said in one line on the error output and in
# the new master's file, since its riders' links end with it and
# nothing else would say why.
#
# Each master binds a socket of its own, named for its start second in
# hex, then $6 (l for a link's) or else the account's first letter,
# then the place, beside the socket $1, and $1 is a link to the newest, laid again by
# rename. A call connects through the link, so it rides the newest; a
# rider already joined keeps its connection to the master it joined,
# and an older master ends by its own ControlPersist after its last
# rider, never here, since nothing ssh answers says how many ride it or
# whether one is joining. A socket at $1 itself, from before, is
# replaced by the link; its master unlinks that name as it ends, the
# link with it, and the next call then starts one master more.
master_start() {
  local socket=$1 word=$2 persist=$3 file=$4 fresh=$5 tag=$6 came=0 logs=() base acct letters bound stale at age now rc
  shift 6
  [[ -z "${file}" ]] || logs=(-E "${file}")
  if answers "$1" "${socket}"; then
    age=$(master_age "${socket}")
    ((age < fresh)) || came=3
    ((came != 0)) || reaches "$1" "${socket}" "${word}" || came=$?
    ((came != 0)) || return 0
    if ((came == 2)); then
      bound=$(master_bound "${socket}")
      at=$(date -u -Iseconds)
      echo "gcp-provider: ended the master for $1 at ${at}: no word came back through it in six seconds" |
        tee -a ${file:+"${file}"} >&2
      timeout -k 1 5 ssh -F /dev/null -o "ControlPath=${socket}" -O exit "$1" </dev/null >/dev/null 2>&1 || true
      # A master told to exit lets its socket go as it ends, in a moment;
      # two seconds is far past it, and one still holding it then is
      # left, as a hung one is.
      for _ in {1..20}; do
        held "${bound}" || break
        sleep 0.1
      done
      ! held "${bound}" || return 1
    fi
  else
    # A master that answers no check, and still holds its socket, is
    # left as a hung one is: the call dials alone beside it.
    bound=$(master_bound "${socket}")
    ! held "${bound}" || return 1
  fi
  base=${socket##*/}
  acct=${base##*-}
  letters=${acct:0:1}
  [[ "${letters}" != m ]] || letters=lm
  # A socket no process holds is one a master killed left; where the
  # kernel's list can't be read, as on a Mac, none is taken as left.
  # The list, read while sockets come and go, can pass over one that
  # stood throughout, so a socket is taken only once a check through it
  # is refused as well; a master that answers, or hangs, keeps it.
  if [[ -r /proc/net/unix ]]; then
    for stale in "${socket%/*}"/*"-${base%-*}"; do
      [[ "${stale##*/}" =~ ^[0-9a-f]+[${letters}]-${base%-*}$ && -S "${stale}" ]] || continue
      ! held "${stale}" || continue
      rc=0
      timeout -k 1 3 ssh -F /dev/null -o "ControlPath=${stale}" -O check "$1" </dev/null >/dev/null 2>&1 || rc=$?
      ((rc != 255)) || rm -f "${stale}"
    done
  fi
  now=$(date +%s)
  bound=${socket%/*}/$(printf '%x' "${now}")${tag:-${acct:0:1}}-${base%-*}
  # A name already standing for this second, a master that answers or
  # hangs or a socket the list passed over, is never taken: the master
  # is named for the next second instead.
  for _ in {1..20}; do
    [[ -e "${bound}" || -L "${bound}" ]] || break
    # A second turns within one; two seconds in tenths is far past it.
    sleep 0.1
    now=$(date +%s)
    bound=${socket%/*}/$(printf '%x' "${now}")${tag:-${acct:0:1}}-${base%-*}
  done
  [[ ! -e "${bound}" && ! -L "${bound}" ]] || return 1
  rc=0
  timeout --foreground -k 5 60 ssh -F /dev/null -f -N -o ServerAliveInterval=5 \
    -o ServerAliveCountMax=3 "${logs[@]}" "${@:2}" -o ControlMaster=yes \
    -o "ControlPath=${bound}" -o "ControlPersist=${persist}" "$1" </dev/null >/dev/null 2>&1 || rc=$?
  # ssh ends 255 where the machine never answered its dial, which reach
  # takes as the call's end; a dial still going at a minute is left as a
  # hung master is.
  ((rc != 255)) || return 4
  ((rc == 0)) || return 1
  ln -sf "${bound##*/}" "${socket}.next" && mv -f "${socket}.next" "${socket}" || return 1
  answers "$1" "${socket}"
}

# The age in seconds of the newest master at the socket $1, read from
# the start its socket is named for, or from the socket's own time for
# one from before the links; 0 where neither says.
master_age() {
  local to now made
  to=$(readlink "$1" 2>/dev/null) || to=
  now=$(date +%s)
  if [[ "${to}" =~ ^([0-9a-f]{1,12})[lmwj]-[^/]+$ ]]; then
    echo "$((now - 16#${BASH_REMATCH[1]}))"
  elif [[ -S "$1" && ! -L "$1" ]]; then
    made=$(date -r "$1" +%s)
    echo "$((now - made))"
  else
    echo 0
  fi
}

# The socket the newest master at $1 binds: the link's end, or $1 itself
# for one from before the links.
master_bound() {
  local to
  if [[ -L "$1" ]]; then
    to=$(readlink "$1")
    echo "${1%/*}/${to}"
  else
    echo "$1"
  fi
}

# Says each master standing for the place $1, one to a line: its
# account, its start, its age in seconds, whether a link started it
# and whether it is the newest, the one calls ride; the newest last
# for each account. So the masters' ages read without the journal
# (KP0L6A 6e1092d5). A socket no process holds is said as left, where
# the kernel's list can be read.
masters_of() {
  local name=${1:-} short socket to stamp letter kind newest state at now link rc
  [[ "${name}" =~ ^${prefix}[a-z0-9-]+$ ]] || fail "masters takes a place's name"
  short=${name#"${prefix}"}
  for socket in "${masters}"/*"-${short}"; do
    [[ -S "${socket}" ]] || continue
    [[ "${socket##*/}" =~ ^([0-9a-f]{1,12})([lmwj])-${short}$ ]] || continue
    stamp=$((16#${BASH_REMATCH[1]}))
    letter=${BASH_REMATCH[2]}
    case ${letter} in
    [lm]) kind=mycelium ;;
    w) kind=worker ;;
    *) kind=joins ;;
    esac
    to=$(readlink "${masters}/${short}-${kind}" 2>/dev/null) || to=
    newest=no
    [[ "${to}" != "${socket##*/}" ]] || newest=yes
    # Said left only where the kernel's list doesn't name it and a check
    # through it is refused too, as master_start takes one away.
    state=standing
    if [[ -r /proc/net/unix ]] && ! held "${socket}"; then
      rc=0
      timeout -k 1 3 ssh -F /dev/null -o "ControlPath=${socket}" -O check "${kind}@${name}" </dev/null >/dev/null 2>&1 || rc=$?
      ((rc != 255)) || state=left
    fi
    # GNU date reads an epoch by -d @, a Mac's by -r.
    at=$(date -u -d "@${stamp}" +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date -u -r "${stamp}" +%Y-%m-%dT%H:%M:%SZ)
    now=$(date +%s)
    link=no
    [[ "${letter}" != l ]] || link=yes
    printf '%s %s %s %s link=%s newest=%s %s\n' "${kind}" "${at}" "$((now - stamp))" "${name}" "${link}" "${newest}" "${state}"
  done | sort -k1,1 -k6,6 -k2,2
}

# Runs its words in a user scope of its own where this account's systemd
# makes one, else as they are. A master dialled in a systemd unit ended
# when that unit stopped: a feed's attach whose unit ended at 02:44:45Z
# on 10 December took the joins' master, and every window riding it lost
# its link for nine seconds (K205V7 dee97d4a; PUR3W9 f0058fbf). In a
# scope of its own the master ends only as it always has, past its
# ControlPersist or at a dead path. A scope is asked for with a probe
# first, five seconds at most, so one that can't be made, as where no
# user manager answers or on a Mac, leaves the words run bare rather
# than failing a dial that would have stood. The scope goes in
# agents.slice, where the node's own unit runs, since a master carries
# the node's links: left to systemd it went in app.slice, the slice of
# what the person touches, and so took his apps' memory floors and
# processor weight from them (LS2S9R 13c3c940). A user manager makes a
# slice it holds no unit of when a scope names it.
own_scope() {
  if command -v systemd-run >/dev/null 2>&1 &&
    timeout -k 1 5 systemd-run --user --scope --quiet --collect --slice=agents.slice -- true </dev/null >/dev/null 2>&1; then
    systemd-run --user --scope --quiet --collect --slice=agents.slice -- "$@"
  else
    "$@"
  fi
}

# Whether a process holds the socket $1 bound, as a master does for as
# long as it lives, answering or not: the kernel's list of bound Unix
# sockets names it there, or at its path and a dot and the 16 characters
# ssh first binds a master at before renaming it (OpenSSH's mux.c,
# muxserver_listen). A list that can't be read holds nothing, and one
# read while sockets come and go can pass over a socket that stood
# throughout, so nothing is taken away on its word alone.
held() {
  local _ bound
  while read -r _ _ _ _ _ _ _ bound; do
    [[ "${bound}" == "$1" || "${bound}" =~ ^"$1"\.[A-Za-z0-9]{16}$ ]] && return 0
  done 2>/dev/null </proc/net/unix
  return 1
}

# Whether a master answers for the account and place $1 at the socket
# $2, within ten seconds.
answers() {
  timeout -k 1 10 ssh -F /dev/null -o "ControlPath=$2" -O check "$1" </dev/null >/dev/null 2>&1
}

# Whether the word $3, asked through the master at the socket $2 for
# the account and place $1, comes back from the place within six
# seconds: 0 when the place answered it, whatever it said, 1 when ssh
# itself failed, and 2 when nothing came back. Six seconds is past a
# tunnel's round trip on a loaded laptop, and under the fifteen in which
# the master would know a dead path itself. ssh is given no way to dial
# but the master, so a master gone as it's asked dials nothing.
reaches() {
  local rc=0
  timeout -k 1 6 ssh -F /dev/null -T -o BatchMode=yes -o ControlMaster=no -o "ControlPath=$2" \
    -o ProxyCommand=false "$1" "$3" </dev/null >/dev/null 2>&1 || rc=$?
  case ${rc} in
  124 | 137) return 2 ;;
  255) return 1 ;;
  *) return 0 ;;
  esac
}

# Sets `sharing` to the ssh options that give every ssh to the place $1
# as account $2 one connection, so one IAP tunnel, kept ten minutes past
# the last. Each link and each run had dialled a tunnel of its own, a
# gcloud on this machine apiece: 58 of them, six to each VM, on 28
# November. A link is as mycelium and a run as worker, each with its own
# key, so the two never share a master. The folder is made 0700 and
# refused if it's a link or anyone else's. A socket path too long for a
# Unix socket shares nothing, and ssh dials as it did. A call is only
# ever the master's client, which `mastered` starts apart from it, and
# one that finds no master there dials alone.
sharing=()
shared() {
  local short=${1#"${prefix}"} socket=${masters}/${1#"${prefix}"}-$2 mode
  sharing=()
  # ssh binds a master at its path and a dot and 16 characters, then
  # renames it there, and a Unix socket's path holds 107 bytes. Each
  # master binds its own socket beside the place's, named by
  # master_start for its start second, eight hex digits until 2106, a
  # letter, a dash and the place.
  ((${#masters} + 1 + 8 + 2 + ${#short} + 17 <= 107)) || return 0
  [[ ! -L "${masters}" ]] || fail "${masters} is a link, not a folder of ssh's masters"
  [[ -e "${masters}" ]] || mkdir -m 0700 "${masters}"
  [[ ! -L "${masters}" && -d "${masters}" && -O "${masters}" ]] ||
    fail "${masters} isn't a folder of this account's"
  mode=$(stat -c %a "${masters}")
  [[ "${mode}" = 700 ]] || fail "${masters} is open to others"
  sharing=(-o ControlMaster=no -o "ControlPath=${socket}")
}

link() {
  carried link "$@"
}

# A bulk stream, which mycelium asks where it asks a link, to carry a
# session's scratch parts across: its own stream on this program's input
# and output, raw both ways, with no terminal and nothing else written
# to the output, since the node reads the stream's first byte there as
# the word that the far end has it. It goes as the link does, by the
# link's key, which the place's sshd pins to `mycelium ssh --from`, and
# that takes `bulk` beside `link` (mycelium/src/ssh.rs, ASKS).
bulk() {
  carried bulk "$@"
}

# Carries the stream mycelium asks as $1, `link` or `bulk`, to the far
# end of the same name on the place the rest of the words name.
carried() {
  local word=$1 asked name dir lapped=${EPOCHREALTIME//[!0-9]/} lap staged
  shift
  [[ "${1:-}" = --realm ]] || fail "${word} takes --realm REALM PLACE"
  asked=${2:-}
  name=${3:-}
  [[ "${asked}" = "${realm}" ]] || fail "machines here join realm ${realm}, not ${asked}"
  # The node's word of a handover is for this program alone, which
  # carries the link itself, so nothing it runs is given it (mycelium's
  # PROTOCOL.md, a provider's link).
  unset MYCELIUM_FROM_A_WAY
  dir=$(made "${name}")
  # A master that answers for the link's account rides a path to the
  # place that stands, so the VM runs and Compute Engine isn't asked:
  # its describe was a gcloud of its own, about 1.7 of a link's 2.5 CPU
  # seconds at home, where a node starts a hundred links an hour (GEC99M
  # 7b46bfcd). A VM stopped or gone leaves no master that answers past
  # the fifteen seconds in which a master knows a dead path, and a dial
  # in them fails at its word through the master (mastered); the next
  # finds none and asks.
  #
  # Each stage before the far end is dialled is timed and said in one
  # line, which a node writes in its journal beside the link: a healthy
  # dial of a machine just started took 21 to 28 s from its begin to
  # the far end's first line, and nothing said which stage held it
  # (20JEF4 20428e6c; K205V7 d8380c84). reach says it, as it dials.
  if link_rides "${name}"; then
    lapsed
    staged="the ${word} to ${name} took ${lap} s to read that its VM runs (a master answered)"
  else
    said_of_vm "${name}" "${dir}"
    lapsed
    staged="the ${word} to ${name} took ${lap} s to read that its VM runs (the cloud was asked)"
  fi
  host_key "${name}" "${dir}"
  lapsed
  staged+=", ${lap} s to read its key"
  # The far end's key is pinned to `mycelium --realm REALM ssh --from
  # FROM`, which runs nothing but its end of the link. What it says on
  # its error output goes through far_said, so the word that a VM is
  # gone or stopped comes from here alone. reach still becomes ssh, so
  # the node ending the link ends ssh, and mycelium reads what's said
  # to its end, in a task of its own (its src/link/dial.rs, `carried`),
  # which it waits five seconds for once the link has ended (its
  # src/node/mod.rs, `said_why`), so what ssh said last isn't lost for
  # being passed on after ssh ended.
  reach "${name}" "${dir}" mycelium "${dir}/key" -T yes mycelium "${word}" --realm "${realm}" \
    2> >(far_said || true)
}

# Sets `lap` to the seconds, to the thousandth, since the microsecond
# of the epoch `lapped` holds, and lays `lapped` at now, so each call
# times the stage since the last. Both are the caller's.
lapsed() {
  local now=${EPOCHREALTIME//[!0-9]/}
  printf -v lap '%d.%03d' $(((now - lapped) / 1000000)) $(((now - lapped) / 1000 % 1000))
  lapped=${now}
}

# Whether a master answers for the link's account at the place $1,
# within three seconds, as master_start asks of a socket it would take.
link_rides() {
  shared "$1" mycelium
  ((${#sharing[@]} > 0)) || return 1
  timeout -k 1 3 ssh -F /dev/null -o "${sharing[-1]}" -O check "mycelium@$1" </dev/null >/dev/null 2>&1
}

# Says, before any tunnel, whether the VM at place $1, in folder $2, is
# gone or stopped, as Compute Engine describes it. One it describes as
# stopped or suspended, and that is still the instance made here, is
# stopped, so its node keeps it and stops dialling it: every dial of a
# stopped VM opened a tunnel that only failed, once a minute a machine
# (WCJQSG 2fb89485). One being stopped or suspended says nothing yet,
# since a spot VM taken back, or at its end, is deleted and never
# stopped, as make asks (`--instance-termination-action=DELETE`), and
# a delete takes a VM from STOPPING to gone with no TERMINATED between,
# which only a stop ends in (Compute Engine's "Compute Engine instance
# lifecycle", STOPPING state, and "Spot VMs", Preemption process, read
# 1 December 2026). This project's audit log agrees: each of its VMs
# taken back or at its end, 23 to 28 November 2026, was one operation,
# `compute.instances.preempted` or `compute.instances.deferredDelete`,
# with no stop before it. The next dial reads where it settled. One
# Compute Engine stopped itself, as when its host fails, is stopped as
# one asked to stop is, since its disk holds its lanes' homes the same:
# a word of stopped said wrongly keeps a VM, where none said has it
# released at its time. One it
# doesn't find, in its zone, is gone, as a spot VM is once it's taken
# back. Any other failure to describe it, of auth, the network, quota,
# an unknown zone or half a minute passing, says nothing, so a link
# that can't ask is let fail as before and no VM is given up on an
# outage: an account that may no longer describe it is refused, never
# told it wasn't found (Google's AIP-211, which has permission checked
# before the resource is looked for). Its
# status is read from what gcloud writes out alone, so a notice gcloud
# adds on its error output, as it does on every call that acts as
# another account, can't hide it. Nor is one said gone that was made in
# another project than this one, or before its project was kept: this
# project's not finding it says nothing of it, and a word said wrongly
# releases a live VM. To have it asked, once its VM is known to be in
# this project, write the project's id into the place's `project` file,
# as make does. A burst room, one whose metadata says `room-burst` 1,
# is stopped too, though it runs: its bar expires its node's account,
# so no link signs in, and every dial of one was a tunnel and an ssh
# refused at login, once a minute from home (KP0L6A 4400c0f8, K205V7
# 6fc9f80b). Its runs reach it as worker, never by a link.
said_of_vm() {
  local name=$1 dir=$2 zone err said ended status id burst asked
  zone=$(<"${dir}/zone")
  asked=${EPOCHREALTIME//[!0-9]/}
  # What gcloud wrote on its error output, what it wrote out and how it
  # ended, read apart through one pipe. No file holds any of it: a link
  # is killed outright when its node drops it, which would leave a file
  # for each one killed while it asks, and a link would need room on the
  # state disk to ask at all. One cut off before it said all three says
  # nothing.
  {
    IFS= read -r -d '' err
    IFS= read -r -d '' said
    IFS= read -r -d '' ended
  } < <(described "${name}" "${zone}" 2>&1 </dev/null || true) || return 0
  if [[ "${ended}" = 0 ]]; then
    read -r status id burst <<<"${said}" || true
    [[ -s "${dir}/id" && "${id}" = "$(<"${dir}/id")" ]] || return 0
    case ${status} in
    TERMINATED | SUSPENDED)
      # A read a start overtook says nothing, and the link dials.
      mark_stopped "${dir}" "${asked}" || return 0
      stopped "${name} is ${status}"
      ;;
    *)
      # Running, its runs reach it again, a burst room's too.
      [[ "${status}" != RUNNING ]] || rm -f "${dir}/stopped"
      [[ "${burst}" != 1 ]] || stopped "${name} is a burst room, whose node takes no link"
      return 0
      ;;
    esac
  fi
  [[ -s "${dir}/project" && "$(<"${dir}/project")" = "${project}" ]] || return 0
  [[ "${err}" != *"The resource 'projects/${project}/zones/${zone}/instances/${name}' was not found"* ]] ||
    gone "${name} no longer exists"
}

# Marks the place in folder $1 as one whose VM was read stopped, by a
# file `stopped` holding that VM's id, written anew at each read, so its
# time is the last read's. A VM made again under the name has another
# id, which no mark names. A mark that can't be written marks nothing.
# A read asked at $2, in microseconds of the epoch, no later than the
# end of the last start, which `start-ended` holds, marks nothing: it may
# have read the VM before that start, whose mark it would lay again
# after the start took it away (HBZALA fc68b3e8), and it fails, so its
# caller dials. Microseconds, since a start and a read a link asks after
# it fall in one second. A stop says no time and marks whatever it
# follows.
mark_stopped() {
  local ended=0
  if [[ -n "${2:-}" && -s "$1/start-ended" ]]; then
    ended=$(<"$1/start-ended")
    [[ "${ended}" =~ ^[0-9]+$ ]] || ended=0
    (($2 > ended)) || return 1
  fi
  printf '%s\n' "$(cat "$1/id" 2>/dev/null)" >"$1/stopped" 2>/dev/null || true
}

# Refuses a run or an attach to the place $1, in folder $2, before any
# tunnel, while its mark says its VM was read stopped: a link's read or
# a stop writes it and a start takes it away. Every dial of a stopped VM
# opened a tunnel that only failed: twenty a minute from home's loops
# on 11 December, which swept away the tunnel files of a link drop
# (9R6RA6 59e9422a, PUR3W9 7070871e). A mark of the last quarter hour
# is taken as it stands, with nothing asked. An older one has the cloud
# asked again, as a link asks, and goes where the VM is no longer read
# stopped, so a VM started by another hand than `start` is reached
# again within a quarter hour; a describe that fails or is cut off
# says nothing, and the call dials as before. A mark dated ahead of now
# is taken as old, so a clock set wrong can't refuse a place unasked
# (HBZALA fc68b3e8). It is said in mycelium's words and ends 69, as a
# link to a stopped VM does.
unless_stopped() {
  local name=$1 dir=$2 said ended status id now marked at asked
  [[ -s "${dir}/stopped" && -s "${dir}/id" && "$(<"${dir}/stopped")" = "$(<"${dir}/id")" ]] || return 0
  printf -v now '%(%s)T' -1
  marked=$(stat -c %Y "${dir}/stopped" 2>/dev/null) || marked=0
  at=$(date -u -d "@${marked}" +%Y-%m-%dT%H:%M:%SZ) || at='an unread time'
  ((now < marked || now - marked >= 900)) ||
    stopped "${name} was read stopped at ${at}, and nothing is opened to it until it is started"
  asked=${EPOCHREALTIME//[!0-9]/}
  {
    IFS= read -r -d '' _
    IFS= read -r -d '' said
    IFS= read -r -d '' ended
  } < <(described "${name}" "$(<"${dir}/zone")" 2>&1 </dev/null || true) || return 0
  [[ "${ended}" = 0 ]] || return 0
  read -r status id _ <<<"${said}" || true
  if [[ "${id}" = "$(<"${dir}/id")" && "${status}" =~ ^(TERMINATED|SUSPENDED)$ ]]; then
    mark_stopped "${dir}" "${asked}" && stopped "${name} is ${status}"
  fi
  rm -f "${dir}/stopped"
}

# Asks Compute Engine to describe the VM named $1 in zone $2, and says
# on its error output what gcloud wrote there, then what gcloud wrote
# out, then how it ended, a NUL before each of the last two and after
# them, so one pipe carries the three apart. It is cut off after half a
# minute, and killed five seconds on if it hasn't ended by then, so a
# cloud that never answers can't keep a link from its tunnel. It is
# asked with no input, where it would otherwise hold the link's own,
# mycelium's end of it, for any question gcloud came to ask.
described() {
  local said ended=0
  said=$(timeout -k 5 30 gcloud compute instances describe "$1" --project="${project}" \
    --zone="$2" --format='value(status,id,metadata.items.filter(key:room-burst).extract(value).flatten())') ||
    ended=$?
  printf '\0%s\0%s\0' "${said}" "${ended}" >&2
}

# The most of a far end's line passed on as one line, in bytes. With a
# mark before each word it could hold, a line passed on stays under the
# 4096 bytes mycelium keeps of one (its src/link/refused.rs, LINE_MOST),
# so where a line starts for mycelium never turns on where mycelium
# cuts one the far end made long.
far_line_most=2048

# Passes on the far end's error output, but marks each `mycelium-gone:`
# and `mycelium-stopped:` in it as the far end's, wherever in a line it
# stands, since mycelium takes a line starting with either as a
# provider's word that the VM is gone, or stopped (its
# src/link/refused.rs, `turned_away`). The VM could otherwise say it of
# itself before its link came up, and the node would release it, or
# stop dialling it. Each is marked where it stands, not at its line's
# start, so no reading of where a line starts, past a space, a carriage
# return or an escape, finds either word unmarked. Read as bytes and at
# most far_line_most at once, so a far end that never ends a line can't
# grow this program, as it couldn't grow ssh. It takes the link's error
# output as its only output, for good, so it holds no end of the link
# itself: it lives until the tunnel's helper lets go of ssh's error
# output, and the link's own output would otherwise stay open as long,
# past ssh's end.
far_said() {
  local line cut=no LC_ALL=C
  exec >&2
  while IFS= read -r -n "${far_line_most}" line || [[ -n "${line}" ]]; do
    # The end of a line that was cut at its most, which is no line.
    if [[ "${cut}" = yes && -z "${line}" ]]; then
      cut=no
      continue
    fi
    cut=no
    [[ "${#line}" -lt "${far_line_most}" ]] || cut=yes
    line=${line//mycelium-gone:/far: mycelium-gone:}
    line=${line//mycelium-stopped:/far: mycelium-stopped:}
    printf '%s\n' "${line}"
  done
}

# Runs the words as the VM's worker account, which can't sudo, with a
# terminal when this has one, for the asker the VM was made for or the
# person. ssh joins what it's given with spaces for the far shell to
# split again, so each word goes quoted, as one, and `sh -c 'exit 7'`
# runs as asked and fails with it.
run_words() {
  local name=${1:-} dir terminal=-T at said asker kept as opened
  [[ "${2:-}" = -- ]] || fail "run takes PLACE -- WORDS"
  shift 2
  # A start's attach goes to the node's mycelium account, whose holder
  # holds the session, over the link's pinned key: its forced `mycelium
  # ssh` lets through `attach ID` and `holds ID attach` alone besides the
  # link (KP0L6A 83d43c82), so it opens no login and no worker home.
  # Whoever joins runs these words, the launcher, the CLI or a carry,
  # and mycelium tells a provider no asker but a make's (KP0L6A
  # bb9da18c), so an attach saying none opens as before. One saying an
  # asker is held to a run's refusals, and is written down by name: the
  # person on every VM, an agent only on its own. That every
  # attach says who joins, checked against the session's starter, is the
  # node's to give.
  if [[ "$*" =~ ^mycelium\ --realm\ ${realm}\ (attach\ [A-Za-z0-9_-]+|holds\ [A-Za-z0-9_-]+\ attach)$ ]]; then
    dir=$(made "${name}")
    said=${MYCELIUM_ASKER:-}
    asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
    opened=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    if [[ -n "${said}" ]]; then
      kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
      if [[ "${said}" != person && "${said}" != "${kept}" ]]; then
        printf '%s %s %s refused: %s\n' "${opened}" "${name}" "${asker:-unsaid}" "$*" >>"${openings}"
        fail "${name}'s sessions are attached only by the person or the asker it was made for"
      fi
      [[ "${said}" != person ]] || shared_said "${name}" "${kept}"
    fi
    unless_stopped "${name}" "${dir}"
    host_key "${name}" "${dir}"
    [[ ! -t 0 ]] || terminal=-t
    printf '%s %s mycelium: %s %s\n' "${opened}" "${name}" "${asker:-unsaid}" "$*" >>"${openings}"
    # An attach is a terminal, and like a run never compresses.
    reach "${name}" "${dir}" mycelium "${dir}/key" "${terminal}" no "$@"
  fi
  said=$(asker_said)
  dir=$(made "${name}")
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  # An asker said otherwise than openings names it is written down as
  # said too, quoted, so a refusal of one isn't read as of the other.
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  # As in make: an asker openings can't name opens nothing. Each refusal
  # comes before the VM is asked for its host key.
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "nothing is opened for an asker with no letter or digit"
  # A VM's worker account is its asker's, and a room's sessions run as
  # that same worker: a room keeps the bar of the person's own machine,
  # where the person's runs and his sessions share a user (WCJQSG 59ef8d8a; 48BD93D0
  # 2c130d68). So the person is let in on every VM, an agent's included,
  # and his run there is the same worker its sessions are, at the room's
  # own level. What the sessions left in worker's folders, an .envrc, git
  # hooks, node_modules/.bin or a Makefile, runs if his run opens them,
  # and anything his run leaves there is theirs to read (ISXEG8 9125efa5,
  # cedb0d10). reach forwards nothing to it, no agent, display, port or
  # credential, though what runs there can write to his terminal;
  # shared_said tells him so before an agent's VM opens. So run opens a
  # VM for the person, and otherwise only for the asker make kept for it,
  # said exactly as it was then; a place keeping no asker opens
  # for the person alone (ISXEG8 63a559fd), and each refusal of an asker
  # said with a letter or digit is written down too. MYCELIUM_ASKER is
  # taken as said, so a refusal stops a mistake, not someone naming the
  # agent.
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  if [[ "${said}" != person && -z "${kept}" ]]; then
    printf '%s %s %s refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${openings}"
    fail "${name} keeps no asker, as a place made before make kept them, so only the person runs there"
  fi
  # A machine agent-rooms or agent-machines lists is every agent's, so a
  # cell feeding it its sessions' credentials (package.nix's feeders)
  # runs there too, whoever made it, and is written down as feeding it;
  # never on the person's (ISXEG8 5aee7820). What it runs isn't held to
  # the feed. With -q, a name found in one list answers though the other
  # isn't there.
  # No other cell runs there by a list: until 4 December a merging
  # cell's gate, named in package.nix, ran its checks on a shared
  # machine as the worker its sessions are, outside their fence and
  # with no bound of its own, which no machine ever named one for.
  # The home zone's gate is run by a session of the room itself, or
  # sent by the cell the room was made for, so it is one of that
  # room's own and trusted no further than they are. A gate held
  # apart from the sessions it judges needs an account of its own
  # there, which would come as an image's change (9R6RA6 10c9ca93).
  # `feeding` marks a feeder's run, as its opening is written.
  local feeding=
  if [[ "${said}" != person && "${said}" != "${kept}" && "${kept}" != person ]] &&
    grep -qsxF -- "${name}" "${agent_rooms}" "${agent_machines}" &&
    [[ " ${feeders} " = *" ${said} "* ]]; then
    feeding=" feeding a shared machine"
  fi
  if [[ "${said}" != person && "${said}" != "${kept}" && -z "${feeding}" ]]; then
    printf '%s %s %s refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${openings}"
    fail "${name} was made for another asker than ${asker}"
  fi
  [[ "${said}" != person ]] || shared_said "${name}" "${kept}"
  unless_stopped "${name}" "${dir}"
  host_key "${name}" "${dir}"
  [[ ! -t 0 ]] || terminal=-t
  printf '%s %s %s%s%s\n' "${at}" "${name}" "${asker}" "${as}" "${feeding}" >>"${openings}"
  # What its far end says goes on as it's said, unmarked, where a link's
  # is marked: mycelium takes the word that a VM is gone or stopped
  # from a link's error output alone (its src/link/dial.rs, the two
  # places `turned_away` is asked: of a link, and of a release, whose
  # answer it drops), and a run's is its asker's to read.
  reach "${name}" "${dir}" worker "${dir}/run" "${terminal}" no "${*@Q}"
}

# Tells the person, on his error output, before a VM named $1 made for
# the asker $2 opens, that he joins it as the worker its sessions are:
# nothing he types or leaves there is private from them, and what runs
# there can write to his terminal (48BD93D0 2c130d68). Said on any VM
# but one he made or kept himself.
shared_said() {
  [[ "$2" != person && -n "$2" ]] || return 0
  printf 'gcp-provider: %s\n' "you are worker on $1, as its sessions are; nothing typed here is private from them, and what runs there can write to this terminal" >&2
}

# How the gatherer ended the last time gather_before ran it, and the
# last line it said, for the stop's own line in `stops`; empty where it
# didn't run.
gathered=

# Runs the realm's necromass gatherer on the VM at place $1, as a $4,
# release or stop, asked at $2 by the asker $3 lets it go, for at most
# ten minutes: `once --leaving` brings home the line each session there
# owes. It ends 0 where every log has its line or needs none, and 75
# where one is owed, saying last what is owed. A stop goes whatever it
# ends, its line in `stops` saying how (KP0L6A fb267f90). A release
# goes on a 0 or another failure, one that didn't end 0 written down
# in `stops`, and is held by a 75 (this ends 1) while the VM still
# runs, unless all its last line owes is that the VM has no necromass,
# whose image holds none yet, so nothing there could read a log. A VM
# that doesn't run, as one stopped or gone, can't be reached, so a 75
# there is read by how its lines were last taken (lines_taken): it
# goes where our own stop since it last ran gathered every line, or
# where the cloud preempted it, which a spot VM's common end is, and
# otherwise where the release says $5, `--lines-lost`, its holder's
# word; else it is held, said once in `stops` with its disks and their
# cost a day, since a release is the one step here nothing puts back
# (KP0L6A c96bf77d, 74f6472c). With no gatherer linked, nothing is gathered, and a
# release says so there too. Its --by is one word,
# gcp-provider-for-ASKER, since the gatherer takes a who of letters,
# digits and ._:@/- alone and refused the spaced words, so no release
# gathered (necromass-gather's WHO).
gather_before() {
  local by ended=0 said last status
  gathered=
  by=$(printf '%s' "$3" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  if [[ -z "${gather}" ]]; then
    return 0
  fi
  if [[ ! -x "${gather}" ]]; then
    gathered="no gatherer is linked at ${gather}"
    [[ "$4" != release ]] ||
      printf '%s %s release gathered nothing, %s\n' "$2" "$1" "${gathered}" >>"${stops}"
    return 0
  fi
  said=$(timeout -k 10 600 "${gather}" once --leaving "$1" --by "gcp-provider-for-${by:-its-node}" </dev/null 2>&1) ||
    ended=$?
  [[ -z "${said}" ]] || printf '%s\n' "${said}" >&2
  last=${said##*$'\n'}
  last=$(printf '%s' "${last}" | tr -cd '[:print:]' | sed 's/^ *//' | cut -c1-300)
  gathered="the gatherer ended ${ended}${last:+: ${last}}"
  [[ "$4" = release ]] || return 0
  ((ended != 0)) || return 0
  if ((ended == 75)) && [[ "${last}" != "$1 has no necromass, so no log there has its line" ]]; then
    status=$(vm_runs "$1")
    if [[ "${status}" = runs ]]; then
      printf '%s %s release refused, %s\n' "$2" "$1" "${gathered}" >>"${stops}"
      return 1
    fi
    gathered+=", its VM is ${status}"
    if ! lines_taken "$1" "$5" "$3"; then
      held_once "$1" "$2"
      gathered+=", and nothing took its lines; release it with --lines-lost once they may go"
      return 1
    fi
  fi
  printf '%s %s release gathered not every line, %s\n' "$2" "$1" "${gathered}" >>"${stops}"
}

# Whether the lines of the VM at place $1, which doesn't run, were taken
# or may go, adding to $gathered how: our own stop since it last ran
# (its last line in `stops` of `stopped` or `started`) gathered every
# line, or found no necromass; or Compute Engine preempted it after
# that line, losing every line since the last gather here that ended
# 0; or $2 is `--lines-lost`, said by the asker $3.
lines_taken() {
  local last at zone since preempted by ran=0 when=0
  last=$(awk -v n="$1" '$2 == n && $4 ~ /^(stopped,?|started)$/ { l = $0 } END { print l }' "${stops}" 2>/dev/null) || last=
  at=${last%% *}
  if [[ "${last}" =~ ^[^\ ]+\ [^\ ]+\ [^\ ]+\ stopped ]]; then
    if [[ "${last}" =~ ,\ the\ gatherer\ ended\ ([0-9]+) && "${BASH_REMATCH[1]}" = 0 ]] ||
      [[ "${last}" == *"$1 has no necromass, so no log there has its line"* ]]; then
      gathered+=", its stop at ${at} gathered every line"
      return 0
    fi
  fi
  zone=$(cat "${places}/$1/zone" 2>/dev/null) || zone=
  if [[ -n "${zone}" ]]; then
    preempted=$(gcloud compute operations list --project="${project}" --zones="${zone}" \
      --filter="operationType=compute.instances.preempted AND targetLink~/instances/$1\$" \
      --format='value(insertTime)' 2>/dev/null </dev/null | sort | tail -n 1) || preempted=
    preempted=$(printf '%s' "${preempted}" | tr -cd '0-9TZ:.+-')
    [[ -z "${preempted}" ]] || when=$(date -u -d "${preempted}" +%s 2>/dev/null) || when=0
    [[ -z "${at}" ]] || ran=$(date -u -d "${at}" +%s 2>/dev/null) || ran=0
    if [[ -n "${preempted}" ]] && ((when > ran)); then
      since=$(awk -v n="$1" '$2 == n && / the gatherer ended 0(:| said |$)/ { l = $1 } END { print l }' "${stops}" 2>/dev/null) || since=
      gathered+=", preempted at ${preempted}, so every line since ${since:-its make} is lost"
      return 0
    fi
  fi
  if [[ "$2" = --lines-lost ]]; then
    by=$(printf '%s' "$3" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
    gathered+=", its lines let go by ${by:-its-node}"
    return 0
  fi
  return 1
}

# Writes once in `stops`, at $2, that the release of the VM at place $1
# is held, with $gathered, the size of its disks and their cost a day,
# each GiB priced at the dearer of the two disks' kinds as a month of 30
# days, so the cost said is never below what it is; once, as the node
# asks a release again and again, unless it ran or stopped since.
held_once() {
  local zone sizes gib=0 size price cost list=()
  if awk -v n="$1" '$2 == n && ($4 ~ /^(stopped,?|started)$/ || / release held, /) { l = $0 } END { exit l ~ / release held, / ? 0 : 1 }' "${stops}" 2>/dev/null; then
    return 0
  fi
  zone=$(cat "${places}/$1/zone" 2>/dev/null) || zone=
  sizes=$(gcloud compute instances describe "$1" --project="${project}" --zone="${zone}" \
    --format='value(disks[].diskSizeGb)' 2>/dev/null </dev/null) || sizes=
  IFS=';' read -r -a list <<<"${sizes}" || true
  for size in "${list[@]}"; do
    if [[ "${size}" =~ ^[0-9]{1,6}$ ]]; then
      gib=$((gib + size))
    fi
  done
  price=0.10
  [[ "${disk_type} ${data_type}" != *pd-ssd* ]] || price=0.17
  if ((gib > 0)); then
    cost=$(awk -v g="${gib}" -v p="${price}" 'BEGIN { printf "%.2f", g * p / 30 }')
    printf '%s %s release held, %s, and no stop here gathered every line since it last ran; its disks hold %s GiB, about %s USD a day, till a release says --lines-lost\n' \
      "$2" "$1" "${gathered}" "${gib}" "${cost}" >>"${stops}"
  else
    printf '%s %s release held, %s, and no stop here gathered every line since it last ran; its disks could not be read, till a release says --lines-lost\n' \
      "$2" "$1" "${gathered}" >>"${stops}"
  fi
}

# Says `runs` where the VM at place $1 runs, or may (Compute Engine
# can't be asked, or says it is being made, started or repaired), and
# otherwise its state, as TERMINATED of one stopped, or `gone`, where
# Compute Engine found no VM of the name or no zone is kept for it.
vm_runs() {
  local zone answer said
  zone=$(cat "${places}/$1/zone" 2>/dev/null) || zone=
  if [[ -z "${zone}" ]]; then
    printf 'gone'
    return 0
  fi
  said=$(mktemp)
  if ! answer=$(gcloud compute instances describe "$1" --project="${project}" --zone="${zone}" \
    --format='value(status,scheduling.maxRunDuration.seconds)' 2>"${said}" </dev/null); then
    answer=$(<"${said}")
    rm -f "${said}"
    if [[ "${answer}" == *"/zones/${zone}/instances/$1' was not found"* ]]; then
      printf 'gone'
    else
      printf 'runs'
    fi
    return 0
  fi
  rm -f "${said}"
  answer=${answer%%[[:space:]]*}
  case "${answer}" in
  STOPPING | TERMINATED | SUSPENDING | SUSPENDED) printf '%s' "${answer}" ;;
  *) printf 'runs' ;;
  esac
}

# Deletes the VM at place $1 and forgets it. One already gone, as Compute
# Engine deletes it at its end, is let go; one whose folder is gone is
# found by its name, so a release never leaves a VM nothing here knows of.
# Its keys are forgotten only once every VM of the name is deleted, so a
# release that fails can be asked again. It's marked released before its
# VMs are deleted, so one cut off part-way still says the place is gone,
# and the node asks for the release again rather than dialling it. A kept
# place is released only when the person asks: the node asks release,
# saying no asker, once a machine's sessions have all ended, as keep's
# stop ends them, and a release it's refused leaves the machine linked
# (KP0L6A 4ece70c6), so it's refused before it's marked. An agents' room
# is released by the person or by the asker its make kept, said exactly.
# A place whose disks a read is copying is released only once that read
# has ended, and until then nothing of it is deleted. An adopted place's
# boot disks go after its VM (drop_boots). Before anything is deleted,
# the realm's necromass gatherer brings home each session's last lines
# from the VM, whose disks hold them (gather_before).
release() {
  local name=${1:-} lost=${2:-} said=${MYCELIUM_ASKER:-} owner dir zone at read named pair source asker keeps=
  [[ "${name}" =~ ^${prefix}[a-z0-9]+-[0-9]+$ ]] || fail "${name} isn't a place made here"
  [[ -z "${lost}" || "${lost}" = --lines-lost ]] || fail "a release takes only --lines-lost after its place"
  if [[ -e "${places}/${name}/kept" && "${said}" != person ]]; then
    owner=$(cat "${places}/${name}/asker" 2>/dev/null) || owner=
    [[ -e "${places}/${name}/room" && -n "${said}" && "${said}" = "${owner}" ]] ||
      fail "${name} is kept, so only the person or the room's own asker releases it"
  fi
  dir=${places}/${name}
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  # A read copying this place's disks holds its `read-of` shared for as
  # long as it runs, and deleting a disk under its copy would lose what
  # the read was asked to keep. So a release asked meanwhile deletes
  # nothing and is asked again; one that goes on
  # holds `read-of` to its end, so no read begins on disks being deleted.
  # A second release asked while one goes on finds it held the same way,
  # so the refusal names both rather than a read that may not be there.
  if [[ -d "${dir}" ]]; then
    exec {source}>>"${dir}/read-of"
    if ! flock -n "${source}"; then
      printf '%s %s release refused, a read or a release holds its disks\n' "${at}" "${name}" >>"${stops}"
      fail "${name}'s disks are held by a read copying them or by a release already begun: release it once that has ended"
    fi
  fi
  # The signing key a made machine registered with a forge stays there
  # (8VBQXO): a key removed there leaves every commit it signed
  # unverified, and a VM released can sign none again, so a removal
  # can't be undone. Its private half goes with the VM's disks.
  gather_before "${name}" "${at}" "${said}" release "${lost}" ||
    fail "${name} still owes a line its necromass hasn't brought home (${gathered}): release it once that is gathered"
  mark_released "${name}"
  rooms_say "${name}" gone
  unmake "${name}"
  # The copies it read left its VM as that was deleted, and each bills
  # on as a disk until it's deleted too. One the cloud keeps is written
  # down in `stops` by every name the note held, and the place is kept
  # with its note of it, since nothing else here could unread it after:
  # the release fails, and asked again deletes what is still written
  # down.
  zone=$(cat "${dir}/zone" 2>/dev/null) || zone=
  # A read still running may have written a copy down and not yet asked
  # for it, which the cloud would say it has no disk of here and make
  # after, with no place left to unread it. So the place is kept, its
  # VM deleted, while a read or unread of it runs, and the release is
  # asked again: that read fails for want of the VM, and its note is
  # whole by then.
  if [[ -d "${dir}" ]]; then
    exec {pair}>>"${dir}/reading"
    if ! flock -n "${pair}"; then
      printf '%s %s release kept the place, it is reading\n' "${at}" "${name}" >>"${stops}"
      fail "${name}'s VM is deleted, but a read or unread of it still runs: release it again once that has ended"
    fi
  fi
  for read in "${dir}"/reads/*; do
    [[ -f "${read}" && -n "${zone}" && "${read##*/}" =~ ^${prefix}[a-z0-9]+-[0-9]+$ ]] || continue
    named=$(paste -sd ' ' "${read}" 2>/dev/null) || named=
    if ! drop_copies "${name}" "${dir}" "${zone}" "${read##*/}"; then
      printf '%s %s release left copies of %s: %s\n' "${at}" "${name}" "${read##*/}" "${named}" >>"${stops}"
      keeps=yes
    fi
  done
  [[ -z "${keeps}" ]] ||
    fail "${name}'s VM is deleted, but the cloud kept a copy it read: release it again to delete the copy"
  if [[ -f "${dir}/boot" ]] && ! drop_boots "${name}" "${dir}" "${zone}"; then
    printf '%s %s release kept the place, a boot disk its record names is left\n' "${at}" "${name}" >>"${stops}"
    fail "${name}'s VM is deleted, but a boot disk its record names is left: release it again to delete it"
  fi
  rm -rf "${places:?}/${name}"
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  # Written down as a stop is, so the time, the place and who asked are
  # kept here past the day its mark of release stands.
  printf '%s %s %s released\n' "${at}" "${name}" "${asker:-its-node}" >>"${stops}"
  node_hears "${name}" released "gcp-provider for ${asker:-its node}"
}

# Reads the system the VM at place $1 runs, as its worker reads
# /run/current-system through this provider's own run, so every refusal
# a run has holds; tried once, cut off after $2 seconds. Says the store
# path, or nothing where it isn't read or isn't one.
system_of() {
  local said
  said=$(timeout "$2" "$0" run "$1" -- readlink /run/current-system </dev/null 2>/dev/null) || said=
  said=${said%%$'\n'*}
  [[ "${said}" =~ ^/nix/store/[0-9a-z]{32}-nixos-system-[0-9A-Za-z._+-]+$ ]] || said=
  printf '%s' "${said}"
}

# Stops the VM at place $1 and deletes nothing, for the asker the VM was
# made for, said exactly as then, or for the person on any place, since a
# stop runs nothing on the VM but a read of the system it runs, through
# `run`, which opens for the same askers, and keeps all it holds. Each
# refusal and
# each stop is written down in `stops`, with the time, the VM, who asked
# and how it went. It stops only the instance
# made here, by the ids make kept, so a VM made again under the name is
# never stopped for its place. Before the stop it reads the system the
# VM runs, once and for at most 60 s, and keeps it as `stopped-system`,
# so `system` can say whether the VM came back on it, and writes it in
# its line in `stops`; a system that can't be read leaves that line as
# it was and holds up nothing, since a VM that answers nothing is the
# one a stop most needs to reach. The system's store hash is laid on the
# VM as its label `mycelium-stopped-system`. Before all that, the
# realm's necromass gatherer brings home each session's line, as a
# release's does, and the stop goes whatever it ends, its line in
# `stops` saying how and the last line it said (gather_before).
# Where the cloud's API is read (api.sh), the VM and its disk are read
# by it, the label is laid by it, or else by gcloud, and the stop is
# asked by it and waited out, the label first as by gcloud, so a stop
# cut off as it waits leaves no VM stopped under another stop's label.
# By gcloud the two reads, the labelling and the stop's own start were
# four Python processes, some fifteen seconds beside the gather and the
# system's read, before the cloud heard a stop; by the API they are
# three asks of it. Where the API isn't read, or its answer to the stop
# or to the wait on it isn't, the stop goes by gcloud as it stood, a
# stop asked twice being one stop, and a line in `stops` says why; a
# stop the cloud took and then ended with an error isn't asked again.
stop_place() {
  local name=${1:-} dir zone at said asker kept as lock system hash ended now went=no
  said=$(asker_said)
  dir=$(made "${name}")
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "nothing is stopped for an asker with no letter or digit"
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  if ! [[ "${said}" = person || "${said}" = "${kept}" ]]; then
    printf '%s %s %s refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} was made for another asker than ${asker}, so only that asker or the person stops it"
  fi
  zone=$(<"${dir}/zone")
  api_reads "${name}" "${dir}" "${zone}" || [[ -z "${api_left}" ]] ||
    printf '%s %s %s stop goes by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_left}" \
      "${as}" >>"${stops}"
  if ! (same_vm "${name}" "${dir}" "${zone}"); then
    printf '%s %s %s refused, not the VM made here%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} isn't the VM made here, so it isn't stopped for its place"
  fi
  gather_before "${name}" "${at}" "${said}" stop
  system=$(system_of "${name}" 60)
  if [[ -n "${system}" ]]; then
    printf '%s\n' "${system}" >"${dir}/stopped-system"
    # Labelled too, by its store hash, so a list read on any machine says
    # which system each stopped VM would start on (list.sh), and a starter
    # can start first the one on the system now wanted: by the API where
    # it read the VM and takes the label, else by gcloud.
    hash=${system#/nix/store/}
    api_labels "${name}" "${zone}" mycelium-stopped-system "${hash%%-*}" ||
      gcloud compute instances add-labels "${name}" --project="${project}" --zone="${zone}" \
        --labels="mycelium-stopped-system=${hash%%-*}" --quiet --format=none 2>/dev/null ||
      printf '%s %s %s stop labelled no system%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
  else
    rm -f "${dir}/stopped-system"
  fi
  # Compute Engine stops a shape with local disks only when told to drop
  # them, so every stop is (PUR3W9 6d3a2237): what it held there goes.
  if [[ "${api_of}" = "${name}" ]]; then
    if api_posts "${zone}" "instances/${name}/stop?discardLocalSsd=true&prettyPrint=false" \
      "the stop of ${name}" --data ''; then
      ended=0
      api_waits "${zone}" "the stop of ${name}" || ended=$?
      case ${ended} in
      0) went=yes ;;
      # Taken, and ended by the cloud with an error: its refusal.
      2) went=failed ;;
      *) ;;
      esac
    fi
    [[ "${went}" != no ]] ||
      printf '%s %s %s stop goes by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_left}" \
        "${as}" >>"${stops}"
  fi
  if [[ "${went}" = no ]] &&
    gcloud compute instances stop "${name}" --project="${project}" --zone="${zone}" \
      --discard-local-ssd=true --quiet --format=none; then
    went=yes
  fi
  if [[ "${went}" != yes ]]; then
    printf '%s %s %s stop failed%s%s\n' "${at}" "${name}" "${asker}" "${gathered:+, ${gathered}}" "${as}" >>"${stops}"
    fail "the cloud didn't stop ${name}"
  fi
  # A start cut off before it ended left the place marked `starting`,
  # which counts it whatever its end; its VM is stopped now, so the mark
  # goes, unless a start still running holds it, which takes it away
  # itself once it has kept how it ended.
  # It is taken only under make's lock, which a start holds from before
  # it opens its mark until it has locked it, so no start is left
  # holding a mark this took from under it; while a make or start holds
  # that lock the mark stays, for the next stop or start to take.
  if [[ -e "${places}/${name}/starting" ]]; then
    exec {lock}>>"${places}/.making"
    if flock -n "${lock}"; then
      flock -n "${places}/${name}/starting" rm -f "${places}/${name}/starting" || true
    fi
    exec {lock}>&-
  fi
  mark_stopped "${dir}"
  printf '%s %s %s stopped%s%s%s\n' "${at}" "${name}" "${asker}" "${system:+ on ${system}}" \
    "${gathered:+, ${gathered}}" "${as}" >>"${stops}"
  node_hears "${name}" stopped "gcp-provider for ${asker}"
  # The list is asked afresh and kept once the VM has stopped and all
  # else is done, so it says so: asked while the cloud still stopped
  # it, it would say the VM runs, and the start that takes its room
  # would find none by it and ask a list of its own. It is a second
  # and a half more on a stop, and ten where the cloud never answers.
  if [[ "${api_of}" = "${name}" ]]; then
    printf -v now '%(%s)T' -1
    lists_matter "${now}" "${zone}"
    relist_behind
    relist_ends
  fi
}

# Starts the stopped VM at place $1 again, on the disk it kept, for the
# asker the VM was made for, said exactly as then, or for the person, as
# a stop is asked. Only the instance made here is started, by the ids
# make kept, and only one Compute Engine describes as TERMINATED: one
# suspended is resumed, not started, and one running needs no start. A
# started VM bills as a made one does, so it is started only while room
# is left under the most, counted under make's lock as a make counts it,
# and only while no other asker's place holds its fold, as a make is
# refused: a place past its end frees its fold, and another asker may
# have made in it since. The place is marked `starting` there, so a make
# asked while the cloud still lists its VM as stopped counts it, a place
# past its end too. The start holds the mark locked while it runs, so a
# second start of the place is refused, and writes down that it asked
# before the cloud answers. The mark goes when the start ends: at once where
# the cloud refused it and still describes the VM as stopped, and else
# with the place's end written anew and the second kept as `started`,
# for a count reading an older list. A start the cloud failed whose VM
# it doesn't describe as stopped after, as one whose answer was lost, is
# kept as a start that went, since its VM may bill; one cut off before
# it ended leaves the mark, held by nothing, which counts the place
# until a stop, a start or a release, and its `start asked` in `stops`
# with no end after it. Compute Engine counts a run's duration again from each
# start, so the end is the duration the VM keeps past the start; a VM
# keeping none runs until it's stopped, so its place ends only at its
# release. Each start, refusal and failure is written down in `stops`,
# beside the stops, with the time, the VM, who asked and how it went.
# What ran on the VM is gone, as at any boot: its lanes, and all it kept
# in memory or under /run, such as a token fed to it. The start is said
# to the node, which dials the place at that word, and written down as
# `started`, only once the VM's boot says it answers by a word of its
# own (boot_answers), how long after the ask being written down before
# it, or once `boot_within` seconds have gone since the ask, which is
# written down too: a node that dialled at the cloud's word met an
# sshd that greeted it and then said nothing for 74 s as the boot went
# on (0KURZN, 18 December). A VM that said no such word before the
# start, as one whose disk holds an older image, or whose word is the
# one the last start's wait went past, is said started at the cloud's
# word, as before, and `stops` says so; one stopped, released
# or started again while its boot is waited for stops waiting and isn't
# said started at all. The system it
# comes back on is read by `system`, once its node answers, not here.
# Where the cloud's API is read (api.sh), the three guards read what it
# said of the VM and its boot disk in one curl, the start is asked by
# one POST and its operation waited out, so the cloud hears the start
# in about a second, and how long after the verb was asked it heard is
# written down in `stops`; by gcloud three Python processes came first,
# 16.8 s on 17 December. Where the API isn't read, or its answer to the
# start or to the wait on it isn't, the verb goes by gcloud as it
# stood, a start asked twice being one start, and a line in `stops`
# says why; a start the cloud took and then ended with an error isn't
# asked again. The list a start at the most counts by is the kept one
# while it is read (kept_list), and else asked of the API beside the
# three reads, which of the two being said in the line of how long the
# cloud took to hear; it is gcloud's only where the API gives none
# whole, which a line in `stops` says too. A start that counted by
# the kept list, or had none of the API, asks one behind its wait on
# the cloud and keeps it; a stop asks one once its VM has stopped. The first two starts by the
# API, on 18 December, were heard 7.361 s and 6.655 s after they were
# asked: 4.6 s of it gcloud's list, 1.3 s the processes started to
# read 137 place folders.
start_place() {
  local name=${1:-} dir zone at said asker kept as answer status lasting lock mark now fold failed ended reading begun
  local asks=() was answered mine unanswered silent=
  local asked=${EPOCHREALTIME} heard went=no
  said=$(asker_said)
  dir=$(made "${name}")
  zone=$(<"${dir}/zone")
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "nothing is started for an asker with no letter or digit"
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  [[ "${said}" = person || "${said}" = "${kept}" ]] || {
    printf '%s %s %s start refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} was made for another asker than ${asker}, so only that asker or the person starts it"
  }
  # A copy of a disk made from the image this VM boots may carry its
  # root's own label, and a boot finding two could take the copy's.
  # A glob no file matches stays as written, which names nothing; the
  # bash this runs in has no compgen to ask.
  reading=("${dir}"/reads/*)
  if [[ -e "${reading[0]}" ]]; then
    printf '%s %s %s start refused, it reads a disk%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} still reads another place's disks, whose copies a boot could take for its own: unread them first"
  fi
  # Where the places alone reach the most, this start's count reads a
  # list of the VMs here: the kept one while it is read, and else one
  # asked of the API beside the three reads, in the one curl.
  now=$(date +%s)
  reads_kept=yes
  lists_matter "${now}" "${zone}"
  asks=("${zones_here[@]}")
  ((${#asks[@]} == 0)) || ! reads_kept_list || asks=()
  api_reads "${name}" "${dir}" "${zone}" --boot "${asks[@]}" || [[ -z "${api_left}" ]] ||
    printf '%s %s %s start goes by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_left}" \
      "${as}" >>"${stops}"
  [[ -z "${api_unlisted}" ]] ||
    printf '%s %s %s start counts by gcloud, %s%s\n' "${at}" "${name}" "${asker}" \
      "${api_unlisted}" "${as}" >>"${stops}"
  if ! (same_vm "${name}" "${dir}" "${zone}"); then
    printf '%s %s %s start refused, not the VM made here%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} isn't the VM made here, so it isn't started for its place"
  fi
  if [[ "${api_of}" = "${name}" ]]; then
    IFS='|' read -r status lasting < <(api_says state || true) || true
  else
    answer=$(gcloud compute instances describe "${name}" --project="${project}" --zone="${zone}" \
      --format='value(status,scheduling.maxRunDuration.seconds)' 2>/dev/null) || answer=
    read -r status lasting <<<"${answer}" || true
  fi
  if [[ "${status}" != TERMINATED ]]; then
    printf '%s %s %s start refused, %s%s\n' "${at}" "${name}" "${asker}" "${status:-undescribed}" "${as}" >>"${stops}"
    fail "${name} is ${status:-undescribed}, not stopped, so it isn't started"
  fi
  # The boot's word before the start, which the boot it starts must say
  # another than: read with the VM where the API read it, and else
  # here, before make's lock is taken. None is read of a VM whose disk
  # holds an image from before the word, or where the read failed, and
  # then the boot isn't waited for: any word read after could be the
  # boot before's, and a VM that never says one would hold every start
  # to the end of its wait.
  # A VM whose boot said nothing within the last start's wait, the
  # word still the one that start waited past, isn't waited for again
  # either: a boot that never says one, as one rolled back to a system
  # from before the word, would hold every start to the end of its wait.
  if boot_word=$(api_boot_kept "${name}"); then
    boot_shaped
  else
    # The API read the VM and failed the word beside it, so the read
    # here goes by gcloud alone rather than asking the API again.
    [[ "${api_of}" != "${name}" ]] || boot_by=gcloud
    boot_said "${name}" "${zone}"
  fi
  was=${boot_word}
  unanswered=$(cat "${dir}/boot-unanswered" 2>/dev/null) || unanswered=
  fold=${name#"${prefix}"}
  hold_places "${now}"
  # The kept list may say a VM stopped since runs still, so no refusal
  # is its word: a fresh one is asked, the lock let go as for any, and
  # the places counted again. The fold is judged after, under the lock
  # this start keeps until its place is marked.
  if [[ "${listed_from}" = kept* ]] && ! (room_is_left "${now}" "${name}") 2>/dev/null; then
    reads_kept=
    flock -u "${lock}"
    # Asked of the zones as they stand now: the places may have
    # reached the most only since this start first looked.
    lists_matter "${now}" "${zone}"
    api_relists "${zones_here[@]}" ||
      printf '%s %s %s start counts by gcloud, %s%s\n' "${at}" "${name}" "${asker}" \
        "${api_unlisted}" "${as}" >>"${stops}"
    ask_stopped
    lock_places
  fi
  if ! (fold_is_theirs "${fold%-*}" "${kept}" "${now}" "${name}"); then
    printf "%s %s %s start refused, its fold is another asker's%s\n" "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    exit 1
  fi
  if ! (room_is_left "${now}" "${name}"); then
    printf '%s %s %s start refused, at the most%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    exit 1
  fi
  # The mark is held open and locked for as long as this start runs,
  # the cloud's answer included, so a second start of the place is
  # refused and a stop leaves the mark to the start that holds it.
  exec {mark}>>"${dir}/starting"
  if ! flock -n "${mark}"; then
    printf '%s %s %s start refused, being started%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} is being started already"
  fi
  # Make's lock is held still, and a stop takes a mark away only under
  # it, so the mark locked here is the file its path names.
  # A read asked since the check above wrote its copies down before it
  # looked for this mark, so either it saw the mark and left, or its
  # note is here now.
  begun=("${dir}"/reads/*)
  if [[ -e "${begun[0]}" ]]; then
    rm -f "${dir}/starting"
    printf '%s %s %s start refused, it reads a disk%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} began to read another place's disks, whose copies a boot could take for its own: unread them first"
  fi
  # Written down before the cloud is asked, so a start cut off while it
  # answers, whose VM may bill, has left its line.
  printf '%s %s %s start asked%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
  exec {lock}>&-
  failed=
  if [[ "${api_of}" = "${name}" ]]; then
    if api_posts "${zone}" "instances/${name}/start?prettyPrint=false" "the start of ${name}" \
      --data ''; then
      heard=$(api_heard_after "${asked}")
      [[ -z "${heard}" ]] ||
        printf '%s %s %s start heard by the cloud %s s after it was asked%s%s\n' "${at}" "${name}" \
          "${asker}" "${heard}" "${listed_from:+, list ${listed_from}}" "${as}" >>"${stops}"
      # A list this start had of the API itself is kept already. The
      # mark this start holds is closed to the list's asking, so a
      # start cut off as it waits leaves its mark held by the wait's
      # own curl alone, as before, and not by a list asked behind it.
      [[ -n "${api_listed_at}" && -z "${api_unlisted}" ]] || relist_behind "${mark}"
      ended=0
      api_waits "${zone}" "the start of ${name}" || ended=$?
      relist_ends
      case ${ended} in
      0) went=yes ;;
      # Taken, and ended by the cloud with an error: its refusal.
      2) went=failed ;;
      *) ;;
      esac
    fi
    [[ "${went}" != no ]] ||
      printf '%s %s %s start goes by gcloud, %s%s\n' "${at}" "${name}" "${asker}" "${api_left}" \
        "${as}" >>"${stops}"
  fi
  if [[ "${went}" = no ]] &&
    gcloud compute instances start "${name}" --project="${project}" --zone="${zone}" \
      --quiet --format=none; then
    went=yes
  fi
  if [[ "${went}" != yes ]]; then
    answer=$(gcloud compute instances describe "${name}" --project="${project}" --zone="${zone}" \
      --format='value(status,scheduling.maxRunDuration.seconds)' 2>/dev/null) || answer=
    read -r status _ <<<"${answer}" || true
    if [[ "${status}" = TERMINATED ]]; then
      rm -f "${dir}/starting"
      printf '%s %s %s start failed%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
      fail "the cloud didn't start ${name}"
    fi
    failed=${status:-undescribed}
  fi
  ended=$(date +%s)
  # Written before the mark goes, so a read that overtook this start
  # finds it when it would mark (mark_stopped).
  mine=${EPOCHREALTIME//[!0-9]/}
  printf '%s\n' "${mine}" >"${dir}/start-ended" 2>/dev/null || true
  rm -f "${dir}/stopped"
  if [[ "${lasting}" =~ ^[1-9][0-9]{0,8}$ ]]; then
    printf '%s\n' "$((ended + lasting))" >"${dir}/ends"
  else
    printf 'release\n' >"${dir}/ends"
  fi
  # Kept before the mark goes, so a count reading a list asked before
  # this second, which may say the VM is stopped still, counts it.
  printf '%s\n' "${ended}" >"${dir}/started"
  rm -f "${dir}/starting"
  # Its node dials the place once the start is said, so it is said only
  # once the boot answers, or the wait on it is over: a start whose
  # boot never said so is said all the same, since its VM runs and
  # bills, and the dial then finds it as it is.
  if [[ -n "${failed}" ]]; then
    :
  elif [[ -z "${was}" ]]; then
    printf '%s %s %s boot not waited for, no word of it was read before the start%s\n' \
      "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
  elif [[ "${was}" = "${unanswered}" ]]; then
    printf '%s %s %s boot not waited for, its word is unchanged since a boot that said none%s\n' \
      "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
  elif answered=$(boot_answers "${name}" "${zone}" "${was}" "${asked}" "${dir}" "${mine}"); then
    rm -f "${dir}/boot-unanswered"
    printf '%s %s %s boot answered %s s after the start was asked%s\n' "${at}" "${name}" \
      "${asker}" "${answered}" "${as}" >>"${stops}"
  elif (($? == 1)); then
    silent=1
    printf '%s %s %s boot said no new word within %s s of the start being asked%s\n' "${at}" \
      "${name}" "${asker}" "${boot_within}" "${as}" >>"${stops}"
  fi
  # A stop, a release or another start asked while the boot was waited
  # for has said its own word to the node by now, and this start said
  # after it would have the node dial a VM that is stopped, gone or
  # booting again. A stop that ends between this and the word below can
  # still be heard first: nothing here holds a stop off while the node
  # is told, as nothing did before the wait.
  if start_overtaken "${dir}" "${mine}"; then
    printf '%s %s %s start overtaken while its boot was waited for%s\n' "${at}" \
      "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} was stopped, released or started again as its boot was waited for:" \
      "this start isn't said"
  fi
  # Kept only once the start is known not overtaken, since a stop that
  # came during the last read cut that boot short, and the next start's
  # boot should be waited for.
  [[ -z "${silent}" ]] || printf '%s\n' "${was}" >"${dir}/boot-unanswered" 2>/dev/null || true
  # Said of a start the cloud failed too, since it is kept as one
  # that went: the node dials the place once and hears how it is.
  node_hears "${name}" started "gcp-provider for ${asker}"
  if [[ -n "${failed}" ]]; then
    printf '%s %s %s start failed, the VM %s%s\n' "${at}" "${name}" "${asker}" "${failed}" "${as}" >>"${stops}"
    fail "the cloud failed the start of ${name}, whose VM is ${failed} after: it is kept as started, so stop it if it isn't wanted"
  fi
  printf '%s %s %s started%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
}

# Reads the system the VM at place $1 runs now, once and for at most 60
# s, and says it beside the one its last stop read (stop_place): the
# same, another, or none read at either end. It changes nothing, so any
# asker may ask; a VM on another system than it was stopped with, or
# one whose system can't be read, is written down in `stops` too. It
# ends 0 on the same system or where its stop read none, 1 where none
# is read now, and 3 on another, so a starter tells them apart.
system_place() {
  local name=${1:-} dir at said asker as system was
  said=$(asker_said)
  dir=$(made "${name}")
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  was=$(cat "${dir}/stopped-system" 2>/dev/null) || was=
  system=$(system_of "${name}" 60)
  if [[ -z "${system}" ]]; then
    printf '%s %s %s system read none%s\n' "${at}" "${name}" "${asker:-its-node}" "${as}" >>"${stops}"
    fail "the system ${name} runs wasn't read in 60 s"
  fi
  if [[ -z "${was}" ]]; then
    echo "gcp-provider: ${name} runs ${system}; no system was read at its stop"
  elif [[ "${system}" = "${was}" ]]; then
    echo "gcp-provider: ${name} runs the system it was stopped with, ${system}"
  else
    printf '%s %s %s system %s, stopped on %s%s\n' "${at}" "${name}" "${asker:-its-node}" "${system}" "${was}" "${as}" >>"${stops}"
    echo "gcp-provider: ${name} runs ${system}, not ${was}, which it was stopped with" >&2
    exit 3
  fi
}

# Lets the asker $2 have a place of its own read the disks of the place
# $1, for the asker $1 was made for, said exactly as then, or the
# person: a place's disks hold what its lanes left, so only those who
# may stop it say who else reads them. It asks the cloud nothing: the
# asker is kept in the place's `readers`, a line each, as that asker
# says itself, and each letting and refusal is written down in `stops`.
let_read() {
  local name=${1:-} reader=${2:-} dir at said asker kept as
  said=$(asker_said)
  dir=$(made "${name}")
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "nothing is let for an asker with no letter or digit"
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  if ! [[ "${said}" = person || "${said}" = "${kept}" ]]; then
    printf '%s %s %s let-read refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} was made for another asker than ${asker}, so only that asker or the person lets its disks be read"
  fi
  [[ "${reader}" =~ ^[A-Za-z0-9_.-]{1,64}$ && "${reader}" =~ [A-Za-z0-9] ]] ||
    fail "${name}'s disks are let to an asker said in 1 to 64 letters, digits, dots, dashes and underscores"
  grep -qxF -- "${reader}" "${dir}/readers" 2>/dev/null || printf '%s\n' "${reader}" >>"${dir}/readers"
  printf '%s %s %s let %s read%s\n' "${at}" "${name}" "${asker}" "${reader}" "${as}" >>"${stops}"
}

# Has the place $1 read the stopped place $2's disks. Each disk of $2's
# own is copied, as Compute Engine clones a disk, and the copy attached
# to $1's VM read-only under the device name read-DISK: nothing on $1
# writes to it, and $2's VM isn't started nor its disks detached or
# written. It is asked by the asker $1 was made for, said exactly as
# then, or the person; and of $2 only by its own asker, the person, or
# an asker its `readers` names (let_read). Both VMs are the instances
# made here, by the ids make kept. $2's is one Compute Engine describes
# as TERMINATED, since a running VM's disk changes under its copy and
# its lanes haven't left; and both stand in one zone, where alone a
# disk is copied at once. A disk $2's VM holds that isn't named for it,
# or is itself a copy, isn't copied. Each copy is named DISK-read,
# labelled as the VMs are and with `reads`, the place read, and written
# to $1's `reads/$2` before it is asked for, so one cut off or failed
# part-way is dropped by `unread`: a copy bills as a disk of its size
# until then, bounded by no count here. It says each device name as
# it's attached, a line each, and each read, refusal and failure is
# written down in `stops`.
read_place() {
  local name=${1:-} from=${2:-} dir theirs zone at said asker kept as answer status disks disk copy other pair mark held lock source any=
  said=$(asker_said)
  dir=$(made "${name}")
  theirs=$(made "${from}")
  zone=$(<"${dir}/zone")
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "nothing is read for an asker with no letter or digit"
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  if ! [[ "${said}" = person || "${said}" = "${kept}" ]]; then
    printf '%s %s %s read refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} was made for another asker than ${asker}, so only that asker or the person has it read a disk"
  fi
  kept=$(cat "${theirs}/asker" 2>/dev/null) || kept=
  # Only an asker said in the plain words a letting takes is looked for
  # among the readers, since one said over several lines would be found
  # there by any line of it.
  if ! [[ "${said}" = person || "${said}" = "${kept}" ]] &&
    ! { [[ "${said}" = "${asker}" ]] && grep -qxF -- "${said}" "${theirs}/readers" 2>/dev/null; }; then
    printf '%s %s %s read of %s refused, not let%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
    fail "${from} was made for another asker than ${asker} and isn't let to it, so its disks aren't read"
  fi
  [[ "${name}" != "${from}" ]] || fail "${name} reads no disk of its own"
  [[ "$(<"${theirs}/zone")" = "${zone}" ]] ||
    fail "${from} stands in $(<"${theirs}/zone") and ${name} in ${zone}, and a disk is copied only in its own zone"
  # One read or unread of a place runs at a time, so an unread never
  # passes over a copy a read has written down and not yet asked for,
  # and no read writes over the note of one before it.
  exec {pair}>>"${dir}/reading"
  flock -n "${pair}" || fail "${name} is reading or unreading already: read once that has ended"
  [[ ! -e "${dir}/reads/${from}" ]] ||
    fail "${name} reads ${from} already, or a read of it was cut off: unread it first"
  # The place read is held, shared, until this read ends, so a release
  # of it deletes no disk under a copy; one that holds it already is
  # deleting them. A release that ended before this took the folder
  # with it, or left its VM deleted, which is refused below.
  { exec {source}>>"${theirs}/read-of"; } 2>/dev/null || fail "${from} isn't a place made here"
  flock -s -n "${source}" || fail "${from} is being released, so nothing of it is read"
  if ! (same_vm "${name}" "${dir}" "${zone}") || ! (same_vm "${from}" "${theirs}" "${zone}"); then
    printf '%s %s %s read of %s refused, not the VMs made here%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
    fail "${name} or ${from} isn't the VM made here, so no disk is read"
  fi
  answer=$(gcloud compute instances describe "${from}" --project="${project}" --zone="${zone}" \
    --format='value(status,disks[].source.basename())' 2>/dev/null) || answer=
  read -r status disks <<<"${answer}" || true
  if [[ "${status}" != TERMINATED ]]; then
    printf '%s %s %s read of %s refused, %s%s\n' "${at}" "${name}" "${asker}" "${from}" "${status:-undescribed}" "${as}" >>"${stops}"
    fail "${from} is ${status:-undescribed}, not stopped, so its disks aren't read"
  fi
  mkdir -p "${dir}/reads"
  : >"${dir}/reads/${from}"
  # One place at a time reads a stopped place, since a copy is named
  # for its disk alone and a second reader's would be the first's. The
  # note above is written before another's is looked for, so of two
  # reads asked at once each finds the other's and neither goes on; and
  # before this place's `starting` mark is, as a start looks for the
  # note once it holds the mark, so no copy is attached to a VM being
  # started. A mark no start holds, as one cut off left it, refuses
  # nothing here.
  for other in "${places}"/*/reads/"${from}"; do
    [[ -e "${other}" && "${other}" != "${dir}/reads/${from}" ]] || continue
    other=${other%/reads/*}
    rm -f "${dir}/reads/${from}"
    rmdir "${dir}/reads" 2>/dev/null || true
    printf '%s %s %s read of %s refused, read at %s%s\n' "${at}" "${name}" "${asker}" "${from}" "${other##*/}" "${as}" >>"${stops}"
    fail "${from} is read at ${other##*/}, and one place at a time reads a stopped place: have it unread first"
  done
  # The mark is opened for reading alone, so looking for it never makes
  # one where a start has just taken its own away. It is tried under
  # make's lock, which a start holds from before it opens its mark until
  # it has locked it: tried while a start stood between the two, the
  # start would find its own mark held, refuse itself and leave a mark
  # nothing holds.
  held=
  (umask 077 && : >>"${places}/.making")
  exec {lock}>>"${places}/.making"
  lock_places
  if { exec {mark}<"${dir}/starting"; } 2>/dev/null; then
    flock -n "${mark}" || held=yes
    exec {mark}<&-
  fi
  exec {lock}>&-
  if [[ -n "${held}" ]]; then
    rm -f "${dir}/reads/${from}"
    rmdir "${dir}/reads" 2>/dev/null || true
    printf '%s %s %s read of %s refused, being started%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
    fail "${name} is being started, and a boot could take a copy for its own disk: read once it has started"
  fi
  for disk in ${disks//;/ }; do
    [[ "${disk}" =~ ^${from}(-[a-z0-9]+)?$ && "${disk}" != *-read ]] || continue
    copy=${disk}-read
    printf '%s\n' "${copy}" >>"${dir}/reads/${from}"
    if ! gcloud compute disks create "${copy}" --project="${project}" --zone="${zone}" \
      --source-disk="${disk}" --source-disk-zone="${zone}" --labels="${labels},reads=${from}" \
      --quiet --format=none ||
      ! gcloud compute instances attach-disk "${name}" --project="${project}" --zone="${zone}" \
        --disk="${copy}" --device-name="read-${disk}" --mode=ro --quiet --format=none; then
      printf '%s %s %s read of %s failed at %s%s\n' "${at}" "${name}" "${asker}" "${from}" "${copy}" "${as}" >>"${stops}"
      fail "the cloud didn't copy ${disk} and attach it to ${name}: unread ${name} ${from} drops what was made"
    fi
    printf 'read-%s\n' "${disk}"
    any=yes
  done
  if [[ -z "${any}" ]]; then
    rm -f "${dir}/reads/${from}"
    rmdir "${dir}/reads" 2>/dev/null || true
    printf '%s %s %s read of %s refused, no disk of its own%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
    fail "${from}'s VM holds no disk named for it, so none is read"
  fi
  printf '%s %s %s reads %s%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
}

# Detaches from the VM $1, whose folder is $2, in zone $3, each copy it
# reads of the place $4, and deletes it, failing while one is left.
# Only what `read` wrote down for the pair is touched, and of that only
# a disk named for $4 and ending -read, so no place's own disk is
# detached or deleted here. Nor is the name alone trusted: the cloud is
# asked of each, and only a disk it labels `reads` with $4 and says no
# VM uses, or $1's alone, is touched, so neither $4's own VM's disk nor
# a copy another reader holds, however the cloud writes several users;
# any other is refused, written down
# in `stops`, and kept written down, as one that can't be asked after
# is. One the cloud has no disk of is passed over, as never made or
# dropped before. The list is read on a descriptor of its own, so a
# gcloud reading its input takes none of it. A detach is asked whatever it answers: the
# cloud refuses it of a copy never attached, and of a VM deleted, whose
# disks left with it. A copy the cloud doesn't delete is asked after,
# and only one it no longer lists in the zone is taken as gone, as one
# never made or dropped before is; one still listed, or that can't be
# asked after, keeps the pair written down for the next try.
drop_copies() {
  local name=$1 dir=$2 zone=$3 from=$4 copy answer said at listed left=
  said=$(mktemp)
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  while read -r -u 3 copy; do
    [[ "${copy}" =~ ^${from}(-[a-z0-9]+)?-read$ ]] || continue
    if ! answer=$(gcloud compute disks describe "${copy}" --project="${project}" --zone="${zone}" \
      --format='value[separator="|"](labels.reads,users.basename())' 2>"${said}"); then
      [[ "$(<"${said}")" = *"/zones/${zone}/disks/${copy}' was not found"* ]] || left=yes
      continue
    fi
    if [[ "${answer%%|*}" != "${from}" || (-n "${answer#*|}" && "${answer#*|}" != "${name}") ]]; then
      printf '%s %s unread of %s refused %s, not a copy a read made\n' \
        "${at}" "${name}" "${from}" "${copy}" >>"${stops}"
      left=yes
      continue
    fi
    gcloud compute instances detach-disk "${name}" --project="${project}" --zone="${zone}" \
      --disk="${copy}" --quiet --format=none 2>/dev/null || true
    if ! gcloud compute disks delete "${copy}" --project="${project}" --zone="${zone}" \
      --quiet --format=none 2>/dev/null; then
      listed=$(gcloud compute disks list --project="${project}" --filter="name=${copy}" \
        --format='value(zone.basename())' 2>/dev/null) || listed=${zone}
      ! grep -qxF -- "${zone}" <<<"${listed}" || left=yes
    fi
  done 3<"${dir}/reads/${from}"
  rm -f "${said}"
  [[ -z "${left}" ]] || return 1
  rm -f "${dir}/reads/${from}"
  rmdir "${dir}/reads" 2>/dev/null || true
}

# Deletes the boot disks the place $1, in folder $2 and zone $3, booted:
# the disk make made, the disk its record adopted and the one that stood
# in before it, and every other `boots` keeps, each by the name and id
# kept here, since the VM's
# delete takes with it only a disk attached to it to be deleted so, and
# one a swap detached, or attached by hand, stays with what the room
# wrote (HBZALA fe76f2ce). Only a disk the cloud says has the id kept
# and no VM using it is deleted; one the cloud has no disk of is passed
# over, as gone with the VM or before; any other is refused and written
# down in `stops`, and the place keeps its record for the next try.
drop_boots() {
  local name=$1 dir=$2 zone=$3 pairs disk id answer said at left=
  said=$(mktemp)
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  pairs=$(printf '%s %s\n' "${name}" "$(<"${dir}/disk")"
    sed -n '1{N;s/\n/ /p};4{N;s/\n/ /p}' "${dir}/boot"
    cat "${dir}/boots" 2>/dev/null || true)
  pairs=$(sort -u <<<"${pairs}")
  while read -r -u 3 disk id; do
    if ! named_for "${name}" "${disk}" || [[ ! "${id}" =~ ^[0-9]+$ ]]; then
      printf '%s %s release refused a boot disk its record keeps torn\n' "${at}" "${name}" >>"${stops}"
      left=yes
      continue
    fi
    if ! answer=$(gcloud compute disks describe "${disk}" --project="${project}" --zone="${zone}" \
      --format='value[separator="|"](id,users.basename())' 2>"${said}"); then
      [[ "$(<"${said}")" = *"/zones/${zone}/disks/${disk}' was not found"* ]] || left=yes
      continue
    fi
    if [[ "${answer%%|*}" != "${id}" || -n "${answer#*|}" ]]; then
      printf '%s %s release refused boot disk %s, not the %s kept here or still used\n' \
        "${at}" "${name}" "${disk}" "${id}" >>"${stops}"
      left=yes
      continue
    fi
    if gcloud compute disks delete "${disk}" --project="${project}" --zone="${zone}" \
      --quiet --format=none 2>/dev/null; then
      printf '%s %s release deleted boot disk %s %s\n' "${at}" "${name}" "${disk}" "${id}" >>"${stops}"
    else
      left=yes
    fi
  done 3<<<"${pairs}"
  rm -f "${said}"
  [[ -z "${left}" ]]
}

# Takes from the place $1 the copies of the place $2's disks it reads
# and deletes them (drop_copies), for the asker $1 was made for, said
# exactly as then, or the person. $2 may have been released since, so
# only its name is read. Each unread, refusal and failure is written
# down in `stops`.
unread_place() {
  local name=${1:-} from=${2:-} dir zone at said asker kept as pair
  said=$(asker_said)
  dir=$(made "${name}")
  zone=$(<"${dir}/zone")
  [[ "${from}" =~ ^${prefix}[a-z0-9]+-[0-9]+$ ]] || fail "${from} isn't a place made here"
  at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  asker=$(printf '%s' "${said}" | tr -cd 'A-Za-z0-9_.-' | cut -c1-64)
  as=
  [[ "${said}" = "${asker}" ]] || printf -v as ' said %q' "${said:0:256}"
  [[ "${asker}" =~ [A-Za-z0-9] ]] || fail "nothing is unread for an asker with no letter or digit"
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  if ! [[ "${said}" = person || "${said}" = "${kept}" ]]; then
    printf '%s %s %s unread refused%s\n' "${at}" "${name}" "${asker}" "${as}" >>"${stops}"
    fail "${name} was made for another asker than ${asker}, so only that asker or the person has it unread a disk"
  fi
  exec {pair}>>"${dir}/reading"
  flock -n "${pair}" || fail "${name} is reading or unreading already: unread once that has ended"
  [[ -f "${dir}/reads/${from}" ]] || fail "${name} reads nothing of ${from}"
  if ! drop_copies "${name}" "${dir}" "${zone}" "${from}"; then
    printf '%s %s %s unread of %s failed%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
    fail "the cloud kept a copy of ${from}'s disks, which ${name} still has written down: unread it again"
  fi
  printf '%s %s %s unread %s%s\n' "${at}" "${name}" "${asker}" "${from}" "${as}" >>"${stops}"
}

# Every word but `offers`, `masters` and its help asks the cloud. Where
# package.nix names a
# token's file and none is there, or an empty one, nothing is asked:
# gcloud would look for a login of its own, and on a machine holding
# one the calls would start from that instead.
[[ "${1:-}" = offers || "${1:-}" = masters || "${1:-}" = --help || "${1:-}" = -h ||
  -z "${token_file}" || -s "${token_file}" ]] ||
  fail "no access token is at ${token_file}, where package.nix says this machine is fed one, so nothing is asked of the cloud"

# Its help, in the shape every command here takes (docs/commands.md), by
# hand: it reads no place and asks the cloud nothing.
helps() {
  cat <<'EOF'
gcp-provider  spot VMs in Compute Engine, for a node

USAGE
  gcp-provider offers
  gcp-provider make SHAPE --lasting SECONDS
  gcp-provider link --realm REALM PLACE
  gcp-provider bulk --realm REALM PLACE
  gcp-provider run PLACE -- WORDS
  gcp-provider release PLACE [--lines-lost]
  gcp-provider stop PLACE
  gcp-provider start PLACE
  gcp-provider system PLACE
  gcp-provider adopt-boot PLACE DISK-ID
  gcp-provider let-read PLACE ASKER
  gcp-provider read PLACE FROM
  gcp-provider unread PLACE FROM
  gcp-provider keep PLACE --lasting 0
  gcp-provider list [--mark WORD]
  gcp-provider masters PLACE

  A node asks these as mycelium's protocol says. make, stop,
  start, adopt-boot, let-read, read, unread and a list by a
  mark take who asks from MYCELIUM_ASKER, and keep is the
  person's alone.

EXIT
  0 done · 1 refused or failed, with why on stderr
  2 a keep refused for good · 3 system: another than at
  its stop · 69 the machine is stopped
EOF
}

case ${1:-} in
-h | --help) helps ;;
offers) offers ;;
make) make_machine "${@:2}" ;;
link) link "${@:2}" ;;
bulk) bulk "${@:2}" ;;
run) run_words "${@:2}" ;;
release) release "${@:2}" ;;
stop) stop_place "${@:2}" ;;
start) start_place "${@:2}" ;;
system) system_place "${@:2}" ;;
adopt-boot) adopt_boot "${@:2}" ;;
let-read) let_read "${@:2}" ;;
read) read_place "${@:2}" ;;
unread) unread_place "${@:2}" ;;
keep) keep_place "${@:2}" ;;
list) list_machines "${@:2}" ;;
masters) masters_of "${@:2}" ;;
*) fail "asked as offers, make, link, bulk, run, release, stop, start, system, adopt-boot, let-read, read, unread, keep, list or masters" ;;
esac
