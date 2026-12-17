# shellcheck shell=bash
# The red-first check's cases of a test's words: a test that arrives in
# another file is the same test where Rust reads the same words there,
# and another where it does not; of a byte the shell can't hold as it
# reads a patch, under which a test would be read as none; and of a
# test whose attribute alone is written anew, which is one that stood,
# changed. Sourced by red-first-names-test.sh once its repository
# stands, and laid through its `commit`.

: "${check:?Source red-first-words-cases.sh from red-first-names-test.sh}" "${failed:?}"

# A case moved out of a module to the top of another file, `held` there
# and `laid` here, under `#[test]` or the lines given in its place.
moves() {
  local branch=$1 held=$2 laid=$3
  git checkout -q -b "from-${branch}" main
  printf '%s\n' 'mod a {' "${4:-    #[test]}" '    fn upper() {' "${held}" '    }' '}' \
    > tests/from.rs
  echo 'plain weak calm still spare upper twin' > src/lib.rs
  commit 'feat(tests): one stands'
  git checkout -q -b "to-${branch}" "from-${branch}"
  printf '%s\n' 'mod a {' '}' > tests/from.rs
  printf '%s\n' "${5:-#[test]}" 'fn upper() {' "${laid}" '}' > tests/to.rs
  commit 'refactor(tests): move a case and lay it again'
}
# What the check makes of the move, asked once where awk counts bytes
# and, of words that hold a character outside ASCII, once more where it
# counts characters, as `wide` names a locale for: `same` wants the
# case said as moved, and anything else wants it judged as a test
# added and not said as moved. A file read less surely gives the second
# too, so a case that wants it stands beside one of its shape that
# wants the first.
asked() {
  local branch=$1 same=$2 why=$3 words=$4 ways=C way said got
  if [[ -n ${wide} ]] && LC_ALL=C grep -q '[^ -~]' <<< "${words//[$'\t\n\f']/}"; then
    ways+=" ${wide}"
  fi
  for way in ${ways}; do
    got=0
    said=$(LC_ALL=${way} bash "${check}" "from-${branch}" "to-${branch}" 2>&1) || got=$?
    if [[ -n ${same} ]]; then
      ((got == 0)) && [[ ${said} == *"Cases that only changed file: 1."* ]] && continue
    elif ((got != 0)) && [[ ${said} == *"prove nothing of HEAD's change: upper"* &&
      ${said} != *"only takes back what"* &&
      ${said} != *"moved, the same words in another file"* ]]; then
      continue
    fi
    echo "FAIL ${why}, asked as ${way}: it exited ${got}, saying: ${said}" >&2
    failed=1
  done
}
across() {
  moves "${1}" "${2}" "${3}" "${5:-}" "${6:-}"
  asked "${1}" "" "${4}" "${2}${3}${5:-}${6:-}"
}
along() {
  moves "${1}" "${2}" "${3}" "${5:-}" "${6:-}"
  asked "${1}" same "${4}" "${2}${3}${5:-}${6:-}"
}
# The byte a kept line end is told as is one a file can hold, and so are
# the two a string's line end and its tab are told as and the one a raw
# string is kept behind and a name's tests end by: a file that holds one
# is read less surely and moves none, so a line joined onto a comment
# across the first reads as no line's end, a string that holds the
# second or third as no string that held the end or the tab, and a test
# the fourth stands in as no test read whole.
across ended $'        let it = 1; // why\n        assert!(it > 0); // sure' \
  $'    let it = 1; // why\036assert!(it > 0); // sure' \
  "a line joined onto a comment across the byte a line end is told as is lost"
across tabbed $'        let it = "a\tb";' $'    let it = "a\035b";' \
  "a string whose tab became the byte a tab is told as is another string"
across strung $'        let it = "a\nb";' $'    let it = "a\034b";' \
  "a string whose line end became the byte one is told as is another string"
across pieced $'        let it = m!(a\037b);' $'    let it = m!(a\037b);' \
  "a test that holds the byte a name's tests end by is no test read whole"
# A test's words are read as Rust reads them: a string, a raw string, a
# character and a comment each found as Rust finds it, a carried string
# told by its value, and code by its tokens. Each case says which.
across unspaced $'        assert_eq!(\n            said(), "no such cell",\n        );' \
  '    assert_eq!(said(), "no suchcell");' \
  "a string that lost a blank as it moved is another string"
along spaced $'        assert_eq!(\n            said(), "no such cell",\n        );' \
  '    assert_eq!(said(), "no such cell");' \
  "a string that kept its blanks, its line laid again, moved"
across columned $'        let it = "a\tb\tc  d";' $'    let it = "a\tb\tc d";' \
  "a string that lost a blank past its two tabs is another string"
along carried $'        let it = "no such \\\n            cell";' \
  $'    let it = "no such \\\n      cell";' \
  "a carried string set in less as it moves is the same string"
along wrapped $'        let it = "a \\\n\t\tb \\\n\t\tc";' $'    let it = "a b \\\n      c";' \
  "a string carried over three lines under tabs, wrapped anew, is the same string"
along marked $'        let it = "//a \\\n            b";' $'    let it = "//a \\\n      b";' \
  "a carried string that holds the comment's mark, set in less, is the same string"
along stringed $'        let it = "a//b";\n        let so = 1;' '    let it = "a//b"; let so = 1;' \
  "a line joined onto one whose string holds the comment's mark is the same code"
across uncarried $'        let it = "no such \\\n            cell";' \
  $'    let it = "no such\\\n      cell";' \
  "a carried string that lost the blank before its backslash is another string"
across unbacked $'        let it = "a\\\n            b";' $'    let it = "a\n      b";' \
  "a string that lost the backslash that carried it as it moved is another string"
across set-in $'        let it = "a\n            b";' $'    let it = "a\n      b";' \
  "a string written over lines with no backslash, set in anew, is another string"
across unended $'        let it = "a\\\n            n";' $'    let it = "a\\n";' \
  "a carried string whose line end is lost and whose backslash stays is another string"
across fed $'        let it = "a \\\n\fb";' $'    let it = "a \\\nb";' \
  "a carried string that lost the form feed under its backslash is another string"
across rawed $'        let it = r"a \\\n            b";' $'    let it = r"a \\\n      b";' \
  "a raw string that is set in less under its backslash is another string"
along raw-lined $'        let it = r"a\n  b";' $'    let it = r"a\n  b";' \
  "a raw string over lines that keeps how far each is set in moved"
across hashed $'        let it = r#"a \\\n            b"#;' $'    let it = r#"a \\\n      b"#;' \
  "a raw string under a hash that is set in less under its backslash is another string"
across cornered $'        let it = r#"a" "b \\\n            c"#;' \
  $'    let it = r#"a" "b \\\n      c"#;' \
  "a raw string that holds a quote, set in less under a later backslash, is another string"
across parted '        let it = m!(r "a");' '    let it = m!(r"a");' \
  "an r a blank parts from a quote is a name before a string, and no raw string"
across raw-bytes '        let it = m!(br #"a"#);' '    let it = m!(br#"a"#);' \
  "a blank between a byte string's r and its hash is the test's own"
across sided '        let it = m!("x" r"a");' '    let it = m!("x"r"a");' \
  "a raw string a blank parts from a string is no r that ends that string before a plain one"
across blanked $'        let it = "user\n".contains("z");' $'    let it = "user ".contains("z");' \
  "a string whose line end became a blank as it moved is another string"
across lined $'        let it = "a\n\nc";' $'    let it = "a\nc";' \
  "a string that lost its empty line is another"
across slashed $'        let it = "a\n// b\nc";' $'    let it = "a\nc";' \
  "a string that lost its line that opens with the comment's mark is another"
one='        let it = 1;'
across armed "${one}" "${one}" "an attribute's string that lost its empty line is another" \
  $'    #[test]\n    #[should_panic(expected = "a\n\nb")]' \
  $'#[test]\n#[should_panic(expected = "a\nb")]'
along armed-whole "${one}" "${one}" "an attribute's string that kept its empty line moved" \
  $'    #[test]\n    #[should_panic(expected = "a\n\nb")]' \
  $'#[test]\n#[should_panic(expected = "a\n\nb")]'
across slanted "${one}" "${one}" "and one that lost its line that opens with the comment's mark" \
  $'    #[test]\n    #[should_panic(expected = "a\n// x\nb")]' \
  $'#[test]\n#[should_panic(expected = "a\nb")]'
across led "${one}" "${one}" "a string over a test's attribute that lost its empty line is new" \
  $'    #[cfg_attr(a, doc = "a\n\nb")]\n    #[test]' $'#[cfg_attr(a, doc = "a\nb")]\n#[test]'
along led-whole "${one}" "${one}" "one over a test's attribute that kept its empty line moves" \
  $'    #[cfg_attr(a, doc = "a\n\nb")]\n    #[test]' $'#[cfg_attr(a, doc = "a\n\nb")]\n#[test]'
# An attribute's brackets are counted less what its strings hold, on
# whichever line a string began. A bracket a string holds leaves no
# attribute open, so a case under one is read whole and moves; and one
# a string holds on its second line ends no attribute, so an attribute
# laid above that one is over the case, which is another for it.
along strung-open "${one}" "${one}" "a case under a string that holds a bracket moves" \
  $'    #[test]\n    #[should_panic(expected = "an open [")]' \
  $'#[test]\n#[should_panic(expected = "an open [")]'
across shut-under "${one}" "${one}" "an attribute over a string's shut bracket is the case's" \
  '' $'#[ignore]\n#[doc = "a ]\n b"]\n#[test]'
along aligned '        let it = m!(r#"a"b"#,   x, "c");' '    let it = m!(r#"a"b"#, x, "c");' \
  "code after a raw string that holds a quote is code, its blanks laid again"
along chared $'        let it = [\'"\',   1, \'"\'];' $'    let it = [\'"\', 1, \'"\'];' \
  "code between two characters that hold a quote is code, its blanks laid again"
across worded '        let it = a as u8;' '    let it = aas u8;' \
  "a blank between two names is the test's own"
across digited '        let it = m!(x 1);' '    let it = m!(x1);' \
  "a blank between a name and a digit is the test's own"
across figured '        let it = m!(1 2);' '    let it = m!(12);' \
  "a blank between two digits is the test's own"
across scored '        let it = m!(a _b);' '    let it = m!(a_b);' \
  "a blank between a name and an underscore is the test's own"
# A blank that parts what Rust would read as one without it, the blank
# where the `~` stands: two marks that are one joined, a mark and the
# `=` that ends one, and the edges of the rules for an `r` and a number.
glue=0
for glued in 'm!(a =~= b)' 'm!(a &~& b)' 'm!(a |~| b)' 'm!(a <~< b)' 'm!(a -~> b)' 'm!(a =~> b)' \
  'm!(a >~> b)' 'm!(a :~: b)' 'm!(a .~. b)' 'm!(a <~- b)' 'm!(a /~/ b // c' 'm!(a /~* b */ b)' \
  'm!(a /* b *~/ c */ b)' '1; /*~* a */' '1; /*~! a */' '1; /**~*/' '1; //~! a' 'm!(a, 1~.0)' \
  'm!(-1~.0)' 'm!(1~.-2)' 'm!(..1~.0)' 'm!(1_.~x)' 'm!(1.~r"a")' 'm!(a, r~#b)' \
  $'m!(\342\200\216r~#a)' $'m!(\342\200\2161~.0)'; do
  across "glued$((glue += 1))" "        let it = ${glued/\~/ };" "    let it = ${glued/\~/};" \
    "a blank that parts what Rust could read as one is the test's own: ${glued/\~/ }"
done
for left in - ! '<' '>' + '*' / % ^ '&' '|' ..; do
  across "ended$((glue += 1))" "        let it = m!(a ${left} = b);" \
    "    let it = m!(a ${left}= b);" \
    "a blank before the = that ends a mark is the test's own: ${left} ="
done
across dot-ended '        let it = m!(a . = b);' '    let it = m!(a .= b);' \
  "a blank between a dot and an = is the test's own, the two being part of a mark"
along chained $'        let it = a()?\n            .b();' '    let it = a()?.b();' \
  "a chain joined at its question mark as it moves is the same code"
along fielded $'        let it = a1\n            .0\n            .b();' '    let it = a1.0.b();' \
  "a chain joined at a field's number as it moves is the same code"
along stepped $'        let it = a.0\n            .1;' '    let it = a.0.1;' \
  "a chain joined between two fields' numbers reads as the same code, which Rust lexes apart"
along summed $'        let it = 1\n            .max(2);' '    let it = 1.max(2);' \
  "a chain joined at a number a name's dot follows as it moves is the same code"
across pointed '        let it = m!(1 .0);' '    let it = m!(1.0);' \
  "a blank between a number and a dot no name follows is the test's own"
along spread '        let it = m!(1 . , 2 . );' '    let it = m!(1 ., 2 .);' \
  "a blank after the dot a blank parts from its number is out, the code the same"
across dotted '        let it = m!(1. e5);' '    let it = m!(1.e5);' \
  "a blank after a number's dot is the test's own"
across lifed "        let it = m!('a 'b);" "    let it = m!('a'b);" \
  "a blank between two lifetimes is the test's own"
along bounded "        let it = m!('a,   x, 'b);" "    let it = m!('a, x, 'b);" \
  "code between two lifetimes is code, its blanks laid again"
across accented $'        let it = m!(\303\251 \303\251);' $'    let it = m!(\303\251\303\251);' \
  "a blank between two names outside ASCII is the test's own"
along widely $'        let it = m!(a,\342\200\250  b);' '    let it = m!(a, b);' \
  "one of Rust's blanks outside ASCII is a blank, and laid again the code is the same"
across prefixed '        let it = m!(b "a");' '    let it = m!(b"a");' \
  "a blank between a name and a string is the test's own"
across suffixed '        let it = m!("a" b);' '    let it = m!("a"b);' \
  "a blank between a string and a name is the test's own"
across hatched '        let it = m!(r #a);' '    let it = m!(r#a);' \
  "a blank between an r and its hash is the test's own"
across hooked '        let it = m!(r# a);' '    let it = m!(r#a);' \
  "a blank between a raw name's hash and its letters is the test's own"
# A test a line of its string, of its raw string or of its comment cut
# short, the line reading as its closing one, moves as none, though each
# side reads the same words as far as the cut.
across cut $'        let it = "a \\\n    }\n        ";' $'    let it = "a \\\n}\n    ";' \
  "a test a carried string's line cut short is told as no other test"
across cut-raw $'        let it = r"a\n    }\n        ";' $'    let it = r"a\n}\n    ";' \
  "a test a raw string's line cut short is told as no other test"
across cut-noted $'        let it = 1; /* a\n    }\n        */' $'    let it = 1; /* a\n}\n    */' \
  "a test a comment's line cut short is told as no other test"
# A raw string is kept as written, the blanks its lines open with among
# them, so a test one cuts short reads the same in two files only where
# both hold it as far in: such a one is told as no other test too.
twice=('    #[test]' '    fn upper() {' '        let it = r"a' '    }' '        ";' '    }')
git checkout -q -b from-cut-alike main
printf '%s\n' 'mod a {' "${twice[@]}" '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands'
git checkout -q -b to-cut-alike from-cut-alike
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' 'mod b {' "${twice[@]}" '}' > tests/to.rs
commit 'refactor(tests): move a case a raw string cuts short'
asked cut-alike "" \
  "a test a raw string's line cut short the same way in both files is no test moved" ""
# Two tests of one name in a file are each read by itself, so the
# second's quote shuts no string the first left open: laid again with
# the second in a comment, which adds no name, the two would else read
# as one case moved.
git checkout -q -b from-cut-twice main
printf '%s\n' 'mod a {' "${twice[@]}" '}' 'mod b {' "${twice[@]}" '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): two of a name stand'
git checkout -q -b to-cut-twice from-cut-twice
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' 'mod a {' "${twice[@]}" '}' '/*' 'mod b {' "${twice[@]}" '}' '*/' > tests/to.rs
commit 'refactor(tests): move two of a name a raw string cuts short'
asked cut-twice "" "two tests of a name a raw string cuts short are each told as no other test" ""
# And two of a name that nothing cuts short, the second in a comment in
# both files, read the same in each: the case moved.
unbroken=('    #[test]' '    fn upper() {' '        let it = 1;' '    }')
git checkout -q -b from-twice-whole main
printf '%s\n' 'mod a {' "${unbroken[@]}" '}' '/*' 'mod b {' "${unbroken[@]}" '}' '*/' \
  > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands over its copy in a comment'
git checkout -q -b to-twice-whole from-twice-whole
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' 'mod a {' "${unbroken[@]}" '}' '/*' 'mod b {' "${unbroken[@]}" '}' '*/' \
  > tests/to.rs
commit 'refactor(tests): move a case and its copy in a comment'
asked twice-whole same "a case moved with its copy in a comment is the same two tests moved" ""
# A comment is found as Rust finds one. A case laid again whole inside
# one is no test there, so it left its file and no file took it; and one
# laid again under a test attribute a comment stands before on its line
# is a test there, another for the comment's words, and none that left;
# changed where it stands by a `test` commit, it is run on main's code.
git checkout -q -b from-noted-whole main
printf '%s\n' 'mod a {' "${unbroken[@]}" '}' > tests/from.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands'
git checkout -q -b to-noted-whole from-noted-whole
printf '%s\n' 'mod a {' '}' > tests/from.rs
printf '%s\n' '/*' "${unbroken[@]}" '*/' > tests/to.rs
commit 'refactor(tests): move a case into a comment'
expect 0 from-noted-whole to-noted-whole \
  "left its file, and no file of the change takes it: upper" \
  "a case moved whole into a comment is said as one that left"
across after-note "${one}" "${one}" "a case under a comment and its test attribute is another" \
  '' '/* why */ #[test]'
unsaid from-after-note to-after-note "left its file" "and is none that left"
git checkout -q -b less-after-note to-after-note
relaid tests/to.rs "${one}" '        let it = 2;'
commit 'test(tests): ask another thing of the case'
echo 'plain weak calm still spare upper twin more' > src/lib.rs
commit 'fix(src): hold more'
expect 0 to-after-note less-after-note "stood, changed, passes on main's code: upper" \
  "and one so laid that a test commit changes is run on main's code"
# The lines over a test are read by that reader too. A helper under an
# attribute whose string holds what opens a comment is no line of the
# test below it, and an attribute inside a comment that a line of code
# left open is none: a `test` commit that changes either changes no
# test that stood.
git checkout -q -b from-mark-held main
printf '%s\n' '#[doc = "a /*' ' b"]' 'fn helper() {}' "${unbroken[@]}" > tests/to.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands under a helper'
git checkout -q -b to-mark-held from-mark-held
relaid tests/to.rs 'fn helper() {}' 'fn helper() -> u8 { 0 }'
commit 'test(tests): the helper says more'
expect 0 from-mark-held to-mark-held "Tests that stood, changed: 0." \
  "a helper under a string that holds a comment's mark is no line of the test below it"
git checkout -q -b from-note-open main
printf '%s\n' 'fn helper() {} /* why' '   so' '*/' "${unbroken[@]}" > tests/to.rs
echo 'plain weak calm still spare upper twin' > src/lib.rs
commit 'feat(tests): one stands under a long comment'
git checkout -q -b to-note-open from-note-open
relaid tests/to.rs '   so' '#[ignore]'
commit 'test(tests): the comment names an ignore'
expect 0 from-note-open to-note-open "Tests that stood, changed: 0." \
  "an attribute inside a comment a line of code left open is none of the test's"
# An attribute whose hash, bracket and first word a blank, a comment or
# a line's end parts is one to Rust and would be none here, so a head
# that holds one is not judged, wherever on a line it opens: over a case
# that moves, and over a pin in a file that stood. A comment past an
# attribute's first word parts nothing.
parted=0
for apart in '#/* */[ignore]' $'#[ // why\n  ignore]' $'#\n[ignore]' '# [ignore]' \
  $'//! a page\n#![\n  ignore]' '#[ ignore]' '#[/* why */ignore]' \
  $'fn helper() {} #\n[ignore]' 'fn helper() {} # [ignore]'; do
  moves "apart$((parted += 1))" "${one}" "${one}" '' "${apart}"$'\n#[test]'
  expect 2 "from-apart${parted}" "to-apart${parted}" \
    "tests/to.rs holds an attribute whose hash, bracket and first word stand apart" \
    "a head that lays an attribute apart is not judged: ${apart//$'\n'/\\n}"
done
moves hid "${one}" "${one}" '' '#[/* why */test]'
expect 2 from-hid to-hid \
  "tests/to.rs holds an attribute whose hash, bracket and first word stand apart" \
  "a head whose test attribute a comment parts is not judged as one that lost its test"
git checkout -q -b pin-apart from-noted-whole
printf '%s\n' 'mod a {' "${unbroken[@]}" '    #/* */[ignore]' '    #[test]' '    fn twin() {' \
  "${one}" '    }' '}' > tests/from.rs
commit 'test(tests): pin the twin'
expect 2 from-noted-whole pin-apart \
  "tests/from.rs holds an attribute whose hash, bracket and first word stand apart" \
  "a pin under an attribute laid apart is not judged"
across word-kept "${one}" "${one}" "a comment past an attribute's first word parts nothing" \
  '' $'#[cfg_attr(all(), // why\n  ignore)]\n#[test]'
# Rust reads five blanks outside ASCII as blanks and a rule here reads a
# line from its margin past ASCII's alone, so a line that opens with one
# hides its attribute from every rule, and rustfmt leaves it there where
# it is either of the two that say which way words run; one inside an
# attribute's opening parts it as a blank does. A head that holds either
# is not judged, where awk counts bytes and where it counts characters;
# one inside a string or a comment parts nothing.
for blank in $'\302\205' $'\342\200\216' $'\342\200\217' $'\342\200\250' $'\342\200\251'; do
  moves "blank$((parted += 1))" "${one}" "${one}" '' "${blank}"$'#[ignore]\n#[test]'
  for way in C ${wide}; do
    LC_ALL=${way} expect 2 "from-blank${parted}" "to-blank${parted}" \
      "tests/to.rs holds a line that opens, outside any comment or string, with one of" \
      "a head with a blank outside ASCII before an attribute is not judged, asked as ${way}"
  done
done
moves blank-within "${one}" "${one}" '' $'#[/**/\342\200\216ignore]\n#[test]'
expect 2 from-blank-within to-blank-within \
  "tests/to.rs holds an attribute whose hash, bracket and first word stand apart" \
  "a head with a blank outside ASCII inside an attribute's opening is not judged"
along blank-held $'        let it = "a\342\200\250b"; // c\342\200\216d' \
  $'    let it = "a\342\200\250b"; // c\342\200\216d' \
  "a blank outside ASCII in a string or a comment parts nothing of the code"
# A file's first line that opens `#!` is an attribute's to Rust where a
# `[` follows it, each of Rust's blanks and comments that document
# nothing apart, on that line or a later one, and rustfmt leaves some of
# each. So laid it is an attribute apart, and a head that holds one is
# not judged, where awk counts bytes and where it counts characters; a
# first line Rust drops, as it does for a comment that documents, parts
# nothing.
for apart in $'#!\n[cfg(any())]' $'#!// why\n[cfg(any())]' $'#!//// why\n[cfg(any())]' \
  '#!/* why */[cfg(any())]' '#! [cfg(any())]' '#!/**/ [cfg(any())]' '#!/*** */ [cfg(any())]' \
  $'#! \t\f\v\r\302\205\342\200\216\342\200\217\342\200\250\342\200\251[cfg(any())]' \
  $'#!/* */\302\205/* */\342\200\251[cfg(any())]'; do
  moves "apart$((parted += 1))" "${one}" "${one}" '' "${apart}"$'\n#[test]'
  for way in C ${wide}; do
    LC_ALL=${way} expect 2 "from-apart${parted}" "to-apart${parted}" \
      "tests/to.rs holds an attribute whose hash, bracket and first word stand apart" \
      "a first line's attribute laid apart is not judged, asked as ${way}: ${apart//$'\n'/\\n}"
  done
done
for dropped in '#!//! a page' '#!/// a page'; do
  along "dropped$((parted += 1))" "${one}" "${one}" \
    "a first line Rust drops for its comment parts nothing: ${dropped}" '' "${dropped}"$'\n#[test]'
done
# A test whose lines stand and which the change brings into being: it
# takes away what kept Rust from reading them, a comment's opening or
# a string's, and cuts or adds no line of the test. `was` is the file
# on main and `now` at the head. The code names the test, so it passes
# on main's code: read as a test added it proves nothing, and read by
# its added lines alone the change would add no test.
wakes() {
  local branch=$1 was=$2 now=$3 why=$4
  git checkout -q -b "asleep-${branch}" main
  printf '%s\n' "${was}" > tests/asleep.rs
  echo 'plain weak calm still spare upper' > src/lib.rs
  commit 'feat(tests): one sleeps'
  git checkout -q -b "awake-${branch}" "asleep-${branch}"
  printf '%s\n' "${now}" > tests/asleep.rs
  commit 'fix(tests): wake it'
  judged "asleep-${branch}" "awake-${branch}" "prove nothing of HEAD's change: upper" "${why}"
}
woke=$'#[test]\nfn upper() {}'
wakes bared $'/*\n'"${woke}"$'\n*/' "${woke}" \
  "a test the comment around it was cut from is a test added"
wakes lined $'/* a\n'"${woke}"$'\n// */' $'// a\n'"${woke}"$'\n// */' \
  "a test one changed line above it lets out of a comment is a test added"
wakes unstrung $'const S: &str = r#"\n'"${woke}"$'\n"#;' "${woke}" \
  "a test the raw string around it was cut from is a test added"
wakes under $'#[test]\n/*\nfn upper() {}\n*/\nfn lower() {}' \
  $'#[test]\nfn upper() {}\nfn lower() {}' \
  "a function let out of a comment under a test attribute that stands is a test added"
wakes laden $'/*\n#[test]\n#[allow(unused)]\nfn upper() {}\n*/' \
  $'#[test]\n#[allow(unused)]\nfn upper() {}' \
  "a test let out of a comment with an attribute more over its function is a test added"
wakes topped $'/*\n#[allow(unused)]\nfn upper() {}\n*/' \
  $'#[test]\n#[allow(unused)]\nfn upper() {}' \
  "a function let out of a comment under a test attribute added over it is a test added"
# A comment above a test laid another way, the test read on both sides
# as it was, wakes nothing.
git checkout -q -b asleep-never main
printf '%s\n' '/* a */' "${woke}" > tests/asleep.rs
commit 'feat(tests): one stands under a comment'
git checkout -q -b awake-never asleep-never
printf '%s\n' '// a' "${woke}" > tests/asleep.rs
commit 'fix(tests): lay its comment another way'
expect 0 asleep-never awake-never "HEAD adds no test over BASE" \
  "a test that stood under a comment laid another way is no test added"
across unshut $'        let it = m!(r#"a \\\n            b");' \
  $'    let it = m!(r#"a \\\n      b");' \
  "a test whose raw opening nothing shuts is told as no other test"
across unquoted $'        let it = "\\\n\\";' $'    let it = "\\\\\\\n";' \
  "a quote nothing shuts is not the string its words would make"
along tailed $'        let it = m!("a"r"b \\\n            c");' \
  $'    let it = m!("a"r"b \\\n      c");' \
  "a string after a name that ends a string is no raw one, and set in less is the same string"
along tailed-bytes $'        let it = m!("a"br"b \\\n            c");' \
  $'    let it = m!("a"br"b \\\n      c");' \
  "nor is one after such a name that ends in b and r"
along noted '        let it = (/* /* */ " */ 1,   2 /* " */);' \
  '    let it = (/* /* */ " */ 1, 2 /* " */);' \
  "code between two comments that hold a quote, one of them a comment too, is code laid again"
along documented '        let it = 1; /** a  b */' '    let it = 1; /** a b */' \
  "a comment that documents, its words laid again, reads the same, which Rust tells apart"
along thinned $'        let it = 1;\n        // why\n\n        assert!(it > 0);' \
  $'    let it = 1;\n    assert!(it > 0);' \
  "a case that lost a comment's line and an empty line of its code moved"
along remarked $'        let it = 1; // a "b\n        let so = (c,   d, "e");' \
  $'    let it = 1; // a "b\n    let so = (c, d, "e");' \
  "a quote in a comment after code opens no string"
across escaped $'        let it = "a\\"b  c";' $'    let it = "a\\"b c";' \
  "a string that lost a blank past its escaped quote is another string"
across backed $'        let it = "a\\\\\n            b";' $'    let it = "a\\\\\n      b";' \
  "a string whose escaped backslash ends a line is not carried, and set in less is another string"
across inked $'        let it = (\'\\"\', "a  b");' $'    let it = (\'\\"\', "a b");' \
  "a string after a character that holds an escaped quote is a string"
across coded $'        let it = m!(\'\\x41\'"\'", "a  b");' \
  $'    let it = m!(\'\\x41\'"\'", "a b");' \
  "a string after a character told by its code is a string"
across lettered $'        let it = m!(\'\303\251\'"\'", "a  b");' \
  $'    let it = m!(\'\303\251\'"\'", "a b");' \
  "a string after a character outside ASCII is a string"
across broken $'        let it = m!(\'\n\' r);' $'    let it = m!(\'\n\'r);' \
  "a blank after a character that holds a line's end is the test's own"
across byted $'        let it = (br"\\", "a  b");' $'    let it = (br"\\", "a b");' \
  "a string after a raw string of bytes that ends in a backslash is a string"
across named $'        let it = m!(r#r"a\\"b,  c");' $'    let it = m!(r#r"a\\"b, c");' \
  "a string after a raw name is no raw string, and one that lost a blank is another"
across lived $'        let it = m!(\'r"a\\"b,  c");' $'    let it = m!(\'r"a\\"b, c");' \
  "a string after a lifetime is no raw string, and one that lost a blank is another"
across wided $'        let it = m!("a"\303\251r"a\\"b,  c");' \
  $'    let it = m!("a"\303\251r"a\\"b, c");' \
  "a string after a letter outside ASCII is no raw string, and one that lost a blank is another"
# Code laid again after each of those is the same code: none of them
# is told as a test added for being read less surely.
whole=0
for shape in $'("a\\"b  c"' $'(\'\\"\', "a  b"' $'m!(\'\\x41\'"\'", "a  b"' \
  $'m!(\'\303\251\'"\'", "a  b"' $'(br"\\", "a  b"' $'m!(r#r"a\\"b,  c"' $'m!(\'r"a\\"b,  c"' \
  $'m!("a"\303\251r"a\\"b,  c"'; do
  along "whole$((whole += 1))" "        let it = ${shape},   1);" "    let it = ${shape}, 1);" \
    "code laid again after such a string is the same code: ${shape}"
done
# A NUL byte in a Rust file is lost to the shell a patch is read in,
# and the reader's place with it: the character it stood as closes one
# byte early, the string after it is read as code, and a test under
# what that leaves open is read as none. A change with such a byte in
# its Rust is not judged, whichever commit of it holds the byte, and
# one that writes the byte as an escape, or holds it in a file that is
# no Rust, is judged as any is.
nul_laid() {
  printf 'macro_rules! pair { () => { (\047%b\047"\047/*") }; }\n' "$1" > tests/nul.rs
  printf '%s\n' '#[test]' 'fn hidden() {}' '// */' >> tests/nul.rs
}
nul_said="Can't judge: tests/nul.rs holds a NUL byte between "
git checkout -q -b nul main
nul_laid '\0'
commit 'test(tests): add a case under a NUL byte'
expect 2 main nul "${nul_said}" "a test under a NUL byte in its file is not judged"
git checkout -q -b nul-gone nul
nul_laid '\\0'
commit 'test(tests): write the byte as an escape'
expect 2 main nul-gone "${nul_said}" \
  "a NUL byte one commit lays and the next takes out is not judged"
git checkout -q -b nul-escaped main
nul_laid '\\0'
commit 'test(tests): add a case under an escaped byte'
expect 0 main nul-escaped "1 red first, 0 pins that passed before." \
  "a test under a byte written as an escape is judged as any"
printf 'a\0b\n' > tests/held.bin
commit 'test(tests): hold a NUL byte in no Rust'
expect 0 main nul-escaped "1 red first, 0 pins that passed before." \
  "a NUL byte in a file that is no Rust is no matter"
# Nor is one whose byte stood in a file before it, which the reader
# reads whole, nor one whose byte only a merge among its commits lays.
git checkout -q -b nul-stood nul
printf '%s\n' '#[test]' 'fn beside() {}' >> tests/nul.rs
commit 'test(tests): add a case beside a NUL byte that stood'
expect 2 nul nul-stood "${nul_said}" \
  "a test in a file whose NUL byte stood before it is not judged"
git checkout -q -b nul-side main
echo aside > tests/aside.txt
commit 'docs(tests): lay a file aside'
git checkout -q -b nul-merged main
git merge -q --no-ff --no-commit nul-side
nul_laid '\0'
commit 'Merge nul-side with a NUL byte of its own'
expect 2 main nul-merged "${nul_said}" "a NUL byte only a merge lays is not judged"

# A test whose attribute alone is written anew, its function's line
# standing under it as it stood, is a test that stood, changed: BASE
# holds a test attribute straight over that line and so does the head.
# The plainest mend of a case that waits on a real clock is this one.
git checkout -q -b paused main
relaid src/tests.rs '#[test]' '#[tokio::test(start_paused = true)]'
commit 'test(src): pause the clock one that stood runs on'
expect 0 main paused "stood, changed, not run here: calm" \
  "a test whose attribute alone is written anew is one that stood, changed"
expect 0 main paused "Tests that stood, changed: 1." "and counted as one"
unsaid main paused "over no function" "and no attribute of it is said to name nothing"
# Beside a commit of another kind it runs on main's code, as any test
# that stood and a `test` commit changed.
git checkout -q -b paused-mended paused
echo 'plain weak calm still spare more' > src/lib.rs
commit 'fix(src): name one more'
expect 0 main paused-mended "stood, changed, passes on main's code: calm" \
  "a test whose attribute alone is written anew runs on main's code"
expect 0 main paused-mended \
  "Tests that stood, changed: 1. On main's code 0 fail, 1 pass, 0 not run." \
  "and is counted as one that passes there"
# Laid with a bar under it, the attribute is not read past: a test that
# may never run is no test that stood as it was.
git checkout -q -b paused-barred main
relaid src/tests.rs '#[test]' $'#[tokio::test(start_paused = true)]\n#[ignore]'
commit 'test(src): pause the clock of one that stood and bar it'
expect 2 main paused-barred "over no function" \
  "a test attribute written anew with a bar laid under it can't be judged"
# Nor past a `#[should_panic]` added with it, which turns what a pass
# means as a bar does.
git checkout -q -b paused-turned main
relaid src/tests.rs '#[test]' $'#[tokio::test(start_paused = true)]\n#[should_panic]'
commit 'test(src): pause the clock of one that stood and want its panic'
expect 2 main paused-turned "over no function" \
  "a test attribute written anew with a should_panic added under it can't be judged"
# An attribute that is no test's, laid where the test attribute stood,
# makes the function no test: it is said as a test that left its file,
# as it was, and never as one that stood, changed.
git checkout -q -b unmade main
relaid src/tests.rs '#[test]' '#[inline]'
commit 'test(src): make one that stood no test'
expect 0 main unmade "left its file, and no file of the change takes it: calm" \
  "a test whose attribute gives way to one that is no test's is said as a test that left"
expect 0 main unmade "Tests that stood, changed: 0." "and never as one that stood, changed"
# Where the attribute cut was another function's, cut with it, the line
# under the new one was no test's: it is a test added that the patch
# adds no line of, and is not judged.
git checkout -q -b from-swapped main
printf '%s\n' '#[test]' 'fn gone() {}' 'async fn helper() {}' > tests/swapped.rs
commit 'test(tests): one stands over a function that is no test'
git checkout -q -b to-swapped from-swapped
printf '%s\n' '#[tokio::test]' 'async fn helper() {}' > tests/swapped.rs
commit 'test(tests): cut the one and make the other a test'
expect 2 from-swapped to-swapped "over no function" \
  "a test attribute laid over a function that was no test can't be judged"
