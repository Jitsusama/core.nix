#!/usr/bin/env bash
# Shows reads-the-keys.sh is a guard and not only a pass: it must accept
# spend-watch's files as they are, and refuse each copy changed as a
# rename in spend-watch would change it, saying the words of the guard
# meant to catch it, so a case caught by another guard can't stand in for
# its own. Each change is made from today's file, anchored on the line it
# changes, so the copies can't drift from the source the way kept fixtures
# would, and one that changes nothing fails here rather than passing as
# caught.
# It takes reads-the-keys.sh, then the same files in the same order.
set -euo pipefail

check=$1
shift
files=("$@")
budgets=2
collection=3
standing=5
status=6
config=7
daemon=8
cadence=9
listed=10
rent=11
work=$(mktemp -d)

if ! bash "$check" "${files[@]}" 2>"$work/said"; then
  echo "a key cadence copies is no longer the one spend-watch writes:" >&2
  cat "$work/said" >&2
  exit 1
fi

# A copy of file number $2 changed by the sed program $3 must be refused,
# with the words $4.
refused() {
  local name=$1 at=$2 copy="$work/$1.rs" given=("${files[@]}")
  sed "$3" "${files[$at]}" >"$copy"
  if cmp -s "$copy" "${files[$at]}"; then
    echo "$name changed nothing in ${files[$at]}, so it can't show the check fails" >&2
    exit 1
  fi
  given[at]=$copy
  if bash "$check" "${given[@]}" 2>"$work/said"; then
    echo "the check passed ${files[$at]} with $name" >&2
    exit 1
  fi
  if ! grep -qF -- "$4" "$work/said"; then
    echo "the check refused $name, but not by saying '$4':" >&2
    cat "$work/said" >&2
    exit 1
  fi
}

# Above the name field of the Allowance struct, rather than another's.
allowance_name="/^pub struct Allowance {\$/,/^}/{/^    pub name: String,\$/i\\"
attributes="has serde attributes"
unread="can't read whole"
gone="no longer has the line"

refused field-renamed "$standing" \
  '/^    pub nearest: Option<f64>,$/i\    #[serde(rename = "near")]' "$attributes"
refused struct-renamed "$standing" \
  '/^pub struct Standing {$/i #[serde(rename_all = "SCREAMING_SNAKE_CASE")]' "$attributes"
refused budget-renamed "$standing" \
  '/^pub struct Budget {$/i #[serde(rename_all = "UPPERCASE")]' "$attributes"
# Budget keeps its label, so only a field found in its own struct fails.
refused allowance-field-renamed "$standing" \
  '/^pub struct Allowance {$/,/^}/s/^    pub label: String,$/    pub title: String,/' \
  "Allowance $gone:     pub label: String,"
# Above a field with no attribute of its own, so only the guard on what
# it can't read whole fails it.
refused attribute-split "$standing" \
  "$allowance_name"'    #[serde(\n        rename = "id"\n    )]
}' "$unread"
refused renamed-past-a-comment "$standing" \
  "$allowance_name"'    #[serde(rename = "id")]\n    // a comment
}' "$attributes"
# Split before its parenthesis, which Rust and serde read as one.
refused attribute-split-before-its-parenthesis "$standing" \
  "$allowance_name"'    #[serde\n        (rename = "id")]
}' "$unread"
# Split with serde alone on its line, which Rust also reads as one.
refused serde-alone-on-its-line "$standing" \
  "$allowance_name"'    #[\n        serde\n        (rename = "id")\n    ]
}' "$unread"
hand="writes Serialize by hand"
refused serialized-by-hand "$standing" '1i impl serde::Serialize for Allowance {}' "$hand"
refused serialized-by-its-full-path "$standing" \
  '1i impl serde::ser::Serialize for Allowance {}' "$hand"
refused serialized-from-the-root "$standing" '1i impl ::serde::Serialize for Allowance {}' "$hand"
refused serialized-in-another-file "$status" \
  '1i impl Serialize for crate::standing::Allowance {}' "$hand"
# Allowance's derive is the one between Total's opening and its own.
allowance_derive='/^pub struct Total {$/,/^pub struct Allowance {$/'
derive_dropped='s/^#\[derive(\(.*\), Serialize)\]$/#[derive(\1)]/'
refused derive-dropped "$standing" "$allowance_derive$derive_dropped" \
  "Allowance no longer derives Serialize"
refused written-elsewhere "$daemon" \
  's/writer\.write(&config\.runtime()?,/writer.write(\&config.runtime()?.join("v2"),/' \
  "$gone"
refused attribute-inside-another "$standing" \
  "$allowance_name"'    #[cfg_attr(test, serde(rename = "id"))]
}' "$unread"
refused version-moved "$standing" \
  's/^pub const VERSION: u32 = 1;$/pub const VERSION: u32 = 2;/' "$gone: pub const VERSION"
refused version-field-renamed "$standing" 's/^    pub v: u32,$/    pub version: u32,/' \
  "Standing $gone:     pub v: u32,"
refused folder-renamed "$config" 's/join("spend-watch")/join("spend")/' "$gone"
refused runtime-from-another-variable "$config" \
  's/None => std::env::var_os("XDG_RUNTIME_DIR")/None => std::env::var_os("XDG_STATE_HOME")/' \
  "$gone"
refused cadence-reads-another-variable "$cadence" \
  's/^        std::env::var_os("XDG_RUNTIME_DIR")$/        std::env::var_os("XDG_STATE_HOME")/' \
  "$gone"
refused file-renamed "$status" 's/join("budgets.json")/join("standing.json")/' "$gone"
refused read-from-another-folder "$budgets" \
  's|join("spend-watch/budgets.json")|join("spend/budgets.json")|' "$gone"
refused read-at-another-version "$budgets" \
  's/^const VERSION: u32 = 1;$/const VERSION: u32 = 2;/' "$gone: const VERSION"
# The rent the measure of the machines' list reads.
refused rent-renamed "$collection" \
  '/^    pub rent: Option<crate::rent_kept::Rent>,$/i\    #[serde(rename = "rented")]' \
  "$attributes"
rent_field='    pub rent: Option<crate::rent_kept::Rent>,'
refused rent-field-renamed "$collection" \
  "s/^$rent_field\$/    pub rented: Option<crate::rent_kept::Rent>,/" \
  "Collection $gone: $rent_field"
refused rent-struct-renamed "$rent" \
  '/^pub struct Rent {$/i #[serde(rename_all = "UPPERCASE")]' "$attributes"
refused seen-renamed "$rent" 's/^    pub seen: String,$/    pub listed: String,/' \
  "Rent $gone:     pub seen: String,"
refused unread-renamed "$rent" \
  '/^    pub unread: bool,$/i\    #[serde(rename = "unsummed")]' "$attributes"
refused rent-serialized-by-hand "$rent" '1i impl serde::Serialize for Rent {}' "$hand"
refused measure-reads-another-key "$listed" 's/rent\.get("seen")/rent.get("listed")/' \
  "$gone:     let seen = rent.get"
refused seen-renamed-by-serde "$rent" \
  '/^    pub seen: String,$/i\    #[serde(rename = "listed")]' "$attributes"
refused collection-struct-renamed "$collection" \
  '/^pub struct Collection {$/i #[serde(rename_all = "UPPERCASE")]' "$attributes"
refused collection-serialized-by-hand "$collection" \
  '1i impl serde::Serialize for Collection {}' "$hand"
refused measure-reads-another-rent "$listed" 's/read\.get("rent")/read.get("rented")/' \
  "$gone:     let rent = read.get"
refused measure-reads-another-mark "$listed" 's/rent\.get("unread")/rent.get("unsummed")/' \
  "$gone:     rent.get"
# The hours rent that is read always says, a hold's own key, and the
# finding a hold from before that key writes alone.
refused hours-renamed "$rent" 's/^    pub hours: Vec<f64>,$/    pub last: Vec<f64>,/' \
  "Rent $gone:     pub hours: Vec<f64>,"
refused measure-reads-other-hours "$listed" 's/rent\.get("hours")/rent.get("last")/' \
  "$gone:     let hours = rent.get"
refused hold-renamed "$collection" 's/^    pub hold: bool,$/    pub held: bool,/' \
  "Collection $gone:     pub hold: bool,"
refused measure-reads-another-hold "$listed" 's/read\.get("hold")/read.get("held")/' \
  "$gone:     read.get"
refused findings-renamed "$collection" \
  '/^    pub findings: Vec<Line>,$/i\    #[serde(rename = "found")]' "$attributes"
refused finding-key-renamed "$collection" \
  '/^pub struct Line {$/,/^}/s/^    pub key: String,$/    pub id: String,/' \
  "Line $gone:     pub key: String,"
refused measure-reads-another-hold-finding "$listed" \
  's/^const HELD: &str = "held";$/const HELD: &str = "hold";/' "$gone: const HELD"
# The measure's own reads of the findings and of a finding's key, and
# the struct a finding is written from (round 000541, F11, F18). The
# first changes the hold's read alone, on its own line, and is caught by
# that line's words: unanchored, it changed the pass's read of the
# findings too, whose guard said enough to pass it (round 000585, F6).
refused measure-reads-other-findings "$listed" \
  '/\.and_then(Value::as_array);$/s/read\.get("findings")/read.get("found")/' \
  "$gone:     let findings = read.get(\"findings\").and_then"
refused measure-reads-another-finding-key "$listed" 's/one\.get("key")/one.get("id")/' \
  "$gone:     let finding = |one"
# Each derive is found by the struct it stands two lines above, the
# serde attribute between them, and not by a comment's prose, which may
# be reworded (round 000572, F10).
above='/^#\[derive(.*, Serialize)\]$/{N;N;/\npub struct'
underived='{$/s/, Serialize)\]/)]/}'
refused line-derive-dropped "$collection" "$above Line $underived" \
  "Line no longer derives Serialize"
refused collection-derive-dropped "$collection" "$above Collection $underived" \
  "Collection no longer derives Serialize"
refused rent-derive-dropped "$rent" "$above Rent $underived" \
  "Rent no longer derives Serialize"
refused line-struct-renamed "$collection" \
  '/^pub struct Line {$/i #[serde(rename_all = "UPPERCASE")]' "$attributes"
# What says a pass rents nothing: each of the measure's three reads,
# changed on its own line alone.
refused pass-told-by-another-hold "$listed" \
  's/^    let hold = read\.get("hold");$/    let hold = read.get("held");/' \
  "$gone:     let hold = read.get"
refused pass-told-by-other-findings "$listed" \
  's/^    let findings = read\.get("findings");$/    let findings = read.get("found");/' \
  "$gone:     let findings = read.get(\"findings\");"
refused pass-told-by-another-rent "$listed" \
  's/read\.get("rent")\.is_none()/read.get("rented").is_none()/' \
  "$gone:     findings.is_some_and(Value::is_array) && read.get"
