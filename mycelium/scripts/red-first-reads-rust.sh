# shellcheck shell=bash
# The red-first check's reader of Rust's lines, in awk, which
# `rust_reader` says: each reader of Rust in red-first.sh opens with it.
# red-first.sh sources this from beside itself, before it goes anywhere
# else, and keeps what `rust_reader` says as `reads_rust`. `words_of`,
# at this file's end, is the one of those readers kept here: it says a
# test's words as a commit holds them.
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
