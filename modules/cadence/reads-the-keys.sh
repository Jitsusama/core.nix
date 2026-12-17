#!/usr/bin/env bash
# Finds each key cadence copies from spend-watch on both sides: the finding
# keys its budget measures match, and the fields of budgets.json its budget
# alarm reads. One renamed in spend-watch fails here rather than reading
# on the card as no budget unbilled or missed, or as no budget near its
# allowance. Each is a whole line on both sides, so a test's fixture or a
# comment holding the same key can't stand in for one, and a field is
# found in its own struct, as two of spend-watch's share a field's name.
# A field's serde attributes, and its struct's, are pinned with it, as
# serde can rename the key cadence reads without touching the field, and
# a serde attribute the check can't read whole, as one split over lines
# or inside another, fails it rather than reading as none. Each struct
# written must derive Serialize, as one written by hand, in any file, can
# write any key its fields don't say, and a derived one can't be written
# by hand beside it. The runtime folder is pinned from the variable each
# side reads it from.
# It takes cadence's unbilled.rs, unresolved.rs and watch/budgets.rs, then
# spend-watch's collection.rs, detect/billing.rs, standing.rs, status.rs,
# config.rs and daemon.rs, then cadence's main.rs, then cadence's
# listed.rs and spend-watch's rent_kept.rs, for the rent the measure of
# the machines' list reads.
# reads-the-keys-catches.sh shows it fails each rename it guards.
set -euo pipefail

unbilled=$1
unresolved=$2
budgets=$3
collection=$4
detect=$5
standing=$6
status=$7
config=$8
daemon=$9
cadence=${10}
listed=${11}
rent=${12}

line() {
  grep -qxF -- "$2" "$1" || {
    echo "$1 no longer has the line: $2" >&2
    exit 1
  }
}

# Two lines, the second straight after the first, as a folder and the
# variable it is made from.
follows() {
  awk -v first="$2" -v second="$3" '
    $0 == second && last == first { found = 1; exit }
    { last = $0 }
    END { exit !found }' "$1" || {
    echo "$1 no longer has the line: $3, straight after: $2" >&2
    exit 1
  }
}

# A struct whose derive, among the attributes just above its opening
# line, names Serialize, on one line.
derived() {
  awk -v open="pub struct $2 {" '
    $0 == open { found = 1; exit }
    /^[[:space:]]*#\[derive\((.*,)?[[:space:]]*(serde::)?Serialize[[:space:]]*[,)]/ { ok = 1; next }
    /^[[:space:]]*(#\[|\/\/)/ { next }
    { ok = 0 }
    END { exit !(found && ok) }' "$1" || {
    echo "$1's $2 no longer derives Serialize, so a hand-written one may write its keys" >&2
    exit 1
  }
}

# A line of one struct's body, between its opening line and the first
# line that closes it, with the serde attributes just above it, each ended
# by a semicolon; an empty line stands for the struct's own opening line.
# A comment or a blank line between an attribute and its line keeps it.
within() {
  local got rc=0
  got=$(awk -v open="pub struct $2 {" -v want="$3" '
    function said() { printf "found:%s", attrs; found = 1; exit }
    /serde\(/ && !/^[[:space:]]*(\/\/|#\[serde\(.*\)\][[:space:]]*$)/ { unread = 1; exit }
    /#\[[[:space:]]*serde/ && !/^[[:space:]]*#\[serde\(.*\)\][[:space:]]*$/ { unread = 1; exit }
    /^[[:space:]]*serde[[:space:]]*(\(|$)/ { unread = 1; exit }
    $0 == open { if (want == "") said(); inside = 1; attrs = ""; next }
    inside && /^}/ { exit }
    /^[[:space:]]*(#\[|\/\/|$)/ {
      if ($0 ~ /^[[:space:]]*#\[serde/) { a = $0; sub(/^[[:space:]]+/, "", a); attrs = attrs a ";" }
      next
    }
    inside && $0 == want { said() }
    { attrs = "" }
    END { if (unread) exit 4; if (!found) exit 3 }' "$1") || rc=$?
  if ((rc == 4)); then
    echo "$1 has a serde attribute this check can't read whole, split or inside another" >&2
    exit 1
  elif ((rc != 0)); then
    echo "$1's $2 no longer has the line: $3" >&2
    exit 1
  fi
  [[ $got == "found:${4-}" ]] || {
    echo "$1's $2 has serde attributes '${got#found:}' on '${3:-its opening}', not '${4-}'" >&2
    exit 1
  }
}

line "$unbilled" 'const FINDING: &str = "finding:unbilled:";'
line "$unbilled" '    "held",'
line "$unbilled" '    "finding:unbilled-unsettled:",'
line "$unbilled" '    "finding:unbilled-held:",'
line "$unresolved" 'const FINDING: &str = "finding:unresolved:";'
line "$unresolved" 'const UNJUDGED: [&str; 1] = ["held"];'
line "$collection" '        format!("finding:{}", finding.key),'
line "$collection" '    let mut made = line("held", "Watch on hold", "newer history");'
line "$detect" '        format!("unbilled:{budget}"),'
line "$detect" 'pub const UNBILLED_UNSETTLED: &str = "unbilled-unsettled";'
line "$detect" '        format!("{UNBILLED_UNSETTLED}:{feed}"),'
line "$detect" 'pub const UNBILLED_HELD: &str = "unbilled-held";'
line "$detect" '        format!("{UNBILLED_HELD}:{feed}"),'
line "$detect" 'pub const UNRESOLVED: &str = "unresolved";'
line "$detect" '        format!("{UNRESOLVED}:{budget}"),'

# budgets.json, written whole from spend-watch's Standing, of the version
# cadence reads, in spend-watch's own folder of the runtime directory,
# where its daemon writes unless its config names another.
follows "$config" '            None => std::env::var_os("XDG_RUNTIME_DIR")' \
  '                .map(|dir| PathBuf::from(dir).join("spend-watch"))'
line "$daemon" '    writer.write(&config.runtime()?, &shown, &collection, Some(&standing))?;'
derived "$standing" Standing
derived "$standing" Budget
derived "$standing" Allowance
for file in "$collection" "$detect" "$standing" "$status" "$config" "$daemon" "$rent"; do
  if grep -Eq \
    '^[[:space:]]*impl(<[^>]*>)?[[:space:]]+([[:alnum:]_:]*::)?Serialize[[:space:]]+for ' \
    "$file"; then
    echo "$file writes Serialize by hand, whose keys this check can't read" >&2
    exit 1
  fi
done
follows "$cadence" '    let budgets = watch::budgets::gather(' \
  '        std::env::var_os("XDG_RUNTIME_DIR")'
line "$budgets" '    match std::fs::read_to_string(runtime.join("spend-watch/budgets.json")) {'
line "$status" '        let path = runtime.join("budgets.json");'
line "$status" '        budgets: Option<&Standing>,'
line "$status" \
  '            let text = serde_json::to_string(budgets).map_err(|error| error.to_string())?;'
line "$standing" 'pub const VERSION: u32 = 1;'
line "$budgets" 'const VERSION: u32 = 1;'
within "$standing" Standing ''
within "$standing" Standing '    pub v: u32,'
line "$standing" '        v: VERSION,'
line "$budgets" '    if file["v"] != VERSION {'
within "$standing" Standing '    pub at: String,'
line "$budgets" '    let written = file["at"]'
within "$standing" Standing '    pub budgets: Vec<Budget>,'
line "$budgets" '    Ok(file["budgets"]'
within "$standing" Budget ''
within "$standing" Budget '    pub name: String,'
within "$standing" Budget '    pub label: String,'
line "$budgets" '                        budget: text(&budget["name"]),'
line "$budgets" '                        label: text(&budget["label"]),'
within "$standing" Budget '    pub allowances: Vec<Allowance>,'
line "$budgets" '            budget["allowances"]'
within "$standing" Allowance '' '#[serde(rename_all = "camelCase")];'
within "$standing" Allowance '    pub name: String,'
within "$standing" Allowance '    pub label: String,'
line "$budgets" '                        name: text(&allowance["name"]),'
line "$budgets" '                        window: text(&allowance["label"]),'
within "$standing" Allowance '    pub nearest: Option<f64>,' \
  '#[serde(skip_serializing_if = "Option::is_none")];'
line "$budgets" '                        share: allowance["nearest"].as_f64()?,'
within "$standing" Allowance '    pub standing: String,' \
  '#[serde(skip_serializing_if = "String::is_empty")];'
line "$budgets" '                        standing: text(&allowance["standing"]),'
within "$standing" Allowance '    pub resets: Option<String>,' \
  '#[serde(skip_serializing_if = "Option::is_none")];'
line "$budgets" '                        resets: allowance["resets"].as_str().map(Into::into),'

# The rent the measure of the machines' list reads from the collection:
# the collection's key for it and for a hold, the finding a hold writes,
# and the three fields of spend-watch's Rent the measure judges by, when
# a list was last seen, whether rent is unread, and the hours rent that
# is read always says. One renamed would read as no rent kept, as rent
# unread, or as a hold that is a pass, and the measure as unmade,
# unjudged or judged falsely, for as long as nobody looked.
derived "$collection" Collection
within "$collection" Collection '' '#[serde(rename_all = "camelCase")];'
within "$collection" Collection '    pub rent: Option<crate::rent_kept::Rent>,' \
  '#[serde(skip_serializing_if = "Option::is_none")];'
line "$listed" '    let rent = read.get("rent")?.as_object()?;'
derived "$rent" Rent
within "$rent" Rent '' '#[serde(rename_all = "camelCase")];'
within "$rent" Rent '    pub unread: bool,' \
  '#[serde(skip_serializing_if = "std::ops::Not::not")];'
line "$listed" '    rent.get("unread").and_then(Value::as_bool) != Some(true)'
within "$rent" Rent '    pub seen: String,'
line "$listed" '    let seen = rent.get("seen").and_then(Value::as_str);'
within "$rent" Rent '    pub hours: Vec<f64>,'
line "$listed" '    let hours = rent.get("hours").and_then(Value::as_array);'
within "$collection" Collection '    pub hold: bool,' \
  '#[serde(skip_serializing_if = "std::ops::Not::not")];'
line "$listed" '    read.get("hold").and_then(Value::as_bool) == Some(true)'
within "$collection" Collection '    pub findings: Vec<Line>,'
line "$listed" '    let findings = read.get("findings").and_then(Value::as_array);'
derived "$collection" Line
within "$collection" Line '' '#[serde(rename_all = "camelCase")];'
within "$collection" Line '    pub key: String,'
line "$listed" \
  '    let finding = |one: &Value| one.get("key").and_then(Value::as_str) == Some(HELD);'
line "$listed" 'const HELD: &str = "held";'
# What says a pass rents nothing, the one answer that unmakes the
# measure: the measure's own reads of the three keys a pass's collection
# says or leaves out. One read by another name would take every pass
# as renting nothing, the measure unmade where a list goes stale, or
# none as such, the line unjudged for good where nothing is rented. A
# hold's `rents` isn't read: no hold's word unmakes the measure.
line "$listed" '    let hold = read.get("hold");'
line "$listed" '    let findings = read.get("findings");'
line "$listed" \
  '    findings.is_some_and(Value::is_array) && read.get("rent").is_none() && pass && !held(read)'
