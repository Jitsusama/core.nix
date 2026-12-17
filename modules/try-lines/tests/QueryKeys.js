// A stand-in for the launcher's table, written the ways the real one may be:
// a row over several lines, with spaces of its own, a trailing comma, a
// comment after it, one hard after its comma and one around a row, a } key
// and sequences, and an
// object of the code's own that isn't a row. Seven rows.
const rows = [
    { act: "open", mode: "line", keys: ["Return"] },
    { act:  "next",   mode: "line",  keys: ["Down", "Tab", "Ctrl+n"] }, // { act: "x", mode: "y", keys: ["Zq"] }
    { act: "down", mode: "normal", keys: ["j", "Down"] },
    /* { act: "gone", mode: "normal", keys: ["Zq"] } */
    { act: "first", mode: "normal", keys: [["g", "g"]] },
    { act: "close", mode: "normal",
      keys: [["Space", "w"],
             "ZZ"] },
    { act: "paragraph", mode: "page", keys: ["}"] },// { act: "z", mode: "y", keys: ["Zw"] }
    { act: "keys", mode: "normal", keys: [["Space", "?"], "F1",], },
];

function begun(row) {
    return { act: row.act, begun: false };
}
