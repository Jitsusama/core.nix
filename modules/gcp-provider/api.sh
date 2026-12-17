# shellcheck shell=bash # package.nix reads it into provider.sh, before its dispatch.
# gcp-provider's road to Compute Engine's API over HTTPS, which a start
# and a stop take in place of gcloud where package.nix names a program
# that says the agents' account's token.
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

# What provider.sh, which holds this, sets above it, each asked for
# here, so shellcheck takes any other name left unset for a mistake.
: "${project:?provider.sh sets it}" "${acts_as:?provider.sh sets it}" \
  "${ask_every:?provider.sh sets it}"

# The program that says the agents' account's token, asked in gcloud's
# own words, or nothing.
api_token=${GCP_PROVIDER_API_TOKEN?package.nix names the program that says the API token, or none}
api=https://compute.googleapis.com/compute/v1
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
# the rest are curl's words, its URLs among them. The token goes in a
# config on curl's input, and no curlrc is read. It keeps in api_said
# each answer's body and then its status. curl writes the status after
# each body, on a line of its own that ends ` answered`, so a body is
# all the lines before one, however many: the API is asked for each on
# one line, and still says a refusal of the token on many. What curl
# says of an ask that got no answer is kept in api_curl.
api_asks() {
  local within=$1 line said body=
  shift
  api_said=()
  said=$(mktemp)
  while IFS= read -r line; do
    if [[ "${line}" =~ ^([0-9]{3})\ answered$ ]]; then
      api_said+=("${body}" "${BASH_REMATCH[1]}")
      body=
    else
      body+=${line}
    fi
  done < <(printf 'header = "Authorization: Bearer %s"\n' "${api_word}" |
    timeout -k 5 "$((within + 10))" curl --disable --config - --silent --show-error --globoff \
      --proto '=https' --connect-timeout 5 --max-time "${within}" \
      --write-out '\n%{http_code} answered\n' "$@" 2>"${said}" || true)
  api_curl=$(<"${said}")
  rm -f "${said}"
  api_curl=$(api_errs "${api_curl}")
}

# Reads by the API the VM named $1, in folder $2 and zone $3, and the
# disk it should boot, its own or the one its record adopted, in one
# curl. Keeps what the cloud said of both, for same_vm and the verb to
# judge; fails, saying why in api_left, where no token is said or the
# cloud's API answers anything but 200 and a JSON object to both, a VM
# gone among them, which gcloud then says in its own words.
api_reads() {
  local name=$1 dir=$2 zone=$3 boot=$1 at said=()
  api_left=
  api_of=
  api_vm=
  api_disk=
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
  api_asks 20 \
    "${at}/instances/${name}?prettyPrint=false&fields=id,status,disks(source),scheduling/maxRunDuration,labels,labelFingerprint" \
    "${at}/disks/${boot}?prettyPrint=false&fields=id,lastAttachTimestamp,lastDetachTimestamp"
  said=("${api_said[@]}")
  if [[ ${#said[@]} != 4 || "${said[1]}" != 200 || "${said[3]}" != 200 ]]; then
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
  *) return 1 ;;
  esac 2>/dev/null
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
  api_asks 30 --request POST --header 'Content-Type: application/json' "$@" \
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
# each ask held two minutes at the most, for the ten minutes a call of
# gcloud has, or the $within seconds its caller sets. Ends 0 once it is
# done with no error and 2 once it is done with one, said on the error
# output. Ends 1, saying why in api_left, where its end isn't read: the
# API refuses the wait outright, which no later ask would change, or
# says no end in that time, an ask unanswered or answered as running
# still being put again $ask_every seconds on, so a cloud that holds no
# ask open is not asked without pause.
api_waits() {
  local zone=$1 what=$2 name now until said=() why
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
    api_asks 130 --request POST --header 'Content-Type: application/json' --data '' \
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
    sleep "${ask_every}"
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
