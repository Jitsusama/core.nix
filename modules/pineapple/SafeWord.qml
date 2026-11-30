// The safe word in For You: each stop that stands, each saying that
// nearly was one (a joke, an ask without the phrase, the phrase without
// Joel's tag) and each ask to resume, as `pineapple serve` serves them
// (modules/pineapple/src/serve.rs, tell.rs). The daemon serves only live
// ones, so nothing shows while it's in shadow. Its rows are To Do's, as
// Sound's offer is, read whole from the daemon's records, which hold every
// fact and a title in the launcher's own words; nothing here words a stop.
// Return opens where it was said, where that's a web link, and the foot
// names no Return where it isn't; its verbs ask the daemon back on the
// same socket, and the daemon acts only for this shell's own process and
// only on a row it serves now, so a press here is the one way in.
import qs
import Quickshell
import QtQuick
import "ForYou.js" as ForYou
import "../Confirm.js" as Confirm

Provider {
    id: provider

    what: "pineapple"

    Daemon {
        id: daemon
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/pineapple.sock`
        kind: "pineapple"
    }

    // The daemon's rows, as it orders them; For You weighs them by since.
    readonly property var records: {
        void daemon.revision;
        return Object.values(daemon.held)
            .filter(one => one && typeof one.key === "string");
    }

    // A verb the daemon offers on a row: its words the launcher's, by the
    // act's key, and Return on it the daemon's ask. One the daemon serves
    // costly, a resume, which undoes someone's safe word, arms on its first
    // Return, saying what a second does, as secret asks' Release It does;
    // a command's flags can't say it, since resume's are every Resume's.
    // What the daemon refused is said in the foot, since the row it was on
    // stays and nothing else would show why nothing moved, in the
    // vocabulary's words for its code: its own message is for its journal.
    // The act that clears its row, Leave It, or a stop's Resume, is d's
    // (Words.ending), so every row here is cleared where For You shows it,
    // the foot saying how; a costly one asks first (Operators.asks). Joel,
    // 29 Nov: "my for you menu has been showing me this nonsense for days
    // with no way for me to remove it."
    function verbOf(act) {
        const arms = act.costly === true ? Words.of(act.key).said?.arms ?? "" : "";
        return thing(Object.assign({
            key: act.key,
            name: Words.name(act.key),
            verb: Words.verb(act.key),
            glyph: Words.glyph(act.key),
            hue: "action",
            arms,
            run: () => daemon.ask(act.ask, answer => {
                if (answer?.error)
                    provider.refused(act, answer.error);
            })
        }, Confirm.asking(act), Words.ending(act.key)));
    }

    // Says in the foot that the daemon refused a press, and why, as Joel
    // would say it; a code with no words of its own is said as a failure.
    function refused(act, error) {
        const said = Words.of("for-you:source:pineapple").said ?? {};
        const why = said[`refused:${error.code}`] ?? said["refused:failed"];
        console.warn(`pineapple refused ${act.key}: ${error.message ?? ""}`);
        provider.launcher?.tellOnOpen([[Words.name("for-you:source:pineapple"),
            ForYou.filled(said.refused, { verb: Words.name(act.key), why }), Theme.alert]]);
    }

    function drawerOf(one) {
        const now = Date.now();
        const say = Object.assign({}, Words.of("on:waiting").said ?? {}, {
            clock: at => Qt.formatDateTime(new Date(at), "ddd d MMM, HH:mm")
        });
        const told = Words.of("for-you:source:pineapple").said ?? {};
        // A row Return opens nothing from, as Joel's own stop on every
        // agent, whose where is words, is told without saying it does.
        const tells = Words.of("for-you:source:pineapple").tells ?? {};
        const body = (provider.opens(one) ? undefined : tells[`${one.what}:unlinked`])
            ?? tells[one.what] ?? "";
        const fact = (id, value) => ({ label: Words.name(id), value: String(value ?? "") });
        const count = Number(one.count ?? 1);
        return {
            eyebrow: ForYou.filled(say.from, { from: Words.name("for-you:source:pineapple"),
                kind: say.todo }),
            eyebrowNames: true,
            title: String(one.title ?? ""),
            facts: [
                fact("pineapple:fact:said", one.words),
                fact("pineapple:fact:where", one.link),
                fact("on:waiting:since", one.since ? say.clock(one.since) : ""),
                fact("pineapple:fact:count", count > 1 ? ForYou.filled(told.count, { count }) : "")
            ].filter(each => each.value !== ""),
            body: String(body),
            acts: actsOf(one)
        };
    }

    // The drawer's acts, given rather than taken from the row's verbs
    // (Showing.acted), which would mark the first verb by Return: Return on
    // the row opens where it was said, its run, so that's what ↵ names, and
    // only where there's a web link to open. Resume and the rest are inside.
    function actsOf(one) {
        const open = provider.opens(one)
            ? [{ name: Words.name("pineapple:act:open"), key: "\u21b5" }] : [];
        const verbs = (Array.isArray(one.acts) ? one.acts : [])
            .map(act => ({ name: Words.name(act.key), key: "" }));
        return open.concat(verbs);
    }

    // Whether Return on a stop's row opens where it was said: only a web
    // link does. Joel's own stop on every agent says its where in words.
    function opens(one) {
        return typeof one.link === "string" && /^https?:\/\//.test(one.link);
    }

    function rowOf(one) {
        const verbs = (Array.isArray(one.acts) ? one.acts : []).map(act => provider.verbOf(act));
        return thing({
            key: `on:waiting:${one.key}`,
            what: "on",
            forYou: { kind: "do", source: "pineapple" },
            name: String(one.title ?? ""),
            verb: Words.verb("for-you:source:pineapple"),
            glyph: Words.glyph("for-you:source:pineapple"),
            hue: one.what === "stop" ? "strong" : "action",
            stays: true,
            // Return opens nothing without a web link, so the foot names no
            // Return there (launcher/FootReturn.js), rather than "open".
            returnsNothing: !provider.opens(one),
            // A thing, so the launcher draws its drawer (Launcher.qml's
            // detailed): what was said, where, and the acts (actsOf).
            thing: true,
            drawer: () => provider.drawerOf(one),
            verbs: () => verbs,
            targets: () => verbs,
            run: () => {
                if (provider.opens(one))
                    Niri.spawn(["xdg-open", one.link]);
            }
        });
    }

    // Pause All Agents, found by its name from the launcher's top as Reboot
    // is (WCJQSG, 2026-11-19 [1c8863e1]: for Joel's demo): Joel's own stop on
    // every agent, here and on each machine that stops with this one, asked
    // of the daemon on this socket, which takes it only from this shell's
    // own process (src/serve.rs's paused). Costly, it arms on its first
    // Return, saying what a second does, as Reboot's does, and the : line
    // asks once, as it asks Reboot. Found only by what's typed, it's in no
    // place a walk from outside goes, so a terminal's `launcher do` never
    // finds it, which matters since serve can tell only that this shell
    // asked. It stays while the daemon stops them, a few seconds, saying so
    // at once, then says in the foot what stopped, or why nothing did, in
    // the vocabulary's words for its code; the stop's own row in For You,
    // with Resume, follows as any stop's.
    readonly property var pauseAll: thing({
        key: "agents:pause-all",
        name: Words.name("agents:pause-all"),
        verb: Words.verb("agents:pause-all"),
        glyph: Words.glyph("agents:pause-all"),
        hue: "action",
        costly: true,
        keywords: (Words.of("agents:pause-all").words ?? []).join(" "),
        arms: Words.of("agents:pause-all").said?.arms ?? "",
        confirm: true,
        asked: () => Words.of("agents:pause-all").asked ?? "",
        stays: true,
        run: () => provider.pauseEveryAgent()
    })

    // Whether a pause is asked and not yet answered, so a Return while it is
    // asks nothing more.
    property bool pausing: false

    function pauseEveryAgent() {
        if (pausing)
            return;
        // Never sent is told from sent and lost: only the first is sure to
        // have stopped nothing.
        if (daemon.wire === null) {
            provider.refused({ key: "agents:pause-all" }, { code: "unreached" });
            return;
        }
        provider.launcher?.tellOnOpen([[Words.name("agents:pause-all"),
            Words.of("agents:pause-all").said?.pausing ?? "", Theme.strong]]);
        pausing = true;
        daemon.ask({ ask: "pause", scope: "all" }, answer => {
            pausing = false;
            provider.paused(answer);
        });
    }

    // The refusals serve gives before it stops anything (OX4WFV, 2026-11-19
    // [05cd8c54]), said as didn't take. Any other end, a failure, a code
    // these words don't know or an answer lost, may come after some
    // stopped, so it says so and points at For You.
    readonly property var stoppedNothing: ["not-joel", "no-peer", "bad-scope", "no-plan",
        "paused-already"]

    things: [pauseAll]

    // Says in the foot what the daemon answered Pause All Agents: what it
    // stopped, in its own line; why it stopped nothing, for a refusal
    // before any stop, or a serve too old to take a pause (unknown-ask);
    // else that it may not have stopped them all, in no alert's colour,
    // since some may have stopped. No answer at all (null) means the
    // connection went after the ask was sent.
    function paused(answer) {
        const code = answer?.error?.code ?? "";
        if (code === "unknown-ask") {
            provider.refused({ key: "agents:pause-all" }, { code: "unoffered" });
            return;
        }
        if (stoppedNothing.includes(code)) {
            provider.refused({ key: "agents:pause-all" }, answer.error);
            return;
        }
        const words = Words.of("agents:pause-all").said ?? {};
        const said = answer !== null && !answer.error && typeof answer.said === "string"
            ? answer.said : "";
        if (said === "")
            console.warn(`pineapple: pause all ended unsure: ${JSON.stringify(answer)}`);
        provider.launcher?.tellOnOpen([[Words.name("agents:pause-all"),
            said === "" ? words.unsure ?? "" : said,
            said === "" ? Theme.strong : Theme.success]]);
    }

    // What For You is given (ForYou.js's given): each row a thing to do now,
    // weighed by how long it has waited and, for a stop, by the sessions it
    // parked, which wait on Joel as a session's want does.
    readonly property var forYou: records.map(one => ({
        row: provider.rowOf(one),
        thing: { kind: "todo", ready: true, takes: 1, since: one.since ?? null,
            blocks: Number(one.parked ?? 0) }
    }))
}
