// How pi, as an agent source, sorts and says its sessions, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `pi-tells-of-its-sessions-as-an-agent-source` check copies
// modules/quickshell/PiSource.js beside this file and runs
// `qml -platform offscreen pi-source.qml`, over session records as the
// realm's mycelium node serves them, each saying how it stands: running,
// here or elsewhere, parked or closed, and passed over when it says
// nothing or has no address. Each is said as the contract's record, with
// OpenTelemetry's gen_ai names and pi's own under `pi.`, leaving out what
// pi didn't say, and its step, what it used and cost, which the shell is
// never told of. A change whose records carry no new digest of what the
// shell reads moves nothing. It exits 0 once every
// case holds, and otherwise 1, saying which didn't.
import QtQuick
import "PiSource.js" as Pi
import "launcher/MeshAddress.js" as MeshAddress

QtObject {
    Component.onCompleted: {
        try {
            run();
            console.log("every source case holds");
            Qt.exit(0);
        } catch (error) {
            console.warn(`FAIL ${error}`);
            Qt.exit(1);
        }
    }

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function presence(id, address, more) {
        return Object.assign({ session: id, addresses: [address], cwd: `/home/joel/src/${id}` },
            more ?? {});
    }

    function held() {
        const at = "2026-11-08T01:00:00Z";
        return {
            "session:s-busy": { state: "busy", standing: "running", here: true, at,
                window: { id: 7 }, presence: presence("s-busy", "A001", { busy: true, since: at,
                    questInfo: { id: "QEST-1", title: "Lights", short: "AAA111", status: "active" },
                    orchestratedBy: "P9R1KI",
                    stepDetail: { kind: "tool", name: "bash", detail: "nix fmt", since: at },
                    usage: { "gen_ai.request.model": "claude", last: { "gen_ai.usage.input_tokens": 2 },
                        "pi.cost.usd": { last: 0.05, today: 1.25 } } }) },
            "session:s-asks": { state: "idle", standing: "running", here: true, at,
                presence: presence("s-asks", "A002", { wants: [{ kind: "question" }] }) },
            "session:s-away": { state: "idle", standing: "running", here: false,
                machine: "lantern", at, attach: ["kitty"], presence: presence("s-away", "A003") },
            "session:s-out": { state: "unreachable", standing: "running", here: false,
                machine: "lantern", at, attach: ["kitty"], presence: presence("s-out", "A004") },
            "session:s-old": { state: "idle", here: false, machine: "lantern", at,
                presence: presence("s-old", "A005") },
            "session:s-nap": { state: "ended", standing: "parked", here: true, machine: "skiff", at,
                presence: presence("s-nap", "A006", { state: "parked" }) },
            "session:s-done": { state: "ended", standing: "closed", here: true, at,
                presence: presence("s-done", "A008") },
            "session:s-mute": { state: "busy", standing: "running", here: true, at,
                presence: { session: "s-mute" } }
        };
    }

    function run() {
        // This machine goes by the name the node gives it on a session it
        // says is here, parked ones too, never one a session elsewhere
        // says; with none here it has no name to carry a quest home to.
        expect("this machine is named as the node names it on a session here",
            Pi.machineByNode(held()) === "skiff", Pi.machineByNode(held()));
        const elsewhere = { "session:s-away": held()["session:s-away"],
            "carry:7": { here: true, machine: "tern" } };
        expect("and by no session elsewhere, nor a record that's no session's",
            Pi.machineByNode(elsewhere) === "", Pi.machineByNode(elsewhere));
        const sorted = Pi.sorted(held());
        const ids = list => list.map(one => one.file).join(" ");
        expect("those the node says run are kept, here and elsewhere",
            ids(sorted.live) === "s-asks s-away s-busy s-out", ids(sorted.live));
        expect("those it says are parked rest",
            ids(sorted.resting) === "s-nap", ids(sorted.resting));
        expect("those it says closed are ending",
            ids(sorted.ending) === "s-done", ids(sorted.ending));
        const out = sorted.live.find(one => one.file === "s-out");
        expect("one out of reach is kept, saying so, with nothing to join it by",
            out.reachable === false && out.attach === null && out.here === false,
            JSON.stringify(out));
        const away = sorted.live.find(one => one.file === "s-away");
        expect("one elsewhere says where, how to join it and when it changed",
            away.machine === "lantern" && away.attach[0] === "kitty"
                && away.changed === Date.parse("2026-11-08T01:00:00Z"), JSON.stringify(away));

        // One pi's host runs here keeps the words the node gives to view
        // it, which Go To and Reopen Them All open its viewer by.
        const viewing = ["mycelium", "--realm", "work", "attach", "--session", "s-host"];
        const hosted = Pi.sorted({ "session:s-host": { state: "idle", standing: "running",
            here: true, at: "2026-11-08T01:00:00Z", attach: viewing,
            presence: presence("s-host", "A009", { hosted: { host: "work-background",
                conversation: "s-host" } }) } }).live[0];
        expect("one hosted here keeps the words to view it",
            JSON.stringify(hosted.attach) === JSON.stringify(viewing),
            JSON.stringify(hosted));
        // And asleep in the host, since viewing it is what wakes it there.
        const sleeping = Pi.sorted({ "session:s-host": { state: "ended", standing: "parked",
            here: true, at: "2026-11-08T01:00:00Z", attach: viewing,
            presence: presence("s-host", "A009", { state: "parked",
                hosted: { host: "work-background", conversation: "s-host" } }) } }).resting[0];
        expect("one asleep in the host keeps the words to view it",
            JSON.stringify(sleeping?.attach) === JSON.stringify(viewing),
            JSON.stringify(sleeping));
        // One parked on another machine says where, so Wake never reopens
        // it here; one parked here says nothing of it, as before.
        const parkedAt = here => Pi.sorted({ "session:s-far": { state: "ended",
            standing: "parked", here, machine: "far", at: "2026-11-08T01:00:00Z",
            presence: presence("s-far", "A010", { state: "parked" }) } }).resting[0];
        const parkedSays = JSON.stringify([parkedAt(false)?.here, parkedAt(false)?.machine,
            parkedAt(true)?.here !== false]);
        expect("one parked elsewhere says so, one parked here doesn't",
            parkedSays === JSON.stringify([false, "far", true]), parkedSays);
        // One parked on a machine out of reach says so, and keeps no words to join it.
        const parkedOut = Pi.sorted({ "session:s-gone": { state: "unreachable",
            standing: "parked", here: false, machine: "far", at: "2026-11-08T01:00:00Z",
            attach: "mycelium attach s-gone",
            presence: presence("s-gone", "A011", { state: "parked" }) } }).resting[0];
        const outSays = JSON.stringify([parkedOut?.reachable, parkedOut?.attach,
            parkedAt(false)?.reachable]);
        expect("one parked out of reach keeps no way in",
            outSays === JSON.stringify([false, null, true]), outSays);
        // What its node says a session is stuck on goes with it, running
        // here or elsewhere and parked, as For You reads one standing not
        // presenting; one whose record says none says none, and a word
        // that is no record's is left out.
        const stood = { by: "node", why: "not-presenting", since: 1797419765907,
            of: "the hold 7a0c68f0 has run a program 45 s with nothing presenting",
            weight: { started: 2, orchestrates: 0, first: ["HW2L3M", "NMKI2S"] } };
        const stuckAs = (more, stuck) => Object.assign({ state: "idle", standing: "running",
            here: true, at: "2026-11-08T01:00:00Z", presence: presence("s-stood", "A018") },
            more, stuck === undefined ? {} : { stuck });
        const sticking = (more, stuck) => {
            const sorted = Pi.sorted({ "session:s-stood": stuckAs(more, stuck) });
            return sorted.live.concat(sorted.resting)[0];
        };
        const stuckSays = JSON.stringify([sticking({}, stood).stuck,
            sticking({ here: false, machine: "lantern" }, stood).stuck,
            sticking({ standing: "parked", state: "ended" }, stood).stuck,
            "stuck" in sticking({}), "stuck" in sticking({}, null),
            "stuck" in sticking({}, "not-presenting"), "stuck" in sticking({}, [stood])]);
        expect("what its node says it is stuck on goes with a session, only where its "
            + "record says so",
            stuckSays === JSON.stringify([stood, stood, stood, false, false, false, false]),
            stuckSays);
        // A session writes its own presence: an address out of an
        // address's shape is none, and a session whose first, its own, is
        // out of it is passed over, as one naming none is.
        const odd = addresses => ({ state: "idle", standing: "running", here: true,
            at: "2026-11-08T01:00:00Z", presence: { session: "s", addresses } });
        const named = { "session:s-fits": odd(["A012", "skiff7", "ABCDEFGHIJKL"]),
            "session:s-odd": odd(["SKI\nFF", "A013"]),
            "session:s-own": odd(["A014", "SKI\nFF", "\u017fKIFF", "A-B", "", 7,
                "ABCDEFGHIJKLM", "A015"]),
            // No list at all names none, though it reads as one by index.
            "session:s-obj": odd({ 0: "A016", length: 1 }), "session:s-str": odd("A017") };
        const going = Pi.sorted(named).live;
        const goes = JSON.stringify(going.map(one => one.presence.addresses));
        expect("a session goes by its addresses of an address's shape, none by a misshapen first",
            goes === JSON.stringify([["A012", "skiff7", "ABCDEFGHIJKL"], ["A014", "A015"]]),
            goes);
        expect("and one whose every address fits is kept as it came",
            going[0].presence === named["session:s-fits"].presence, goes);
        // The launcher's own rule for a name read from a look or a talk record
        // (launcher/MeshAddress.js) is this one's, name for name.
        const names = ["A012", "skiff7", "ABCDEFGHIJKL", "ABCDEFGHIJKLM", "", "SKI\nFF",
            "\u017fKIFF", "A-B", "A B", 7, null, undefined, ["A012"]];
        expect("the launcher's files hold a name to the shape pi's source holds one to",
            names.every(name => MeshAddress.shaped(name) === Pi.shaped(name))
                && MeshAddress.capitals("skiff7") === "SKIFF7"
                && MeshAddress.capitals("\u017fkiff") === "" && MeshAddress.capitals(7) === "",
            JSON.stringify(names.map(name => [MeshAddress.shaped(name), Pi.shaped(name)])));

        const records = Pi.sessions(sorted, "skiff");
        const of = id => records.find(one => one["gen_ai.conversation.id"] === id);
        const states = ["s-busy", "s-asks", "s-away", "s-out", "s-nap", "s-done"]
            .map(id => of(id).state).join(" ");
        expect("each says how it stands in the contract's words",
            states === "working needs listening unreachable parked closed", states);
        const busy = of("s-busy");
        expect("a record keeps its key as Agents' rows do, and names pi as its agent",
            busy.key === "session:s-busy" && busy["gen_ai.agent.name"] === "pi"
                && busy.address === "A001" && busy.machine === "skiff" && busy.here === true,
            JSON.stringify(busy));
        expect("its step, what it used, its cost and since when aren't said, though pi says them",
            !("step" in busy) && !("usage" in busy) && !("cost.usd" in busy)
                && !("since" in busy), JSON.stringify(busy));
        expect("what only pi has is under pi's name",
            busy["pi.quest"].short === "AAA111" && busy["pi.orchestratedBy"] === "P9R1KI"
                && busy.title === "Lights", JSON.stringify(busy));
        const said = of("s-away");
        expect("what pi didn't say is left out, never guessed",
            !("title" in said) && !("pi.quest" in said) && !("wants" in said)
                && said.machine === "lantern",
            JSON.stringify(said));

        // A change the node tells of re-places only the sessions it names:
        // the rest keep their entries and records as the same objects, so
        // whatever compares them in place stops at once, and what's sorted
        // is what sorting everything again would say.
        const now = held();
        const kept = {};
        const made = {};
        const first = Pi.resorted(now, kept, Object.keys(now));
        const firstRecords = Pi.sessions(first, "skiff", made);
        now["session:s-busy"] = Object.assign({}, now["session:s-busy"], {
            presence: presence("s-busy", "A001", { busy: false }) });
        delete now["session:s-done"];
        now["session:s-new"] = { state: "idle", standing: "running", here: true,
            at: "2026-11-08T01:00:00Z", presence: presence("s-new", "A010") };
        const again = Pi.resorted(now, kept, ["session:s-busy", "session:s-done",
            "session:s-new"]);
        expect("what's re-placed by the keys heard sorts as everything sorted again",
            Pi.alike(again, Pi.sorted(now)), `${JSON.stringify(again)} against ${
                JSON.stringify(Pi.sorted(now))}`);
        const entry = (sorting, id) => sorting.live.concat(sorting.resting, sorting.ending)
            .find(one => one.file === id);
        const untouched = ["s-asks", "s-away", "s-out", "s-nap"];
        const placedAgain = untouched.filter(id => entry(again, id) !== entry(first, id));
        expect("a session the change didn't name keeps its entry",
            placedAgain.length === 0, placedAgain.join(" "));
        const againRecords = Pi.sessions(again, "skiff", made);
        const record = (records, id) => records.find(one => one["gen_ai.conversation.id"] === id);
        const remade = untouched.filter(id =>
            record(againRecords, id) !== record(firstRecords, id));
        expect("a session the change didn't name keeps its record",
            remade.length === 0, remade.join(" "));
        expect("a session it named is said anew, and one gone is let go",
            record(againRecords, "s-busy").state === "listening"
                && record(againRecords, "s-new") !== undefined
                && !("s-done" in made), JSON.stringify(Object.keys(made)));
        // Parsed, since a literal's `__proto__` sets what it inherits rather than a key.
        const bare = Pi.sorted(JSON.parse('{"__proto__": {"id": "s-bare", "state": "idle", '
            + '"standing": "running", "here": true, '
            + '"presence": {"session": "s-bare", "addresses": ["A011"]}}}'));
        expect("a session keyed as what every object inherits is placed as any other",
            ids(bare.live) === "s-bare", JSON.stringify(bare));

        // What Sessions.qml makes of each entry is kept while the entry is
        // the same object, so a change makes copies only of what it named:
        // a window moved comes as a new entry, so its copy is new too, with
        // the new window, and one gone is let go.
        let makes = 0;
        const copied = one => {
            makes += 1;
            return { file: one.file, window: one.window?.id ?? null };
        };
        const copies = {};
        const before = Pi.keptBy(first.live, copies, copied);
        const making = makes;
        const moved = Object.assign({}, entry(first, "s-asks"), { window: { id: 9 } });
        const after = Pi.keptBy(first.live.filter(one => one.file !== "s-away")
            .map(one => one.file === "s-asks" ? moved : one), copies, copied);
        const copyOf = (list, id) => list.find(one => one.file === id);
        expect("a copy is kept while its entry stands",
            copyOf(after, "s-busy") === copyOf(before, "s-busy")
                && copyOf(after, "s-out") === copyOf(before, "s-out") && makes === making + 1,
            `${makes - making} made again`);
        expect("an entry made anew is copied anew, as it now stands",
            copyOf(after, "s-asks") !== copyOf(before, "s-asks")
                && copyOf(after, "s-asks").window === 9, JSON.stringify(copyOf(after, "s-asks")));
        expect("one gone is let go", !("s-away" in copies), JSON.stringify(Object.keys(copies)));

        // What the node tells as a session works on: a step moving alone
        // carries no new digest of what the shell reads, and anything more
        // does.
        const stepped = { id: 2, changed: [{ key: "session:s-busy", step: "edit",
            presence: { step: "edit" } }] };
        expect("a change carrying no new digest moves nothing",
            !Pi.movesRead(stepped), JSON.stringify(stepped));
        const wanting = { id: 2, changed: [{ key: "session:s-busy", told: "00ab",
            presence: { wants: [{ kind: "question" }] } }] };
        expect("one carrying a new digest moves what the shell reads",
            Pi.movesRead(wanting), JSON.stringify(wanting));
        expect("as one gone does",
            Pi.movesRead({ id: 2, changed: [], gone: ["session:s-done"] }), "it moved nothing");
        expect("and a whole answer",
            Pi.movesRead({ id: "all", records: [] }), "it moved nothing");

        // What Sessions.qml keeps each list by, said as JSON would say it.
        const pairs = [[{ a: 1, b: [1, { c: "x" }] }, { b: [1, { c: "x" }], a: 1 }, true],
            [{ a: 1, b: undefined }, { a: 1 }, true], [{ a: null }, {}, false],
            [[1, 2], [1, 2, 3], false], [[], {}, false], [{ a: [1] }, { a: [2] }, false],
            ["1", 1, false], [{ a: { b: 1 } }, { a: { b: 1, c: 2 } }, false],
            [[{ a: [{ b: 1 }] }, { c: "x" }], [{ a: [{ b: 1 }] }, { c: "x" }], true],
            [[{ a: [{ b: 1 }] }, { c: "x" }], [{ a: [{ b: 2 }] }, { c: "x" }], false],
            [{ a: undefined, b: 1 }, { b: 1, c: undefined }, true], [[1, 2, 3], [1, 2, 4], false],
            [{ a: 1, b: 2 }, { a: 1, b: 3 }, false]];
        const missaid = pairs.filter(([before, after, same]) => Pi.alike(before, after) !== same
            || Pi.alike(after, before) !== same);
        expect("lists and records are alike only where their JSON would be",
            missaid.length === 0, JSON.stringify(missaid));

        // A change that moves only whether a session works, and what of its
        // presence nothing reading Sessions' lists reads, is one they are
        // handed in place; one moving anything they read, or which sessions
        // there are, makes them again. Each record as Sessions.qml keeps one.
        const keeps = (file, presence, more) => Object.assign({ file, presence,
            held: null, kitty: { socket: "unix:@kitty-1", window: 1 }, opened: "" }, more);
        const was = { session: "s-one", addresses: ["ONE111"], busy: false, state: "listening",
            title: "One", wants: [], step: "read", usage: { turns: 3 } };
        const still = keeps("s-two", { session: "s-two", addresses: ["TWO222"] });
        const turns = now => Pi.stirred([keeps("s-one", was), still],
            [keeps("s-one", Object.assign({}, was, now)), still]);
        const works = { busy: true, state: "working", step: "edit", at: "2026-12-18T07:00:00Z",
            usage: { turns: 4 }, footer: ["edit"], waits: ["a job"] };
        expect("a session turning to work, its step and what it used moving with it, stirs",
            JSON.stringify(turns(works)) === "[0]", JSON.stringify(turns(works)));
        const read = [["wants", { wants: [{ kind: "question" }] }], ["title", { title: "Other" }],
            ["looks", { looks: [{ id: "a" }] }], ["wanting", { wanting: [{ id: "w" }] }],
            ["addresses", { addresses: ["ONE111", "ALSO11"] }], ["parked", { state: "parked" }],
            ["unreachableSince", { unreachableSince: 5 }]];
        const unstirred = read.filter(([, now]) => turns(Object.assign({}, works, now)) !== null)
            .map(([name]) => name);
        expect("one moving what a reader of the lists reads beside its turn doesn't",
            unstirred.length === 0, `stirred alone with ${unstirred.join(", ")} moved`);
        const wakes = Pi.stirred([keeps("s-one", Object.assign({}, was, { state: "parked" }))],
            [keeps("s-one", was)]);
        expect("nor one no longer parked", wakes === null, JSON.stringify(wakes));
        const beside = [["reachable", { reachable: false }], ["attach", { attach: ["join"] }],
            ["kitty", { kitty: { socket: "unix:@kitty-1", window: 2 } }],
            ["stuck", { stuck: { on: "a key" } }], ["file", { file: "s-other" }]];
        const laid = beside.filter(([, more]) => Pi.stirred([keeps("s-one", was)],
            [keeps("s-one", Object.assign({}, was, works), more)]) !== null)
            .map(([name]) => name);
        expect("nor one whose record moves beside its presence", laid.length === 0,
            `stirred alone with ${laid.join(", ")} moved`);
        const far = Pi.stirred([keeps("s-one", was, { here: false, changed: 1 })],
            [keeps("s-one", Object.assign({}, was, works), { here: false, changed: 2 })]);
        expect("when one elsewhere changed moves with its turn", JSON.stringify(far) === "[0]",
            JSON.stringify(far));
        const fewer = Pi.stirred([keeps("s-one", was), still], [still]);
        const other = Pi.stirred([keeps("s-one", was)], [still]);
        expect("a session come, gone or another's in its place is no stirring",
            fewer === null && other === null, JSON.stringify([fewer, other]));
        const none = Pi.stirred([still], [still]);
        expect("and lists holding the same records stir nowhere",
            Array.isArray(none) && none.length === 0, JSON.stringify(none));

        const states2 = [null, { state: "starting" }, { state: "not answering" },
            { state: "running" }].map(link => Pi.state(link)).join(" ");
        expect("the source says whether it answers",
            states2 === "quiet quiet lost answering", states2);
    }
}
