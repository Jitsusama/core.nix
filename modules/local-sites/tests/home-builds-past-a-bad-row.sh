# shellcheck shell=bash
# Checks what the home's builder does with a row of sites.json it can't read.
# A row of a kind the home had no word for once failed the build, and no row
# written after it showed until the record was mended by hand. So each case
# here writes a record of a good row, one bad row and a good row written
# after it, and holds that the bad row alone is left out: the two good rows
# are on the page, in llms.txt, the twin and rows.json, the page after it has
# its strip, the build ends 0, standard error says the row, by its path or
# by its place in the file where it has none, and why, in one line, and the
# home's own line counts it. The rows are every way a row was found to fail
# the builder: no object, no path, name or kind, a kind of no word, on a
# growing row or a kept one, for the site or for a page of its own, a kind
# that is no text, pages that are anything but an object or null, a page no
# file can be named, a page that is a file of the home's own, judged as the
# very file its strip would be written to, a path that leads off the sites,
# NaN, an infinity, a lone surrogate and a row nested past what a reader of
# rows.json takes, one level past the deepest that still builds. What a line
# quotes of a row has each character that could move, break or turn the line
# written as its escape, and is cut after sixty characters as written,
# between them. A page that can't take its strip (a folder, one that isn't
# UTF-8, one with nowhere for it) is said and passed over, its row still
# listed. A record whose rows are all bad, or that can't be opened, a pipe
# among them, keeps the last build where one stands, says so in one line and
# ends by the code the builder keeps for what sessions write; where no home
# is built yet it builds one of what it can read, says that instead and ends
# by the same code; and one with no rows builds the home with nothing on it.
# A bad row a declared row stands in for gives it its place and goes unsaid,
# and a declared row that is bad itself fails the build with the same words,
# before anything is written, but for one a link in the sites' folder leads
# to a file of the home's own, which is listed, named with the link and
# given no strip, the build ending by that code. A record that holds no list
# of sites, or nests past what Python parses, keeps the last build, says why
# and ends 0, over a home already built. What stands in the way of a file of
# the home's own in the sites' folder (a folder of its name, a link to a
# declared site's page) is said in one line, in the home's own words, and
# passed over, the rest of the home written and the build ending by that
# code, its last line saying that what was passed over stays so and what
# builds it again; a file there that is no UTF-8 is written over, and a copy
# another build is writing is no file of this one's. A declared row's fault
# ends the build by neither 0 nor that code. Every case runs, so one failure
# names each case that fails (home-tells-whose-fault-it-is.sh holds the rest
# of what the folder and the disk can do).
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
# What the builder ends by where the record or the sites' folder, which
# sessions write, is why the home isn't whole: the code sysexits keeps for a
# person's data, which is the one a switch goes on past.
record=$("$python" -c 'import os; print(os.EX_DATAERR)')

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
# The row Nix declares in the cases that have one.
echo '{"sites": [{"path": "grove/", "name": "The grove", "kind": "app", "when": "live"}]}' \
  > "$work/declared.json"

# Builds the home in $work/$1 from a record of Tern, the row $2 and Wren, in
# that order, beside a page of Wren's that asks a strip. What it said on
# standard output is kept in $said and on standard error in $told. A build
# that ended other than 0, or wrote no page, fails the case here in one line
# and leaves $sound empty, since nothing more of it is worth saying.
built() {
  local ended=0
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
# the home built as $1, that standard error says "home: $3: left out" and no
# more, and that the home's own line counts the one row and no other.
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
  [[ $said == *"; left out 1 row" ]] || fail "$1: the home's own line said: $said"
}

# Holds that the row $2 is listed with the rest in the home built as $1, and
# that nothing is said of it.
builds() {
  built "$1" "$2"
  [ -n "$sound" ] || return 0
  rest_built "$1"
  grep -q 'Gull' "$work/$1/rows.json" || fail "$1: the row was left out of rows.json"
  [ -z "$told" ] || fail "$1: standard error said: $told"
}

builds "a sound row" "$gull}"
left_out "a kind of no word" '{"path": "gull/", "name": "Gull", "kind": "tour"}' \
  "the row \"gull/\" has the kind \"tour\", which is none of $kinds"
# Kept, it is the page itself that fails to write, not the lists after it.
left_out "a kind of no word, kept" \
  '{"path": "gull/", "name": "Gull", "kind": "tour", "status": "settled"}' \
  "the row \"gull/\" has the kind \"tour\", which is none of $kinds"
left_out "a kind that is no text" '{"path": "gull/", "name": "Gull", "kind": 5}' \
  "the row \"gull/\" has the kind 5, which is none of $kinds"
# A list can't be looked up in the table of kinds at all, as a number can.
left_out "a kind that is a list" '{"path": "gull/", "name": "Gull", "kind": ["mock"]}' \
  "the row \"gull/\" has the kind [\"mock\"], which is none of $kinds"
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
# A stray path is named once, on its own line, and the home's line counts it.
plain="steps of letters, digits and -._~, none starting with a dot"
left_out "a path off the sites" '{"path": "../gull/", "name": "Gull", "kind": "mock"}' \
  "row 2 of sites.json has the path \"../gull/\", no path of ours ($plain)"
[[ $said != *gull* ]] || fail "a path off the sites: the home's own line names it again: $said"

# Each bad row is said by its own place, and the home's line counts them all.
built "a second bad row" '{"name": "Gull", "kind": "mock"}, "Gull"'
no_object='is "Gull", not an object with a path, a name and a kind: left out'
want=$'home: row 2 of sites.json has no path: left out\n'
want+="home: row 3 of sites.json $no_object"
if [ -n "$sound" ]; then
  rest_built "a second bad row"
  [ "$told" = "$want" ] || fail "a second bad row: standard error said: $told"
  [[ $said == *"; left out 2 rows" ]] || fail "a second bad row: the home's own line said: $said"
fi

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
# Pages that are there and are no object are no pages only where they are an
# empty object, or null, which is how many writers say none: nothing else
# empty or false stands for one.
for pages in '[]' '""' 0 false; do
  left_out "pages that are $pages" "$gull, \"pages\": $pages}" \
    "the row \"gull/\" has the pages $pages, not an object giving each page its kind"
done
builds "pages that are an empty object" "$gull, \"pages\": {}}"
builds "pages that are null" "$gull, \"pages\": null}"
left_out "a page no file can be named" "$gull, \"pages\": {\"a\u0000b\": \"test\"}}" \
  'the row "gull/" has the page "a\u0000b", a name no file can have'

# A page that is a file the home itself writes or reads would take a strip
# over the home's own work, or be listed as a site. The files are read from a
# home just built, with its record, so one the home comes to write later is
# held here too.
for file in "$work/a sound row"/*; do
  [ -f "$file" ] || continue
  name=${file##*/}
  left_out "a page that is the home's own $name" \
    "$gull, \"strip\": true, \"pages\": {\"../$name\": \"test\"}}" \
    "the row \"gull/\" has the home's own $name for its page \"../$name\""
  ! grep -qs 'sites strip' "$work/a page that is the home's own $name/$name" ||
    fail "a page that is the home's own $name: the home's own $name took a strip"
done
left_out "a row at the home's own page" \
  '{"path": "index.html", "name": "Gull", "kind": "mock", "strip": true}' \
  "the row \"index.html\" has the home's own index.html for its page"
# A page is found as its strip would find it, so a link to the sites' folder
# makes a site's own page the home's.
mkdir -p "$work/a folder that is the sites' own"
ln -s . "$work/a folder that is the sites' own/gull"
left_out "a folder that is the sites' own" "$gull, \"strip\": true}" \
  "the row \"gull/\" has the home's own index.html for its page"
# A page named by nothing is its row's path as written, which for a row at
# index.html/ is the home's page, though the row's own page is another. The
# file judged is the very one the strip would be written to.
named="a page named by nothing that is the home's own"
left_out "$named" \
  '{"path": "index.html/", "name": "Gull", "kind": "mock", "strip": true, "pages": {"": "test"}}' \
  "the row \"index.html/\" has the home's own index.html for its page \"\""
! grep -qs 'sites strip' "$work/$named/index.html" ||
  fail "$named: the home's own index.html took a strip"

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
# The bound itself: the row is the first level, so ninety-eight lists inside
# it and the number the innermost holds make a hundred, and build; one list
# more puts the number past it.
printf -v bound '%98s' ''
builds "a row nested to the bound" "$gull, \"note\": ${bound// /[}1${bound// /]}}"
left_out "a row nested one past the bound" "$gull, \"note\": [${bound// /[}1${bound// /]}]}" \
  'row 2 of sites.json nests past 100 levels, deeper than a strict reader of rows.json takes'

# What a line quotes is read in a terminal or a log, so a character that
# moves the cursor, breaks the line or turns its direction is written as its
# escape: a control past the first thirty-two (DEL, a C1 control, NEL), a
# line or paragraph separator, and a format character (a bidi override, an
# isolate).
for unseen in 007f 009b 0085 2028 2029 202e 2066; do
  left_out "a kind holding U+$unseen" \
    "{\"path\": \"gull/\", \"name\": \"Gull\", \"kind\": \"a\\u${unseen}b\"}" \
    "the row \"gull/\" has the kind \"a\\u${unseen}b\", which is none of $kinds"
done
# A long value is cut after sixty characters as the record writes them, an
# escape being one, so no escape is cut in two: the quote, fifty-eight
# letters and the separator, whole.
printf -v long '%58s' ''
long=${long// /a}
left_out "a long kind, cut after an escape" \
  "{\"path\": \"gull/\", \"name\": \"Gull\", \"kind\": \"$long\\u2028bcd\"}" \
  "the row \"gull/\" has the kind \"$long\\u2028..., which is none of $kinds"
# An escape the record itself writes, a line feed, is one character as
# written too: the sixtieth stays whole, and the sixty-first goes whole.
left_out "a long kind, cut after an escape of the record's" \
  "{\"path\": \"gull/\", \"name\": \"Gull\", \"kind\": \"$long\\nbcd\"}" \
  "the row \"gull/\" has the kind \"$long\\n..., which is none of $kinds"
left_out "a long kind, cut before an escape of the record's" \
  "{\"path\": \"gull/\", \"name\": \"Gull\", \"kind\": \"a$long\\nbcd\"}" \
  "the row \"gull/\" has the kind \"a$long..., which is none of $kinds"
# The edge itself: sixty characters as written, its two quotes among them,
# are said whole, and one more is cut.
left_out "a kind of sixty characters as written" \
  "{\"path\": \"gull/\", \"name\": \"Gull\", \"kind\": \"$long\"}" \
  "the row \"gull/\" has the kind \"$long\", which is none of $kinds"
left_out "a kind of sixty-one characters as written" \
  "{\"path\": \"gull/\", \"name\": \"Gull\", \"kind\": \"a$long\"}" \
  "the row \"gull/\" has the kind \"a$long..., which is none of $kinds"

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
  '"gull"' "it can't be read or written (a folder stands there)"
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
# A page named by nothing is the site's folder, which no strip can be written
# to, while the site's own page takes its strip.
mkdir -p "$work/a page named by nothing/gull"
printf '<!doctype html>\n<body>\n' > "$work/a page named by nothing/gull/index.html"
unstripped "a page named by nothing" "$gull, \"strip\": true, \"pages\": {\"\": \"test\"}}" \
  '"gull/"' "it can't be read or written (a folder stands there)"
grep -qs 'sites strip' "$work/a page named by nothing/gull/index.html" ||
  fail "a page named by nothing: the site's own page got no strip"

# Holds that the build of $1, its record set wrong over the home already
# built in $work/$1, keeps the last build: it ends by the record's code, says
# nothing on standard output, writes over no file, and standard error is the
# lines $2 and then "home: $3, so the last build stays" and no more, so no
# traceback. $4 is the rows Nix declares, in a case that has them. A build
# that waits on its record is stopped after a minute, which none takes that
# doesn't: a pipe nobody writes to never ends.
stays() {
  local ended=0 before after
  before=$(cd "$work/$1" && find . -type f -printf '%p %T@\n' | sort)
  timeout 60 "$python" "$sources/home.py" "$sources" "$work/$1" "$theme" ${4:+"$4"} \
    > "$work/$1.out" 2> "$work/$1.said" || ended=$?
  after=$(cd "$work/$1" && find . -type f -printf '%p %T@\n' | sort)
  told=$(< "$work/$1.said")
  said=$(< "$work/$1.out")
  if [ "$ended" = 124 ]; then
    fail "$1: the build never ended, and was stopped after a minute"
  elif [ "$ended" != "$record" ]; then
    fail "$1: the build ended $ended, not by the record's code, $record: ${told##*$'\n'}"
  elif [ "$told" != "$2home: $3, so the last build stays" ]; then
    fail "$1: standard error ended: ${told##*$'\n'}"
  elif [ -n "$said" ]; then
    fail "$1: standard output said: $said"
  elif [ "$before" != "$after" ]; then
    fail "$1: the last build was written over"
  fi
}

# Bad rows alone would leave a home with nothing on it where it listed sites
# a minute ago, which is worse than a stale one. The last build stays, each
# row is still said, and the build fails, so its service shows it.
built "bad rows alone" "$gull}"
echo '{"sites": ["Gull", {"path": "gull/", "name": "Gull", "kind": "tour"}]}' \
  > "$work/bad rows alone/sites.json"
rows="home: row 1 of sites.json $no_object"$'\n'
rows+="home: the row \"gull/\" has the kind \"tour\", which is none of $kinds: left out"$'\n'
stays "bad rows alone" "$rows" "no row of sites.json can be read"
# The rows Nix declares don't make such a record good, nor does a bad row one
# of them stands in for count as read.
beside="bad rows beside declared ones"
mkdir -p "$work/$beside"
echo "{\"sites\": [$tern]}" > "$work/$beside/sites.json"
"$python" "$sources/home.py" "$sources" "$work/$beside" "$theme" "$work/declared.json" \
  > /dev/null || fail "$beside: the home wasn't built first"
unread_beside='{"sites": [{"path": "./grove/", "kind": "tour"}, "Gull"]}'
echo "$unread_beside" > "$work/$beside/sites.json"
rows="home: row 2 of sites.json $no_object"$'\n'
stays "$beside" "$rows" "no row of sites.json can be read" "$work/declared.json"
# A record that can't be opened is said in one line, with its path and what
# stands there in the home's own words, never a traceback.
built "a record that can't be opened" "$gull}"
rm "$work/a record that can't be opened/sites.json"
mkdir "$work/a record that can't be opened/sites.json"
stays "a record that can't be opened" "" \
  "$work/a record that can't be opened/sites.json can't be opened (a folder stands there)"
# A record that is no plain file is refused before it is read, so a pipe
# nobody writes to keeps no build waiting.
built "a record that is a pipe" "$gull}"
rm "$work/a record that is a pipe/sites.json"
mkfifo "$work/a record that is a pipe/sites.json"
stays "a record that is a pipe" "" \
  "$work/a record that is a pipe/sites.json can't be opened (no plain file stands there)"

# Holds that the build of $1, with no home built yet in $work/$1, builds one
# all the same of what it can read, the rows Nix declares where $4 gives
# them: it ends by the record's code, standard error is the lines $2 and then
# "home: $3, and no home is built yet, so this one is built with none of the
# record's rows" and no more, the home's own line is "home: $5", and
# llms.txt lists $6.
first() {
  local ended=0 listed
  "$python" "$sources/home.py" "$sources" "$work/$1" "$theme" ${4:+"$4"} \
    > "$work/$1.out" 2> "$work/$1.said" || ended=$?
  told=$(< "$work/$1.said")
  said=$(< "$work/$1.out")
  listed=$(grep -so '^- \[[^]]*\]' "$work/$1/llms.txt" | tr '\n' ' ') || true
  if [ "$ended" != "$record" ]; then
    fail "$1: the build ended $ended, not by the record's code, $record: ${told##*$'\n'}"
  elif [ "$told" != "$2home: $3, and no home is built yet, $none" ]; then
    fail "$1: standard error said: $told"
  elif [ "$said" != "home: $5" ]; then
    fail "$1: the home's own line said: $said"
  elif [ ! -f "$work/$1/index.html" ]; then
    fail "$1: no page was written"
  elif [ "$listed" != "$6" ]; then
    fail "$1: llms.txt lists: $listed"
  fi
}

# The last build is kept only where one stands. Where no home is built yet,
# keeping it would leave live sites with no home at all, so one is built of
# what can be read, and the build still ends by the record's code, for its
# service to show.
none="so this one is built with none of the record's rows"
mkdir -p "$work/bad rows alone, with no home yet"
echo '{"sites": ["Gull", {"path": "gull/", "name": "Gull", "kind": "tour"}]}' \
  > "$work/bad rows alone, with no home yet/sites.json"
rows="home: row 1 of sites.json $no_object"$'\n'
rows+="home: the row \"gull/\" has the kind \"tour\", which is none of $kinds: left out"$'\n'
first "bad rows alone, with no home yet" "$rows" "no row of sites.json can be read" "" \
  "0 sites, 0 kept; strips on 0 pages; left out 2 rows" ""
mkdir -p "$work/$beside, with no home yet"
echo "$unread_beside" > "$work/$beside, with no home yet/sites.json"
rows="home: row 2 of sites.json $no_object"$'\n'
first "$beside, with no home yet" "$rows" "no row of sites.json can be read" \
  "$work/declared.json" "1 sites, 0 kept; strips on 0 pages; left out 1 row" "- [The grove] "
unopened="a record that can't be opened, with no home yet"
mkdir -p "$work/$unopened/sites.json"
first "$unopened" "" "$work/$unopened/sites.json can't be opened (a folder stands there)" \
  "$work/declared.json" "1 sites, 0 kept; strips on 0 pages" "- [The grove] "

# A record with no rows at all is no slip: it builds the home with nothing
# on it, and every list.
mkdir -p "$work/no rows"
echo '{"sites": []}' > "$work/no rows/sites.json"
ended=0
"$python" "$sources/home.py" "$sources" "$work/no rows" "$theme" > "$work/no rows.out" \
  2> "$work/no rows.said" || ended=$?
page="$work/no rows/index.html"
said=$(< "$work/no rows.out")
told=$(< "$work/no rows.said")
if [ "$ended" != 0 ]; then
  fail "no rows: the build ended $ended: ${told##*$'\n'}"
elif [ ! -f "$page" ]; then
  fail "no rows: no page was written: $said"
elif ! grep -q '0 growing' "$page" || grep -q 'class="bed"' "$page"; then
  fail "no rows: the page isn't the home with nothing on it"
elif [ ! -f "$work/no rows/llms.txt" ] || [ ! -f "$work/no rows/rows.json" ]; then
  fail "no rows: the page was written without its lists"
elif [ -n "$told" ]; then
  fail "no rows: standard error said: $told"
fi

# Holds that the home built as $1 from the record $2, beside the grove Nix
# declares, lists $3 in llms.txt, in that order, and says nothing on standard
# error.
stood_in() {
  local ended=0 listed
  mkdir -p "$work/$1"
  printf '%s\n' "$2" > "$work/$1/sites.json"
  "$python" "$sources/home.py" "$sources" "$work/$1" "$theme" "$work/declared.json" \
    > "$work/$1.out" 2> "$work/$1.said" || ended=$?
  said=$(< "$work/$1.out")
  told=$(< "$work/$1.said")
  listed=$(grep -so '^- \[[^]]*\]' "$work/$1/llms.txt" | tr '\n' ' ') || true
  if [ "$ended" != 0 ]; then
    fail "$1: the build ended $ended: ${told##*$'\n'}"
  elif [ ! -f "$work/$1/llms.txt" ]; then
    fail "$1: nothing was built: $said"
  elif [ "$listed" != "$3" ]; then
    fail "$1: the declared row isn't in its place: $listed"
  elif [ -n "$told" ]; then
    fail "$1: standard error said: $told"
  fi
}

# A recorded row a declared row stands in for is never read, only its place
# taken, so what is wrong in it stops nothing and is no one's to be told.
stood_in "a bad row a declared row stands in for" \
  "{\"sites\": [$tern, {\"path\": \"./grove/\", \"kind\": \"tour\"}, $wren]}" \
  "- [Tern] - [The grove] - [Wren] "
# Alone in the record, it leaves no row unread, so the home is built.
stood_in "a lone bad row a declared row stands in for" \
  '{"sites": [{"path": "./grove/", "kind": "tour"}]}' "- [The grove] "

# Holds that the rows $2, declared as Nix's, fail the build of $1 before it
# writes anything, its last line on standard error ending "the declared rows
# can't be listed: $3", and by no code a switch goes on past, since the
# fault is the machine's.
undeclared() {
  local ended=0 written
  mkdir -p "$work/$1"
  printf '%s\n' "$2" > "$work/$1.json"
  "$python" "$sources/home.py" "$sources" "$work/$1" "$theme" "$work/$1.json" \
    > /dev/null 2> "$work/$1.said" || ended=$?
  told=$(tail -n 1 "$work/$1.said")
  written=$(ls -A "$work/$1")
  if [ "$ended" = 0 ] || [ "$ended" = "$record" ]; then
    fail "$1: the build ended $ended, as no fault of the machine's does"
  elif [[ $told != *"the declared rows can't be listed: $3" ]]; then
    fail "$1: it failed saying: $told"
  elif [ -n "$written" ]; then
    fail "$1: it failed after writing $written"
  fi
}

# A declared row is Nix's own, so one the home can't list is the build's
# fault rather than a row to leave out: it fails before anything is written,
# saying which row, by its path or by its place among them, and why.
undeclared "a declared row of no kind" \
  '{"sites": [{"path": "grove/", "name": "The grove", "kind": "tour"}]}' \
  "the row \"grove/\" has the kind \"tour\", which is none of $kinds"
undeclared "a declared row with an empty name" \
  '{"sites": [{"path": "grove/", "name": "", "kind": "app"}]}' 'the row "grove/" has no name'
undeclared "a declared row with no path" \
  '{"sites": [{"path": "grove/", "name": "The grove", "kind": "app"}, {"name": "Gull"}]}' \
  'declared row 2 has no path'
undeclared "a declared row at the home's own page" \
  '{"sites": [{"path": "index.html", "name": "The grove", "kind": "app"}]}' \
  "the row \"index.html\" has the home's own index.html for its page"

# A link in the sites' folder at a declared site's path, leading to a file of
# the home's own, is the folder's fault, which sessions write, and none of
# Nix's. The row is listed all the same, since its site is served from its
# mount whatever the folder holds, no strip is written through the link, the
# link is named, and the build ends by the record's code.
linked="a link at a declared site's path"
mkdir -p "$work/$linked"
echo "{\"sites\": [$tern]}" > "$work/$linked/sites.json"
ln -s . "$work/$linked/grove"
grove='{"path": "grove/", "name": "The grove", "kind": "app", "when": "live", "strip": true}'
echo "{\"sites\": [$grove]}" > "$work/$linked.json"
ended=0
"$python" "$sources/home.py" "$sources" "$work/$linked" "$theme" "$work/$linked.json" \
  > "$work/$linked.out" 2> "$work/$linked.said" || ended=$?
told=$(< "$work/$linked.said")
listed=$(grep -so '^- \[[^]]*\]' "$work/$linked/llms.txt" | tr '\n' ' ') || true
want="home: the row \"grove/\" has the home's own index.html for its page, by the link"
want+=" \"grove\" in the sites' folder: listed all the same, as Nix declares it, with no"
want+=" strip written"
if [ "$ended" != "$record" ]; then
  fail "$linked: the build ended $ended, not by the record's code, $record: ${told##*$'\n'}"
elif [ "$told" != "$want" ]; then
  fail "$linked: standard error said: $told"
elif [ "$listed" != "- [The grove] - [Tern] " ]; then
  fail "$linked: llms.txt lists: $listed"
elif grep -q 'sites strip' "$work/$linked/index.html"; then
  fail "$linked: the home's own index.html took a strip"
fi

# Holds that the record $2 is no row's fault: the build of $1, over a home
# already built there, ends 0, writes over nothing, and says why in the
# words a record that can't be read always had, with $3 as the reason where
# the reason is the builder's own to word. The home built first lists a
# row, so a build that went on without the record would write over it.
unread() {
  local ended=0 said why before after
  mkdir -p "$work/$1"
  echo "{\"sites\": [$tern]}" > "$work/$1/sites.json"
  "$python" "$sources/home.py" "$sources" "$work/$1" "$theme" > /dev/null ||
    fail "$1: the home wasn't built first"
  printf '%s\n' "$2" > "$work/$1/sites.json"
  before=$(cd "$work/$1" && find . -type f -printf '%p %T@\n' | sort)
  said=$("$python" "$sources/home.py" "$sources" "$work/$1" "$theme" 2> "$work/$1.said") ||
    ended=$?
  after=$(cd "$work/$1" && find . -type f -printf '%p %T@\n' | sort)
  why=${said#*\(}
  why=${why%\)*}
  if [ "$ended" != 0 ]; then
    told=$(tail -n 1 "$work/$1.said")
    fail "$1: the build ended $ended: ${told:0:120}"
  elif [ "$before" != "$after" ]; then
    fail "$1: the last build was written over"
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

# Builds the home in $work/$1, whose folder the case has laid, from a record
# of Tern and Wren beside Wren's page, and holds that it ended by $2, said
# $3 and no more on standard error, and listed both rows in each of the
# lists named after, Wren's page taking its strip.
in_folder() {
  local ended=0 listing name=$1 by=$2 want=$3
  shift 3
  printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/$name/wren/index.html"
  printf '{"sites": [\n%s,\n%s\n]}\n' "$tern" "$wren" > "$work/$name/sites.json"
  "$python" "$sources/home.py" "$sources" "$work/$name" "$theme" \
    > "$work/$name.out" 2> "$work/$name.said" || ended=$?
  told=$(< "$work/$name.said")
  if [ "$ended" != "$by" ]; then
    fail "$name: the build ended $ended, not $by: ${told##*$'\n'}"
    return 0
  fi
  [ "$told" = "$want" ] || fail "$name: standard error said: $told"
  for listing in "$@"; do
    if [ ! -f "$work/$name/$listing" ]; then
      fail "$name: no $listing was written"
    elif ! grep -q 'Tern' "$work/$name/$listing" || ! grep -q 'Wren' "$work/$name/$listing"; then
      fail "$name: $listing lacks a row"
    fi
  done
  grep -q 'sites strip' "$work/$name/wren/index.html" || fail "$name: Wren's page got no strip"
}

# The sites' folder is the sessions' to write, so what stands there in the
# way of a file of the home's own is no fault of the machine's: it is said,
# naming the file, and passed over, every other file is written, and the
# build ends by the record's code, which a switch goes on past. What stands
# there is said in the home's own words, which every system says alike, and
# the last line says that it stays so, and what builds the home again.
stays="home: 1 passed over, and each stays so until what is in its way is moved; then"
stays+=" \`systemctl --user start local-sites-home\` builds it again."
folder="in the sites' folder"
mkdir -p "$work/a list that is a folder/wren" "$work/a list that is a folder/llms.txt"
in_folder "a list that is a folder" "$record" \
  "home: llms.txt $folder can't be written (a folder stands there): passed over"$'\n'"$stays" \
  index.html index.md rows.json
mkdir -p "$work/an old script that is a folder/wren" "$work/an old script that is a folder/home.js"
in_folder "an old script that is a folder" "$record" \
  "home: home.js $folder can't be taken away (a folder stands there): passed over"$'\n'"$stays" \
  index.html llms.txt index.md rows.json

# A file of the home's own that is no UTF-8 is only what the home writes
# over, never a text it must read first.
mkdir -p "$work/a twin that is no UTF-8/wren"
printf '\377\376' > "$work/a twin that is no UTF-8/index.md"
in_folder "a twin that is no UTF-8" 0 "" index.html llms.txt index.md rows.json

# The path unit can start a build beside a switch's, so each writes its copy
# of a file under a name of its own, and what another left under the one
# name every build once wrote under is nothing to this one.
mkdir -p "$work/a copy another build left/wren" "$work/a copy another build left/.rows.json.new"
in_folder "a copy another build left" 0 "" index.html llms.txt index.md rows.json

# A file of the home's own that is a link to a declared site's page is the
# folder's fault as a link at the site's path is: the row is listed, no strip
# is written through the link, the link is named, the home's file is written
# in the link's place, and the build ends by the record's code.
own_link="a list linked to a declared site's page"
mkdir -p "$work/$own_link/grove"
printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/$own_link/grove/index.html"
ln -s grove/index.html "$work/$own_link/llms.txt"
echo "{\"sites\": [$tern]}" > "$work/$own_link/sites.json"
echo "{\"sites\": [$grove]}" > "$work/$own_link.json"
ended=0
"$python" "$sources/home.py" "$sources" "$work/$own_link" "$theme" "$work/$own_link.json" \
  > "$work/$own_link.out" 2> "$work/$own_link.said" || ended=$?
told=$(< "$work/$own_link.said")
listed=$(grep -so '^- \[[^]]*\]' "$work/$own_link/llms.txt" | tr '\n' ' ') || true
want="home: the row \"grove/\" has the home's own llms.txt for its page, by the link"
want+=" \"llms.txt\" in the sites' folder: listed all the same, as Nix declares it, with no"
want+=" strip written"
if [ "$ended" != "$record" ]; then
  fail "$own_link: the build ended $ended, not by the record's code, $record: ${told##*$'\n'}"
elif [ "$told" != "$want" ]; then
  fail "$own_link: standard error said: $told"
elif [ -L "$work/$own_link/llms.txt" ] || [ "$listed" != "- [The grove] - [Tern] " ]; then
  fail "$own_link: llms.txt is still the link, or lists: $listed"
elif grep -q 'sites strip' "$work/$own_link/grove/index.html"; then
  fail "$own_link: the site's page took a strip through the link"
fi

exit "$failed"
