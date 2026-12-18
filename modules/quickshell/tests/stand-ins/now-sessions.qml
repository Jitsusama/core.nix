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
// and each Save It for Later asked is kept as its session's address and the
// ask it names, which the case sets by address (knowns); each Clear It
// asked is kept so too, its session leaving for those cleared, and the
// names Agents' row held that were handed over to be carried are kept
// (carried);
// and what each session asks beside its first is the case's (beside).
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
    signal visited(string address)
    function visit(address) {
        visited(String(address).toUpperCase());
    }

    // Saving an ask for later, as Sessions.qml's putOffWant does, for a case
    // that says it `saves`: the session asking it leaves `wanting` for `saved`,
    // each { session, one, at, told }, owed its telling, saved at
    // `savedClock`, which a case sets; any other case's is only listed. Read back as
    // the real one says them: the asks standing in Later, the sessions whose
    // first ask is one, whether an ask is saved and when, and what each session
    // asks, of which this keeps the saved alone.
    property bool saves: false
    property var saved: []
    property var savedClock: () => 0
    readonly property var savedAsks: saved.map(each => ({ session: each.session, one: each.one }))
    readonly property var savedWanting: saved.filter(each => each.one.beside !== true)
        .map(each => each.session)
    readonly property string savedStanding: saved
        .map(each => `${each.session.address} ${each.one.known}`).join("\n")
    function savedOf(address, known) {
        return saved.find(each => each.session.address === address
            && String(each.one.known ?? "") === String(known ?? "")) ?? null;
    }
    function wantSaved(address, known) {
        return savedOf(address, known) !== null;
    }
    function wantSavedAt(address, one) {
        return savedOf(address, one?.known)?.at ?? 0;
    }
    function everyAsked(address) {
        return saved.concat(cleared).filter(each => each.session.address === address)
            .map(each => each.one);
    }
    // Clearing an ask, as Sessions.qml's clearWant does, each listed as
    // asked: for a case that says it `saves`, the session asking it
    // leaves `wanting`, or `saved`, for `cleared`, each { session, one,
    // told }, owed its telling, cleared at `savedClock`. Read back as the
    // real one says them: the asks he cleared that stand, for History,
    // and the sessions whose first ask is one. Its undoing, each listed,
    // puts back what stood.
    property var cleared: []
    property var clearsAsked: []
    property var clearsUndone: []
    readonly property var clearedAsks: cleared.map(each => ({ session: each.session,
        one: each.one }))
    readonly property var clearedWanting: cleared.filter(each => each.one.beside !== true)
        .map(each => each.session)
    readonly property string clearedStanding: cleared
        .map(each => `${each.session.address} ${each.one.known}`).join("\n")
    function clearWant(address, known) {
        clearsAsked = clearsAsked.concat([`${address} ${known}`]);
        const was = { wanting: wanting, saved: saved, cleared: cleared };
        const held = savedOf(address, known);
        const session = held?.session ?? wanting.find(one => one.address === address) ?? null;
        if (!saves || session === null)
            return was;
        wanting = wanting.filter(one => one !== session);
        saved = saved.filter(each => each !== held);
        cleared = cleared.concat([{ session, told: false, one: { known: String(known ?? ""),
            wants: session.presence?.wants?.kind, since: session.presence?.wants?.since,
            putOff: true, cleared: true, clearedAt: savedClock() } }]);
        return was;
    }
    function wantUncleared(address, known, was) {
        clearsUndone = clearsUndone.concat([`${address} ${known}`]);
        wanting = was.wanting;
        saved = was.saved;
        cleared = was.cleared;
    }
    // Whether a clearing is told as the launcher closes: its session is
    // among those running and its machine in reach, as the real one says.
    function clearTellsNow(address) {
        return running.some(one => one.address === address && notReached(one) === 0);
    }
    // The telling of each cleared ask owed one, as Sessions.qml's
    // clearsTell does: sent as the machine's own line to one awake in
    // reach, and marked told once put (`puts`).
    readonly property string clearsOwedAwake: cleared.filter(each => !each.told
        && clearTellsNow(each.session.address)).map(each => each.session.address).join(" ")
    function clearsTell(words) {
        for (const each of cleared.filter(one => !one.told
                && clearTellsNow(one.session.address))) {
            steerUnasked(each.session.address, { text: words, from: "machine" }, put => {
                if (put)
                    cleared = cleared.map(one => one === each
                        ? Object.assign({}, one, { told: true }) : one);
            });
        }
    }
    // The names Agents' row held, handed over to be carried into the
    // record of asks cleared: kept as handed, and those that are no
    // session's ask given back, as Sessions.qml's wantsCarry does.
    property var carried: []
    function wantsCarry(names) {
        carried = carried.concat([names]);
        return names.filter(name => !/^(cleared \d+ |visited )?want:/u.test(name));
    }
    function putOffWant(address, known) {
        putOffAsked = putOffAsked.concat([`${address} ${known}`]);
        const session = wanting.find(one => one.address === address) ?? null;
        if (!saves || session === null)
            return;
        wanting = wanting.filter(one => one !== session);
        saved = saved.concat([{ session, one: { known: String(known ?? ""),
            wants: session.presence?.wants?.kind, since: session.presence?.wants?.since },
            at: savedClock(), told: false }]);
    }
    // Bringing one back, by ss in Later or by u (`undone`), each listed as
    // asked: its session wants him again, and what was saved is given back for
    // wantSavedAgain to save as it was.
    property var broughtBack: []
    function wantBroughtBack(address, known, undone) {
        broughtBack = broughtBack.concat([`${address} ${known} ${undone === true}`]);
        const was = savedOf(address, known);
        if (was === null)
            return undefined;
        saved = saved.filter(each => each !== was);
        wanting = wanting.concat([was.session]);
        return was;
    }
    function wantSavedAgain(address, known, was) {
        if (was === undefined)
            return;
        wanting = wanting.filter(one => one !== was.session);
        saved = saved.concat([was]);
    }
    // The telling of each saved ask owed one, sent as the machine's own line
    // and marked told once put (`puts`), as Sessions.qml's wantsTell does.
    readonly property string wantsOwedAwake: saved.filter(each => !each.told)
        .map(each => each.session.address).join(" ")
    function wantsTell(words) {
        for (const each of saved.filter(one => !one.told)) {
            steerUnasked(each.session.address, { text: words, from: "machine" }, put => {
                if (put)
                    saved = saved.map(one => one === each
                        ? Object.assign({}, one, { told: true }) : one);
            });
        }
    }
    // An ask he pressed to save that the daemon, full, saved not; a case says it.
    signal savedFull(int most)
    // Why a session's ask is back after he saved one of its; the case sets it.
    property var returned: ({})
    function wantReturned(address) {
        return String(returned[address] ?? "");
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
