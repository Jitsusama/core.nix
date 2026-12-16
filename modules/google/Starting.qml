// A meeting coming, which wants Joel (Calendar.qml's wanting): true from
// an hour before its start, or its first reminder when that's sooner, to
// five after, while its call isn't yet open in a window of its own, when
// it's on air instead (Call.qml). Now lists it, counting down ("in 42
// min"); the margin wears its mark only from ten minutes before, so an
// hour's notice doesn't crowd it. It's named for the meeting, and its
// first action joins its call, or opens it in Calendar when it has none.
// It's said as a notice of Calendar's (Arrivals.qml) at each of its
// reminders, as Google Calendar keeps them for it, and again as it
// starts, each taking the last one back, unless another notice told him
// the same already; notices held while Joel asked for quiet hold these
// too. Its notice goes, read, once it no longer wants him: its call open,
// or five minutes after its start. Where the machine draws no card, a
// reminder had nothing to show for it further out than ten minutes, so
// there its letter lies from a reminder come within the hour
// (Calendar.js's lies). Its notice sounds nothing but at its start,
// where he's in it with others: it then knocks once, as a message to
// him does, by the notices daemon's word (modules/notices' judged.rs),
// and not while notices are held, he's away or a call is on. It isn't
// critical, which would draw its card through Do Not
// Disturb where cards are drawn, so its start would draw nothing where
// its letter lies already: there the puppy comes up from its start,
// since people are then waiting on him (2026-12-14: "maybe even
// introducing the puppy more for certain things"), until its call opens
// or five minutes on, and only for one he's in with others (Calendar.js's
// attending), whichever meeting is the one told, since nobody waits on
// him in one he was only invited to or holds alone. Its letter and
// the puppy are the margin's, which Do Not Disturb hushes no more than
// it does For You's. Its notice says whether he's in it with others and
// whether it has begun (Calendar.js's stands), so the notices daemon can
// say which of his four kinds it is: what needs him once both hold, and
// important until then.
import qs
import QtQuick

Piece {
    id: piece

    readonly property var meeting: Calendar.wanting
    readonly property string named: !meeting ? ""
        : meeting.title || Words.name("calendar:meeting", "untitled")

    active: meeting !== null
    kind: "wants"
    wants: true
    collected: !Calendar.lies(Options.notices.cards)
    waited: Calendar.awaited(Options.notices.cards)
    arrives: Calendar.telling !== "" && !Calendar.toldElsewhere(meeting, Notices.history)
    telling: Calendar.telling
    says: Calendar.stands
    withdraws: true
    app: "Calendar"
    hue: "person"
    title: named
    value: meeting ? Calendar.when(meeting) : ""
    hint: meeting ? `${named} ${Calendar.when(meeting)}` : ""
    context: !meeting ? "" : meeting.place ? `${Calendar.span(meeting)}, ${meeting.place}`
        : Calendar.span(meeting)
    // Its letter says when it began and who is in it, never its own name
    // again as what it holds up (E6N55C, 2026-12-15), and only while the
    // meeting told here is the one people wait on him in. The puppy comes
    // for any such meeting (waited), so where an invitation he hasn't
    // answered starts first and is the one told, this says no letter: one
    // would name that meeting, and its Return join its call, where nobody
    // waits on him.
    letter: !Calendar.awaitedIn(meeting, Options.notices.cards) ? ({})
        : ({ began: meeting.start, by: Calendar.withWhom(meeting) })
    actions: !meeting ? [] : meeting.link ? [{
        glyph: Words.glyph("verb:calendar:join"),
        name: Words.name("verb:calendar:join"),
        verb: Words.verb("verb:calendar:join"),
        run: () => Calendar.join(piece.meeting)
    }, {
        glyph: Words.glyph("verb:calendar:open"),
        name: Words.name("verb:calendar:open"),
        verb: Words.verb("verb:calendar:open"),
        run: () => Calendar.open(piece.meeting)
    }] : [{
        glyph: Words.glyph("verb:calendar:open"),
        name: Words.name("verb:calendar:open"),
        verb: Words.verb("verb:calendar:open"),
        run: () => Calendar.open(piece.meeting)
    }]
}
