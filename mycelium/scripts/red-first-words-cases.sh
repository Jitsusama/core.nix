# shellcheck shell=bash
# The red-first check's cases of a test's words: a test that arrives in
# another file is the same test where Rust reads the same words there,
# and another where it does not. Sourced by red-first-names-test.sh once
# its repository stands, and asked through its `commit`, `expect`,
# `judged` and `unsaid`.

: "${check:?Source red-first-words-cases.sh from red-first-names-test.sh}"

# A case moved out of a module to the top of another file, `held` there
# and `laid` here, under `#[test]` or the lines given in its place:
# `across` wants another test read, `along` the same.
moves() {
  local branch=$1 held=$2 laid=$3
  git checkout -q -b "from-${branch}" main
  printf '%s\n' 'mod a {' "${4:-    #[test]}" '    fn upper() {' "${held}" '    }' '}' > tests/from.rs
  echo 'plain weak calm still spare upper twin' > src/lib.rs
  commit 'feat(tests): one stands'
  git checkout -q -b "to-${branch}" "from-${branch}"
  printf '%s\n' 'mod a {' '}' > tests/from.rs
  printf '%s\n' "${5:-#[test]}" 'fn upper() {' "${laid}" '}' > tests/to.rs
  commit 'refactor(tests): move a case and lay it again'
}
across() {
  moves "${1}" "${2}" "${3}" "${5:-}" "${6:-}"
  judged "from-${1}" "to-${1}" "prove nothing of HEAD's change: upper" "${4}"
  unsaid "from-${1}" "to-${1}" "moved, the same words in another file" "and it is not said as moved"
}
along() {
  moves "${1}" "${2}" "${3}"
  expect 0 "from-${1}" "to-${1}" "Cases that only changed file: 1." "${4}"
}
# The byte a kept line end is told as is one a file can hold, and so are
# the two a string's line end and its tab are told as: a file that holds
# one is read less surely and moves none, so a line joined onto a
# comment across the first reads as no line's end, and a string that
# holds one of the others as no string that held the end or the tab.
across ended $'        let it = 1; // why\n        assert!(it > 0); // sure' \
  $'    let it = 1; // why\036assert!(it > 0); // sure' \
  "a line joined onto a comment across the byte a line end is told as is lost"
across tabbed $'        let it = "a\tb";' $'    let it = "a\035b";' \
  "a string whose tab became the byte a tab is told as is another string"
across strung $'        let it = "a\nb";' $'    let it = "a\034b";' \
  "a string whose line end became the byte one is told as is another string"
# A test's words are read as Rust reads them: a string, a raw string, a
# character and a comment each found as Rust finds it, a carried string
# told by its value, and code by its tokens. Each case says which.
across unspaced $'        assert_eq!(\n            said(), "no such cell",\n        );' \
  '    assert_eq!(said(), "no suchcell");' "a string that lost a blank as it moved is another string"
along spaced $'        assert_eq!(\n            said(), "no such cell",\n        );' \
  '    assert_eq!(said(), "no such cell");' "a string that kept its blanks, its line laid again, moved"
along carried $'        let it = "no such \\\n            cell";' $'    let it = "no such \\\n      cell";' \
  "a carried string set in less as it moves is the same string"
along wrapped $'        let it = "a \\\n\t\tb \\\n\t\tc";' $'    let it = "a b \\\n      c";' \
  "a string carried over three lines under tabs, wrapped anew, is the same string"
along marked $'        let it = "//a \\\n            b";' $'    let it = "//a \\\n      b";' \
  "a carried string that holds the comment's mark, set in less, is the same string"
across uncarried $'        let it = "no such \\\n            cell";' $'    let it = "no such\\\n      cell";' \
  "a carried string that lost the blank before its backslash is another string"
across unbacked $'        let it = "a\\\n            b";' $'    let it = "a\n      b";' \
  "a string that lost the backslash that carried it as it moved is another string"
across unended $'        let it = "a\\\n            n";' $'    let it = "a\\n";' \
  "a carried string whose line end is lost and whose backslash stays is another string"
across fed $'        let it = "a \\\n\fb";' $'    let it = "a \\\nb";' \
  "a carried string that lost the form feed under its backslash is another string"
across rawed $'        let it = r"a \\\n            b";' $'    let it = r"a \\\n      b";' \
  "a raw string that is set in less under its backslash is another string"
across hashed $'        let it = r#"a \\\n            b"#;' $'    let it = r#"a \\\n      b"#;' \
  "a raw string under a hash that is set in less under its backslash is another string"
across cornered $'        let it = r#"a" "b \\\n            c"#;' $'    let it = r#"a" "b \\\n      c"#;' \
  "a raw string that holds a quote, set in less under a later backslash, is another string"
across unshut $'        let it = m!(r#"a \\\n            b");' $'    let it = m!(r#"a \\\n      b");' \
  "the string under a raw opening nothing shuts, set in less, is another string"
across parted $'        let it = m!(r"a \\\nb");' $'    let it = m!(r "a \\\n      b");' \
  "a carried string that blanks part from an r is not the raw string it would be without them"
across blanked $'        let it = "user\n".contains("z");' $'    let it = "user ".contains("z");' \
  "a string whose line end became a blank as it moved is another string"
across lined $'        let it = "a\n\nc";' $'    let it = "a\nc";' "a string that lost its empty line is another"
across slashed $'        let it = "a\n// b\nc";' $'    let it = "a\nc";' \
  "a string that lost its line that opens with the comment's mark is another"
across armed '        let it = 1;' '    let it = 1;' "an attribute's string that lost its empty line is another" \
  $'    #[test]\n    #[should_panic(expected = "a\n\nb")]' $'#[test]\n#[should_panic(expected = "a\nb")]'
across slanted '        let it = 1;' '    let it = 1;' "and one that lost its line that opens with the comment's mark" \
  $'    #[test]\n    #[should_panic(expected = "a\n// x\nb")]' $'#[test]\n#[should_panic(expected = "a\nb")]'
across led '        let it = 1;' '    let it = 1;' "a string over the test attribute that lost its empty line is another" \
  $'    #[cfg_attr(a, doc = "a\n\nb")]\n    #[test]' $'#[cfg_attr(a, doc = "a\nb")]\n#[test]'
along aligned '        let it = m!(r#"a"b"#,   x, "c");' '    let it = m!(r#"a"b"#, x, "c");' \
  "code after a raw string that holds a quote is code, its blanks laid again"
along chared $'        let it = [\'"\',   1, \'"\'];' $'    let it = [\'"\', 1, \'"\'];' \
  "code between two characters that hold a quote is code, its blanks laid again"
across worded '        let it = a as u8;' '    let it = aas u8;' "a blank between two names is the test's own"
glue=0
for glued in '=_=' '&_&' '|_|' '<_<' '-_>' '=_>' '>_>' ':_:' '._.' '<_-' '/_/ b // c' '/_* b */' \
  '/* b *_/ c */'; do
  across "glued$((glue += 1))" "        let it = m!(a ${glued/_/ } b);" "    let it = m!(a ${glued/_/} b);" \
    "a blank that parts two marks Rust could read as one is the test's own: ${glued/_/ }"
done
for left in - ! '<' '>' + '*' / % ^ '&' '|' .; do
  across "ended$((glue += 1))" "        let it = m!(a ${left} = b);" "    let it = m!(a ${left}= b);" \
    "a blank before the = that ends a mark is the test's own: ${left} ="
done
along chained $'        let it = a()?\n            .b();' '    let it = a()?.b();' \
  "a chain joined at its question mark as it moves is the same code"
along fielded $'        let it = a1\n            .0\n            .b();' '    let it = a1.0.b();' \
  "a chain joined at a field's number as it moves is the same code"
along stepped $'        let it = a.0\n            .1;' '    let it = a.0.1;' \
  "a chain joined between two fields' numbers as it moves is the same code"
along summed $'        let it = 1\n            .max(2);' '    let it = 1.max(2);' \
  "a chain joined at a number a name's dot follows as it moves is the same code"
across pointed '        let it = m!(1 .0);' '    let it = m!(1.0);' \
  "a blank between a number and a dot no name follows is the test's own"
along spread '        let it = m!(1 . , 2 . );' '    let it = m!(1 ., 2 .);' \
  "a blank after the dot a blank parts from its number is out, the code the same"
across dotted '        let it = m!(1. e5);' '    let it = m!(1.e5);' "a blank after a number's dot is the test's own"
across lifed "        let it = m!('a 'b);" "    let it = m!('a'b);" "a blank between two lifetimes is the test's own"
along bounded "        let it = m!('a,   x, 'b);" "    let it = m!('a, x, 'b);" \
  "code between two lifetimes is code, its blanks laid again"
across accented $'        let it = m!(\303\251 \303\251);' $'    let it = m!(\303\251\303\251);' \
  "a blank between two names outside ASCII is the test's own"
across prefixed '        let it = m!(b "a");' '    let it = m!(b"a");' \
  "a blank between a name and a string is the test's own"
across suffixed '        let it = m!("a" b);' '    let it = m!("a"b);' \
  "a blank between a string and a name is the test's own"
across hatched '        let it = m!(r #a);' '    let it = m!(r#a);' "a blank between an r and its hash is the test's own"
across hooked '        let it = m!(r# a);' '    let it = m!(r#a);' \
  "a blank between a raw name's hash and its letters is the test's own"
across unquoted $'        let it = "\\\n\\";' $'    let it = "\\\\\\\n";' \
  "a quote nothing shuts is not the string its words would make"
along tailed $'        let it = m!("a"r"b \\\n            c");' $'    let it = m!("a"r"b \\\n      c");' \
  "a string after a name that ends a string is no raw one, and set in less is the same string"
along noted '        let it = (/* /* */ " */ 1,   2 /* " */);' '    let it = (/* /* */ " */ 1, 2 /* " */);' \
  "code between two comments that hold a quote, one holding a comment, is code, its blanks laid again"
along thinned $'        let it = 1;\n        // why\n\n        assert!(it > 0);' $'    let it = 1;\n    assert!(it > 0);' \
  "a case that lost a comment's line and an empty line of its code moved"
across remarked $'        let it = 1; // a "b\n        let so = "c  d";' $'    let it = 1; // a "b\n    let so = "c d";' \
  "a string under a comment that holds a quote is a string"
across escaped $'        let it = "a\\"b  c";' $'    let it = "a\\"b c";' \
  "a string that lost a blank past its escaped quote is another string"
across backed $'        let it = "a\\\\\n            b";' $'    let it = "a\\\\\n      b";' \
  "a string whose escaped backslash ends a line is not carried, and set in less is another string"
across inked $'        let it = (\'\\"\', "a  b");' $'    let it = (\'\\"\', "a b");' \
  "a string after a character that holds an escaped quote is a string"
across coded $'        let it = m!(\'\\x41\'"\'", "a  b");' $'    let it = m!(\'\\x41\'"\'", "a b");' \
  "a string after a character told by its code is a string"
across lettered $'        let it = m!(\'\303\251\'"\'", "a  b");' $'    let it = m!(\'\303\251\'"\'", "a b");' \
  "a string after a character outside ASCII is a string"
across broken $'        let it = m!(\'\n\' r);' $'    let it = m!(\'\n\'r);' \
  "a blank after a character that holds a line's end is the test's own"
across byted $'        let it = (br"\\", "a  b");' $'    let it = (br"\\", "a b");' \
  "a string after a raw string of bytes that ends in a backslash is a string"
across named $'        let it = m!(r#r"a\\"b,  c");' $'    let it = m!(r#r"a\\"b, c");' \
  "a string after a raw name is no raw string, and one that lost a blank is another"
across lived $'        let it = m!(\'r"a\\"b,  c");' $'    let it = m!(\'r"a\\"b, c");' \
  "a string after a lifetime is no raw string, and one that lost a blank is another"
across wided $'        let it = m!("a"\303\251r"a\\"b,  c");' $'    let it = m!("a"\303\251r"a\\"b, c");' \
  "a string after a letter outside ASCII is no raw string, and one that lost a blank is another"
