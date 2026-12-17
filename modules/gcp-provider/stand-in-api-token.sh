# shellcheck shell=bash
# The program that says the agents' account's token for Compute
# Engine's API, as the check a-start-reaches-the-cloud-by-its-api has
# provider.sh ask it (api.sh's api_signs_in), where a provider that
# asks a real cloud asks a program signed in with gcloud's own login.
# It takes gcloud's own words for the agents' account alone and refuses
# any others, so a word changed there fails here. Each ask is added to
# the file $ASKED names as `token` and its words, split by tabs. It
# says the token stand-in-curl.sh takes, or $TOKEN_SAID once that's
# set, as a program that says what is no token; and while
# $TOKEN_REFUSED is set it says none and ends 1, saying on its error
# output what such a program says of a mint IAM refused, and after it
# $TOKEN_SLIPS where that's set, as one that let a token slip into its
# error. It refuses an ask left an input other than /dev/null, which
# is its caller's own.
#
#   bash stand-in-api-token.sh auth print-access-token --impersonate-service-account=NAME
set -euo pipefail

account=maker@made-up-project.iam.gserviceaccount.com
(
  IFS=$'\t'
  printf 'token\t%s\n' "$*"
) >>"${ASKED:?}"
[[ "$*" = "auth print-access-token --impersonate-service-account=${account}" ]] || {
  printf 'stand-in token: asked %s, which it never is\n' "$*" >&2
  exit 2
}
[[ /proc/self/fd/0 -ef /dev/null ]] || {
  printf 'stand-in token: asked with an input of its caller'"'"'s\n' >&2
  exit 2
}
if [[ -n "${TOKEN_REFUSED:-}" ]]; then
  printf 'minting a token for %s: status 403 PERMISSION_DENIED: stand-in refusal%s\n' "${account}" \
    "${TOKEN_SLIPS:+ ${TOKEN_SLIPS}}" >&2
  exit 1
fi
printf '%s\n' "${TOKEN_SAID-stand-in-token-of-the-agents-account}"
