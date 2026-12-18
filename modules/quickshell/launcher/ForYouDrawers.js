// For You's History, a place, as its drawer says it (Now.qml's
// historyRow): its row has one, and a drawer that would only repeat its
// row is a row still missing its facts (docs/design.md, Every Row Says a
// Little More), so it says what its row can't. Apart from the view, so
// tests/for-you.qml holds it in Qt's own engine; every word comes from
// the vocabulary, worked out by the view and passed in.
.pragma library

// History's drawer, a place's: its eyebrow saying so, and how many it
// keeps from each source, so it says what its side's count is made of,
// which neither its side nor its note does. Each of `kept` is { name,
// count }, in the order the facts stand, For You's own sources before the
// world's; two of one name are one fact, where the first stands, and one
// keeping none or named nothing is left out; null where none is left.
function historyDrawer(title, kept, eyebrow) {
    const facts = [];
    const counted = (kept ?? []).filter(one => String(one.name ?? "") !== ""
        && Number.isFinite(one.count) && one.count > 0);
    for (const one of counted) {
        const label = String(one.name);
        const same = facts.find(fact => fact.label === label);
        if (same === undefined) {
            facts.push({ label, count: one.count });
        } else {
            same.count += one.count;
        }
    }
    return facts.length === 0 ? null : { eyebrow, title,
        facts: facts.map(fact => ({ label: fact.label, value: String(fact.count) })) };
}
