use super::*;

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex"))
        .collect()
}

fn text(said: &str) -> Opack {
    Opack::Text(said.to_owned())
}

#[test]
fn a_pairing_start_is_written_as_the_apple_tv_reads_it() {
    let start = Opack::map([
        ("_pd", Opack::Data(vec![0, 1, 0, 6, 1, 1])),
        ("_pwTy", Opack::Int(1)),
    ]);
    assert_eq!(
        start.bytes(),
        hex("e2435f706476000100060101455f7077547909"),
        "pyatv's M1, byte for byte, after its frame's header"
    );
}

#[test]
fn what_the_apple_tv_writes_reads_as_it_meant() {
    let cases = [
        (
            "e1435f706473060104",
            Opack::map([("_pd", Opack::Data(vec![6, 1, 4]))]),
            "pyatv's verify M4",
        ),
        (
            "e3416102416244746573744163a2",
            Opack::map([
                ("a", Opack::Bool(false)),
                ("b", text("test")),
                ("c", text("test")),
            ]),
            "a pointer to a value read before it",
        ),
        (
            "df416103",
            Opack::List(vec![text("a")]),
            "a list run to its end byte",
        ),
        (
            "d2016103666f6f",
            Opack::List(vec![Opack::Bool(true), text("foo")]),
            "a counted text",
        ),
        ("6f666f6f00", text("foo"), "a text ended by a zero"),
        ("3020", Opack::Int(32), "a number in a byte"),
        (
            "312001",
            Opack::Int(288),
            "a number in two bytes, little-endian",
        ),
        ("07", Opack::Int(-1), "minus one in its kind byte"),
        (
            "9f720102710303",
            Opack::Data(vec![1, 2, 3]),
            "data in pieces",
        ),
        ("04", Opack::Null, "null"),
    ];
    for (bytes, meant, why) in cases {
        assert_eq!(Opack::read(&hex(bytes)), Some(meant), "{why}: {bytes}");
    }
}

#[test]
fn every_value_net_writes_reads_back() {
    let long_text = "x".repeat(300);
    let many: Vec<Opack> = (0..20).map(Opack::Int).collect();
    let value = Opack::map([
        ("_i", text("_launchApp")),
        ("_x", Opack::Int(70_000)),
        ("big", Opack::Int(5_000_000_000)),
        ("negative", Opack::Int(-5)),
        ("small", Opack::Int(39)),
        ("float", Opack::Float(1.5)),
        ("long", Opack::Text(long_text)),
        ("bytes", Opack::Data(vec![7; 40])),
        ("many", Opack::List(many)),
        ("empty", Opack::Map(Vec::new())),
    ]);
    assert_eq!(
        Opack::read(&value.bytes()),
        Some(value.clone()),
        "it reads back"
    );
    assert_eq!(
        value.get("_i").and_then(Opack::text),
        Some("_launchApp"),
        "text by key"
    );
    assert_eq!(
        value.get("_x").and_then(Opack::int),
        Some(70_000),
        "a number by key"
    );
    assert_eq!(value.get("missing"), None, "a key it lacks");
}

#[test]
fn what_isnt_whole_opack_is_refused() {
    let cases = [
        ("", "nothing"),
        ("43666f", "a text running past the end"),
        ("e1435f7064", "a map missing its value"),
        ("0404", "a second value after the first"),
        ("a0", "a pointer to nothing read"),
        ("00", "the reserved kind"),
        ("9f437a7a7a03", "data pieced from text"),
    ];
    for (bytes, why) in cases {
        assert_eq!(Opack::read(&hex(bytes)), None, "{why}: {bytes}");
    }
}

#[test]
fn nesting_past_the_deepest_is_refused() {
    let deep = [vec![0xd1; DEEPEST + 1], vec![0x04]].concat();
    assert_eq!(
        Opack::read(&deep),
        None,
        "lists nested past {DEEPEST} are refused"
    );
    let deepest = [vec![0xd1; DEEPEST], vec![0x04]].concat();
    assert!(
        Opack::read(&deepest).is_some(),
        "lists nested {DEEPEST} deep read"
    );
}
