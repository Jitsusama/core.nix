# shellcheck shell=bash # package.nix reads it into provider.sh, before its dispatch.
# gcp-provider's road to Compute Engine's API over HTTPS, which a start,
# a stop and a make take in place of gcloud, where package.nix names
# a program that says the agents' account's token.
#
# Each call of gcloud is a Python process that mints a token of its own,
# three to four seconds before the cloud hears anything. A start made
# three or four of them before its start was asked: on 17 December the
# cloud heard one 16.8 s after the verb was asked, where its own start
# takes 11 to 12.5 s and one call of the API was heard in 0.48 s. A
# machine started at need pays those seconds before it boots (Joel, 17
# December: "we also need to target insanely fast VM turnup").
#
# So a start and a stop read what their guards read in one curl of two
# GETs, the VM (its id, status, boot disk, run duration and labels) and
# its boot disk (its id and when it was last attached and detached),
# which same_vm judges as it judges gcloud's answers, and ask the start
# or stop by one POST, waiting out the operation the cloud answers
# with, as gcloud waits, so the verb still ends only once the cloud has.
#
# A start where the places alone reach the most counts them by which
# VMs the cloud lists as stopped (provider.sh's room_is_left). That
# list was gcloud's still on 18 December, when the first starts by this
# road were heard 7.361 s and 6.655 s after they were asked, 4.6 s of
# it that one list, at 137 places against a most of 44. So the same
# curl asks the list too, of each zone a place here keeps, and the
# count reads that. The cloud takes 1.2 to 1.7 s to answer it by its
# API as well, so the list had is kept, a start within ten minutes of
# it counts by the kept one and asks none (provider.sh's kept_list),
# and a start that had none of its own asks it afresh behind its wait
# on the cloud, where it costs the verb nothing, as a stop does once
# its VM has stopped.
#
# A make asked gcloud four or five times around its create: the list
# where the places reach the most, the image it boots, the snapshot
# its data disk is filled of, and after the create the two disks made,
# each 2.4 to 2.5 s at home on 18 December where the API answered the
# same reads in 0.26 to 0.32 s. So a make reads them by this road too:
# the image, the snapshot and the list in one curl before it takes
# make's lock, and the two disks in one after its create.
#
# The create was gcloud's too until 18 December: one more Python
# process before the cloud heard it, then another every five seconds
# asking after the insert, since gcloud holds no wait on one, 68.7
# and 110.4 CPU s a make at home (GEC99M d760df82). So a make asks
# its create by one POST and waits on the insert by the cloud's own
# held wait (provider.sh's asks_create). Its body is made of the
# words gcloud's create is given, by create-body.jq, which is held
# to the bodies gcloud itself wrote for those words
# (a-create-by-the-api-asks-what-gcloud-asks.sh), so a word it holds
# no translation of is never left out of a VM: such a create is
# gcloud's.
#
# Most of a make was none of those: the cloud fills the data disk of
# the kept snapshot before the VM boots, and a 200 GB one took it
# 200.4 s at home on 18 December, where a clone of a filled disk in
# the same zone took 6.1 s. The cloud clones no disk inside a VM's
# insert, so a make by this road clones the zone's filled disk first
# and has its create attach the clone (provider.sh's clone_data); the
# filled disks of each zone ride the first curl too.
#
# The token is the agents' account's, as every gcloud call here acts
# (provider.sh's `acts_as`), said by the token program for this one
# verb, held in memory and written nowhere: a program that mints it
# with gcloud's own login, as gcloud would, and says no other token.
# It is given to curl in a config on its input, never in its words,
# which any process here may read.
#
# Where this road can't be taken, the verb goes by gcloud as it stood
# and says why in a line in `stops`: no token said, or the cloud's API
# answering nothing or other than 200 to a read, to an ask or to the
# wait on what it asked. A start and a stop may be asked twice, the
# second leaving a VM as the first put it, so an ask the API answered
# in any other way is put again by gcloud, which says a refusal of the
# cloud's in the words it always has. Only an operation the cloud took
# and then ended with an error is its refusal here, and isn't asked
# again. Where package.nix names no token program there is no such
# road, and nothing is said of it.
#
# Long because package.nix reads it into provider.sh as one file, and
# each of its asks, reads and waits judges the one set of answers the
# asks before it kept (api_said, api_op), which shellcheck reads in
# this file alone: split, each half would name what the other sets.

# What provider.sh, which holds this, sets above it, each asked for
# here, so shellcheck takes any other name left unset for a mistake.
: "${project:?provider.sh sets it}" "${acts_as:?provider.sh sets it}" \
  "${ask_every:?provider.sh sets it}" "${prefix:?provider.sh sets it}" \
  "${places:?provider.sh sets it}" "${most:?provider.sh sets it}" \
  "${kept_list:?provider.sh sets it}"

# The program that says the agents' account's token, asked in gcloud's
# own words, or nothing.
api_token=${GCP_PROVIDER_API_TOKEN?package.nix names the program that says the API token, or none}
api=https://compute.googleapis.com/compute/v1
# The jq program that makes the body the API's create is asked by, of
# the words gcloud's would be given (create-body.jq).
api_body_by=${GCP_PROVIDER_CREATE_BODY?package.nix names the program that makes the body of a create}
# The token said for this verb, in memory alone.
api_word=
# The operation the cloud last answered an ask with, as JSON.
api_op=
# What the cloud's API last answered, an entry each: an answer's body,
# then its status; and what curl said on its error output of asks
# that got no answer, as one line.
api_said=()
api_curl=
# What the API said, as JSON, of the VM and of the boot disk of the
# place api_reads last read (provider.sh's `api_of`); nothing where it
# read none.
api_vm=
api_disk=
# The boot's word the API said of that VM where api_reads was asked it
# too, as a start asks it (provider.sh's boot_answers): the id of the
# last boot that said it answers, or nothing where it said none; and
# the VM's name where the API answered that read, or nothing.
api_booted=
api_booted_of=
# What the API listed of the VMs here when api_reads last asked it to,
# a line each of name, status and id with a tab between, as gcloud
# says its list, and the second it was asked in; no second where no
# list was asked or had.
api_listed=
api_listed_at=
# What the API said, as JSON, of the image and of the snapshot a make
# asked it of, and of the boot disk and the data disk of the VM a make
# made, each beside the name it was asked by; nothing of one it wasn't
# asked of or didn't answer 200 and a JSON object of.
api_image=
api_image_of=
api_snapshot=
api_snapshot_of=
api_boot=
api_boot_of=
api_data=
api_data_of=
# What the API listed of the disks a zone keeps filled, where a make
# asked it, as JSON, a zone its key: no entry for a zone not asked, or
# whose list wasn't had whole.
declare -A api_filled=()
# The places a list of the VMs here is held to naming one of, where
# the verb read no VM of its own: a make's, each place here short of
# its end.
api_known=()

# Words of another's, $1, as one printable line of at most 200
# characters, for a line in `stops` or a refusal.
api_line() {
  local line=${1//$'\n'/ }
  line=${line//[![:print:]]/}
  printf '%s' "${line:0:200}"
}

# A program's words on its error output, $1, as api_line says them,
# with any unbroken word of 64 letters or more left out: such a word
# could be a token the program let slip, and `stops` is read by more
# than this verb.
api_errs() {
  local line
  line=$(api_line "$1")
  while [[ "${line}" =~ [A-Za-z0-9._~+/=-]{64,} ]]; do
    line=${line//"${BASH_REMATCH[0]}"/(a long word left out)}
  done
  printf '%s' "${line}"
}

# Has the token program say the agents' account's token, within twenty
# seconds, and keeps it in memory. Fails, saying why in api_left, where
# it says none or what is no token.
api_signs_in() {
  local said why
  api_word=
  api_left=
  [[ -n "${api_token}" ]] || return 1
  said=$(mktemp)
  api_word=$(timeout -k 5 20 "${api_token}" auth print-access-token \
    "--impersonate-service-account=${acts_as}" 2>"${said}" </dev/null) || {
    why=$(<"${said}")
    why=$(api_errs "${why}")
    api_left="no token was said for the cloud's API (${why})"
    api_word=
  }
  rm -f "${said}"
  [[ -z "${api_left}" ]] || return 1
  # Its length is counted apart: a bound so large is one a Mac's regex
  # library refuses, which would read every token as none.
  [[ ${#api_word} -ge 16 && ${#api_word} -le 4096 && "${api_word}" =~ ^[A-Za-z0-9._~+/=-]+$ ]] || {
    api_word=
    api_left="what was said for the cloud's API is no token"
    return 1
  }
}

# Asks the cloud's API with curl, each answer cut off after $1 seconds:
# the words after it up to `--` are curl's, and each word after `--` a
# URL. The URLs are asked at once, over the one connection where the
# cloud takes them so, since what a start reads of the cloud is three
# asks that wait on nothing of each other's. The token goes in a config
# on curl's input, and no curlrc is read. It keeps in api_said, in the
# URLs' order, each answer's body and then its status: asked at once,
# answers end in any order, so curl writes each body to a file of its
# own and, after each, on a line of its own that ends ` answered`,
# which URL it was and its status. A body's lines are kept as one: the
# API is asked for each on one line, and still says a refusal of the
# token on many. An ask that got no answer is kept as 000, and what
# curl says of it in api_curl. The files are in a folder beside the
# places, the account's alone, not under $TMPDIR: what the guards
# judge rests in them until curl ends, and the places' folder is the
# one a fence hides from what it runs (home.nix's stateFolder).
api_asks() {
  local within=$1 line said into at=0 body words=() urls=()
  local -A codes=()
  shift
  while (($#)) && [[ "$1" != -- ]]; do
    words+=("$1")
    shift
  done
  shift
  api_said=()
  into=$(mktemp -d "${places}/.asked.XXXXXX" 2>/dev/null) || {
    for line in "$@"; do
      api_said+=('' 000)
    done
    api_curl="no folder beside the places could be made for the answers"
    return 0
  }
  said=${into}/said
  for line in "$@"; do
    urls+=(--output "${into}/${at}" "${line}")
    at=$((at + 1))
  done
  while IFS= read -r line; do
    [[ ! "${line}" =~ ^([0-9]+)\ ([0-9]{3})\ answered$ ]] ||
      codes[${BASH_REMATCH[1]}]=${BASH_REMATCH[2]}
  done < <(printf 'header = "Authorization: Bearer %s"\n' "${api_word}" |
    timeout -k 5 "$((within + 10))" curl --disable --config - --silent --show-error --globoff \
      --proto '=https' --connect-timeout 5 --max-time "${within}" --parallel \
      --write-out '%{urlnum} %{http_code} answered\n' "${words[@]}" "${urls[@]}" 2>"${said}" || true)
  for ((at = 0; at < $#; at++)); do
    { body=$(<"${into}/${at}"); } 2>/dev/null || body=
    api_said+=("${body//$'\n'/}" "${codes[${at}]:-000}")
  done
  { api_curl=$(<"${said}"); } 2>/dev/null || api_curl=
  rm -rf "${into}"
  api_curl=$(api_errs "${api_curl}")
}

# Sets api_urls to the URL that lists, in each zone named, the VMs
# whose names open as a machine's here, by the API's own filter for a
# name matched whole by a regular expression. Fails, saying why in
# api_unlisted, where that opening or a zone isn't plain letters,
# digits and dashes, which can't go in a URL as it stands.
api_urls=()
api_list_urls() {
  local each
  api_urls=()
  for each in "${prefix}" "$@"; do
    [[ "${each}" =~ ^[a-z0-9-]{1,40}$ ]] || {
      api_unlisted="${each:0:40} can't be asked of the cloud's API"
      return 1
    }
  done
  for each in "$@"; do
    api_urls+=("${api}/projects/${project}/zones/${each}/instances?prettyPrint=false&maxResults=500&filter=name%20eq%20${prefix}.*&fields=items(name,status,id),nextPageToken")
  done
}

# Takes the answers api_said holds from its entry $1 on, a list of a
# zone's VMs each, for the zones after $2, the second they were asked
# in: keeps them as api_listed and that second. A list is taken whole
# or not at all, since a zone unanswered, or with more VMs than one
# answer holds, would count its VMs as running: fails then, saying why
# in api_unlisted.
api_takes_lists() {
  local at=$1 asked=$2 each code lines='' some
  shift 2
  api_listed=
  api_listed_at=
  for each in "$@"; do
    code=${api_said[at + 1]:-nothing}
    if [[ "${code}" != 200 ]]; then
      api_unlisted="the cloud's API answered ${code} of the VMs in ${each}${api_curl:+ (${api_curl})}"
      return 1
    fi
    # An answer with no body is no list either, which jq would pass
    # as one of no VMs.
    if [[ -z "${api_said[at]}" ]] || ! some=$(jq -r 'if type == "object" and (has("nextPageToken") | not)
      then (.items // [])[] | [.name // "", .status // "", (.id // "" | tostring)] | @tsv
      else error("in part") end' <<<"${api_said[at]}" 2>/dev/null); then
      api_unlisted="the cloud's API listed the VMs in ${each} in part, or as no list"
      return 1
    fi
    lines+=${some}$'\n'
    at=$((at + 2))
  done
  # The VM this verb read is in a zone asked, so a list without it is
  # no list of the VMs here, whatever the cloud answered it with: a
  # filter it reads otherwise than it is written would list none. A
  # make reads no VM, and the zones it lists are those the places
  # short of their end keep, so its list is held to naming one of
  # those: a list of none of them would refuse a make at the most.
  if [[ -n "${api_of}" ]]; then
    [[ $'\n'"${lines}" = *$'\n'"${api_of}"$'\t'* ]] || {
      api_unlisted="the cloud's API listed the VMs here without ${api_of}, which it read"
      return 1
    }
  else
    some=
    for each in "${api_known[@]}"; do
      [[ -z "${each}" || $'\n'"${lines}" != *$'\n'"${each}"$'\t'* ]] || some=${each}
      [[ -z "${some}" ]] || break
    done
    [[ -n "${some}" ]] || {
      api_unlisted="the cloud's API listed the VMs here without one place short of its end"
      return 1
    }
  fi
  api_listed=${lines}
  api_listed_at=${asked}
}

# Reads by the API the VM named $1, in folder $2 and zone $3, and the
# disk it should boot, its own or the one its record adopted, in one
# curl. Keeps what the cloud said of both, for same_vm and the verb to
# judge; fails, saying why in api_left, where no token is said or the
# cloud's API answers anything but 200 and a JSON object to both, a VM
# gone among them, which gcloud then says in its own words. Where $4
# is --boot, the boot's word of the VM is read in the same curl too,
# kept in api_booted, and nothing where the API says none. Each zone
# named after those is listed in the same curl, the VMs in it whose
# names open as a machine's here: kept, with the second it was asked
# in, where the API answers 200 and a whole list of every zone, and
# else why not is said in api_unlisted, the reads standing either way.
api_reads() {
  local name=$1 dir=$2 zone=$3 boot=$1 at asked within said=() urls=() lists=4 booted=
  shift 3
  [[ "${1:-}" != --boot ]] || {
    booted=yes
    shift
  }
  local zones=("$@")
  api_left=
  api_of=
  api_vm=
  api_disk=
  api_booted=
  api_booted_of=
  api_listed=
  api_listed_at=
  api_unlisted=
  api_signs_in || return 1
  [[ "${zone}" =~ ^[a-z0-9-]{1,40}$ ]] || {
    api_left="its zone as kept is no zone's name"
    return 1
  }
  if [[ -e "${dir}/boot" ]]; then
    { read -r boot <"${dir}/boot" && named_for "${name}" "${boot}"; } || {
      api_left="its adopted boot disk is kept torn"
      return 1
    }
  fi
  at=${api}/projects/${project}/zones/${zone}
  urls=(
    "${at}/instances/${name}?prettyPrint=false&fields=id,status,disks(source),scheduling/maxRunDuration,labels,labelFingerprint"
    "${at}/disks/${boot}?prettyPrint=false&fields=id,lastAttachTimestamp,lastDetachTimestamp"
  )
  if [[ -n "${booted}" ]]; then
    urls+=("$(api_boot_url "${zone}" "${name}")")
    lists=6
  fi
  api_list_urls "${zones[@]}" || zones=()
  printf -v asked '%(%s)T' -1
  # A list that never came holds the reads, answered long since, for
  # as long as it is asked: ten seconds with one, six times what the
  # cloud takes to answer it.
  within=20
  ((${#api_urls[@]} == 0)) || within=10
  api_asks "${within}" -- "${urls[@]}" "${api_urls[@]}"
  said=("${api_said[@]}")
  if [[ ${#said[@]} -lt 4 || "${said[1]}" != 200 || "${said[3]}" != 200 ]]; then
    api_left="the cloud's API answered ${said[1]:-nothing} of the VM and ${said[3]:-nothing} of its disk"
    api_left+=${api_curl:+ (${api_curl})}
    return 1
  fi
  if ! jq -e 'type == "object"' <<<"${said[0]}" >/dev/null 2>&1 ||
    ! jq -e 'type == "object"' <<<"${said[2]}" >/dev/null 2>&1; then
    api_left="the cloud's API answered of the VM and its disk what is no JSON"
    return 1
  fi
  api_of=${name}
  api_vm=${said[0]}
  api_disk=${said[2]}
  if [[ -n "${booted}" ]] && api_booted=$(api_boot_in 4); then
    api_booted_of=${name}
  fi
  ((${#zones[@]} == 0)) || api_takes_lists "${lists}" "${asked}" "${zones[@]}" || true
}

# The URL that reads the boot's word of the VM named $2 in zone $1.
api_boot_url() {
  printf '%s/projects/%s/zones/%s/instances/%s/getGuestAttributes?prettyPrint=false&variableKey=room%%2Fboot' \
    "${api}" "${project}" "$1" "$2"
}

# The boot's word in the answer api_said holds at its entry $1, or
# nothing where the VM said none, which the API answers as not found.
# Fails where the API answered neither.
api_boot_in() {
  case ${api_said[$1 + 1]:-} in
  200) jq -r 'if type == "object" then .variableValue // "" else "" end' <<<"${api_said[$1]}" 2>/dev/null || true ;;
  404) ;;
  *) return 1 ;;
  esac
}

# Says the boot's word api_reads read of the VM named $1 beside its
# reads, which may be nothing; fails where it read none of that VM.
api_boot_kept() {
  [[ -n "${api_booted_of}" && "${api_booted_of}" = "$1" ]] || return 1
  printf '%s' "${api_booted}"
}

# Reads by the API the boot's word of the VM named $1 in zone $2, in a
# curl of its own, and says it, or nothing where the VM said none.
# Fails where the API answered neither.
api_boot_said() {
  local url
  url=$(api_boot_url "$2" "$1")
  api_asks 10 -- "${url}"
  api_boot_in 0
}

# Whether the answer api_said holds at its entry $1 is 200 and a JSON
# object.
api_answered() {
  [[ "${api_said[$1 + 1]:-}" = 200 ]] && jq -e 'type == "object"' <<<"${api_said[$1]}" >/dev/null 2>&1
}

# Whether package.nix names a token program, so this road is there to
# take.
api_road() {
  [[ -n "${api_token}" ]]
}

# Whether this verb was said a token, so the API is there to ask:
# where it was said none, that was written in `stops` once, and each
# ask after is gcloud's with nothing more said.
api_open() {
  [[ -n "${api_word}" ]]
}

# Whether this verb has of the API what it said of the image, the
# snapshot, the boot disk or the data disk, as $1 says which, named $2.
api_read() {
  [[ -n "$2" ]] || return 1
  case $1 in
  image) [[ "${api_image_of}" = "$2" ]] ;;
  snapshot) [[ "${api_snapshot_of}" = "$2" ]] ;;
  boot) [[ "${api_boot_of}" = "$2" ]] ;;
  data) [[ "${api_data_of}" = "$2" ]] ;;
  *) return 1 ;;
  esac
}

# Says what the API listed of the disks the zone $1 keeps filled, as
# JSON. Fails where it listed none whole, or wasn't asked.
api_filled_in() {
  [[ -n "${api_filled[$1]:-}" ]] || return 1
  printf '%s\n' "${api_filled[$1]}"
}

# Reads by the API, in one curl, what a make asked at the second $1
# asks of the cloud before its create: the image $2 and the snapshot
# $3, each its id and the size of its disk, one left empty or of no
# name the cloud gives being asked for nothing, and the VMs here in
# each zone named after $5, which api_takes_lists keeps where the list
# is whole and names one place here short of its end. Keeps what the
# cloud said of the image and the snapshot it answered 200 and a JSON
# object of. Whatever it didn't so answer is gcloud's to ask, which
# says a refusal in its own words: said in api_left, as in
# api_unlisted of the list. Where $4 says how the names
# of the disks kept filled for clones open, each zone in $5, a blank
# between them, is asked in the same curl for those it holds, kept in
# api_filled where the answer is 200 and a whole list: a zone not so
# answered clones nothing, and its make fills from the snapshot as it
# stood. Fails where no token is said, leaving the whole make to
# gcloud.
api_reads_make() {
  local now=$1 image=$2 snapshot=$3 filled=$4 asked at=0 within=20 each live urls=() left=() fills=() fill_urls=()
  local global=${api}/projects/${project}/global named='^[a-z]([-a-z0-9]{0,61}[a-z0-9])?$'
  local -a in_zones=()
  read -r -a in_zones <<<"$5"
  shift 5
  api_filled=()
  live=$(live_places "${now}")
  mapfile -t api_known <<<"${live}"
  api_left=
  api_of=
  api_image=
  api_image_of=
  api_snapshot=
  api_snapshot_of=
  api_listed=
  api_listed_at=
  api_unlisted=
  api_signs_in || return 1
  [[ "${image}" =~ ${named} ]] || image=
  [[ "${snapshot}" =~ ${named} ]] || snapshot=
  [[ -z "${image}" ]] || urls+=("${global}/images/${image}?prettyPrint=false&fields=id,diskSizeGb")
  [[ -z "${snapshot}" ]] || urls+=("${global}/snapshots/${snapshot}?prettyPrint=false&fields=id,diskSizeGb")
  api_list_urls "$@" || set --
  if [[ "${filled}" =~ ^[a-z0-9-]{1,60}$ ]]; then
    for each in "${in_zones[@]}"; do
      [[ "${each}" =~ ^[a-z0-9-]{1,40}$ ]] || continue
      fills+=("${each}")
      fill_urls+=("${api}/projects/${project}/zones/${each}/disks?prettyPrint=false&maxResults=500&filter=name%20eq%20${filled}.*&fields=items(name,id,status,sourceSnapshotId,sizeGb,type,users,lastAttachTimestamp),nextPageToken")
    done
  fi
  ((${#urls[@]} + ${#api_urls[@]} + ${#fill_urls[@]})) || return 0
  printf -v asked '%(%s)T' -1
  # As a start's reads: ten seconds where a list rides them.
  ((${#api_urls[@]} == 0)) || within=10
  api_asks "${within}" -- "${urls[@]}" "${api_urls[@]}" "${fill_urls[@]}"
  if [[ -n "${image}" ]]; then
    if api_answered "${at}"; then
      api_image=${api_said[at]}
      api_image_of=${image}
    else
      left+=("${api_said[at + 1]:-nothing} of the image")
    fi
    at=$((at + 2))
  fi
  if [[ -n "${snapshot}" ]]; then
    if api_answered "${at}"; then
      api_snapshot=${api_said[at]}
      api_snapshot_of=${snapshot}
    else
      left+=("${api_said[at + 1]:-nothing} of the snapshot")
    fi
    at=$((at + 2))
  fi
  (($# == 0)) || api_takes_lists "${at}" "${asked}" "$@" || true
  at=$((at + 2 * $#))
  for each in "${fills[@]}"; do
    ! api_answered "${at}" || ! jq -e 'has("nextPageToken") | not' <<<"${api_said[at]}" >/dev/null 2>&1 ||
      api_filled[${each}]=${api_said[at]}
    at=$((at + 2))
  done
  ((${#left[@]} == 0)) || {
    printf -v api_left '%s and ' "${left[@]}"
    api_left="the cloud's API answered ${api_left% and }${api_curl:+ (${api_curl})}"
  }
}

# Reads by the API, in one curl and within $4 seconds, the disks of
# the VM a make made, $1 in zone $2: its boot disk's image and id, and
# where $3 names one, the snapshot its data disk was filled of and the
# disk it is a clone of. Keeps what the cloud
# said of each it answered 200 and a JSON object of, for the make to
# judge as it judges gcloud's answers; one not so answered is gcloud's
# to ask, said in api_left, and so is every one where this make was
# said no token, of which nothing more is said.
api_reads_made() {
  local name=$1 zone=$2 data=$3 within=$4 at urls=() left=()
  api_left=
  api_boot=
  api_boot_of=
  api_data=
  api_data_of=
  [[ -n "${api_word}" && "${zone}" =~ ^[a-z0-9-]{1,40}$ ]] || return 0
  at=${api}/projects/${project}/zones/${zone}/disks
  urls=("${at}/${name}?prettyPrint=false&fields=sourceImageId,id")
  [[ -z "${data}" ]] || urls+=("${at}/${data}?prettyPrint=false&fields=sourceSnapshotId,sourceDiskId")
  api_asks "${within}" -- "${urls[@]}"
  if api_answered 0; then
    api_boot=${api_said[0]}
    api_boot_of=${name}
  else
    left+=("${api_said[1]:-nothing} of its boot disk")
  fi
  if [[ -n "${data}" ]]; then
    if api_answered 2; then
      api_data=${api_said[2]}
      api_data_of=${data}
    else
      left+=("${api_said[3]:-nothing} of its data disk")
    fi
  fi
  ((${#left[@]} == 0)) || {
    printf -v api_left '%s and ' "${left[@]}"
    api_left="the cloud's API answered ${api_left% and }${api_curl:+ (${api_curl})}"
  }
}

# The seconds, to the thousandth, since the second and microsecond $1,
# as EPOCHREALTIME says them.
api_since() {
  local from=${1//[!0-9]/} to=${EPOCHREALTIME//[!0-9]/} took
  [[ "${from}" =~ ^[0-9]{13,}$ ]] || return 0
  took=$(((to - from) / 1000))
  ((took >= 0)) || took=0
  printf '%d.%03d' "$((took / 1000))" "$((took % 1000))"
}

# Lists by the API, with the token a read of this verb's was said, the
# VMs here in each zone named, and keeps the list as api_reads keeps
# one. Fails, saying why in api_unlisted, where no read was made, no
# zone is named or the list isn't had whole. It is asked for ten
# seconds at the most, six times what the cloud takes to answer it,
# since a start waits on it where a kept list found no room.
api_relists() {
  local asked
  api_listed=
  api_listed_at=
  api_unlisted="the cloud's API wasn't read by this verb"
  [[ -n "${api_of}" && -n "${api_word}" && $# -gt 0 ]] || return 1
  api_unlisted=
  api_list_urls "$@" || return 1
  printf -v asked '%(%s)T' -1
  api_asks 10 -- "${api_urls[@]}"
  api_takes_lists 0 "${asked}" "$@"
}

# Says the list this verb had of the API, for a count to read as it
# reads gcloud's (provider.sh's ask_stopped): the second it was asked
# in on the first line, then a line a VM. Fails where none was had.
api_lists() {
  [[ -n "${api_listed_at}" && -z "${api_unlisted}" ]] || return 1
  printf '%s\n%s\n' "${api_listed_at}" "${api_listed}"
}

# Keeps the list this verb had of the API for a later start's count
# (provider.sh's kept_list), unless one asked later is kept already:
# whole or not at all, by a rename, and its owner's alone to read. A
# kept one of a second yet to come, as a clock set back leaves, is
# replaced: no start reads it, and left, it would be read as young
# once the clock reached it.
keep_listed() {
  local had kept new now
  had=$(api_lists) || return 0
  { kept=$(<"${kept_list}"); } 2>/dev/null || kept=0
  kept=${kept%%$'\n'*}
  printf -v now '%(%s)T' -1
  [[ "${kept}" =~ ^[0-9]{1,18}$ ]] || kept=0
  ((kept <= now)) || kept=0
  ((${had%%$'\n'*} >= kept)) || return 0
  new=$(umask 077 && mktemp "${kept_list}.XXXXXX") || return 0
  if printf '%s\n' "${had}" >"${new}"; then
    mv -f "${new}" "${kept_list}" || rm -f "${new}"
  else
    rm -f "${new}"
  fi
}

# The zones a list of the VMs here is asked of: the verb's own, $2,
# and each zone a place short of its end keeps, once, where those
# places alone reach the most at the second $1, and else none, since
# short of the most no count reads a list (provider.sh's hold_places).
# A place past its end counts for nothing, so its zone is asked for
# nothing: a zone only such places keep would else cost every start
# its list where the cloud didn't answer for it. A zone kept as no
# zone's name is left out: no VM is in it, and its place counts as any
# the list doesn't name.
lists_matter() {
  local each zone live ends
  local -A seen=()
  zones_here=()
  # Counted by the ends of its lines, with no process to count them.
  live=$(live_places "$1")
  ends=${live//[!$'\n']/}
  ((${#live} > 0 && ${#ends} + 1 >= most)) || return 0
  [[ ! "${2:-}" =~ ^[a-z0-9-]{1,40}$ ]] || {
    seen[$2]=1
    zones_here+=("$2")
  }
  while IFS= read -r each; do
    { zone=$(<"${places}/${each}/zone"); } 2>/dev/null || continue
    [[ "${zone}" =~ ^[a-z0-9-]{1,40}$ && -z "${seen[${zone}]:-}" ]] || continue
    seen[${zone}]=1
    zones_here+=("${zone}")
  done <<<"${live}"
}

# Asks the list afresh behind the verb, while it waits on the cloud,
# and keeps it for the next start's count; relist_ends waits it out,
# so the verb that ends leaves no process behind. Nothing is asked
# where no list matters here or the API wasn't read. Each file the verb holds open
# that is named after is closed to the asking, so a lock the verb
# holds goes with the verb, not with a list asked behind one cut off.
# A list not had is said nowhere: the next start asks its own, and
# says why where that one isn't had either.
# What a verb cut off left beside the places an hour ago and more,
# the answers it asked for or a list half kept, goes then too.
relisting=
relist_behind() {
  local held
  (
    for held in "$@"; do
      exec {held}>&-
    done
    find "${places}" -maxdepth 1 \( -name '.asked.*' -o -name "${kept_list##*/}.*" \) -mmin +60 \
      -exec rm -rf {} + || true
    if ((${#zones_here[@]})); then
      api_relists "${zones_here[@]}" && keep_listed
    fi
  ) >/dev/null 2>&1 &
  relisting=$!
}
relist_ends() {
  [[ -z "${relisting}" ]] || wait "${relisting}" 2>/dev/null || true
  relisting=
}

# What the API said of the place read, as its guards read gcloud's
# answers, with a bar between each, which no id, address or time
# holds, so one the cloud leaves unsaid stays empty where it stands:
# for `vm` the VM's id and its boot disk's source, for `state` its
# status and the seconds it may run, and for `disk` its boot disk's id
# and when it was last attached and detached.
api_says() {
  case $1 in
  vm) jq -r '[.id // "", .disks[0].source // ""] | join("|")' <<<"${api_vm}" ;;
  state)
    jq -r '[.status // "", (.scheduling.maxRunDuration.seconds // "" | tostring)] | join("|")' \
      <<<"${api_vm}"
    ;;
  disk)
    jq -r '[.id // "", .lastAttachTimestamp // "", .lastDetachTimestamp // ""] | join("|")' \
      <<<"${api_disk}"
    ;;
  # What a make read: an image's or a snapshot's id and the size of
  # its disk, a boot disk's image and id, each with a blank between as
  # gcloud's answers are read, and of a data disk the snapshot it was
  # filled of, or the disk it is a clone of.
  image) jq -r '[.id // "", .diskSizeGb // ""] | join(" ")' <<<"${api_image}" ;;
  snapshot) jq -r '[.id // "", .diskSizeGb // ""] | join(" ")' <<<"${api_snapshot}" ;;
  boot) jq -r '[.sourceImageId // "", .id // ""] | join(" ")' <<<"${api_boot}" ;;
  filled) jq -r '.sourceSnapshotId // ""' <<<"${api_data}" ;;
  cloned) jq -r '.sourceDiskId // ""' <<<"${api_data}" ;;
  *) return 1 ;;
  esac 2>/dev/null
}

# The body the cloud's API takes for the create of the VM $1 in zone
# $2, made of the words gcloud's `instances create` would be given
# for it, those after $2, by the program package.nix names
# (create-body.jq), which says how each is translated. A file a
# --metadata-from-file word names is read whole, as gcloud reads it,
# and given to that program on its input by a pipe, never as a word
# of its command nor by a file: a startup script is larger than the
# one word a command may be given (home's is 133,768 bytes against
# 131,072), and the body is as large, so it is said on the output
# for its caller to hold. Fails, saying why on its error output, at
# a word that program holds no translation of and at a file that
# can't be read: the create is then gcloud's.
api_body() {
  local name=$1 zone=$2 word pair files='' pairs=()
  shift 2
  for word in "$@"; do
    [[ "${word}" = --metadata-from-file=* ]] || continue
    IFS=, read -ra pairs <<<"${word#*=}"
    for pair in "${pairs[@]}"; do
      files+=$(jq -Rsc --arg key "${pair%%=*}" '{key: $key, value: .}' "${pair#*=}" 2>/dev/null) || {
        printf 'the file of %s is not read\n' "${pair%%=*}" >&2
        return 1
      }
      files+=$'\n'
    done
  done
  printf '%s\n' "${files}" |
    jq -nce --arg name "${name}" --arg zone "${zone}" --arg project "${project}" --arg api "${api}" \
      --slurpfile files /dev/stdin --from-file "${api_body_by}" --args -- "$@"
}

# Asks the cloud's API, by a POST to $2 under the zone $1, for what $3
# names, the rest being curl's words for its body. Keeps the operation
# it answers with in api_op and ends 0. Fails, saying why in api_left
# with the cloud's own words where it gave any, where the API answers
# anything but 200 and an operation, or nothing: a refusal, a token no
# longer taken, a fault of the cloud's or of this road's, or a call cut
# off, each of which its caller then asks by gcloud.
api_posts() {
  local zone=$1 path=$2 what=$3 said=() code='' why
  shift 3
  api_op=
  api_left=
  api_asks 30 --request POST --header 'Content-Type: application/json' "$@" -- \
    "${api}/projects/${project}/zones/${zone}/${path}"
  said=("${api_said[@]}")
  ((${#said[@]} == 0)) || code=${said[-1]}
  case ${code} in
  200)
    if ((${#said[@]} == 2)) && jq -e '(.name | type) == "string"' <<<"${said[0]}" >/dev/null 2>&1; then
      api_op=${said[0]}
      return 0
    fi
    api_left="the cloud's API answered ${what} with no operation"
    return 1
    ;;
  *)
    why=$(jq -r '.error.message // empty' <<<"${said[0]:-}" 2>/dev/null) || why=
    why=$(api_line "${why}")
    api_left="the cloud's API answered ${code:-nothing} to ${what}${why:+: ${why}}"
    api_left+=${api_curl:+ (${api_curl})}
    return 1
    ;;
  esac
}

# Waits out the operation in api_op, in zone $1, for what $2 names, as
# gcloud waits out its own: the cloud is asked to say once it is done,
# each ask held two minutes at the most and no longer than is left,
# for the ten minutes a call of gcloud has, or the $within seconds
# its caller sets, which no ask and no pause between asks runs past.
# Ends 0 once it is
# done with no error and 2 once it is done with one, said on the error
# output. Ends 1, saying why in api_left, where its end isn't read: the
# API refuses the wait outright, which no later ask would change, or
# says no end in that time, an ask unanswered or answered as running
# still being put again $ask_every seconds on, so a cloud that holds no
# ask open is not asked without pause.
api_waits() {
  local zone=$1 what=$2 name now until said=() why held
  api_left="the cloud's API named no operation for ${what}"
  name=$(jq -r '.name // ""' <<<"${api_op}" 2>/dev/null) || name=
  [[ "${name}" =~ ^[A-Za-z0-9._-]{1,200}$ ]] || return 1
  printf -v now '%(%s)T' -1
  until=$((now + ${within:-600}))
  while ! jq -e '.status == "DONE"' <<<"${api_op}" >/dev/null 2>&1; do
    printf -v now '%(%s)T' -1
    if ((now >= until)); then
      api_left="the cloud's API said no end of ${what} in time"
      return 1
    fi
    held=$((until - now))
    ((held <= 130)) || held=130
    api_asks "${held}" --request POST --header 'Content-Type: application/json' --data '' -- \
      "${api}/projects/${project}/zones/${zone}/operations/${name}/wait?prettyPrint=false"
    said=("${api_said[@]}")
    if [[ ${#said[@]} = 2 && "${said[1]}" = 200 ]] &&
      jq -e --arg name "${name}" '.name == $name' <<<"${said[0]}" >/dev/null 2>&1; then
      api_op=${said[0]}
      ! jq -e '.status == "DONE"' <<<"${api_op}" >/dev/null 2>&1 || break
    elif [[ ${#said[@]} = 2 && "${said[1]}" =~ ^4[0-9][0-9]$ && "${said[1]}" != 408 &&
      "${said[1]}" != 429 ]]; then
      api_left="the cloud's API answered ${said[1]} to the wait on ${what}"
      return 1
    fi
    # No pause runs past the time this wait has: one whose hold ran
    # it out ends there, not a pause later.
    printf -v now '%(%s)T' -1
    held=$((until - now))
    ((held > 0)) || continue
    ((held <= ask_every)) || held=${ask_every}
    sleep "${held}"
  done
  api_left=
  if jq -e '.error != null' <<<"${api_op}" >/dev/null 2>&1; then
    why=$(jq -r '[.error.errors[]? | "\(.code // ""): \(.message // "")"] | join("; ")' \
      <<<"${api_op}" 2>/dev/null) || why=
    why=$(api_line "${why}")
    printf 'gcp-provider: the cloud failed %s: %s\n' "${what}" "${why}" >&2
    return 2
  fi
}

# Says of the operation in api_op its name, asked for `name` as $1,
# or the id of what it was asked to make, asked for `target`.
api_did() {
  case $1 in
  name) jq -r '.name // ""' <<<"${api_op}" ;;
  target) jq -r '.targetId // ""' <<<"${api_op}" ;;
  *) return 1 ;;
  esac 2>/dev/null
}

# How long after the second and microsecond $1, as EPOCHREALTIME says
# them, the cloud took in the operation in api_op, by the time the
# cloud says it was inserted: seconds to the thousandth, or nothing
# where that time isn't read or falls outside the ten minutes before
# and after, as between two clocks set apart.
api_heard_after() {
  local asked=${1//[!0-9]/} inserted at
  inserted=$(jq -r '.insertTime // ""' <<<"${api_op}" 2>/dev/null) || inserted=
  [[ "${asked}" =~ ^[0-9]{13,}$ && -n "${inserted}" ]] || return 0
  at=$(date -d "${inserted}" +%s%3N 2>/dev/null) || return 0
  at=$((at - ${asked%???}))
  ((at > -600000 && at < 600000)) || return 0
  # A cloud whose clock is behind this machine's says a time before the
  # ask, which is said as it reads.
  if ((at < 0)); then
    printf -- '-%d.%03d' "$((-at / 1000))" "$((-at % 1000))"
  else
    printf '%d.%03d' "$((at / 1000))" "$((at % 1000))"
  fi
}

# Lays the label $3=$4 on the VM named $1 in zone $2 by the API, beside
# the labels it was read with, one of the same name giving way, and
# waits it out. Fails where this road wasn't read for the VM, or the
# cloud doesn't take it, as where its labels changed since they were
# read.
api_labels() {
  local name=$1 zone=$2 body
  [[ "${api_of}" = "${name}" ]] || return 1
  body=$(jq -c --arg key "$3" --arg value "$4" \
    '{labels: ((.labels // {}) + {($key): $value}), labelFingerprint: (.labelFingerprint // "")}' \
    <<<"${api_vm}" 2>/dev/null) || return 1
  api_posts "${zone}" "instances/${name}/setLabels?prettyPrint=false" "the labelling of ${name}" \
    --data "${body}" 2>/dev/null || return 1
  api_waits "${zone}" "the labelling of ${name}" 2>/dev/null
}
