# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-provider-act-does-only-what-its-ask-names: gcp-provider-act
# (acts.sh), with gcloud and gcp-image stand-ins that write down what
# they are asked.
#
# - image-sign hands gcp-image's sign the sha256 and md5 of the hashes
#   the ask names by their store path, as a hashes folder, the images
#   bucket and the account, and answers the one URL; image-make hands
#   its make the same with the project, family, labels, landed commit
#   and checkout and the machine's git, logs to made.jsonl and leaves
#   images.jsonl as it was, and answers the image and its id.
# - The hashes are read from the signers' bucket alone, as the account,
#   by the real Nix, and only a path one of the machine's signers
#   signed: one unsigned, signed by another key, signed by another key
#   under a signer's name, named by its content, whose bytes are not
#   the ones signed, laid under another path's name, or that the bucket
#   doesn't hold is refused, ending 1, with gcp-image never asked; so
#   are signed hashes that name another image, name none, or hold a
#   hash of another shape or a link. A bucket that can't be read ends
#   69. An ask that says its own sha256 and md5 is refused.
# - An ask of another shape, a key it doesn't name, a name off the
#   prefix, hashes that are no store path of an image's, no JSON or
#   past 64 KiB is refused, ending 1, before the cloud or gcp-image is
#   asked, and the refusal never says the value back. A make gcp-image
#   fails ends 69.
# - image-join appends the made log's own line, only for an image make
#   logged good by that id with a landed commit, only to the list as
#   its asker read it, and once; it answers the list's new sha256.
# - world-snapshot lays NAME ID on one line, only over the file as its
#   asker read it.
# - carry-urls signs only objects under the machine's folder of the
#   carry bucket, a PUT for two hours and a GET for six, 1 to 100 of
#   them, one gcloud call.
# - state reads images.jsonl, made.jsonl, the snapshot, stops and
#   openings by name, each with its sha256 and size, and no other file.
# - cloud-list reads the project's instances or images, by a name.
# - Every gcloud acts as the account, and from the told token when one
#   is told.
#
#   bash a-provider-act-does-only-what-its-ask-names.sh ACT SIGNER
#
# SIGNER is the public half of the one key the act is built to take
# hashes by, as Nix writes one.
set -euo pipefail

act=$1
signer=$2
# Nix makes no store under a folder reached through a link.
work=$(realpath "$(mktemp -d)")
export ASKED=${work}/asked HOME=${work}/home STAND_IN_GCP_IMAGE=${work}/gcp-image.sh
# The signers' bucket, as files: what gcloud's cat reads.
export STAND_IN_BUCKET=${work}/bucket STAND_IN_CAT=good
export XDG_STATE_HOME=${work}/xdg
# The state folder and data disk the check's act is built on.
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
export PATH=${work}/bin:${PATH} STAND_IN_MAKE=good
mkdir -p "${work}/bin" "${HOME}" "${state}"
touch "${ASKED}"

# gcloud: writes down its words and the account it acts as, and answers
# a sign-url with a URL of each object and a list with one item.
# A build's sandbox has no /usr/bin/env, so it's run by this bash.
printf '#!%s\n' "${BASH}" >"${work}/bin/gcloud"
cat >>"${work}/bin/gcloud" <<'EOF'
printf 'gcloud %s | as=%s token=%s project=%s\n' "$*" \
  "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT-}" "${CLOUDSDK_AUTH_ACCESS_TOKEN_FILE-}" \
  "${CLOUDSDK_CORE_PROJECT-}" >>"${ASKED}"
case "$1 $2" in
"storage sign-url")
  shift 2
  printf '['
  first=1
  for word in "$@"; do
    [[ "${word}" == gs://* ]] || continue
    ((first)) || printf ','
    first=0
    path=${word#gs://}
    printf '{"resource":"%s","signed_url":"https://storage.googleapis.com/%s?X-Goog-Signature=s"}' \
      "${word}" "${path}"
  done
  printf ']\n'
  ;;
"storage cat")
  [[ ${STAND_IN_CAT} == good ]] || {
    printf 'ERROR: (gcloud.storage.cat) HTTPError 503: the service is not there\n' >&2
    exit 1
  }
  object=${!#}
  [[ ${object} == gs://made-signed/* ]] || exit 2
  if [[ -f ${STAND_IN_BUCKET}/${object#gs://made-signed/} ]]; then
    cat "${STAND_IN_BUCKET}/${object#gs://made-signed/}"
  else
    printf 'ERROR: (gcloud.storage.cat) The following URLs matched no objects or files:\n%s\n' \
      "${object}" >&2
    exit 1
  fi
  ;;
"compute instances" | "compute images") printf '[{"name":"listed"}]\n' ;;
*) exit 2 ;;
esac
EOF
chmod +x "${work}/bin/gcloud"

# gcp-image: writes down its words and the hashes folder it was given,
# signs with a URL, and makes as STAND_IN_MAKE says: logged good, or
# failed with nothing logged.
cat >"${STAND_IN_GCP_IMAGE}" <<'EOF'
printf 'gcp-image-words %s\n' "$*" >>"${ASKED}"
printf 'gcp-image-git %s\n' "${GCP_IMAGE_GIT-unset}" >>"${ASKED}"
printf 'gcp-image-walker %s\n' "${GCP_PROVIDER_ACT_WALKER-unset}" >>"${ASKED}"
verb=$1
shift
hashes='' log='' landed='' name=''
while (($#)); do
  case $1 in
  --hashes) hashes=$2; shift 2 ;;
  --log) log=$2; shift 2 ;;
  --landed) landed=$2; shift 2 ;;
  --*) shift 2 ;;
  *) name=$1; shift ;;
  esac
done
printf 'gcp-image %s %s | sha256=%s md5=%s as=%s\n' "${verb}" "${*:-}" \
  "$(<"${hashes}/sha256")" "$(<"${hashes}/md5")" \
  "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT-}" >>"${ASKED}"
case ${verb} in
sign) printf 'https://storage.googleapis.com/made-images/%s.tar.gz?X-Goog-Signature=s\n' "${name}" ;;
make)
  [[ ${STAND_IN_MAKE} == good ]] || exit 1
  printf '{"at":1,"image":"%s","md5":"m","generation":"7","id":"4242","refused":null,"landed":"%s"}\n' \
    "${name}" "${landed}" >>"${log}"
  ;;
esac
EOF

fail() {
  printf 'a-provider-act-does-only-what-its-ask-names: %s\n--- asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

said=${work}/said
told=${work}/told
# Asks the act as $1 with input $2, keeping its output in said and its
# error output in told, and says how it ended.
ask() {
  local ended=0
  printf '%s' "$2" | "${act}" "$1" >"${said}" 2>"${told}" || ended=$?
  printf '%s' "${ended}"
}
asked_nothing() {
  [[ ! -s "${ASKED}" ]] || fail "$1 asked gcloud or gcp-image"
}
refused() {
  : >"${ASKED}"
  local ended
  ended=$(ask "$1" "$2")
  [[ ${ended} == 1 ]] || fail "$1 $2 ended ${ended}, not refused"
  grep -q '^gcp-provider-act: ' "${told}" || fail "$1 $2 said no cause"
  if [[ -n "${3-}" ]] && grep -qF -- "$3" "${told}"; then
    fail "$1 said back the value it refused, $3"
  fi
  asked_nothing "$1 $2"
}

# Refused as `refused` is, but once the signers' bucket was read: the
# cloud is asked for the hashes and gcp-image for nothing.
unvouched() {
  : >"${ASKED}"
  local ended
  ended=$(ask "$1" "$2")
  [[ ${ended} == 1 ]] || fail "$3: $1 ended ${ended}, not refused: $(<"${told}")"
  grep -q '^gcp-provider-act: ' "${told}" || fail "$3: $1 said no cause"
  if grep -q '^gcp-image' "${ASKED}"; then fail "$3: $1 asked gcp-image all the same"; fi
  grep -q '^gcloud storage cat gs://made-signed/' "${ASKED}" ||
    fail "$3: $1 was refused before the signers' bucket was read"
}

name=made-gcp-machine-node-0123456789ab
sha=$(printf 'a%.0s' {1..64})
md5=1B2M2Y8AsgTpgAmY7PhCfg==
landed=$(printf '1%.0s' {1..40})

# The signers' bucket, laid by the real Nix as a signer's put leaves it.
# This check's Nix reads no settings but its own, as the act's does.
mkdir -p "${work}/conf"
run=(env "NIX_CONF_DIR=${work}/conf" NIX_USER_CONF_FILES= NIX_CONFIG= "NIX_REMOTE=${work}/built"
  nix --extra-experimental-features nix-command)
# The signer's secret half: the 32 bytes below and its public half, as
# Nix writes a key. It is no secret, and signs nothing but this check's
# folders.
{
  printf "a key the act's check alone uses"
  printf '%s' "${signer#*:}" | base64 -d
} | base64 -w0 >"${work}/signer.half"
printf '%s:%s\n' "${signer%%:*}" "$(<"${work}/signer.half")" >"${work}/signer"
[[ $("${run[@]}" key convert-secret-to-public <"${work}/signer") == "${signer}" ]] ||
  fail "the check's key is not the one the act is built to take hashes by"
# Another machine's key, and another key under the signer's name.
"${run[@]}" key generate-secret --key-name stranger-1 >"${work}/stranger"
"${run[@]}" key generate-secret --key-name "${signer%%:*}" >"${work}/forger"

# lays NAME SHA256 MD5 [KEY]: a hashes folder of those three, put in
# the bucket as a path named by what made it, signed by KEY where one
# is given; its store path is in `laid` and its narinfo's file in `said_in`.
laid='' said_in=''
lays() {
  local folder
  folder=$(mktemp -d "${work}/folder.XXXXXX")
  printf '%s\n' "$1" >"${folder}/name"
  printf '%s\n' "$2" >"${folder}/sha256"
  printf '%s\n' "$3" >"${folder}/md5"
  puts "${folder}" "${4-}"
}
# puts FOLDER [KEY]: that folder, as lays puts one.
puts() {
  local hash
  laid=$("${run[@]}" store add-path --name made-gcp-machine-node-hashes "$1") ||
    fail "the real Nix added no folder"
  "${run[@]}" copy --to "file://${STAND_IN_BUCKET}?compression=xz" "${laid}" 2>"${work}/nix.err" ||
    fail "the real Nix laid no cache: $(<"${work}/nix.err")"
  hash=${laid#/nix/store/}
  said_in=${STAND_IN_BUCKET}/${hash%%-*}.narinfo
  # Added here it is named by its content, which needs no signature:
  # laid as one named by what made it, a key must vouch for it.
  grep -v -e '^CA:' -e '^Sig:' "${said_in}" >"${work}/unvouched"
  mv "${work}/unvouched" "${said_in}"
  [[ -z "${2-}" ]] || "${run[@]}" store sign --store "file://${STAND_IN_BUCKET}" \
    -k "${work}/$2" "${laid}" 2>"${work}/nix.err" ||
    fail "the real Nix signed nothing: $(<"${work}/nix.err")"
}
sign_ask() { printf '{"name":"%s","hashes":"%s"}' "$1" "$2"; }

lays "${name}" "${sha}" "${md5}" signer
hashes=${laid}

# Help, and no verb.
{ [[ $(ask --help '') == 0 ]] && grep -q USAGE "${said}"; } || fail "its help didn't say its usage"
[[ $(ask '' '') == 64 ]] || fail "no verb didn't end 64"
[[ $(ask images.jsonl '') == 64 ]] || fail "a verb it doesn't hold didn't end 64"

# image-sign.
: >"${ASKED}"
[[ $(ask image-sign "$(sign_ask "${name}" "${hashes}")") == 0 ]] ||
  fail "a good image-sign failed: $(<"${told}")"
[[ $(jq -r .url "${said}") == "https://storage.googleapis.com/made-images/${name}.tar.gz?X-Goog-Signature=s" ]] ||
  fail "image-sign answered $(<"${said}"), not the URL"
grep -qE "^gcp-image-words sign --hashes [^ ]+ --bucket made-images --account made-agents@made-up-project\.iam\.gserviceaccount\.com ${name}\$" "${ASKED}" ||
  fail "image-sign asked gcp-image other than sign on the images bucket and the account"
grep -qF "sha256=${sha} md5=${md5} as=made-agents@made-up-project.iam.gserviceaccount.com" "${ASKED}" ||
  fail "image-sign's hashes folder held other than the signed path's, or acted as no account"
# The hashes came from the signers' bucket, read as the account, the
# narinfo and then the nar it names, and from nowhere else.
{
  [[ $(grep -c '^gcloud storage cat ' "${ASKED}") == 2 ]] &&
    grep -qE "^gcloud storage cat gs://made-signed/[0-9a-z]{32}\.narinfo \| as=made-agents@made-up-project\.iam\.gserviceaccount\.com " "${ASKED}" &&
    grep -qE "^gcloud storage cat gs://made-signed/nar/[0-9a-z]{52}\.nar\.xz \| as=made-agents@" "${ASKED}"
} || fail "image-sign read the hashes other than as the account, from the signers' bucket alone"

# An ask's own word on what the tarball hashes to is no ask this takes.
refused image-sign "{\"name\":\"${name}\",\"sha256\":\"${sha}\",\"md5\":\"${md5}\"}"
refused image-sign "{\"name\":\"${name}\",\"hashes\":\"${hashes}\",\"sha256\":\"${sha}\"}"
refused image-sign "$(sign_ask other-image-0123 "${hashes}")" other-image-0123
refused image-sign "{\"name\":\"${name}\",\"hashes\":\"${hashes}\",\"bucket\":\"x\"}"
refused image-sign "{\"name\":\"${name}\",\"hashes\":1}"
refused image-sign "$(sign_ask "${name}; rm -rf /" "${hashes}")" 'rm -rf'
# Hashes that are no store path of a node image's hashes: a folder
# elsewhere, one that climbs, a path of another name, a hash part Nix
# writes none of, and words a shell would read.
refused image-sign "$(sign_ask "${name}" "${work}/folder")" "${work}/folder"
refused image-sign "$(sign_ask "${name}" "${hashes}/../../../etc")" /etc
refused image-sign "$(sign_ask "${name}" "${hashes%-made-gcp-machine-node-hashes}-other-hashes")" other-hashes
refused image-sign "$(sign_ask "${name}" "${hashes%hashes}hashes-too")" hashes-too
refused image-sign "$(sign_ask "${name}" "/nix/store/$(printf 'e%.0s' {1..32})-made-gcp-machine-node-hashes")"
refused image-sign "$(sign_ask "${name}" "/nix/store/\$(touch x)-made-gcp-machine-node-hashes")" 'touch x'

# Hashes no signer of the machine's vouches for, each a folder of its
# own so each is a path of its own.
lays "${name}" "$(printf 'b%.0s' {1..64})" "${md5}"
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "hashes nobody signed"
lays "${name}" "$(printf 'c%.0s' {1..64})" "${md5}" stranger
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "hashes another key signed"
lays "${name}" "$(printf 'd%.0s' {1..64})" "${md5}" forger
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "hashes another key signed under the signer's name"
# Named by its content, which Nix takes with no signature.
lays "${name}" "$(printf 'e%.0s' {1..64})" "${md5}"
printf 'CA: fixed:r:%s\n' "$(sed -n 's/^NarHash: //p' "${said_in}")" >>"${said_in}"
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "hashes named by their content"
# Signed, and then its nar is another folder's: not the bytes signed.
lays "${name}" "$(printf 'f%.0s' {1..64})" "${md5}" signer
swapped=${laid} swapped_in=${said_in}
lays "${name}" "$(printf '0%.0s' {1..64})" "${md5}"
cp -f "${STAND_IN_BUCKET}/$(sed -n 's/^URL: //p' "${said_in}")" \
  "${STAND_IN_BUCKET}/$(sed -n 's/^URL: //p' "${swapped_in}")"
unvouched image-sign "$(sign_ask "${name}" "${swapped}")" "hashes whose bytes are not the ones signed"
# The signed hashes' narinfo, laid where another path's would lie.
other_in=${said_in} other=${laid}
cp -f "${STAND_IN_BUCKET}/${hashes:11:32}.narinfo" "${other_in}"
unvouched image-sign "$(sign_ask "${name}" "${other}")" "signed hashes laid under another path's name"
# A path the bucket doesn't hold: no signer has put it.
rm -f "${other_in}"
unvouched image-sign "$(sign_ask "${name}" "${other}")" "hashes the bucket doesn't hold"
# Signed by the signer, and not this image's, no image's, or no hashes.
lays made-gcp-machine-node-another "${sha}" "${md5}" signer
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "another image's signed hashes"
lays "${name}" "ZZ${sha:2}" "${md5}" signer
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "signed hashes whose sha256 is none"
lays "${name}" "${sha}" 'no md5' signer
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "signed hashes whose md5 is none"
folder=$(mktemp -d "${work}/folder.XXXXXX")
printf '%s\n' "${sha}" >"${folder}/sha256"
printf '%s\n' "${md5}" >"${folder}/md5"
puts "${folder}" signer
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "signed hashes that name no image"
printf '%s\n' "${name}" >"${folder}/name"
rm "${folder}/sha256"
ln -s md5 "${folder}/sha256"
puts "${folder}" signer
unvouched image-sign "$(sign_ask "${name}" "${laid}")" "signed hashes whose sha256 is a link"
# A bucket that can't be read is the cloud's failure, not a refusal.
: >"${ASKED}"
STAND_IN_CAT=failed
[[ $(ask image-sign "$(sign_ask "${name}" "${hashes}")") == 69 ]] ||
  fail "a signers' bucket that couldn't be read didn't end 69"
if grep -q '^gcp-image' "${ASKED}"; then fail "gcp-image was asked with the signers' bucket unread"; fi
STAND_IN_CAT=good
refused image-sign 'not json'
refused image-sign '["a"]'
refused image-sign "{\"name\":\"${name}\",\"pad\":\"$(head -c 70000 /dev/zero | tr '\0' a)\"}"

# image-make: logs to made.jsonl and leaves the list alone.
printf '%s\n' '{"image":"made-gcp-machine-node-old","id":"1","refused":null,"landed":"x"}' \
  >"${state}/images.jsonl"
list_before=$(sha256sum "${state}/images.jsonl" | cut -d' ' -f1)
: >"${ASKED}"
make_ask="{\"name\":\"${name}\",\"hashes\":\"${hashes}\",\"landed\":\"${landed}\"}"
[[ $(ask image-make "${make_ask}") == 0 ]] || fail "a good image-make failed: $(<"${told}")"
[[ $(jq -c . "${said}") == "{\"image\":\"${name}\",\"id\":\"4242\"}" ]] ||
  fail "image-make answered $(<"${said}"), not the image and its id"
{
  grep -qF "gcp-image-words make --hashes" "${ASKED}" &&
    grep -qF -- "--bucket made-images --project made-up-project --family made-family --labels made=up --log ${state}/made.jsonl --landed ${landed} --checkout /made/checkout ${name}" "${ASKED}"
} ||
  fail "image-make asked gcp-image other than make with its settings and the made log"
grep -qF "gcp-image make  | sha256=${sha} md5=${md5} as=" "${ASKED}" ||
  fail "image-make's hashes folder held other than the signed path's"
# The machine's git, never one its asker's surroundings name.
grep -qx 'gcp-image-git /made/git' "${ASKED}" ||
  fail "image-make didn't hand gcp-image the machine's git: $(grep gcp-image-git "${ASKED}")"
grep -qx 'gcp-image-walker unset' "${ASKED}" ||
  fail "an image-make that named no machine to walk main on handed its git one"
# A machine of the machine's own prefix to walk main on is handed to
# its git; any other name is refused before gcp-image is asked.
: >"${ASKED}"
lays made-gcp-machine-node-walked "${sha}" "${md5}" signer
walked_ask="{\"name\":\"made-gcp-machine-node-walked\",\"hashes\":\"${laid}\",\"landed\":\"${landed}\""
[[ $(ask image-make "${walked_ask},\"walker\":\"made-gcp-machine-room1\"}") == 0 ]] ||
  fail "an image-make naming a machine to walk main on failed: $(<"${told}")"
grep -qx 'gcp-image-walker made-gcp-machine-room1' "${ASKED}" ||
  fail "image-make didn't hand its git the machine to walk main on"
refused image-make "${walked_ask},\"walker\":\"someone-elses-room\"}" someone-elses-room
refused image-make "${walked_ask},\"walker\":\"made-gcp-machine-a b\"}" 'a b'
refused image-make "${walked_ask},\"walker\":\"made-gcp-machine-\$(id)\"}" "\$(id)"
asked_nothing "a refused walker"
[[ $(sha256sum "${state}/images.jsonl" | cut -d' ' -f1) == "${list_before}" ]] ||
  fail "image-make changed the list makes boot by"
refused image-make "{\"name\":\"${name}\",\"hashes\":\"${hashes}\",\"landed\":\"main\"}" main
refused image-make "{\"name\":\"${name}\",\"sha256\":\"${sha}\",\"md5\":\"${md5}\",\"landed\":\"${landed}\"}"
# A make is held to the signers as a sign is.
lays "${name}" "$(printf '9%.0s' {1..64})" "${md5}" stranger
unvouched image-make "{\"name\":\"${name}\",\"hashes\":\"${laid}\",\"landed\":\"${landed}\"}" \
  "a make by hashes another key signed"
[[ $(sha256sum "${state}/images.jsonl" | cut -d' ' -f1) == "${list_before}" ]] ||
  fail "a refused image-make changed the list makes boot by"
STAND_IN_MAKE=failed
[[ $(ask image-make "${make_ask}") == 69 ]] || fail "a make gcp-image failed didn't end 69"
STAND_IN_MAKE=good

# image-join.
join_ask() { printf '{"image":"%s","id":"%s","list":"%s"}' "$1" "$2" "$3"; }
refused image-join "$(join_ask "${name}" 4242 "${sha}")"
[[ $(sha256sum "${state}/images.jsonl" | cut -d' ' -f1) == "${list_before}" ]] ||
  fail "an image-join over a list its asker hadn't read changed it"
refused image-join "$(join_ask "${name}" 4243 "${list_before}")"
refused image-join "$(join_ask made-gcp-machine-node-never 4242 "${list_before}")"
printf '%s\n' '{"image":"made-gcp-machine-node-refused","id":"5","refused":"proof","landed":"1111111111111111111111111111111111111111"}' \
  '{"image":"made-gcp-machine-node-unlanded","id":"6","refused":null}' >>"${state}/made.jsonl"
refused image-join "$(join_ask made-gcp-machine-node-refused 5 "${list_before}")"
refused image-join "$(join_ask made-gcp-machine-node-unlanded 6 "${list_before}")"
refused image-join "{\"image\":\"${name}\",\"id\":\"4242\",\"list\":\"${list_before}\",\"line\":\"{}\"}"
[[ $(ask image-join "$(join_ask "${name}" 4242 "${list_before}")") == 0 ]] ||
  fail "a good image-join failed: $(<"${told}")"
[[ $(tail -n 1 "${state}/images.jsonl") == "$(grep -F "\"image\":\"${name}\"" "${state}/made.jsonl")" ]] ||
  fail "image-join appended other than the made log's own line"
[[ $(wc -l <"${state}/images.jsonl") == 2 ]] || fail "image-join appended other than one line"
list_after=$(sha256sum "${state}/images.jsonl" | cut -d' ' -f1)
[[ $(jq -r .sha256 "${said}") == "${list_after}" ]] || fail "image-join answered another sha256"
refused image-join "$(join_ask "${name}" 4242 "${list_after}")"
asked_nothing image-join

# world-snapshot.
snapshot_ask() { printf '{"name":"%s","id":"%s","was":"%s"}' "$1" "$2" "$3"; }
refused world-snapshot "$(snapshot_ask world-2 99 "${sha}")"
[[ $(ask world-snapshot "$(snapshot_ask world-1 98 none)") == 0 ]] ||
  fail "a first world-snapshot failed: $(<"${told}")"
[[ $(<"${state}/world-snapshot") == "world-1 98" ]] || fail "world-snapshot laid other than NAME ID"
was=$(sha256sum "${state}/world-snapshot" | cut -d' ' -f1)
[[ $(jq -r .sha256 "${said}") == "${was}" ]] || fail "world-snapshot answered another sha256"
refused world-snapshot "$(snapshot_ask world-2 99 none)"
refused world-snapshot "$(snapshot_ask 'world 2' 99 "${was}")"
[[ $(ask world-snapshot "$(snapshot_ask world-2 99 "${was}")") == 0 ]] ||
  fail "a world-snapshot over the file as read failed"
[[ $(wc -l <"${state}/world-snapshot") == 1 && $(<"${state}/world-snapshot") == "world-2 99" ]] ||
  fail "world-snapshot left other than one line"

# carry-urls.
: >"${ASKED}"
[[ $(ask carry-urls '{"verb":"PUT","objects":["sys/a.nar","sys/env"]}') == 0 ]] ||
  fail "a good carry PUT failed: $(<"${told}")"
[[ $(jq -c '[.urls[].object]' "${said}") == '["sys/a.nar","sys/env"]' ]] ||
  fail "carry-urls answered $(<"${said}"), not a URL for each object"
{
  [[ $(grep -c '^gcloud storage sign-url' "${ASKED}") == 1 ]] &&
    grep -qF 'gcloud storage sign-url gs://made-carry/sys/a.nar gs://made-carry/sys/env --http-verb=PUT --duration=2h --format=json | as=made-agents@made-up-project.iam.gserviceaccount.com' "${ASKED}"
} ||
  fail "carry-urls asked gcloud other than one PUT of two hours as the account"
: >"${ASKED}"
{
  [[ $(ask carry-urls '{"verb":"GET","objects":["sys/a.nar"]}') == 0 ]] &&
    grep -qF -- '--http-verb=GET --duration=6h' "${ASKED}"
} || fail "a carry GET wasn't of six hours"
refused carry-urls '{"verb":"DELETE","objects":["sys/a"]}'
refused carry-urls '{"verb":"PUT","objects":[]}'
refused carry-urls '{"verb":"PUT","objects":["gs://made-images/x"]}'
refused carry-urls '{"verb":"PUT","objects":["../made-images/x"]}'
refused carry-urls '{"verb":"PUT","objects":["sys/a/../../x"]}'
refused carry-urls '{"verb":"PUT","objects":["sys/a//x"]}'
refused carry-urls '{"verb":"PUT","objects":["sys/a b"]}'
refused carry-urls '{"verb":"PUT","objects":["sys/ok",1]}'
refused carry-urls '{"verb":"PUT","objects":["sys/ok\ngs://made-images/x"]}'
# Each object lies under the folder the machine gives (sys/), so one
# asker's ask reaches no other's carried objects.
refused carry-urls '{"verb":"GET","objects":["sys/a.nar","others/a.nar"]}' others/a.nar
refused carry-urls '{"verb":"GET","objects":["sysx/a.nar"]}' sysx/a.nar
refused carry-urls "{\"verb\":\"PUT\",\"objects\":$(jq -cn '[range(101) | "sys/o\(.)"]')}"

# state.
printf 'a stop\n' >"${state}/stops"
mkdir -p "${state}/places/made-x" "${state}/ssh"
printf 'a private key\n' >"${state}/places/made-x/key"
[[ $(ask state '{"files":["images.jsonl","stops","openings"]}') == 0 ]] ||
  fail "a good state failed: $(<"${told}")"
jq -e --arg sha "${list_after}" --rawfile text "${state}/images.jsonl" \
  '.["images.jsonl"] == {sha256: $sha, bytes: ($text | length), text: $text}
    and .stops.text == "a stop\n" and .openings == {sha256: "none", bytes: 0, text: ""}' \
  "${said}" >/dev/null || fail "state answered $(<"${said}")"
[[ $(ask state '{"files":["snapshot"],"last":3}') == 0 ]] &&
  [[ $(jq -r .snapshot.text "${said}") == "99" ]] || fail "state's last didn't give the file's last bytes"
for file in places/made-x/key ssh ../stops tunnels images.lock /etc/passwd; do
  refused state "{\"files\":[\"${file}\"]}"
done
grep -qF 'a private key' "${said}" "${told}" && fail "state said a place's key"
refused state '{"files":["stops"],"last":0}'
refused state '{"files":["stops","openings"],"last":150000}'
refused state '{"files":[]}'
refused state '{"files":["stops",1]}'
refused state '{"files":["stops\nplaces/made-x/key"]}'

# cloud-list.
: >"${ASKED}"
[[ $(ask cloud-list '{"kind":"images","name":"made-gcp-machine-node-x"}') == 0 ]] ||
  fail "a good cloud-list failed: $(<"${told}")"
[[ $(jq -c . "${said}") == '{"kind":"images","items":[{"name":"listed"}]}' ]] ||
  fail "cloud-list answered $(<"${said}")"
grep -qF 'gcloud compute images list --project=made-up-project --filter=name=made-gcp-machine-node-x --format=json | as=made-agents@made-up-project.iam.gserviceaccount.com' \
  "${ASKED}" || fail "cloud-list asked gcloud other than a list of the project's images"
refused cloud-list '{"kind":"buckets"}'
refused cloud-list '{"kind":"instances","name":"a,b"}'

# A told token is what gcloud starts from.
: >"${ASKED}"
printf 'a token\n' >"${work}/token"
GCP_PROVIDER_ACT_TOKEN=${work}/token ask cloud-list '{"kind":"instances"}' >/dev/null
grep -qF "token=${work}/token project=made-up-project" "${ASKED}" ||
  fail "a told token wasn't the file gcloud starts from"
