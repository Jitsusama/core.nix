# shellcheck shell=bash # writeShellApplication gives it bash.
# gcp-provider-act: the steps of putting a node image in the project, and
# of handing a cloud machine what only the agents' account can sign,
# each as an act the machine holding that account declares to its node,
# so a session on a cloud machine asks for one by its name rather than
# being seated where the account is.
#
# Each verb reads one JSON object on its input, the whole of what its
# asker says, checks every field of it before anything runs and refuses
# any other field, and answers one JSON object on its output. Nothing an
# asker says reaches a shell, and no answer quotes a refused value back,
# since a model reads the refusal and the value came from one:
#
#   image-sign     {name, sha256, md5}            -> {url}
#   image-make     {name, sha256, md5, landed}    -> {image, id}
#   image-join     {image, id, list}              -> {sha256, line}
#   world-snapshot {name, id, was}                -> {sha256}
#   carry-urls     {verb, objects}                -> {urls: [{object, url}]}
#   state          {files, last?}                 -> {FILE: {sha256, bytes, text}}
#   cloud-list     {kind, name?}                  -> {kind, items}
#
# image-sign and image-make are gcp-image's sign and make, on a hashes
# folder this writes from the asker's sha256 and md5: the tarball is
# built and sent by the asker, who holds no account, through the one
# signed PUT. make logs to `made`, a log of its own, never to the list a
# make of a machine boots by: only image-join adds a line there, the
# made log's own line for that image and id, where the make logged it
# good and the list is still the one its asker read (`list`, its
# sha256), so a machine boots only an image its proof was read on.
# world-snapshot lays the data snapshot's line the same way. carry-urls
# signs for objects of the carry bucket alone, a PUT for two hours and a
# GET for six. state reads four files of the provider's state by name,
# and no other: not its places, its keys or its tunnels. cloud-list
# reads the project's machines or images.
#
# It ends 0 done, 1 refused with why on its error output in a line that
# opens `gcp-provider-act:`, 64 asked wrongly, and 69 when gcloud or
# gcp-image failed. A refusal is the machine's own word, never busy:
# whoever asks keeps its ask.
set -euo pipefail
# A refusal inside a command's substitution ends the act, not only the
# substitution, so no field refused is then used blank.
shopt -s inherit_errexit

project=${GCP_PROVIDER_ACT_PROJECT:?package.nix names the project}
acts_as=${GCP_PROVIDER_ACT_AS:?package.nix names the account every call acts as}
image_prefix=${GCP_PROVIDER_ACT_IMAGE_PREFIX:?package.nix names what a node image is named from}
images_bucket=${GCP_PROVIDER_ACT_IMAGES_BUCKET:?package.nix names the bucket an image goes through}
carry_bucket=${GCP_PROVIDER_ACT_CARRY_BUCKET:?package.nix names the bucket carried objects lie in}
# The folder of it every object signed lies under, or none for all of it.
carry_folder=${GCP_PROVIDER_ACT_CARRY_FOLDER?package.nix names the carry folder, or none}
# The provider's state, where provider.sh keeps it, and its data
# snapshot's file there, as provider.sh names it (its data_snapshot).
state_folder=${XDG_STATE_HOME:-${HOME}/.local/state}/${GCP_PROVIDER_ACT_STATE:?package.nix names the provider state folder}
snapshot_file=${state_folder}/${GCP_PROVIDER_ACT_DATA_DISK:?package.nix names the data disk}-snapshot
landed_as=${GCP_PROVIDER_ACT_LANDED_AS:?package.nix names what the log says a landed commit by}
gcp_image=${GCP_PROVIDER_ACT_GCP_IMAGE?package.nix names gcp-image, or says there is none}
family=${GCP_PROVIDER_ACT_FAMILY?package.nix names the images family}
labels=${GCP_PROVIDER_ACT_LABELS?package.nix names the images labels}
checkout=${GCP_PROVIDER_ACT_CHECKOUT?package.nix names the checkout make reads main in}
# The machine's git, or the one on the path: never one the asker's
# surroundings name, since it is what make judges a commit landed by.
if [[ -n "${GCP_PROVIDER_ACT_GIT?package.nix names the git make runs, or says none}" ]]; then
  export GCP_IMAGE_GIT=${GCP_PROVIDER_ACT_GIT}
else
  unset GCP_IMAGE_GIT
fi
# What names a machine make's git may read main on, or none, where an
# ask naming one is refused. Only the ask hands that git a machine.
walker_prefix=${GCP_PROVIDER_ACT_WALKER_PREFIX?package.nix names the walkers prefix, or none}
unset GCP_PROVIDER_ACT_WALKER
export CLOUDSDK_CORE_DISABLE_FILE_LOGGING=1 CLOUDSDK_CORE_PROJECT=${project}
# Every call acts as the agents' account, gcp-image's make among them,
# which names no account of its own.
export CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT=${acts_as}
# In a fence an act's home is empty and gcloud has no login: it is told
# the person's access token in the file the act's `told` lays, and keeps
# its config in a folder of the fence's own, so every call acts as the
# agents' account from that token and writes nothing that lasts.
if [[ -n "${GCP_PROVIDER_ACT_TOKEN-}" ]]; then
  export CLOUDSDK_AUTH_ACCESS_TOKEN_FILE=${GCP_PROVIDER_ACT_TOKEN}
  CLOUDSDK_CONFIG=$(mktemp -d)
  export CLOUDSDK_CONFIG
fi

# The most bytes any input holds, and the most text of the state one
# answer says, all its files together, under the 256 KiB an act's
# answer is held to where it is declared.
input_most=65536
state_most=200000
# The most objects one carry ask names.
objects_most=100

refuse() {
  printf 'gcp-provider-act: %s\n' "$1" >&2
  exit 1
}
failed() {
  printf 'gcp-provider-act: %s\n' "$1" >&2
  exit 69
}

helps() {
  cat <<'EOF'
gcp-provider-act: put a node image in the project and sign carried
objects for a cloud machine, each asked as an act, its ask as JSON on
standard input

USAGE
  gcp-provider-act image-sign      {"name","sha256","md5"}
  gcp-provider-act image-make      {"name","sha256","md5","landed"}
  gcp-provider-act image-join      {"image","id","list"}
  gcp-provider-act world-snapshot  {"name","id","was"}
  gcp-provider-act carry-urls      {"verb":"PUT"|"GET","objects":[...]}
  gcp-provider-act state           {"files":[...],"last":BYTES}
  gcp-provider-act cloud-list      {"kind":"instances"|"images","name"}

  Each answers one JSON object on standard output. state reads
  images.jsonl, made.jsonl, the data snapshot, stops and openings, and
  no other file of the provider's state.

EXAMPLES
  echo '{"files":["images.jsonl"]}' | gcp-provider-act state
      the list makes boot by, with its sha256

EXIT
  0 done · 1 refused, with why on stderr · 64 asked wrongly
  69 gcloud or gcp-image failed
EOF
}

# The asker's input, whole, as one JSON object holding the keys
# `$1` (a jq array) names and no other.
asked=
read_ask() {
  local keys=$1 bytes named
  named=$(jq -r 'join(", ")' <<<"${keys}")
  asked=$(head -c "$((input_most + 1))")
  bytes=$(printf '%s' "${asked}" | wc -c)
  ((bytes <= input_most)) || refuse "an ask is ${input_most} bytes at most"
  jq -e 'type == "object"' <<<"${asked}" >/dev/null 2>&1 ||
    refuse "an ask is one JSON object"
  jq -e --argjson keys "${keys}" '(keys - $keys) == []' <<<"${asked}" >/dev/null ||
    refuse "an ask holds only ${named}"
}

# The string at key $1 of the ask, held to the extended pattern $2 whole,
# or refused as $3.
field() {
  local value
  value=$(jq -r --arg key "$1" 'if (.[$key] | type) == "string" then .[$key] else "" end' \
    <<<"${asked}")
  [[ "${value}" =~ ^($2)$ ]] || refuse "$1 is $3"
  printf '%s' "${value}"
}

# The state's lock, which every act that writes holds to its end.
lock() {
  mkdir -p "${state_folder}"
  exec 9>>"${state_folder}/acts.lock"
  flock -w 30 9 || failed "the state's lock was not had in 30 seconds"
}

sha_of() {
  if [[ -f "$1" ]]; then sha256sum "$1" | cut -d' ' -f1; else printf 'none'; fi
}

# A node image's name: the prefix, then small letters, digits and
# hyphens, 63 at most, as Compute Engine names an image.
image_name='[a-z][-a-z0-9]{0,61}[a-z0-9]'
sha256_shape='[0-9a-f]{64}'
md5_shape='[A-Za-z0-9+/]{22}=='

image_named() {
  local name
  name=$(field name "${image_name}" "a node image's name")
  [[ "${name}" == "${image_prefix}"* ]] || refuse "name is no node image's name of this project"
  printf '%s' "${name}"
}

# The hashes folder gcp-image reads, written from the ask.
hashes() {
  local folder
  local sha256 md5
  sha256=$(field sha256 "${sha256_shape}" "a sha256 in small hex")
  md5=$(field md5 "${md5_shape}" "an md5 in base64")
  folder=$(mktemp -d)
  printf '%s\n' "${sha256}" >"${folder}/sha256"
  printf '%s\n' "${md5}" >"${folder}/md5"
  printf '%s' "${folder}"
}

needs_gcp_image() {
  [[ -n "${gcp_image}" ]] || refuse "this machine names no gcp-image, so it makes and signs no image"
}

image_sign() {
  read_ask '["name","sha256","md5"]'
  needs_gcp_image
  local name folder url
  name=$(image_named)
  folder=$(hashes)
  url=$("${gcp_image}" sign --hashes "${folder}" --bucket "${images_bucket}" \
    --account "${acts_as}" "${name}") || failed "gcp-image's sign failed"
  jq -cn --arg url "${url}" '{url: $url}'
}

# The made log, which image-make writes and image-join reads.
made=${state_folder}/made.jsonl
images=${state_folder}/images.jsonl

image_make() {
  read_ask '["name","sha256","md5","landed","walker"]'
  needs_gcp_image
  [[ -n "${checkout}" && -n "${family}" && -n "${labels}" ]] ||
    refuse "this machine names no checkout, family or labels, so it makes no image"
  local name folder landed line walker
  name=$(image_named)
  landed=$(field landed '[0-9a-f]{40}' "a whole commit in small hex")
  if jq -e 'has("walker")' <<<"${asked}" >/dev/null; then
    [[ -n "${walker_prefix}" ]] || refuse "this machine's make walks main on no machine an ask names"
    walker=$(field walker "${image_name}" "a machine's name")
    [[ "${walker}" == "${walker_prefix}"* ]] || refuse "walker is no machine of this project"
    export GCP_PROVIDER_ACT_WALKER=${walker}
  fi
  folder=$(hashes)
  mkdir -p "${state_folder}"
  "${gcp_image}" make --hashes "${folder}" --bucket "${images_bucket}" --project "${project}" \
    --family "${family}" --labels "${labels}" --log "${made}" --landed "${landed}" \
    --checkout "${checkout}" "${name}" >&2 || failed "gcp-image's make failed or refused, as it said"
  line=$(jq -c --arg name "${name}" 'select(.image == $name)' "${made}" 2>/dev/null | tail -n 1)
  jq -e '(.id | type) == "string" and .refused == null' <<<"${line}" >/dev/null 2>&1 ||
    failed "gcp-image's make logged no image made for the name"
  jq -c '{image, id}' <<<"${line}"
}

# Refuses unless file $1 is still as its asker read it: its sha256 is
# $2, or it is none and the file isn't there. Asked under the state's
# lock, which every write of an act holds.
held_to() {
  local file=$1 was=$2 sha
  sha=$(sha_of "${file}")
  [[ "${sha}" == "${was}" ]] ||
    refuse "${file##*/} is no longer as its asker read it: read it again"
}

image_join() {
  read_ask '["image","id","list"]'
  local name id list line sha
  name=$(field image "${image_name}" "a node image's name")
  id=$(field id '[0-9]{1,20}' "an image's id in digits")
  list=$(field list "${sha256_shape}|none" "the list's sha256 as its asker read it, or none")
  mkdir -p "${state_folder}"
  lock
  held_to "${images}" "${list}"
  line=$(jq -c --arg name "${name}" --arg id "${id}" --arg landed "${landed_as}" \
    'select(type == "object" and .image == $name and .id == $id and .refused == null
      and ((.[$landed] // "") | test("\\A[0-9a-f]{40}\\z")))' "${made}" 2>/dev/null |
    tail -n 1) || line=
  [[ -n "${line}" ]] || refuse "no make logged that image good by that id"
  if jq -e --arg name "${name}" 'select(type == "object" and .image == $name)' \
    "${images}" >/dev/null 2>&1; then
    refuse "the list already holds that image"
  fi
  printf '%s\n' "${line}" >>"${images}"
  sha=$(sha_of "${images}")
  jq -cn --arg sha "${sha}" --argjson line "${line}" \
    '{sha256: $sha, line: $line}'
}

world_snapshot() {
  read_ask '["name","id","was"]'
  local name id was laid sha
  name=$(field name "${image_name}" "a snapshot's name")
  id=$(field id '[0-9]{1,20}' "a snapshot's id in digits")
  was=$(field was "${sha256_shape}|none" "the file's sha256 as its asker read it, or none")
  mkdir -p "${state_folder}"
  lock
  held_to "${snapshot_file}" "${was}"
  laid=$(mktemp "${snapshot_file}.XXXXXX")
  printf '%s %s\n' "${name}" "${id}" >"${laid}"
  mv -f "${laid}" "${snapshot_file}"
  sha=$(sha_of "${snapshot_file}")
  jq -cn --arg sha "${sha}" '{sha256: $sha}'
}

carry_urls() {
  read_ask '["verb","objects"]'
  local verb duration count object objects urls
  verb=$(field verb 'PUT|GET' "PUT or GET")
  if [[ "${verb}" == PUT ]]; then duration=2h; else duration=6h; fi
  count=$(jq -r 'if (.objects | type) == "array" then .objects | length else -1 end' \
    <<<"${asked}")
  ((count >= 1 && count <= objects_most)) ||
    refuse "objects is a list of 1 to ${objects_most} names"
  local -a urls_asked=()
  jq -e '.objects | all(type == "string" and (contains("\n") | not))' <<<"${asked}" >/dev/null ||
    refuse "each object is a name within the carry bucket alone"
  objects=$(jq -r '.objects[]' <<<"${asked}")
  while IFS= read -r object; do
    # An object's name within the carry bucket: no scheme, bucket or
    # folder that climbs, and nothing a URL or a shell would read apart.
    [[ "${object}" =~ ^[A-Za-z0-9][A-Za-z0-9._/=-]{0,1023}$ &&
      "${object}" != *..* && "${object}" != *//* ]] ||
      refuse "each object is a name within the carry bucket alone"
    [[ "${object}" == "${carry_folder}"* ]] ||
      refuse "each object lies under ${carry_folder:-the bucket}, this machine's folder of it"
    urls_asked+=("gs://${carry_bucket}/${object}")
  done <<<"${objects}"
  urls=$(gcloud storage sign-url "${urls_asked[@]}" --http-verb="${verb}" \
    --duration="${duration}" --format=json) || failed "gcloud's sign-url failed"
  jq -ce --arg bucket "${carry_bucket}" '
    [.[] | {object: (.resource | ltrimstr("gs://\($bucket)/")), url: .signed_url}
      | select(.url | startswith("https://storage.googleapis.com/\($bucket)/"))]
    | {urls: .}' <<<"${urls}" || failed "gcloud's sign-url said what isn't URLs of the bucket"
}

state() {
  read_ask '["files","last"]'
  local last count file files path answer='{}' sha bytes tail
  last=$(jq -r 'if has("last") then .last else 65536 end' <<<"${asked}")
  jq -e '(.files | type) == "array" and (.files | length) >= 1 and (.files | length) <= 5' \
    <<<"${asked}" >/dev/null || refuse "files is a list of 1 to 5 names"
  count=$(jq '.files | length' <<<"${asked}")
  { [[ "${last}" =~ ^[0-9]{1,6}$ ]] && ((last >= 1 && last * count <= state_most)); } ||
    refuse "last is a whole number of bytes, from 1 to ${state_most} for all the files asked"
  tail=$(mktemp)
  jq -e '.files | all(type == "string" and (contains("\n") | not))' <<<"${asked}" >/dev/null ||
    refuse "each file is images.jsonl, made.jsonl, snapshot, stops or openings"
  files=$(jq -r '.files[]' <<<"${asked}")
  while IFS= read -r file; do
    case ${file} in
    images.jsonl | made.jsonl | stops | openings) path=${state_folder}/${file} ;;
    snapshot) path=${snapshot_file} ;;
    *) refuse "each file is images.jsonl, made.jsonl, snapshot, stops or openings" ;;
    esac
    if [[ -f "${path}" ]]; then
      sha=$(sha_of "${path}")
      bytes=$(wc -c <"${path}")
      tail -c "${last}" "${path}" >"${tail}"
    else
      sha=none bytes=0
      : >"${tail}"
    fi
    # jq reads the bytes as text, what isn't UTF-8 as U+FFFD, so a
    # tail cut inside a letter still answers.
    answer=$(jq -c --arg file "${file}" --arg sha "${sha}" --argjson bytes "${bytes}" \
      --rawfile text "${tail}" '.[$file] = {sha256: $sha, bytes: $bytes, text: $text}' \
      <<<"${answer}")
  done <<<"${files}"
  printf '%s\n' "${answer}"
}

cloud_list() {
  read_ask '["kind","name"]'
  local kind name='' listed
  kind=$(field kind 'instances|images' "instances or images")
  if jq -e 'has("name")' <<<"${asked}" >/dev/null; then
    name=$(field name "${image_name}" "a machine's or an image's name")
  fi
  local -a filter=()
  [[ -z "${name}" ]] || filter=(--filter="name=${name}")
  listed=$(gcloud compute "${kind}" list --project="${project}" "${filter[@]}" \
    --format=json) ||
    failed "gcloud's list of ${kind} failed"
  jq -ce --arg kind "${kind}" '{kind: $kind, items: .}' <<<"${listed}" ||
    failed "gcloud's list of ${kind} was no JSON"
}

case ${1:-} in
-h | --help) helps ;;
image-sign) image_sign ;;
image-make) image_make ;;
image-join) image_join ;;
world-snapshot) world_snapshot ;;
carry-urls) carry_urls ;;
state) state ;;
cloud-list) cloud_list ;;
*)
  printf 'gcp-provider-act: asked as image-sign, image-make, image-join, world-snapshot, carry-urls, state or cloud-list\n' >&2
  exit 64
  ;;
esac
