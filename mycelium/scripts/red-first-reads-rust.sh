# shellcheck shell=bash
# How the red-first check reads Rust. `rust_reader` says its reader of
# Rust's lines, in awk: each reader of Rust in red-first.sh opens with
# it, and that script, which sources this from beside itself before it
# goes anywhere else, keeps what it says as `reads_rust`. Under it stand
# the readers kept here, each of which asks `rust_reader` itself:
# `words_of`, which asks git for a file as a commit holds it and says a
# test's words there, `tests_of`, which asks git for one so and says the
# lines its own tests module opens and closes on, `weighed`, which reads
# a patch for the tests it adds, by `names_by`, `apart_said`, which
# says what the two readings `weighed` makes of a patch differ by, and
# `nul_in`, which says the file of a change that holds a byte no patch
# read into a shell keeps.
#
# What a line of Rust leaves open for the next, in awk: nothing where it
# ends in code, `s` in a plain string, `c` and how deep in block
# comments, which nest, or the mark that closes the raw string it ends
# in. A `//` comment runs to the line's end, a `'` opens a character
# only where its close stands two or more along, or as far along as the
# bytes of one character outside ASCII run under an awk that counts
# bytes, which would otherwise read such a character's close as
# another's opening; and a string is raw where `r`, after `b` or `c` or
# no letter, and any `#` come before its quote: after a `'` it is a
# lifetime's name, and opens none, and where it stands straight after a
# string's close or a character's, on the line that closed it, it is
# that one's suffix, as a macro may be handed one, and the string after
# it is plain: read raw, `"a"r"\"/*"` would leave a comment open that
# Rust never opens. An `r` that a raw name opens with, `r#r` or `r#br`,
# is a name's and the string after it plain, and so is one that follows
# a letter outside ASCII, which is a name's or a suffix's letter: only a
# space parts it from what came before, one of ASCII's six or of Rust's
# five outside it. A raw name opens only where its own `r` is parted so:
# after a letter outside ASCII that `r` ends a name or a suffix, and the
# `#r` after it opens a raw string: with that `r#` read as a raw name's
# opening, a raw string after a suffix that ends outside ASCII and `r#`
# would be read plain and leave a comment open that Rust never opens.
# Nor does one open where its `r` is the name a raw name before it
# opens: in `r#r#r"` the `#` after that name stands alone and the `r"`
# after it opens a raw string. A `'` with a character outside ASCII
# after it opens a character only where its close stands straight after
# that one character, counted as its bytes under an awk that counts
# bytes. Each of those, read as a raw string's opening or as a
# character's, would leave open a comment or a string that Rust never
# opens.
# What of the line stands outside every comment is left in `bare`, a
# space where a block comment stood, with its strings as they are. A
# file's first line is read by `opens_file`: Rust drops one that opens
# `#!` unless the first thing after it is `[`, spaces and comments
# apart, a comment that documents being a thing and no comment there
# (`/**` or `/*!`, but neither `/**/` nor `/***`; `///` or `//!`, but
# not `////`). The spaces are Rust's own, ASCII's that a line may hold
# and the five outside it, whatever a locale calls a space: by a
# locale's word the five would be no spaces where awk counts bytes, and
# a space that is none of Rust's would be one where it counts
# characters. Such a line is read as empty, whatever it holds. Where
# nothing follows the `#!` on its line but spaces and comments, what
# Rust makes of it lies further down than a line is read: the line is
# read as it stands, a hash with no bracket, which `misleads` has words
# for, and where it ends inside a comment `unplaced` says the reader
# can't tell. Each reader of a whole file reads its first line so, as
# the reader of a change does: taken as code, that line would have all
# under a comment it seemed to open read as the comment's. They ask
# nothing of `unplaced`: where the reader can't tell, the line is read
# as it stands. The characters outside ASCII are made here from their
# bytes, so this file holds none: one of two bytes, by whose length an
# awk says whether it counts bytes; Rust's five spaces; and the mark of
# bytes' order a file may open with, which Rust drops first.
# What `bare` holds less the words of its strings and characters, each
# left as its quotes alone, is left in `lean`: a bracket counted there
# is one Rust reads as a bracket, on whichever line its string began.
# `spans` says how many more of them a line opens than it shuts.
# `misleads` says of a line's `lean`, in words that end a refusal, what
# it holds that Rust reads and no rule of red-first's would, and nothing
# where it holds none. One is a line that opens with one of Rust's five
# blanks outside ASCII: each rule reads a line from its margin past
# ASCII's blanks, so such a line's attribute is none to it, and a line
# of that blank alone is a line of code. The other is an attribute whose
# hash, bracket and first word stand apart, a blank of Rust's, a comment
# or a line's end between them, wherever on the line: a rule reads no
# attribute there. Either hides an `#[ignore]` or a test, and rustfmt
# leaves some of each where they stand. A blank outside ASCII further
# along a line parts tokens as Rust parts them and is left to the reader
# of a test's words.
wide=$'\303\251'
wide_spaces=$'\302\205|\342\200\216|\342\200\217|\342\200\250|\342\200\251'
order_mark=$'\357\273\277'
rust_reader() {
  printf '%s\n' '
  function spans(line,  opened) {
    opened = gsub(/\[/, "", line)
    return opened - gsub(/\]/, "", line)
  }
  function misleads(lean,    wide) {
    wide = "'"${wide_spaces}"'"
    if (lean ~ "^[\t\v\f\r ]*(" wide ")")
      return "holds a line that opens, outside any comment or string, with one of the five" \
        " blanks outside ASCII that Rust reads as a blank and this reads as none: lay a" \
        " plain space there."
    gsub(wide, " ", lean)
    if (lean ~ /#!?([[:space:]]+\[|\[[[:space:]]|\[?[[:space:]]*$)/)
      return "holds an attribute whose hash, bracket and first word stand apart, a blank," \
        " a comment or a line\047s end between them, where this would read no attribute:" \
        " lay the three together on one line, and any comment above it."
    return ""
  }
  function byted(    k) {
    if (length("'"${wide}"'") < 2) return 0
    if (!trails_made) {
      for (k = 128; k < 192; k++) trails[sprintf("%c", k)] = 1
      trails_made = 1
    }
    return 1
  }
  function spaced(text,    n, k, known, long) {
    n = split("'"${wide_spaces}"'", known, "|")
    for (k = 1; k <= n; k++) {
      long = length(known[k])
      if (length(text) >= long && substr(text, length(text) - long + 1) == known[k]) return 1
    }
    return 0
  }
  function names_raw(text, shut,    last, lead) {
    if (text !~ /(^|[^A-Za-z0-9_])r#$/ || shut == length(text) - 1) return 0
    lead = substr(text, 1, length(text) - 2)
    if (lead == "") return 1
    last = substr(lead, length(lead), 1)
    if (last ~ /[\t\n\v\f\r -~]/) return !names_raw(lead, shut)
    return spaced(lead)
  }
  function raw_before(text, shut,    last) {
    if (text !~ /r$/) return 0
    sub(/[bc]?r$/, "", text)
    if (text == "") return 1
    if (names_raw(text, shut)) return 0
    last = substr(text, length(text), 1)
    if (last ~ /[\t\n\v\f\r -~]/) return last !~ /[A-Za-z0-9_\047]/
    return spaced(text)
  }
  function opens_file(line,    mark, rest, depth) {
    unplaced = 0
    mark = "'"${order_mark}"'"
    if (substr(line, 1, length(mark)) == mark) line = substr(line, length(mark) + 1)
    if (substr(line, 1, 2) != "#!") return line
    rest = substr(line, 3)
    for (;;) {
      sub("^([\t\v\f\r ]|'"${wide_spaces}"')+", "", rest)
      if (rest !~ /^\/\*/) break
      if (rest ~ /^\/\*(!|\*([^*\/]|$))/) return ""
      depth = 0
      do {
        if (!match(rest, /\*\/|\/\*/)) {
          unplaced = 1
          return line
        }
        depth += substr(rest, RSTART, 2) == "/*" ? 1 : -1
        rest = substr(rest, RSTART + 2)
      } while (depth)
    }
    return rest ~ /^(\[|$|\/\/([^\/!]|$)|\/\/\/\/)/ ? line : ""
  }
  function left_open(line, state,    i, j, c, depth, mark, kept, shut, drawn) {
    i = 1
    shut = 0
    bare = lean = ""
    kept = state ~ /^c/ ? 0 : 1
    drawn = state == "" ? 1 : 0
    while (i <= length(line)) {
      if (state == "") {
        if (!match(substr(line, i), /["\047\/]/)) break
        i += RSTART - 1
        c = substr(line, i, 1)
        if (c == "/") {
          if (substr(line, i, 2) == "//") {
            bare = bare substr(line, kept, i - kept)
            lean = lean substr(line, drawn, i - drawn)
            return ""
          }
          if (substr(line, i, 2) == "/*") {
            bare = bare substr(line, kept, i - kept) " "
            lean = lean substr(line, drawn, i - drawn) " "
            kept = drawn = 0
            state = "c1"
            i++
          }
          i++
        } else if (c == "\"") {
          mark = ""
          for (j = i - 1; j >= 1 && substr(line, j, 1) == "#"; j--) mark = mark "#"
          if (shut && (shut == j || (shut == j - 1 && substr(line, shut, 1) ~ /[bc]/))) state = "s"
          else if (raw_before(substr(line, 1, j), shut)) state = "\"" mark
          else state = "s"
          lean = lean substr(line, drawn, i - drawn + 1)
          drawn = 0
          i++
        } else if (substr(line, i + 1, 1) == "\\") {
          j = index(substr(line, i + 3), "\047")
          if (j) lean = lean substr(line, drawn, i - drawn) "\047\047"
          i += j ? j + 3 : 1
          if (j) shut = drawn = i
        } else {
          j = i + 2
          if (substr(line, i + 1, 1) !~ /[\t -~]/ && byted())
            while (substr(line, j, 1) in trails) j++
          if (substr(line, j, 1) == "\047") {
            lean = lean substr(line, drawn, i - drawn) "\047\047"
            i = j + 1
            shut = drawn = i
          } else i++
        }
      } else if (state == "s") {
        if (!match(substr(line, i), /["\\]/)) break
        i += RSTART - 1
        if (substr(line, i, 1) == "\\") i += 2
        else { state = ""; i++; shut = drawn = i; lean = lean "\"" }
      } else if (state ~ /^c/) {
        if (!match(substr(line, i), /\*\/|\/\*/)) return state
        i += RSTART + 1
        depth = substr(state, 2) + (substr(line, i - 2, 2) == "/*" ? 1 : -1)
        state = depth ? "c" depth : ""
        if (state == "") kept = drawn = i
      } else {
        j = index(substr(line, i), state)
        if (!j) break
        i += j - 1 + length(state)
        state = ""
        shut = drawn = i
        lean = lean "\""
      }
    }
    if (kept) bare = bare substr(line, kept)
    if (drawn) lean = lean substr(line, drawn)
    return state
  }
'
}

# The test `$3` as commit `$1` holds it in file `$2`: what stands above
# its test attribute from the first attribute there, back to a blank
# line or one whose code, a `//` comment after it set aside, ends in `}`
# or `;`, so an attribute over several lines, or with a comment under it
# or after it, is among them; and that attribute through the line its
# function closes on, or nothing. A line that ends inside a string or a
# comment ends no code, and a blank one inside either parts nothing, so
# an attribute whose string wraps is among them whole.
words_of() {
  git show "$1:./$2" 2> /dev/null | awk -v name="$3" "$(rust_reader)"'
    # The line up to a `//` that stands outside a plain string.
    function code_in(line,    i, c, quoted) {
      for (i = 1; i <= length(line); i++) {
        c = substr(line, i, 1)
        if (quoted) {
          if (c == "\\") i++
          else if (c == "\"") quoted = 0
        } else if (c == "\"") quoted = 1
        else if (c == "/" && substr(line, i + 1, 1) == "/") return substr(line, 1, i - 1)
      }
      return line
    }
    { was = open; open = left_open(NR == 1 ? opens_file($0) : $0, open) }
    said { next }
    taking {
      print
      if (substr($0, 1, length(margin) + 1) == margin "}") said = 1
      next
    }
    /^[[:space:]]*#\[(tokio::)?test([](]|$)/ {
      held = above == "" ? $0 : above "\n" $0
      above = ""
      holding = 1
      next
    }
    holding && /^[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
      holding = 0
      line = $0
      sub(/^[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
      sub(/[^A-Za-z0-9_].*$/, "", line)
      if (line != name) next
      print held
      print
      if ($0 ~ /\}[[:space:]]*$/) { said = 1; next }
      margin = $0
      sub(/[^[:space:]].*$/, "", margin)
      taking = 1
      next
    }
    holding { held = held "\n" $0; next }
    (was == "" && /^[[:space:]]*$/) ||
      (open == "" && (was == "" || was == "s") &&
        code_in(was == "s" ? "\"" $0 : $0) ~ /[};][[:space:]]*$/) { above = ""; next }
    above != "" { above = above "\n" $0; next }
    /^[[:space:]]*#\[/ { above = $0 }
  ' || true
}

# The lines a file's own tests module opens and closes on, as commit
# `$1` holds file `$2`: its `#[cfg(test)]` over `mod tests {`, and the
# first line after it that starts with `}` at the margin, or the line
# it opens on where it closes there too; then the first of the blank
# lines straight above it, or its own where none is. A line that
# starts inside a string or a comment is none of these. Nothing where
# it has no such module or the file can't be read.
tests_of() {
  git show "$1:./$2" 2> /dev/null | awk "$(rust_reader)"'
    { was = open; open = left_open(NR == 1 ? opens_file($0) : $0, open) }
    was != "" || said { next }
    opens && /^\}/ { print opens, NR, lead; opens = 0; said = 1; next }
    opens { next }
    /^[[:space:]]*$/ { if (!blank) blank = NR; at = 0; next }
    /^#\[cfg\(test\)\]$/ { at = NR; lead = blank ? blank : NR; blank = 0; next }
    { blank = 0 }
    at && /^(pub(\([a-z]+\))? )?mod tests \{.*\}[[:space:]]*$/ { print at, NR, lead; said = 1; next }
    at && /^(pub(\([a-z]+\))? )?mod tests \{/ { opens = at; next }
    { at = 0 }
  ' || true
}

# A function added under an added test attribute, the added lines
# between them (more attributes, each over as many lines as it takes)
# skipped. A test attribute reaching an unchanged line, another test
# attribute or the end before any function is printed as `?`, as no test
# can be named: but for an unchanged function's line that BASE held a
# test attribute straight over too, cut where the head's is added. That
# is a test that stood, its attribute written anew, and no test added:
# `stood_by` in red-first.sh reads it as one that stood, changed. It is
# `?` all the same under an `#[ignore` or a `#[cfg` other than
# `#[cfg(test)]` among its own attributes, or a `#[should_panic` added
# among them: each turns what a pass means, and none mends a clock. And
# the first function under a test attribute that
# stands unchanged, where that function's line is added and the file's
# patch cuts no function of its name: git lays a new test's lines over
# those of one cut beside it, so the attribute reads as unchanged and
# only the name as new. Named by nothing, such a test is judged by
# nobody, and they are common: 61 tests in 43 of 500 of main's merges. A
# name the file's patch cuts from under a test attribute, one that
# stands or is cut with it, is a test that stood, its line laid over a
# neighbour's, and is no test added; a function of the name cut from
# anywhere else is no test, and keeps no new test of its name unnamed. A
# test given a new name under its attribute is added by that name, since
# results are read by name. Between the attribute and its function stand
# only what was cut, more attributes, each over as many lines as it
# takes, lines of comment and empty ones: any other line ends the wait,
# as the end of a file's patch does, so a line of a string that reads as
# a test attribute names no function further down. A line is read as
# what of it stands outside every comment, by what the lines before it
# left open on its own side of the patch: one inside a comment of many
# lines is an empty one whatever it opens with, an attribute or a
# function written inside one is neither, and a line of code that opens
# `*` is code. These are said once a file's patch ends, after the rest.
# Asked as `named barred` it says, of the tests added whole and of
# these, only the ones whose own attributes, those that stand straight
# over the function with the test attribute among them, hold an
# `#[ignore` or a `#[cfg` other than `#[cfg(test)]`: under one that
# stood such a test may never run, and no added line says so. `names_by`
# says each with its file before it and a tab between, and reads the
# patch one of two ways: less its comments, as above, or, asked as
# `plain`, each line whole and a line of comment told by how it opens.
# Read less its comments it says a file with `!` for a name where the
# reader can't have kept its place in it: its lines end inside a comment
# or a string on either side, which no file Rust builds does, or its
# first line left `unplaced` set; and with `#`, and what `misleads` says
# of it, where a line of the head's side holds what Rust reads and no
# rule here would, but for a first line that left `unplaced` set.
names_by() {
  local reader
  reader=$(rust_reader)
  awk -v only="${1:-}" -v plain="${2:-}" "${reader}"'
  function of(line) {
    line = substr(line, 2)
    sub(/^[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    return line
  }
  function told(  at) {
    for (at = 1; at <= laid; at++)
      if (!(over[at] in cut) && (only == "" || at in barred)) print file "\t" over[at]
    laid = 0
    split("", cut)
    split("", barred)
    if (lost || open_adds != "" || open_cuts != "") print file "\t!"
    if (apart) print file "\t#\t" apart
    lost = apart = 0
  }
  function quiet(line) {
    if (!plain) return line ~ /^.[[:space:]]*$/
    if (line ~ /^.[[:space:]]*(\/\/.*)?$/) return 1
    if (line !~ /^.[[:space:]]*(\/\*|\*([[:space:]\/]|$))/) return 0
    return line !~ /\*\/.*[^[:space:]]/
  }
  function side(line, open,    text) {
    text = substr(line, 2)
    if (first[open]) {
      text = opens_file(text)
      if (unplaced) lost = 1
      first[open] = 0
    }
    return left_open(text, open == "adds" ? open_adds : open_cuts)
  }
  # `adds` is the line as the head holds it and `cuts` as BASE did, each
  # less its comments, and `adds_lean` and `cuts_lean` those less what
  # strings hold, by which brackets are counted; a line of one side
  # alone is itself on the other, where its mark matches nothing asked
  # of that side. A line that stands, in which the head reads code where
  # BASE read none, a comment or a string having held the whole of it
  # there, is a line added on the side of the head, and on that of BASE
  # stands as it did: a test that a change above it lets out of a
  # comment is a test added, though the patch adds no line of it. A line
  # the head shuts into a comment or a string so is one that stands on
  # both sides. What a side left open is dropped where a file is named,
  # at its `diff` line, once it is said whether the file before ended
  # with anything open, so that a file the patch holds no line of is
  # never said to end as the one before it did. It is dropped again
  # where the lines of the file begin, at its `@@`, the patch holding
  # every line of the file as one run of them: the lines that name the
  # file stand between, and a path may hold what opens a comment, as a
  # folder named `*` does. A rule one of those lines matches finds
  # nothing set, the `diff` line having cleared it. The first line of
  # each side is read as a file is opened, by `opens_file`. Read plain,
  # a line is itself on both sides and nothing is kept open.
  {
    adds = cuts = adds_lean = cuts_lean = $0
    if (!plain && /^[+ ]/) {
      top = first["adds"]
      open_adds = side($0, "adds")
      adds = substr($0, 1, 1) bare
      adds_lean = lean
      if (!(top && unplaced) && !apart) apart = misleads(lean)
    }
    if (!plain && /^[- ]/) {
      open_cuts = side($0, "cuts")
      cuts = substr($0, 1, 1) bare
      cuts_lean = lean
    }
    if (/^ / && cuts_lean ~ /^[[:space:]]*$/ && adds_lean !~ /^[[:space:]]*$/) {
      adds = "+" substr(adds, 2)
    }
  }
  /^@@/ {
    open_adds = open_cuts = ""
    first["adds"] = first["cuts"] = 1
  }
  adds ~ /^[+ ]/ {
    bars = guard
    turned = turns
    if (within > 0 || adds ~ /^.[[:space:]]*#/) {
      line = adds
      gsub(/#\[cfg\(test\)\]/, "", line)
      if (line ~ /#!?\[[[:space:]]*(ignore|cfg)/) guard = 1
      if (line ~ /^\+.*#!?\[[[:space:]]*should_panic/) turns = 1
      within += spans(adds_lean)
    } else if (!quiet(adds)) guard = turns = 0
  }
  adds ~ /^\+[[:space:]]*#\[(tokio::)?test([](]|$)/ {
    if (armed && only == "") print file "\t?"
    armed = 1
    next
  }
  armed && adds ~ /^\+[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    line = adds
    sub(/^\+[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    if (only == "" || bars) print file "\t" line
    armed = 0
    next
  }
  armed && stood && adds ~ /^ [[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    if (!bars && !turned) armed = 0
  }
  armed && adds ~ /^\+/ { next }
  armed {
    if (only == "") print file "\t?"
    armed = 0
  }
  /^diff / {
    told()
    open_adds = open_cuts = ""
    file = $0
    sub(/^diff --git .* b\//, "", file)
    held = 0
    stood = 0
    guard = turns = 0
    within = 0
  }
  stood && cuts ~ /^-[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    cut[of(cuts)] = 1
    stood = 0
  }
  stood && cuts ~ /^[ -]/ {
    if (was > 0 || cuts ~ /^.[[:space:]]*#/) was += spans(cuts_lean)
    else if (!quiet(cuts)) stood = 0
  }
  cuts ~ /^[ -][[:space:]]*#\[(tokio::)?test([](]|$)/ {
    stood = 1
    was = spans(cuts_lean)
  }
  adds ~ /^ [[:space:]]*#\[(tokio::)?test([](]|$)/ {
    held = 1
    deep = spans(adds_lean)
    next
  }
  held && adds ~ /^\+[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    over[++laid] = of(adds)
    if (bars) barred[laid] = 1
    held = 0
    next
  }
  held && adds ~ /^[+ ]/ {
    if (deep > 0 || adds ~ /^.[[:space:]]*#/) deep += spans(adds_lean)
    else if (!quiet(adds)) held = 0
  }
  END {
    if (armed && only == "") print file "\t?"
    told()
  }
'
}
# Both readings of a patch weighed, a line each: `N` and a name the
# reading less its comments has, which is what is judged; `S`, a file
# and what of its head's side would be misread; `L` and a file that
# reader can't have kept its place in, each name the plain reading has
# there and it lacks said as `N` beside, so that no such file is named
# fewer than the plain reading named it; and `A`, a file and a name the
# plain reading alone has anywhere else: a test written inside a
# comment, or one below a line the reader misread and closed again,
# which no file's end shows. A name is weighed in its own file and as
# often as each reading has it there. Either reading failing fails this,
# so that a reader that died names nothing rather than leaving its names
# to be said as the plain reading's alone. Were the reading less its
# comments the only one, a line it misread would hide every test below
# it in that file with nothing said.
weighed() {
  local patch less whole died
  patch=$(cat)
  less=$(names_by "${1:-}" "" <<< "${patch}")
  died=$?
  ((died == 0)) || return 1
  whole=$(names_by "${1:-}" plain <<< "${patch}")
  died=$?
  ((died == 0)) || return 1
  printf '%s\n=\n%s\n' "${less}" "${whole}" | awk -F '\t' '
    $0 == "" { next }
    $0 == "=" { plain = 1; next }
    !plain && $2 == "!" { lost[$1] = 1; print "L\t" $1; next }
    !plain && $2 == "#" { print "S\t" $1 " " $3; next }
    !plain { got[$1, $2]++; print "N\t" $2; next }
    got[$1, $2] > 0 { got[$1, $2]--; next }
    $1 in lost { print "N\t" $2; next }
    { print "A\t" $1 "\t" $2 }
  '
}
# What the two readings of a patch on standard input differ by, said,
# and the sentence that counts it left in the variable `$1` names. What
# the plain reading alone names is said, a line a name, and counted, 0
# on almost every head: a name above 0 is read by the head's writer, as
# a test written inside a comment, which is none, or as one this reader
# lost, which is then judged by hand. A file the reader lost its place
# in is said beside, once, on standard error, by what the whole change
# holds of it: a commit of the range read by itself says none. What
# Rust reads and no rule here would hides an `#[ignore]` or a test, so
# a head that lays it is not judged, in the words `misleads` has for
# it, and the run ends there, 2.
apart_said() {
  local both apart lone lone_count=0
  both=$(weighed)
  awk -F '\t' '
    $1 == "L" {
      print "red-first: " $2 " is read here with no place kept in it: it ends inside a" \
        " comment or a string, or its first line opens `#!` into a comment. The tests" \
        " the plain reading names there are named as well."
    }
  ' <<< "${both}" >&2
  if apart=$(grep -m 1 '^S' <<< "${both}"); then
    echo "Can't judge: ${apart#S?}"
    exit 2
  fi
  lone=$(awk -F '\t' '$1 == "A" { print $2 ": " $3 " is named by the plain reading alone" }' \
    <<< "${both}")
  if [[ -n ${lone} ]]; then
    echo "${lone}"
    lone_count=$(grep -c '' <<< "${lone}")
  fi
  printf -v "$1" 'Named by the plain reading alone: %s.' "${lone_count}"
}
# Which Rust file of the change from `$1` to `$2` holds a NUL byte,
# said as the words a refusal ends on, or nothing where none does. A
# patch read into a shell's variable, as each here is, loses every NUL
# byte in it: a character that held one closes a byte early for the
# reader, the string after it is read as code, and a test under what
# that string would open is read as none, named by the plain reading
# alone and judged by nothing. So each patch the check reads is asked
# for first, as the rest of the line says a patch is, and counted
# before a shell holds it: each commit's of the range that is no merge,
# then the whole change's. Either side of a patch counts, and a line
# it shows as left alone, so a change that takes such a byte out of a
# file main holds, or lays a line in one, is refused as well; none of
# main's Rust holds one. Where git fails it says `?` alone, as no
# file's name is.
nul_in() {
  local base=$1 head=$2 pairs from to files file held count died
  shift 2
  pairs=$(git rev-list --no-merges --format='%P %H' --no-commit-header "${base}..${head}")
  died=$?
  while ((died == 0)) && read -r from to; do
    [[ -n ${to} ]] || continue
    count=$(nuls_of "$@" "${from}" "${to}" -- '*.rs')
    died=$?
    ((died == 0 && count > 0)) || continue
    files=$(git -c core.quotePath=false diff --no-renames --name-only --relative \
      "${from}" "${to}" -- '*.rs')
    died=$?
    held="a Rust file"
    while ((died == 0)) && IFS= read -r file; do
      [[ -n ${file} ]] || continue
      count=$(nuls_of "$@" --no-renames "${from}" "${to}" -- ":(literal)${file}")
      died=$?
      ((died == 0 && count > 0)) || continue
      held=${file}
      break
    done <<< "${files}"
    ((died == 0)) || break
    echo "${held} holds a NUL byte between ${from:0:12} and ${to:0:12}, and the shell this" \
      "reads a patch in drops that byte, so a test under it could be read as none: write" \
      "the byte as an escape, a backslash and 0, in each commit that holds it, then run" \
      "this again."
    return 0
  done <<< "${pairs}"$'\n'"${base} ${head}"
  ((died == 0)) || echo '?'
}
# How many NUL bytes the patch git makes of what it is asked here
# holds. Its pipe fails where git does, which it sets for itself: it is
# asked in a shell of its own.
nuls_of() {
  set -o pipefail
  git diff "$@" | tr -cd '\000' | wc -c
}
