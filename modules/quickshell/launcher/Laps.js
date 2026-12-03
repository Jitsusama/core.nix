.pragma library
.import "Presented.js" as Presented

// What an opening and a step keep of their own work as it runs (Launcher.qml's openLaps,
// stepLaps and openSettling), as plain records the launcher hands its clock's times to, so how
// they add up is proven in Qt's own engine (tests/pacing.qml) rather than only in the shell.

// Laps kept from `at`, with none said yet, or not kept at all where `at` is below 0.
function begun(at) {
    return { at, parts: {} };
}

// The lap from where the last stopped until `now`, said as `name`; nothing where laps aren't
// kept.
function lap(laps, name, now) {
    if (laps.at < 0) {
        return;
    }
    laps.parts[name] = (laps.parts[name] ?? 0) + now - laps.at;
    laps.at = now;
}

// A part of the lap under way, from `began` to `now`, said apart as `name` and taken out of that
// lap, so a lap made of several parts names them without saying where its own stopped. Openings
// into a kept place spent 64 to 94 ms in "kept card's rows", one line setting off the rows'
// handler and the list's keeping, and nothing said which (Joel's journal, 2026-12-02).
function split(laps, name, began, now) {
    if (laps.at < 0) {
        return;
    }
    const took = now - began;
    laps.parts[name] = (laps.parts[name] ?? 0) + took;
    laps.at += took;
}

// An opening's settling, from when its own work was done, with no named work heard yet.
function settlingBegun(from) {
    return { from, spans: [] };
}

// Named work heard ending at `to`, begun at `from`, kept whole however far past the settling it
// ran, as its line cuts it to the settling; nothing where no settling is heard.
function heard(settling, name, from, to) {
    if (settling === null) {
        return;
    }
    settling.spans.push({ name, from, to });
}

// What a settling ending at `to` went on, as its opening's line says it (Presented.settlingParts),
// or nothing where none was heard.
function settlingSaid(settling, to) {
    return settling === null ? "" : Presented.settlingParts(settling.spans, settling.from, to);
}
