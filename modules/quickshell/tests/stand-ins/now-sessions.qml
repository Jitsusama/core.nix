// pi's sessions, for the launcher's Now (tests/now-moment.qml): where an
// item is done names its session, and For You lists the sessions wanting
// Joel, those parked, and those to reopen, each as the case gives, the
// last boot's and those apart, with the boot they're restored from, a
// put-off of the last boot's only counted, since the real one only asks
// the agents daemon, which offers them until it has answered;
// Go To says the session it went to, as it was handed it, and each steer
// is kept as it was sent, and said put or not as the case sets (puts),
// a node's answer given with it, a refusal where not put, and sent or
// not as the case sets (reaches), as Sessions.qml's steer says them,
// or, while the case holds them (holds), kept unanswered (held) for it
// to answer later, as a node slow to say comes back after other keys;
// a going there of Joel's is said as the real one says it (visit), by
// Go To and by each steer as there;
// and each Put It Off asked is kept as its session's address and the
// ask it names, which the case sets by address (knowns); the sessions
// whose put-off ask he hasn't been to since are the case's
// (wantsUnvisited), and each told been to is kept with until when (seen);
// and what each session asks beside its first is the case's (beside); and when an
// ask took the place of another of its want is the case's too (took).
pragma Singleton
import Quickshell
import QtQuick

Singleton {
    property var running: []
    property var parked: []
    property var wanting: []
    // Those whose want only shows him something on a machine out of reach.
    property var shownBeyondReach: []
    // For how many seconds each session's machine has gone unreached while its want
    // keeps its place, by address, as Sessions.qml's notReached says it; the case sets it.
    property var ridesFor: ({})
    function notReached(session) {
        return Number(ridesFor[String(session?.address ?? "")] ?? 0);
    }
    // What each session asks him that he can act on and hasn't put off, by address, as
    // Sessions.qml's standingHere says them, and all it asks that he hasn't put off, in
    // his reach or not, as its asksStanding does; the case sets each.
    property var beside: ({})
    property var asksStanding: ({})
    function standingHere(session) {
        return beside[String(session?.address ?? "")] ?? [];
    }
    // Those and what rides its machine's redial, as its standingThrough says them: what
    // the case sets for a session, else what it can act on.
    property var through: ({})
    // How many times standingThrough was asked, counted in place, which notifies nothing:
    // a case reads how often a session's move asks what each asks beside its first.
    readonly property var throughAsked: ({ times: 0 })
    function standingThrough(session) {
        throughAsked.times += 1;
        return through[String(session?.address ?? "")] ?? standingHere(session);
    }
    // For how many seconds each thing asked beside a first rides its machine's redial, by
    // the daemon's name for it, as Sessions.qml's besideNotReached says it; the case sets it.
    // Only the thing as the daemon serves it rides, as that one is weighed by the answers
    // served of it: a copy with its answers taken out rides nothing.
    property var besideRides: ({})
    function besideNotReached(session, one) {
        const served = through[String(session?.address ?? "")] ?? [];
        return served.includes(one) ? Number(besideRides[String(one?.known ?? "")] ?? 0) : 0;
    }
    property var toReopen: []
    // The node's sessions were heard, as the real one says once it has sorted them, so a
    // notice naming none of the case's sessions is one of a session gone (ForYouHolds.lone).
    property bool heard: true
    property var lastBoot: []
    property var apart: []
    property var restoring: ({ boot: "the-last" })
    property int lastBootPutOff: 0
    property var wentTo: null
    // Whether Go To goes, false as the real one says where it told why it couldn't.
    property bool goes: true
    // What a Go To that doesn't go does besides, as Agents says its
    // refusal: to a walk, or by opening the launcher.
    property var refuses: null
    property var woke: null
    property var steered: []
    property bool puts: true
    property bool holds: false
    property bool reaches: true
    property var held: []
    property var putOffAsked: []
    // The addresses whose wants are put off, in capitals, as Sessions.qml's
    // putOff says them; the case sets it.
    property var putOff: ({})
    property var knowns: ({})
    property var wantsUnvisited: []
    property var seen: []
    function wantSeen(address, at) {
        seen = seen.concat([[address, at]]);
    }

    signal visited(string address)
    function visit(address) {
        visited(String(address).toUpperCase());
    }

    function putOffWant(address, known) {
        putOffAsked = putOffAsked.concat([`${address} ${known}`]);
    }

    // What sessions asked that the agents daemon keeps while each is unheard, as
    // Sessions.qml's unheardAsks says its records; the case sets them. Each answer
    // asked to be kept is listed, and heard as `unheardReply` says the daemon did.
    property var unheardAsks: []
    property var unheardAnswered: []
    property var unheardReply: ({ kept: "" })
    function answerUnheard(address, fields, heard) {
        unheardAnswered = unheardAnswered.concat([[address, fields]]);
        heard(unheardReply);
    }

    function putOffLastBoot() {
        lastBootPutOff += 1;
    }

    function wantKnown(address) {
        return String(knowns[address] ?? "");
    }

    // When what a session asks took the place of another ask of its want, in
    // milliseconds, as Sessions.qml's wantTook says it and its wantsTook says them
    // all: by the daemon's name for a thing asked beside a session's first, and by
    // its session's address for the first; the case sets it. Never of a thing that
    // counts no raising, as the real one tells a taking by the count alone.
    property var took: ({})
    readonly property string wantsTook: JSON.stringify(took)
    function wantTook(address, thing) {
        return Number.isFinite(thing?.answers?.raised)
            ? Number(took[String(thing.known ?? "")] ?? took[String(address)] ?? Number.NaN)
            : Number.NaN;
    }

    function steer(address, fields, then) {
        visit(address);
        steered = steered.concat([{ address: address, fields: fields }]);
        if (then && holds)
            held = held.concat([then]);
        else if (then)
            then(puts && reaches, !reaches ? null
                : puts ? { steered: { machine: "here" } } : { error: { message: "no" } }, reaches);
    }

    // What the shell says to a session of its own, no going there of his: kept as sent,
    // and its caller told whether it was put, as steer's is (`puts`, `reaches`).
    property var steeredUnasked: []
    function steerUnasked(address, fields, then) {
        steeredUnasked = steeredUnasked.concat([{ address: address, fields: fields }]);
        if (then)
            then(puts && reaches, null, reaches);
    }

    // What a kind of ask is said as, where a case says one; "needs you" otherwise.
    property var wantedAs: ({})
    function wanted(wants) {
        return wantedAs[wants] ?? "needs you";
    }

    function goTo(session) {
        visit(session.address);
        wentTo = session;
        if (!goes)
            refuses?.(session);
        return goes;
    }

    function parkedAs(address) {
        const upper = String(address).toUpperCase();
        return parked.find(one => (one.presence?.addresses ?? [one.address])
            .some(each => String(each).toUpperCase() === upper)) ?? null;
    }

    // Keeps whom it woke, as the real one wakes only one parked (resting),
    // and says it went where goTo does or it woke one parked here, as the
    // real one does: one woken elsewhere opens no window here.
    function wakeToGo(resting, session) {
        woke = resting;
        return goTo(session) || Boolean(resting) && resting.here !== false;
    }
}
