# shellcheck shell=bash
# Checks what the home's builder does with a row of sites.json it can't read.
# A row of a kind the home had no word for once failed the build, and no row
# written after it showed until the record was mended by hand. So each case
# here writes a record of a good row, one bad row and a good row written
# after it, and holds that the bad row alone is left out: the two good rows
# are on the page, in llms.txt, the twin and rows.json, the page after it has
# its strip, the build ends 0, and standard error says the row, by its path or
# by its place in the file where it has none, and why, in one line. The rows
# are every way a row was found to fail the builder: no object, no path, name
# or kind, a kind of no word, on a growing row or a kept one, for the site or
# for a page of its own, pages that are no object, a page no file can be
# named, a path that leads off the sites, NaN, an infinity, a lone surrogate
# and a row nested past what a reader of rows.json takes. A page that can't
# take its strip (a folder, one that isn't UTF-8, one with nowhere for it) is
# said and passed over, its row still listed. Bad rows alone still write the
# page. A bad row a declared row stands in for gives it its place and goes
# unsaid, and a declared row that is bad itself fails the build with the
# same words, before anything is written. Only a record that holds no list of
# sites, or nests past what Python parses, stops the build, which keeps the
# last one and says why. Every case runs, so one failure names each case that
# fails.
# usage: home-builds-past-a-bad-row.sh <python> <sources>
set -euo pipefail

python=$1
sources=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A theme that is there, so standard error holds only what a case is about.
theme=$work/theme.css
printf ':root { --action: amber; --background: forest; }\n' > "$theme"
failed=0

fail() {
  echo "home-builds-past-a-bad-row: $*" >&2
  failed=1
}

tern='{"path": "tern/", "name": "Tern", "what": "A first look.", "when": "1 Dec", "kind": "mock"}'
wren='{"path": "wren/", "name": "Wren", "what": "How it went.", "when": "2 Dec", "kind": "record",'
wren+=' "strip": true}'
kinds="app, explainer, mock, proposal, record, test"
# A sound row's opening, for each case to close with what is wrong in it.
gull='{"path": "gull/", "name": "Gull", "kind": "mock"'

# Builds the home in $work/$1 from a record of Tern, the row $2 and Wren, in
# that order, beside a page of Wren's that asks a strip. What it said on
# standard output is kept in $work/$1.out and on standard error in $told. A
# build that ended other than 0, or wrote no page, fails the case here in one
# line and leaves $sound empty, since nothing more of it is worth saying.
built() {
  local ended=0 said
  mkdir -p "$work/$1/wren"
  printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/$1/wren/index.html"
  printf '{"sites": [\n%s,\n%s,\n%s\n]}\n' "$tern" "$2" "$wren" > "$work/$1/sites.json"
  "$python" "$sources/home.py" "$sources" "$work/$1" "$theme" \
    > "$work/$1.out" 2> "$work/$1.said" || ended=$?
  told=$(< "$work/$1.said")
  said=$(< "$work/$1.out")
  sound=
  if [ "$ended" != 0 ]; then
    fail "$1: the build ended $ended: ${told##*$'\n'}"
  elif [ ! -f "$work/$1/index.html" ]; then
    fail "$1: no page was written: $said"
  else
    sound=yes
  fi
}

# Holds that Tern and Wren are in every list the home built in $work/$1, and
# that Wren's page, the one after the bad row, has its strip.
rest_built() {
  local listing
  for listing in index.html llms.txt index.md rows.json; do
    if [ ! -f "$work/$1/$listing" ]; then
      fail "$1: no $listing was written"
    elif ! grep -q 'Tern' "$work/$1/$listing" || ! grep -q 'Wren' "$work/$1/$listing"; then
      fail "$1: $listing lacks a good row"
    fi
  done
  grep -q 'sites strip' "$work/$1/wren/index.html" ||
    fail "$1: the page of the row after it got no strip"
}

# Holds that the row $2, every one of which says Gull, is left out alone of
# the home built as $1, and that standard error says "home: $3: left out" and
# no more.
left_out() {
  local listing
  built "$1" "$2"
  [ -n "$sound" ] || return 0
  rest_built "$1"
  for listing in index.html llms.txt index.md rows.json; do
    if grep -qs 'Gull' "$work/$1/$listing"; then
      fail "$1: $listing lists the row"
    fi
  done
  [ "$told" = "home: $3: left out" ] || fail "$1: standard error said: $told"
}

left_out "a kind of no word" '{"path": "gull/", "name": "Gull", "kind": "tour"}' \
  "the row \"gull/\" has the kind \"tour\", which is none of $kinds"
# Kept, it is the page itself that fails to write, not the lists after it.
left_out "a kind of no word, kept" \
  '{"path": "gull/", "name": "Gull", "kind": "tour", "status": "settled"}' \
  "the row \"gull/\" has the kind \"tour\", which is none of $kinds"
left_out "a kind that is no text" '{"path": "gull/", "name": "Gull", "kind": 5}' \
  "the row \"gull/\" has the kind 5, which is none of $kinds"
left_out "no kind" '{"path": "gull/", "name": "Gull"}' 'the row "gull/" has no kind'
left_out "no name" '{"path": "gull/", "what": "Gull.", "kind": "mock"}' \
  'the row "gull/" has no name'
left_out "an empty name" '{"path": "gull/", "name": "", "what": "Gull.", "kind": "mock"}' \
  'the row "gull/" has no name'
left_out "no path" '{"name": "Gull", "kind": "mock"}' 'row 2 of sites.json has no path'
left_out "a row that is no object" '"Gull"' \
  'row 2 of sites.json is "Gull", not an object with a path, a name and a kind'
left_out "a row that is a list" '["Gull"]' \
  'row 2 of sites.json is ["Gull"], not an object with a path, a name and a kind'
# The home's own line still says a stray path, as it did before each had a line.
plain="steps of letters, digits and -._~, none starting with a dot"
left_out "a path off the sites" '{"path": "../gull/", "name": "Gull", "kind": "mock"}' \
  "row 2 of sites.json has the path \"../gull/\", no path of ours ($plain)"
grep -q "; left out '../gull/', no path of ours\$" "$work/a path off the sites.out" ||
  fail "a path off the sites: the home's own line no longer says it"

# A page's kind is read only as its strip is written, after every list, so
# the row stood in them all while the build failed and the pages after it
# went without their strips.
mkdir -p "$work/a page of no kind/gull"
printf '<!doctype html>\n<body>\n' > "$work/a page of no kind/gull/more.html"
left_out "a page of no kind" \
  "$gull, \"strip\": true, \"pages\": {\"more.html\": \"tour\"}}" \
  "the row \"gull/\" has the page \"more.html\" of the kind \"tour\", which is none of $kinds"
left_out "pages that are no object" "$gull, \"pages\": [\"more.html\"]}" \
  'the row "gull/" has the pages ["more.html"], not an object giving each page its kind'
left_out "a page no file can be named" "$gull, \"pages\": {\"a\u0000b\": \"test\"}}" \
  'the row "gull/" has the page "a\u0000b", a name no file can have'

# What Python reads and no strict reader of rows.json does, which once kept
# the whole record from being read.
for number in NaN -Infinity 1e999; do
  left_out "a row holding $number" "$gull, \"weight\": $number}" \
    "the row \"gull/\" holds NaN or an infinity, which isn't JSON"
done
left_out "a lone surrogate" "$gull, \"note\": \"\ud800\"}" \
  "the row \"gull/\" holds a lone surrogate, which isn't text"
# Deeper than the strictest reader of rows.json goes, and far deeper Python
# can't say or write the row at all.
printf -v deep '%120s' ''
left_out "a row nested past a reader's depth" "$gull, \"note\": ${deep// /[}${deep// /]}}" \
  'row 2 of sites.json nests past 100 levels, deeper than a strict reader of rows.json takes'

# Holds that the row $2, which asks a strip of a page that can't take one, is
# listed in the home built as $1 with the rest, and that standard error says
# "home: the strip of $3 wasn't written: $4" and no more.
unstripped() {
  built "$1" "$2"
  [ -n "$sound" ] || return 0
  rest_built "$1"
  grep -q 'Gull' "$work/$1/rows.json" || fail "$1: the row was left out of rows.json"
  [ "$told" = "home: the strip of $3 wasn't written: $4" ] ||
    fail "$1: standard error said: $told"
}

mkdir -p "$work/a folder named without its slash/gull"
unstripped "a folder named without its slash" \
  '{"path": "gull", "name": "Gull", "kind": "mock", "strip": true}' \
  '"gull"' "it can't be read or written (Is a directory)"
mkdir -p "$work/a page that isn't UTF-8/gull"
printf '<!doctype html>\n<body>\n\xff\n' > "$work/a page that isn't UTF-8/gull/index.html"
unstripped "a page that isn't UTF-8" "$gull, \"strip\": true}" \
  '"gull/index.html"' "it isn't UTF-8"
mkdir -p "$work/a page with nowhere for a strip/gull"
printf '<!doctype html>\n<body class="wide">\n' \
  > "$work/a page with nowhere for a strip/gull/index.html"
unstripped "a page with nowhere for a strip" "$gull, \"strip\": true}" \
  '"gull/index.html"' \
  "it has no skip link and no <body> on a line of its own for one to follow"

# Bad rows alone still write the page, with no bed on it, and every list.
mkdir -p "$work/only"
echo '{"sites": ["Gull", {"path": "gull/", "name": "Gull", "kind": "tour"}]}' \
  > "$work/only/sites.json"
only=0
"$python" "$sources/home.py" "$sources" "$work/only" "$theme" > "$work/only.out" \
  2> "$work/only.said" || only=$?
page=$work/only/index.html
said=$(< "$work/only.out")
told=$(grep -c ': left out$' "$work/only.said") || true
if [ "$only" != 0 ]; then
  fail "bad rows alone: the build ended $only"
elif [ ! -f "$page" ]; then
  fail "bad rows alone: no page was written: $said"
elif ! grep -q '0 growing' "$page" || grep -q 'class="bed"' "$page"; then
  fail "bad rows alone: the page isn't the home with nothing on it"
elif [ ! -f "$work/only/llms.txt" ] || [ ! -f "$work/only/rows.json" ]; then
  fail "bad rows alone: the page was written without its lists"
elif [ "$told" != 2 ]; then
  fail "bad rows alone: $told of the two rows were said"
fi

# A recorded row a declared row stands in for is never read, only its place
# taken, so what is wrong in it stops nothing and is no one's to be told.
mkdir -p "$work/stood in"
printf '{"sites": [%s, {"path": "./grove/", "kind": "tour"}, %s]}\n' "$tern" "$wren" \
  > "$work/stood in/sites.json"
echo '{"sites": [{"path": "grove/", "name": "The grove", "kind": "app", "when": "live"}]}' \
  > "$work/declared.json"
stood=0
"$python" "$sources/home.py" "$sources" "$work/stood in" "$theme" "$work/declared.json" \
  > "$work/stood in.out" 2> "$work/stood in.said" || stood=$?
said=$(< "$work/stood in.out")
told=$(< "$work/stood in.said")
listed=$(grep -so '^- \[[^]]*\]' "$work/stood in/llms.txt" | tr '\n' ' ') || true
if [ "$stood" != 0 ]; then
  fail "a bad row a declared row stands in for: the build ended $stood: ${told##*$'\n'}"
elif [ ! -f "$work/stood in/llms.txt" ]; then
  fail "a bad row a declared row stands in for: nothing was built: $said"
elif [ "$listed" != "- [Tern] - [The grove] - [Wren] " ]; then
  fail "a bad row a declared row stands in for: the declared row isn't in its place: $listed"
elif [ -n "$told" ]; then
  fail "a bad row a declared row stands in for: standard error said: $told"
fi

# A declared row is Nix's own, so one the home can't list is the build's
# fault rather than a row to leave out: it fails before anything is written,
# saying which row and why.
mkdir -p "$work/declared wrong"
echo '{"sites": [{"path": "grove/", "name": "The grove", "kind": "tour"}]}' > "$work/wrong.json"
wrong=0
"$python" "$sources/home.py" "$sources" "$work/declared wrong" "$theme" "$work/wrong.json" \
  > /dev/null 2> "$work/wrong.said" || wrong=$?
told=$(tail -n 1 "$work/wrong.said")
written=$(ls -A "$work/declared wrong")
want="the declared rows can't be listed: the row \"grove/\" has the kind \"tour\", which is"
if [ "$wrong" = 0 ]; then
  fail "a declared row of no kind: the build went on"
elif [[ $told != *"$want none of $kinds" ]]; then
  fail "a declared row of no kind: it failed saying: $told"
elif [ -n "$written" ]; then
  fail "a declared row of no kind: it failed after writing $written"
fi

# Holds that the record $2 is no row's fault: the build of $1 ends 0, writes
# nothing, and says why in the words a record that can't be read always had,
# with $3 as the reason where the reason is the builder's own to word.
unread() {
  local ended=0 said why
  mkdir -p "$work/$1"
  printf '%s\n' "$2" > "$work/$1/sites.json"
  said=$("$python" "$sources/home.py" "$sources" "$work/$1" "$theme" 2> "$work/$1.said") ||
    ended=$?
  why=${said#*\(}
  why=${why%\)*}
  if [ "$ended" != 0 ]; then
    told=$(tail -n 1 "$work/$1.said")
    fail "$1: the build ended $ended: ${told:0:120}"
  elif [ -e "$work/$1/index.html" ]; then
    fail "$1: a page was written: $said"
  elif [[ $said != "home: sites.json can't be read ("*"), so the last build stays" ]]; then
    fail "$1: it said: ${said:0:200}"
  elif [ -n "${3:-}" ] && [ "$why" != "$3" ]; then
    fail "$1: its reason was: ${why:0:200}"
  fi
}

unread "sites that are no list" '{"sites": {"gull/": {"name": "Gull", "kind": "mock"}}}' \
  "it holds no list of sites"
unread "sites that are an empty object" '{"sites": {}}' "it holds no list of sites"
unread "a record that is a list" '[{"path": "gull/", "name": "Gull", "kind": "mock"}]' \
  "it holds no list of sites"
# Past what Python's parser walks, which no row can be judged before.
deepest=$("$python" -c 'print("[" * 300000 + "]" * 300000)')
unread "a record nested past what Python parses" "{\"sites\": $deepest}"

exit "$failed"
