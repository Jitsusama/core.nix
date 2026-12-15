// pi's runs, a collection: the fleets, councils, judges and other review
// rounds of the last day, and any still running, as the realm's mycelium
// node serves them (kind `run`, which the harness publishes as each
// changes, and lets go a day after it ends), told every change as it
// comes rather than read again as the launcher opens. Those running come
// first, then the newest. A review round is named for the change it read,
// a fleet for what it's about; each wears how it stands, and says its
// kind, how far along it is or what it cost (never while the screen is
// shared), how long it ran, and the session that started it, while that
// one runs. One the node still says runs whose session has gone wears
// failure's mark, since nothing is left to finish it.
// Return goes to that session's window, or copies the run's id once it's
// gone; the right arrow steps into its participants, each saying how it
// stands, its model and its cost, whose Return reads its answer in a
// terminal once it has one.
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "../PiSource.js" as Pi
import "KeysServed.js" as KeysServed
import "Order.js" as Order

Provider {
    id: provider

    // Runs, Agents' one word for them (Words.qml), a part of Agents: each
    // a running of subagents, a fleet, a council or a judge's round.
    what: Words.of("runs").what

    collection: Words.collection("runs")

    // Each run's record as its agent's source tells of it (AgentSources),
    // pi's as the realm's node serves them (mycelium's PROTOCOL.md, The
    // Daemon Interface). What was held stays held while the node isn't
    // answering, as while a switch restarts it.
    property var records: AgentSources.runs

    // The session that started each, by its own id, which a run's record
    // names as its `parent`: its address. Said as text first, which
    // changes only when they do. A parked one is still its session. With
    // no prototype, read back too, so a session named "constructor" is
    // one of its own, and a run naming it is gone when it is.
    readonly property string holding: {
        const by = Object.create(null);
        for (const session of Sessions.running)
            by[session.presence.session ?? ""] = { address: session.address, live: true };
        for (const session of Sessions.parked ?? []) {
            const id = session.presence.session ?? "";
            if (!by[id])
                by[id] = { address: session.address, live: false };
        }
        delete by[""];
        return JSON.stringify(by);
    }
    readonly property var started: Object.assign(Object.create(null), JSON.parse(holding))

    // The runs, each as the rows are made from it: its bare id, its kind,
    // what it's about, the session it's of, and its participants. The
    // node's record keeps its own `kind`, so a run's own is its `run.kind`,
    // which the harness writes beside it from 2026-11-07, or else read from
    // its id, which the harness writes as fleet.<id> or review.<round>-<time>.
    readonly property var runs: records.map(record => {
        const id = String(record.id ?? "");
        const bare = id.replace(/^[a-z]+\./, "");
        const round = bare.replace(/-.*$/, "");
        return {
            id: bare,
            // A string, as Launcher.qml's startsWith on a found row's key
            // needs: Daemon.qml's took() holds no record whose key isn't.
            key: record.key ?? `run:${id}`,
            kind: record["run.kind"]
                ?? (id.startsWith("fleet.") ? "fleet" : kinds[round] ? round : "review"),
            about: record.about ?? "",
            parent: record.parent ?? "",
            started: record.since ?? "",
            participants: (record.members ?? []).map(member => ({
                id: member.id ?? "",
                state: member.state ?? "",
                model: member.model ?? "",
                cost: Number(member["pi.cost.usd"] ?? 0),
                started: member.since ?? "",
                ended: member.ended ?? "",
                answer: member.answer ?? ""
            }))
        };
    })

    // Each kind by Agents' own word for it: a fleet or a council is several
    // subagents at once. With no prototype, so a round the node names
    // "constructor" is a review, never a function written into its row.
    readonly property var kinds: Object.assign(Object.create(null), {
        fleet: "fleet",
        council: "council",
        judge: "judge",
        critique: "critique",
        audit: "audit",
        stack: "stack"
    })

    // Each state compared in turn, rather than looked up in a list made at
    // each call: the sort of every run asks at each comparison. Not a
    // list kept as a property either, since reading one inside a binding
    // records it as something the binding hangs on at each reading.
    function running(state) {
        return state === "queued" || state === "starting" || state === "running"
            || state === "idle";
    }

    function failed(state) {
        return state === "failed" || state === "errored" || state === "timeout"
            || state === "idle-timeout" || state === "soft-deadline" || state === "gone";
    }

    // Whether any of a run's participants is still at work. Stepped by
    // index with no function made inside it, since the sort of every run
    // asks it at each comparison, and the function each asking made was
    // 22,282 of what Joel's shell made between two collections
    // (2026-11-17).
    function busy(run) {
        const participants = run.participants;
        for (let at = 0; at < participants.length; at += 1) {
            if (running(participants[at].state))
                return true;
        }
        return false;
    }

    // How a run or participant stands, as a glyph's meaning.
    function mark(states) {
        if (states.some(running))
            return "running";
        if (states.some(failed))
            return "failed";
        if (states.every(state => state === "complete"))
            return "done";
        return "cancelled";
    }

    // How long, from its start to its end or to now.
    function lasted(from, to) {
        const begun = Date.parse(from);
        if (isNaN(begun))
            return "";
        const ended = to ? Date.parse(to) : Date.now();
        // Said as every other length of time is: "1 h 5 min".
        const minutes = Math.max(0, Math.round((ended - begun) / 60000));
        const hours = Math.floor(minutes / 60);
        return minutes < 1 ? "under a minute"
            : minutes < 60 ? `${minutes} min`
            : minutes % 60 === 0 ? `${hours} h` : `${hours} h ${minutes % 60} min`;
    }

    function dollars(amount) {
        return amount >= 10 ? `$${amount.toFixed(0)}` : `$${amount.toFixed(2)}`;
    }

    function ending(run) {
        const ends = run.participants.map(p => p.ended).filter(at => at !== "").sort();
        return ends.length > 0 ? ends[ends.length - 1] : "";
    }

    function cost(participants) {
        return participants.reduce((sum, p) => sum + (p.cost ?? 0), 0);
    }

    // Each finished run's row as last made, by its id, with what it was
    // made from: its record, its session and whether the screen is shared.
    // A running one's time makes every reading's text differ, so each
    // opening made every run's row again, 279 on Joel's shell with only a
    // few running (2026-11-03); a finished one's row is now kept while
    // nothing it says changed. A plain object, so keeping one notifies
    // nothing. What it was made from is compared in place rather than as
    // text, since the text of Joel's 538 runs, about 1.3 million
    // characters, started a garbage collection at every change of a
    // session (2026-11-10). By a run's id, with no prototype.
    readonly property var kept: Object.create(null)

    // A run as its session leaves it: one the node says runs whose session
    // is gone has nothing left to finish it, so its participants still at
    // work are gone. Read where the rows are, so a session coming or going
    // makes them once.
    function settled(run, sessions) {
        if (sessions[run.parent] || !busy(run))
            return run;
        return Object.assign({}, run, { participants: run.participants.map(p => (running(p.state)
            ? Object.assign({}, p, { state: "gone" }) : p)) });
    }

    // Running first, then the newest.
    readonly property var all: {
        const sorted = Order.sorted(runs.map(run => settled(run, started)), Order.stream(
            run => String(run.started ?? ""), busy));
        const sharing = Quiet.sharing;
        const sessions = started;
        const next = Object.create(null);
        const rows = sorted.map(run => {
            if (busy(run))
                return made(run);
            const address = sessions[run.parent]?.live ? sessions[run.parent].address : "";
            const from = [run, address, sharing];
            const before = provider.kept[run.id];
            next[run.id] = before && Pi.alike(before.from, from)
                ? before : { from: from, row: made(run) };
            return next[run.id].row;
        });
        for (const id of Object.keys(provider.kept))
            delete provider.kept[id];
        Object.assign(provider.kept, next);
        return rows;
    }
    onAllChanged: changedTo(all)

    // A review round by the change it read, as "council on core.nix#380",
    // and a fleet by what it's about, its kind beside it.
    function named(run) {
        return run.kind === "fleet" ? run.about || run.id
            : run.about ? `${kinds[run.kind] ?? run.kind} on ${run.about}` : run.id;
    }

    // The session that started it, while that one runs.
    function sessionOf(run) {
        const session = started[run.parent];
        return session?.live ? session : undefined;
    }

    function made(run) {
        const session = sessionOf(run);
        const states = run.participants.map(p => p.state);
        const live = states.some(running);
        const done = states.filter(state => !running(state)).length;
        const spent = cost(run.participants);
        const row = member({
            thing: true,
            key: KeysServed.keyServed(run.key),
            verb: session ? "go to" : "copy",
            // With no session to go to, it copies its id for want of one, as
            // a job's row does, so Return goes into its parts instead
            // (Launcher.qml's copiesOnly) and y copies.
            figure: session ? undefined : false,
            name: named(run),
            live: live,
            glyph: Theme.glyph[mark(states)],
            hue: "program",
            side: [run.kind !== "fleet" && run.about ? "" : (kinds[run.kind] ?? run.kind),
                live ? `${done} of ${states.length} done` : "",
                !live && spent > 0 && !Quiet.sharing ? dollars(spent) : "",
                lasted(run.started, live ? "" : ending(run)),
                session ? session.address : ""]
                .filter(part => part !== "").join(" \u00b7 "),
            note: run.kind !== "fleet" && run.about ? run.id : "",
            later: true,
            now: !session,
            run: () => provider.go(run),
            verbs: () => provider.verbs(run)
        });
        // Its id and kind, made ready to match when first searched, as its
        // name is.
        let also = null;
        Object.defineProperty(row, "also", {
            enumerable: true,
            get: () => also ?? (also = Fuzzy.kept(`${run.id} ${run.kind}`))
        });
        return row;
    }

    function go(run) {
        const session = sessionOf(run);
        const ongoing = session
            ? Sessions.running.find(one => one.address === session.address) : undefined;
        if (ongoing)
            Sessions.goTo(ongoing);
        else
            Quickshell.clipboardText = run.id;
    }

    // A participant's answer, the last words of its result, read in a
    // terminal, in less by name, since an agent's PAGER is often cat, which
    // would close it at once.
    function showAnswer(run, participant) {
        Niri.spawn(["kitty", "--title", `${named(run)} \u00b7 ${participant.id}`, "sh", "-c",
            "jq -r '.finalAssistantText // \"\"' \"$1\" | less", "sh", participant.answer]);
    }

    function verbs(run) {
        const session = sessionOf(run);
        const rows = run.participants.map(p => thing({
            key: `participant:${run.id}:${p.id}`,
            name: p.id,
            glyph: Theme.glyph[mark([p.state])],
            hue: "program",
            side: [p.state === "complete" ? "" : p.state,
                p.model.replace(/^.*\//, ""),
                !running(p.state) && p.cost && !Quiet.sharing ? dollars(p.cost) : "",
                lasted(p.started, running(p.state) ? "" : p.ended)]
                .filter(part => part !== "").join(" \u00b7 "),
            verb: p.answer ? "read" : "close",
            later: true,
            run: () => {
                if (p.answer)
                    provider.showAnswer(run, p);
            }
        }));
        return (session ? provider.withItsCell([thing({
            key: "verb:run:switch",
            verb: Words.verb("verb:run:switch"),
            name: Words.name("verb:run:switch"),
            side: session.address,
            glyph: Words.glyph("verb:run:switch"),
            hue: "action",
            later: true,
            run: () => provider.go(run)
        })], session.address, "") : []).concat(rows);
    }

    // Typing on looks through only what the letters before matched
    // (Provider.qml's poolFor), as Applications does: a day holds hundreds
    // of runs, each matched by its name and by its id, and the first letters
    // pass nearly every row's mask, so one letter's search of them took up
    // to 62 ms on Joel's shell (2026-11-25). A run, a session or the
    // screen's sharing changing makes `all` anew, but a finished run's row
    // is kept (`kept`), so only the rows made again are looked at besides.
    function search(typed) {
        const words = Fuzzy.words(typed);
        const need = Fuzzy.letters(words);
        const found = [];
        for (const row of poolFor(all, typed)) {
            const byName = (row.prepared.mask & need) === need
                ? Fuzzy.match(row.prepared, words, false) : { score: -1 };
            const byWord = (row.also.mask & need) === need
                ? Fuzzy.match(row.also, words, false) : { score: -1 };
            const best = byName.score >= byWord.score ? byName : byWord;
            if (best.score >= 0)
                found.push({ score: best.score, grade: best.grade, row: row });
        }
        matchedIn(all, typed, found.map(f => f.row));
        const grade = Math.min(3, ...found.map(f => f.grade));
        const kept = Order.sorted(found.filter(f => f.grade === grade),
            (a, b) => Number(b.row.live) - Number(a.row.live) || b.score - a.score);
        return { rows: kept.map(f => f.row), grade: grade };
    }

    function everything() {
        return all.slice();
    }

    function counted() {
        if (all.length === 0)
            return "empty";
        const live = all.filter(row => row.live).length;
        return [live > 0 ? `${live} running` : "", `${all.length} today`]
            .filter(part => part !== "").join(", ");
    }

}
