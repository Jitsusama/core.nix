//! Where a source's tests module ends, as [`outside_its_tests`] reads
//! it: at the line closing it at the margin, and at no such line that
//! a string in its tests holds.

use super::outside_its_tests;

// A shell script in a raw string held a line that was `}` alone, so
// the module was read as ending there and the tests after it as code
// that runs.
#[test]
fn a_line_a_raw_string_holds_closes_no_tests_module() {
    let source = "fn a() {}\nmod tests {\n    fn t() {\n        let s = r#\"\nf() {\n}\n\"#;\n\
                  \x20   }\n    fn u() { eprintln!(\"tested\") }\n}\nfn b() {}";
    assert_eq!(
        outside_its_tests(source),
        "fn a() {}\nfn b() {}",
        "the tests after the raw string read as tests, the code after the module as code"
    );
}

// A quote a character or a comment names opens no string, so it
// can't turn the string after it inside out.
#[test]
fn a_line_a_plain_string_holds_closes_no_tests_module() {
    let source = "fn a() {}\nmod tests {\n    const Q: char = '\"';\n\
                  \x20   fn l<'a>(_: &'a str) {} // \"\n\
                  \x20   const S: &str = \"for\n}\n\";\n    fn u() {}\n}\nfn b() {}";
    assert_eq!(
        outside_its_tests(source),
        "fn a() {}\nfn b() {}",
        "a string over lines read as the tests' own, however its lines read"
    );
}
