// Where Reopen Them All puts each session back, run in Qt's own JavaScript
// engine, the one the shell runs it in, and how fast it may go. The
// `reopening-finds-each-screen` check copies modules/quickshell/Places.js,
// Reopening.js, GivingBack.js, HeldListing.js, Viewers.js, SessionLines.js,
// SessionReturns.js, SessionStarts.js, StartHolder.js, StartRealm.js, WantMoves.js,
// WantRaisings.js and WantTurns.js
// beside this file and runs `qml -platform offscreen places.qml`. Each case
// is one a boot or a dock can make: the same monitor on another connector,
// a screen gone, and a place kept before screens were named by what they
// are. Long because
// every case runs in the one engine the check starts, so splitting it
// would start that engine again for each part, and its cases share the
// screens and places they're built from.
import QtQuick
import "GivingBack.js" as GivingBack
import "HeldListing.js" as HeldListing
import "Places.js" as Places
import "Reopening.js" as Reopening
import "SessionLines.js" as SessionLines
import "SessionReturns.js" as SessionReturns
import "SessionStarts.js" as SessionStarts
import "StartHolder.js" as StartHolder
import "StartRealm.js" as StartRealm
import "Viewers.js" as Viewers
import "WantMoves.js" as WantMoves
import "WantRaisings.js" as WantRaisings
import "WantTurns.js" as WantTurns

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function run() {
        const failures = [];
        const expect = (what, got, wanted) => {
            if (JSON.stringify(got) !== JSON.stringify(wanted))
                failures.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
        };
        const monitor = "HP Inc. HP Z27k G3 CN41282GC1";
        const panel = "LG Display 0x07C6";

        expect("a screen as niri's config names it", Places.screensOf({
            "DP-4": { make: "HP Inc.", model: "HP Z27k G3", serial: "CN41282GC1" },
            "eDP-1": { make: "LG Display", model: "0x07C6", serial: null }
        }), { "DP-4": monitor, "eDP-1": panel });
        expect("a screen that's off as gone, as the lid shut on the dock leaves it",
            Places.screensOf({
                "DP-4": { make: "HP Inc.", model: "HP Z27k G3", serial: "CN41282GC1",
                    logical: { x: 0, y: 0, width: 2560, height: 1440 } },
                "eDP-1": { make: "LG Display", model: "0x07C6", serial: null, logical: null }
            }), { "DP-4": monitor });
        // niri's answer, parsed, holds a connector named __proto__ as a key
        // of its own, and it stays one, described, as far as connected().
        const protoSaid = Places.screensOf(JSON.parse(
            '{"__proto__": {"make": "LG Display", "model": "0x07C6", "serial": null}}'));
        expect("a screen niri says on a connector named __proto__ is said and connected by name",
            [Object.keys(protoSaid), protoSaid["__proto__"],
                Places.connected(protoSaid, [{ id: 21, output: "__proto__" }])["__proto__"]],
            [["__proto__"], panel, panel]);

        // Kept on the monitor as DP-4; after the boot it's DP-5, beside the
        // laptop's panel, which is in use.
        const kept = [
            { screen: monitor, output: "DP-4", workspace: 2, column: 1, tile: 1 },
            { screen: panel, output: "eDP-1", workspace: 1, column: 3, tile: 2 },
            null
        ];
        expect("each on its own screen, under its new connector",
            Places.placed(kept, { "DP-5": monitor, "eDP-1": panel }, "eDP-1"), [
                { screen: monitor, output: "DP-5", workspace: 2, column: 1, tile: 1 },
                { screen: panel, output: "eDP-1", workspace: 1, column: 3, tile: 2 },
                null
            ]);

        // Docked with the lid shut: the panel's sessions go on the
        // monitor, after its own workspaces, in their order.
        const docked = [
            { screen: monitor, output: "DP-4", workspace: 1, column: 1, tile: 1 },
            { screen: monitor, output: "DP-4", workspace: 3, column: 1, tile: 1 },
            { screen: panel, output: "eDP-1", workspace: 2, column: 1, tile: 1 },
            { screen: panel, output: "eDP-1", workspace: 1, column: 2, tile: 1 }
        ];
        expect("a gone screen's workspaces after the one in use's",
            Places.placed(docked, { "DP-4": monitor }, "DP-4").map(at => [at.output, at.workspace]),
            [["DP-4", 1], ["DP-4", 3], ["DP-4", 5], ["DP-4", 4]]);

        // The monitor is another one now, on the same connector: its
        // description says it isn't the screen the places were kept on.
        expect("a connector now another screen's isn't taken for it",
            Places.placed([docked[0]], { "DP-4": "Dell Inc. DELL U2723QE 7XY" }, "DP-4")
                .map(at => [at.output, at.workspace]), [["DP-4", 1]]);
        expect("two gone screens, one's workspaces after the other's",
            Places.placed([docked[0], docked[2]], { "DP-4": "Dell Inc. DELL U2723QE 7XY" }, "DP-4")
                .map(at => at.workspace), [1, 3]);

        // Two monitors alike, with no serial to tell them apart: each
        // place goes to the one it was kept on.
        const twin = "QEMU QEMU Monitor";
        expect("two screens alike, each place on its own",
            Places.placed([{ screen: twin, output: "Virtual-2", workspace: 1, column: 1, tile: 1 }],
                { "Virtual-1": twin, "Virtual-2": twin }, "Virtual-1").map(at => at.output),
            ["Virtual-2"]);

        // Kept before screens were named so: found by its connector.
        const older = [{ output: "eDP-1", workspace: 2, column: 1, tile: 1 }];
        expect("a place without a screen, by its connector",
            Places.placed(older, { "eDP-1": panel, "DP-4": monitor }, "DP-4")
                .map(at => [at.output, at.workspace]), [["eDP-1", 2]]);
        // Only a connector niri said is one: a prototype's name never is, so
        // a place kept on one is gone, and says it's away from it (away).
        expect("a place kept on a prototype's name is gone, to the screen in use",
            Places.placed([{ output: "constructor", workspace: 2, column: 1, tile: 1 }],
                { "eDP-1": panel }, "eDP-1").map(at => [at.output, at.away?.screen ?? null]),
            [["eDP-1", "constructor"]]);
        // Nor heard on one: a twin kept on a prototype's name is among the
        // others a gone twin's note says, as any twin gone is.
        const protoTwin = { screen: twin, output: "Virtual-1", workspace: 1, column: 1, tile: 1 };
        expect("a twin kept on a prototype's name is among the others it left",
            Places.whereKept(protoTwin, [protoTwin, Object.assign({}, protoTwin,
                { output: "toString" })], { "eDP-1": panel }, { inUse: "eDP-1" }).away.others,
            { "eDP-1": panel, "toString": twin });
        // __proto__ too, though a write to it on a plain object sets a
        // prototype: gone after the screen in use's workspaces, among the
        // others, and noted away (Reopening's notedAway, noteAway's) as any.
        const proto = { output: "__proto__", workspace: 2, column: 1, tile: 1 };
        const panelKept = { screen: panel, output: "eDP-1", workspace: 2, column: 1, tile: 1 };
        expect("a place kept on __proto__ is gone, after the screen in use's workspaces",
            Places.placed([panelKept, proto], { "eDP-1": panel }, "eDP-1")
                .map(at => [at.output, at.workspace, at.away?.screen ?? null]),
            [["eDP-1", 2, null], ["eDP-1", 4, "__proto__"]]);
        expect("a twin kept on __proto__ is among the others it left",
            Places.whereKept(protoTwin, [protoTwin, Object.assign({}, protoTwin,
                { output: "__proto__" })], { "eDP-1": panel }, { inUse: "eDP-1" }).away.others,
            { "eDP-1": panel, ["__proto__"]: twin });
        const noted = (awayFrom, screen, id) => Reopening.notedAway(awayFrom,
            { screen, workspace: 2, output: screen, others: {} }, id);
        const protoNoted = noted(noted({}, "constructor", 7), "__proto__", 8);
        expect("a workspace away from a prototype's name is noted, once",
            [Object.keys(protoNoted).map(screen => [screen, protoNoted[screen].map(one => one.id)]),
                noted(protoNoted, "__proto__", 8), noted(protoNoted, "constructor", 7),
                Reopening.notedAway(protoNoted, null, 9),
                Reopening.notedAway(protoNoted, { screen: panel })],
            [[["constructor", [7]], ["__proto__", [8]]], null, null, null, null]);
        const protoMore = Reopening.notedAway(protoNoted, { screen: "__proto__", workspace: 3,
            output: "DP-9", others: { "eDP-1": panel } }, 9);
        expect("a workspace noted away keeps its number, connector and others",
            [protoMore["__proto__"], Object.getPrototypeOf(protoMore)],
            [[{ id: 8, workspace: 2, output: "__proto__", others: {} },
                { id: 9, workspace: 3, output: "DP-9", others: { "eDP-1": panel } }], null]);

        // No screen known, as when niri didn't answer: left as it was kept,
        // rather than every place taken for a gone screen's.
        expect("no screen known leaves it as kept",
            Places.placed([docked[2]], {}, "DP-4").map(at => [at.output, at.workspace]),
            [["eDP-1", 2]]);
        expect("no screen in use leaves a gone one as kept",
            Places.placed([docked[2]], { "DP-4": monitor }, null)
                .map(at => [at.output, at.workspace]), [["eDP-1", 2]]);

        // A gone screen's place says where it belongs, so its workspace
        // can go there when the screen comes; one on its screen doesn't.
        // It also says which connectors were other screens as it was found
        // gone, since a reopen notes it minutes later, by when the screen
        // may have come back on one of them.
        expect("a gone screen's place says where it belongs",
            Places.placed(docked, { "DP-4": monitor }, "DP-4").map(at => at.away ?? null), [
                null, null,
                { screen: panel, workspace: 2, output: "eDP-1", others: { "DP-4": monitor } },
                { screen: panel, workspace: 1, output: "eDP-1", others: { "DP-4": monitor } }
            ]);
        // Two alike screens are two only when one moment, the other
        // windows a boot kept at once, shows windows on both.
        const twins = [{ screen: twin, output: "Virtual-1", workspace: 1, column: 1, tile: 1 },
            { screen: twin, output: "Virtual-2", workspace: 1, column: 1, tile: 1 }];
        expect("two alike screens gone at a boot are other screens to each other",
            Places.placed(twins, { "eDP-1": panel }, "eDP-1", [twins, twins]).map(at => at.away.others), [
                { "eDP-1": panel, "Virtual-2": twin },
                { "eDP-1": panel, "Virtual-1": twin }
            ]);
        // A twin's connector connected but not heard yet ("") is its twin
        // still, as the boot's moment says, not a screen undescribed; heard
        // as another screen, as one plugged in there since, it's that.
        const twinOthers = virtual2 => Places.placed([twins[0]],
            { "eDP-1": panel, "Virtual-2": virtual2 }, "eDP-1", [twins])[0].away?.others ?? null;
        expect("a twin's connector is among the others as its twin until heard as another",
            [twinOthers(""), twinOthers(monitor)],
            [{ "eDP-1": panel, "Virtual-2": twin }, { "eDP-1": panel, "Virtual-2": monitor }]);
        // One alike twin of the two kept back: the place kept on it stays,
        // and the other's screen is gone, rather than both taken for it.
        expect("a twin kept beside another isn't taken for it",
            Places.placed(twins, { "Virtual-1": twin }, "Virtual-1", [twins, twins])
                .map(at => [at.output, at.workspace, at.away?.others ?? null]),
            [["Virtual-1", 1, null], ["Virtual-1", 2, { "Virtual-1": twin }]]);
        // Both renumbered, as a dock does: each takes a connector of its
        // own, and with only one back the other's is gone.
        expect("twins back renumbered share their connectors out",
            Places.placed(twins, { "Virtual-3": twin, "Virtual-4": twin }, "Virtual-3", [twins, twins])
                .map(at => at.output), ["Virtual-3", "Virtual-4"]);
        // Windows put back one at a time do the same, each told those given.
        const bothBack = { "Virtual-3": twin, "Virtual-4": twin };
        const firstBack = Places.whereKept(twins[0], twins, bothBack, { inUse: "Virtual-3" });
        expect("twin windows back renumbered share their connectors out",
            [firstBack.output, Places.whereKept(twins[1], twins, bothBack,
                { given: [{ at: twins[0], output: firstBack.output }], inUse: "Virtual-3" })
                .output], ["Virtual-3", "Virtual-4"]);
        // And go where their sessions went, whatever order each comes back in.
        const twinsLast = [twins[1], twins[0]];
        const sessions = Reopening.placedGiven(twinsLast, bothBack, "Virtual-3",
            { moments: [twins, twins], before: [] });
        const sessionsGiven = sessions.given;
        expect("a twin window back renumbered goes where its sessions went",
            [Places.whereKept(twins[0], twins, bothBack,
                { given: sessionsGiven, inUse: "Virtual-3" }).output,
                sessionsGiven.map(one => one.output), sessions.places.map(at => at.output)],
            ["Virtual-4", ["Virtual-3", "Virtual-4"], ["Virtual-3", "Virtual-4"]]);
        // A window back before its sessions were placed gives way to them,
        // so the other twin's windows still have a connector to go to; one
        // whose twin's sessions said nothing keeps what it took.
        const early = [{ at: twins[0], output: "Virtual-3" }];
        const seeded = Reopening.placedGiven(twinsLast, bothBack, "Virtual-3",
            { moments: [twins, twins], before: early }).given;
        expect("a window back before its sessions gives way to them",
            [seeded.map(one => one.output), Places.whereKept(twins[1], twins, bothBack,
                { given: seeded, inUse: "Virtual-3" }).output],
            [["Virtual-3", "Virtual-4"], "Virtual-3"]);
        expect("placing's options may be left out, as whereKept's may",
            [Reopening.placedGiven([twins[1]], bothBack, "Virtual-3").given.length,
                Reopening.keptBack(twins[1], twins, bothBack).gives.at === twins[1]], [1, true]);
        const twinFirst = Reopening.placedGiven([twins[1]], bothBack, "Virtual-3",
            { moments: [twins], before: early }).given;
        expect("nor keeps a connector the other twin's sessions were given",
            [twinFirst.map(one => one.output), Places.whereKept(twins[1], twins, bothBack,
                { given: twinFirst, inUse: "Virtual-3" }).output], [["Virtual-3"], "Virtual-3"]);
        // Nor to another screen's session, though its connector is called
        // what the twin's was when kept.
        const panelThere = { "Virtual-1": panel, "Virtual-3": twin, "Virtual-4": twin };
        const panelAt = { screen: panel, output: "Virtual-1", workspace: 1, column: 1, tile: 1 };
        const panelFirst = Reopening.placedGiven([panelAt], panelThere, "Virtual-1",
            { moments: [[]], before: early }).given;
        expect("nor gives way to another screen's session",
            [panelFirst.map(one => one.output), Places.whereKept(twins[1], twins, panelThere,
                { given: panelFirst, inUse: "Virtual-1" }).output],
            [["Virtual-1", "Virtual-3"], "Virtual-4"]);
        // Nor to a session of its twin's given no connector: sent to another
        // screen in use, or left as kept, with no screen said or none in use,
        // though last boot's connector is another screen's now. (One kept
        // away on a screen showing its own is the twin gone's case below.)
        const tookFirst = [{ at: twins[1], output: "Virtual-3" }];
        const givenNone = (why, screens, inUse) => {
            const given = Reopening.placedGiven([twins[1]], screens, inUse,
                { moments: [twins], before: tookFirst }).given;
            expect(`nor gives way to its twin's session ${why}`,
                [given.map(one => one.output ?? "none"), Places.whereKept(twins[0], twins,
                    bothBack, { given, inUse: "Virtual-3" }).output],
                [["none", "Virtual-3"], "Virtual-4"]);
        };
        givenNone("sent to another screen in use", { "eDP-1": panel }, "eDP-1");
        givenNone("left as kept with no screen said", {}, "Virtual-3");
        givenNone("left as kept with none in use", { "eDP-1": panel }, null);
        givenNone("left as kept on another screen's connector", { "Virtual-2": panel }, null);
        // A window put back gives the connector it's found on only while
        // that shows its screen: a twin's, one kept before screens were
        // named, never last boot's with no screen said, nor a twin's on one
        // not heard yet, nor a prototype's name, nor any with no screens.
        const windowOn = (at, screens, inUse) =>
            Reopening.keptBack(at, twins, screens, { given: [], inUse }).gives.output ?? "none";
        const unnamed = { output: "Virtual-3", workspace: 1, column: 1, tile: 1 };
        expect("a window put back gives only a connector showing its screen",
            [windowOn(twins[1], bothBack, "Virtual-3"), windowOn(unnamed, bothBack, "Virtual-3"),
                windowOn(twins[1], {}, null), windowOn(twins[1], { "Virtual-2": "" }, "Virtual-2"),
                Reopening.givenOn("", { output: "constructor" }, {}) ?? "none",
                Reopening.givenOn(twin, { output: "Virtual-3" }) ?? "none"],
            ["Virtual-3", "Virtual-3", "none", "none", "none", "none"]);
        // It goes back by where it's found, but gives only givenOn's: found
        // on last boot's connector with no screen said, or on one not heard
        // yet, it goes back there and gives none; found on the connector its
        // own sessions were given, it gives that one.
        const backAt = (screens, given, inUse) => {
            const back = Reopening.keptBack(twins[1], twins, screens, { given, inUse });
            return [back.kept.output, back.gives.at === twins[1], back.gives.output ?? "none"];
        };
        expect("a window put back gives givenOn's connector, not the one it's found on",
            [backAt({}, [], null), backAt({ "Virtual-2": "" }, [], "Virtual-2"),
                backAt(bothBack, sessionsGiven, "Virtual-3")],
            [["Virtual-2", true, "none"], ["Virtual-2", true, "none"],
                ["Virtual-3", true, "Virtual-3"]]);
        // And past a connector given its twin this pass, so split twins take one each.
        const pastTwin = Reopening.keptBack(twins[1], twins, bothBack,
            { given: [{ at: twins[0], output: "Virtual-3" }], inUse: "Virtual-3" });
        expect("a window put back passes its twin's given connector by",
            [pastTwin.kept.output, pastTwin.gives.output], ["Virtual-4", "Virtual-4"]);
        expect("one whose twin's sessions said nothing keeps what it took",
            Places.whereKept(twins[1], twins, bothBack,
                { given: Reopening.givenBy([], [], early, {}), inUse: "eDP-1" }).output,
            "Virtual-4");
        // A twin gone gives its windows no connector, so none is kept from
        // them, and one kept nowhere gives nothing.
        const oneTwin = [twins[0], twins[1], null];
        expect("a twin gone gives its windows no connector, nor one kept nowhere",
            Reopening.placedGiven(oneTwin, { "Virtual-3": twin }, "Virtual-3", { moments: [twins,
                twins, []], before: [] }).given.map(one => [one.at.output, one.output ?? "none"]),
            [["Virtual-1", "Virtual-3"], ["Virtual-2", "none"]]);
        // A window back joins its own twin's windows, not the other's, though
        // both monitors are one screen to look at.
        const twinBack = (id, output, workspace) => ({ id, at: { screen: twin, output, workspace,
            column: 1, tile: 1 }, workspace: { id: 30 + id, idx: workspace, output }, column: 1 });
        expect("a window back doesn't join its twin's workspace",
            Places.whereBack(Object.assign({}, twins[0], { column: 2 }),
                [twinBack(1, "Virtual-2", 1)], Places.twinsOf(twins[0], twins)),
            { make: true, output: null, index: 1 });
        expect("a window back joins its own twin's workspace",
            Places.whereBack(Object.assign({}, twins[0], { column: 2 }),
                [twinBack(1, "Virtual-2", 1), twinBack(2, "Virtual-1", 1)],
                Places.twinsOf(twins[0], twins)),
            { join: 32, after: 2 });
        expect("one twin back renumbered is the first's, and the other's is gone",
            Places.placed(twins, { "Virtual-3": twin }, "Virtual-3", [twins, twins])
                .map(at => [at.output, at.away?.others ?? null]),
            [["Virtual-3", null], ["Virtual-3", { "Virtual-3": twin, "Virtual-1": twin }]]);
        // One monitor kept on two connectors in one boot, as a session
        // ended before a redock keeps its old place, with no moment showing
        // it on both: one screen, so neither is the other's, gone or found.
        const renumbered = [{ screen: monitor, output: "DP-4", workspace: 1, column: 1, tile: 1 },
            { screen: monitor, output: "DP-5", workspace: 2, column: 1, tile: 1 }];
        const moment = [renumbered[1]];
        const afterRedock = [moment, moment];
        expect("one monitor kept on two connectors isn't another screen to itself",
            Places.placed(renumbered, { "eDP-1": panel }, "eDP-1", afterRedock)
                .map(at => at.away.others), [{ "eDP-1": panel }, { "eDP-1": panel }]);
        expect("one monitor kept on two connectors is found on its one",
            Places.placed(renumbered, { "DP-5": monitor, "eDP-1": panel }, "eDP-1", afterRedock)
                .map(at => at.output), ["DP-5", "DP-5"]);

        // niri keeps a workspace on each screen it has connected, an empty
        // one where Joel has none, and homeward counts a screen there only
        // so. These cases name the screens connected, so each is given the
        // empty one niri would list; the stale-screen cases below call
        // Places.homeward bare, listing niri's workspaces themselves.
        function homeward(away, screens, workspaces) {
            const empty = Object.keys(screens).map((output, at) => ({ id: 900 + at, output }));
            return Places.homeward(away, screens, workspaces.concat(empty));
        }
        // The monitor comes after the reopen began: the workspaces given
        // the panel in its place go to it, lowest kept number first, their
        // order there the windows daemon's; one gone stays gone, and one
        // there already is marked and left.
        const away = { [monitor]: [
            { id: 11, workspace: 1 }, { id: 13, workspace: 3 }, { id: 12, workspace: 2 },
            { id: 14, workspace: 4 }, { id: 15, workspace: 5 }
        ] };
        const workspaces = [
            { id: 11, output: "eDP-1" }, { id: 12, output: "eDP-1" }, { id: 13, output: "eDP-1" },
            { id: 15, output: "DP-4" }, { id: 16, output: "DP-4" }
        ];
        expect("a screen come back takes its workspaces, lowest kept first",
            homeward(away, { "eDP-1": panel, "DP-4": monitor }, workspaces), {
                moves: [{ output: "DP-4", id: 11 },
                    { output: "DP-4", id: 12 },
                    { output: "DP-4", id: 13 },
                    { output: "DP-4", id: 15, there: true }],
                waiting: {}
            });
        expect("a screen still gone keeps its workspaces waiting, but not one gone",
            homeward(away, { "eDP-1": panel }, workspaces), { moves: [], waiting: {
                [monitor]: [{ id: 11, workspace: 1 }, { id: 12, workspace: 2 },
                    { id: 13, workspace: 3 }, { id: 15, workspace: 5 }]
            } });
        // The monitor is on another connector now, which was no other
        // screen as it left, or another screen's then, so this is it.
        const another = { [monitor]: [{ id: 11, workspace: 1, output: "DP-4", others: { "eDP-1": panel } }] };
        expect("a screen come back on another connector takes its workspaces",
            homeward(another, { "eDP-1": panel, "DP-5": monitor }, [{ id: 11, output: "eDP-1" }]),
            { moves: [{ output: "DP-5", id: 11 }], waiting: {} });
        expect("a screen come back on a connector another's as it left takes its workspaces",
            homeward({ [monitor]: [{ id: 11, workspace: 1, output: "DP-4",
                others: { "DP-5": "Dell Inc. DELL U2723QE 7XY" } }] },
                { "eDP-1": panel, "DP-5": monitor }, [{ id: 11, output: "eDP-1" }]),
            { moves: [{ output: "DP-5", id: 11 }], waiting: {} });
        // One monitor noted twice, from two connectors at two times (a
        // reopen's kept place, then an unplug): both are it, so both go.
        const twice = { [monitor]: [{ id: 1, workspace: 1, output: "DP-4", others: {} },
            { id: 2, workspace: 2, output: "DP-5", others: { "eDP-1": panel } }] };
        expect("one monitor noted from two connectors takes both workspaces",
            homeward(twice, { "eDP-1": panel, "DP-5": monitor },
                [{ id: 1, output: "eDP-1" }, { id: 2, output: "eDP-1" }]), {
                moves: [{ output: "DP-5", id: 1 }, { output: "DP-5", id: 2 }], waiting: {}
            });

        // Two screens alike, as two monitors of one model without serials
        // are, and as a VM's are. Each workspace decides by the connector it
        // left: it goes back there, however niri lists them, rather than to
        // an alike screen as if home (vm-screens-keep-places flaked so,
        // 2026-11-16 and 18 Nov).
        const qemu = "Red Hat, Inc. QEMU Monitor Unknown";
        const left = { [qemu]: [{ id: 21, workspace: 2, output: "Virtual-2",
            others: { "eDP-1": panel, "Virtual-1": qemu } }] };
        const onThePanel = [{ id: 21, output: "eDP-1" }];
        expect("a workspace goes back to the alike screen it left, wherever it sits",
            homeward(left, { "eDP-1": panel, "Virtual-1": qemu, "Virtual-2": qemu },
                [{ id: 21, output: "Virtual-1" }]),
            { moves: [{ output: "Virtual-2", id: 21 }], waiting: {} });
        expect("a workspace niri handed back to the screen it left is there",
            homeward(left, { "Virtual-1": qemu, "Virtual-2": qemu }, [{ id: 21, output: "Virtual-2" }]),
            { moves: [{ output: "Virtual-2", id: 21, there: true }], waiting: {} });
        // While the screen it left is gone, an alike screen that was
        // connected when it was noted isn't that screen come back, so it
        // waits wherever it is: on the alike screen it was sent to, on
        // another (as Joel might move it), or beside two more alike. Taken
        // for home, its note was dropped and the replug left it where it was.
        const waits = { moves: [], waiting: left };
        expect("a workspace on the alike screen it was sent to waits for the one it left",
            homeward(left, { "Virtual-1": qemu }, [{ id: 21, output: "Virtual-1" }]), waits);
        expect("a workspace off the alike screen still there waits for the one it left",
            homeward(left, { "eDP-1": panel, "Virtual-1": qemu }, onThePanel), waits);
        // niri's screens are asked for apart from its workspaces, and under
        // load the answer can be from before the screen it left went, so it
        // still lists that connector. A screen is there only while niri lists
        // a workspace on it, as it does on each it has connected; taken for
        // there, the workspace was sent to a gone connector and its note
        // dropped (vm-screens-keep-places, 21 and 22 Nov).
        expect("a screen niri said before it went isn't there to go back to",
            Places.homeward(left, { "Virtual-1": qemu, "Virtual-2": qemu },
                [{ id: 21, output: "Virtual-1" }]), waits);
        expect("an alike screen niri said before it went isn't one new since",
            Places.homeward(left, { "Virtual-1": qemu, "Virtual-3": qemu },
                [{ id: 21, output: "Virtual-1" }]), waits);
        // The other way round, the screens heard before niri says the
        // workspace it makes on one come, it waits as just above, and goes
        // once that's said.
        expect("a screen come back goes once niri lists a workspace on it",
            Places.homeward(left, { "Virtual-1": qemu, "Virtual-2": qemu },
                [{ id: 21, output: "Virtual-1" }, { id: 22, output: "Virtual-2" }]),
            { moves: [{ output: "Virtual-2", id: 21 }], waiting: {} });
        expect("the screens connected are those niri lists a workspace on",
            Places.connected({ "Virtual-1": qemu, "Virtual-2": qemu, "eDP-1": panel },
                [{ id: 21, output: "Virtual-1" }, { id: 22, output: "eDP-1" }]),
            { "Virtual-1": qemu, "eDP-1": panel });
        // Before niri lists any workspace, as when Reopen Them All comes
        // first, nothing says a screen went, and each said keeps its
        // connector found anew, as before the rule.
        expect("with no workspace listed yet each screen said is taken for there",
            Places.connected({ "Virtual-1": qemu, "eDP-1": panel }, []),
            { "Virtual-1": qemu, "eDP-1": panel });
        expect("a screen said on a connector named __proto__ is connected by name",
            Object.keys(Places.connected({ ["__proto__"]: qemu },
                [{ id: 21, output: "__proto__" }])),
            ["__proto__"]);
        // A screen niri lists a workspace on that the answer to Outputs
        // predates is there all the same, undescribed (""). Left out, as
        // when that answer named only the monitor since unplugged, the
        // screen in use was taken for none: Reopen Them All left the
        // monitor's places on its gone connector, noted nowhere, and took
        // the panel's own for a gone screen's.
        const onlyThePanel = [{ id: 21, output: "eDP-1" }];
        expect("a screen niri lists a workspace on but wasn't heard yet is there, undescribed",
            Places.connected({ "DP-4": monitor }, onlyThePanel), { "eDP-1": "" });
        expect("a workspace on no screen names none",
            Places.connected({ "DP-4": monitor }, [{ id: 20, output: null }].concat(onlyThePanel)),
            { "eDP-1": "" });
        // With no screen said at all, as when niri never answered and
        // Reopen Them All went ahead after screensPatience, nothing says
        // which screen is which: each place is left as it was kept, as
        // before, rather than every one off the screen in use taken for
        // a gone screen's.
        const bothListed = [{ id: 21, output: "DP-4" }, { id: 22, output: "eDP-1" }];
        expect("with no screen said, those listed aren't taken for unheard ones",
            Places.connected({}, bothListed), {});
        expect("with no screen said, each place is left as kept",
            Places.placed(docked, Places.connected({}, bothListed), "DP-4")
                .map(at => [at.output, at.workspace, at.away ?? null]),
            [["DP-4", 1, null], ["DP-4", 3, null], ["eDP-1", 2, null], ["eDP-1", 1, null]]);
        // A window put back so is left as kept too, and noted nowhere,
        // rather than sent to the screen in use beside sessions that stay.
        expect("with no screen said, a window put back is found where it was kept, not noted",
            Places.whereKept(docked[0], [], {}, { inUse: "eDP-1" }),
            { output: "DP-4", away: null });
        // Only the screen in use is taken for its own connector's while
        // it isn't heard: it holds a gone screen's places anyway, so no
        // place lands on a screen it wouldn't have. It may be another
        // screen now, so each place kept on it is noted too, and goes
        // home if its own turns up elsewhere. Another not heard may be
        // another screen as well, so a place kept on it is gone.
        const panelSoon = Places.connected({ "DP-4": monitor }, onlyThePanel);
        expect("a place on the screen in use not heard yet stays, noted, a gone one's after",
            Places.placed(docked, panelSoon, "eDP-1")
                .map(at => [at.output, at.workspace, at.away?.others ?? null]),
            [["eDP-1", 3, {}], ["eDP-1", 5, {}], ["eDP-1", 2, {}], ["eDP-1", 1, {}]]);
        // Each answer below is stale: it names the monitor as it was,
        // on a connector niri lists no workspace on now.
        const panelAndFour = onlyThePanel.concat([{ id: 22, output: "DP-4" }]);
        const fourSoon = Places.connected({ "DP-3": monitor }, panelAndFour);
        expect("a place on a screen not heard yet, not in use, is gone",
            Places.placed([docked[0]], fourSoon, "eDP-1")
                .map(at => [at.output, at.away?.screen ?? null]), [["eDP-1", monitor]]);
        expect("a place kept on the screen in use not heard yet is found there",
            Places.whereKept(docked[2], [], panelSoon, { inUse: "eDP-1" }).output, "eDP-1");
        // Heard as another screen, the one in use isn't the place's own.
        expect("a place kept on the screen in use heard as another is gone",
            Places.whereKept(docked[2], [], { "eDP-1": monitor }, { inUse: "eDP-1" }).output,
            undefined);
        // Its own screen heard on another connector is where it goes,
        // as a monitor renumbered while its old connector is now the
        // screen in use, not heard yet.
        expect("a place whose screen is heard elsewhere goes there, not to the one in use",
            Places.placed([docked[2]], { "eDP-1": "", "DP-6": panel }, "eDP-1")
                .map(at => [at.output, at.workspace, at.away ?? null]), [["DP-6", 2, null]]);
        // A place kept by its connector alone is found by it, which is all
        // it has, so it isn't noted for its screen not being heard.
        expect("a place kept by its connector on the screen in use not heard yet isn't noted",
            Places.placed(older, { "eDP-1": "" }, "eDP-1").map(at => at.away ?? null), [null]);
        expect("a window put back by its connector on a screen not heard yet isn't noted",
            Places.awayOf(older[0], "eDP-1", [], { "eDP-1": "" }), null);
        // Nor is it gone from a screen not heard that isn't in use, as one
        // kept by what it is would be: its connector is all there is.
        expect("a place kept by its connector on a screen not heard, not in use, stays",
            Places.placed([{ output: "DP-5", workspace: 2, column: 1, tile: 1 }],
                { "eDP-1": panel, "DP-5": "" }, "eDP-1")
                .map(at => [at.output, at.workspace, at.away ?? null]), [["DP-5", 2, null]]);
        // A screen heard as nothing, no make, model or serial, can't be
        // told from one not heard, so it isn't another screen to a place
        // gone either: it may be its own, its description not read yet.
        expect("a screen heard as nothing isn't another screen to a place gone",
            Places.placed([docked[0]], { "eDP-1": panel, "DP-6": "" }, "eDP-1")[0].away?.others,
            { "eDP-1": panel });
        expect("a window put back on a screen not heard, not in use, is gone",
            Places.whereKept(docked[0], [], fourSoon, { inUse: "eDP-1" }).output, undefined);
        expect("a window put back on a screen gone carries the note its session does",
            [Places.whereKept(docked[0], [], fourSoon, { inUse: "eDP-1" }).away,
                Places.placed([docked[0]], fourSoon, "eDP-1")[0].away],
            [0, 1].map(() => ({ screen: monitor, workspace: 1, output: "DP-4", others: {} })));
        // The note a window put back so carries, the same as placed's.
        const panelNote = Places.whereKept(docked[2], [], panelSoon, { inUse: "eDP-1" }).away;
        expect("a window put back on the screen in use not heard yet is noted",
            panelNote, { screen: panel, workspace: 2, output: "eDP-1", others: {} });
        expect("a window put back on its screen heard isn't noted",
            Places.awayOf(docked[2], "eDP-1", [], { "eDP-1": panel }), null);
        // Heard as itself, the note is done; heard as another screen, as
        // a monitor kept on that connector before it was the panel's, or
        // one niri gives no make, model or serial, the note waits for its
        // own screen, which takes its places home wherever it comes.
        const panelWaits = { [panel]: [Object.assign({ id: 21 }, panelNote)] };
        expect("a place noted on the screen in use is home once that's heard as its own",
            Places.homeward(panelWaits, { "eDP-1": panel }, onlyThePanel),
            { moves: [{ output: "eDP-1", id: 21, there: true }], waiting: {} });
        expect("a place noted on the screen in use waits while that's not heard",
            Places.homeward(panelWaits, { "eDP-1": "" }, onlyThePanel),
            { moves: [], waiting: panelWaits });
        expect("a place noted on the screen in use waits once that's heard as another",
            Places.homeward(panelWaits, { "eDP-1": monitor }, onlyThePanel),
            { moves: [], waiting: panelWaits });
        expect("a place noted on the screen in use goes to its own once heard elsewhere",
            Places.homeward(panelWaits, { "eDP-1": monitor, "DP-6": panel },
                onlyThePanel.concat([{ id: 23, output: "DP-6" }])),
            { moves: [{ output: "DP-6", id: 21 }], waiting: {} });
        // A place kept before screens were named by what they are is
        // noted by its connector, which is all it has to know it by, so
        // it goes home as soon as niri lists a workspace there.
        expect("a place noted by its connector goes home once that's listed, heard or not",
            Places.homeward({ "DP-5": [{ id: 21, workspace: 1, output: "DP-5", others: {} }] },
                { "eDP-1": panel }, [{ id: 21, output: "eDP-1" }, { id: 22, output: "DP-5" }]),
            { moves: [{ output: "DP-5", id: 21 }], waiting: {} });
        expect("a place noted by its connector goes home once that's heard as any screen",
            Places.homeward({ "DP-5": [{ id: 21, workspace: 1, output: "DP-5", others: {} }] },
                { "eDP-1": panel, "DP-5": monitor },
                [{ id: 21, output: "eDP-1" }, { id: 22, output: "DP-5" }]),
            { moves: [{ output: "DP-5", id: 21 }], waiting: {} });
        // A note for no screen, as for a workspace first seen on none, goes
        // to no screen not heard yet, any of which it would match.
        const nowhere = { "": [{ id: 21, workspace: 1, output: "", others: {} }] };
        expect("a note for no screen waits rather than take a screen not heard",
            Places.homeward(nowhere, { "eDP-1": panel },
                [{ id: 21, output: "eDP-1" }, { id: 22, output: "DP-5" }]),
            { moves: [], waiting: nowhere });
        // A screen not heard as a place is found gone may be its own,
        // renumbered, so it isn't noted as another screen: noted so, the
        // monitor back on DP-5 after a boot never took its workspace home.
        const panelAndFive = onlyThePanel.concat([{ id: 22, output: "DP-5" }]);
        const renumberedSoon = Places.placed([docked[0]],
            Places.connected({ "DP-4": monitor }, panelAndFive),
            "eDP-1")[0].away ?? null;
        expect("a screen not heard as one is found gone isn't another screen to it",
            renumberedSoon?.others ?? null, {});
        expect("a screen renumbered, not heard as it was found gone, takes it home once heard",
            Places.homeward({ [monitor]: [Object.assign({ id: 21 }, renumberedSoon)] },
                { "eDP-1": panel, "DP-5": monitor }, panelAndFive),
            { moves: [{ output: "DP-5", id: 21 }], waiting: {} });
        // A twin in use not heard yet keeps its place, and is another
        // screen to its twin gone, which doesn't take it once it's heard.
        const onTheFirst = [{ id: 21, output: "Virtual-1" }];
        const twinsSoon = Places.placed(twins, Places.connected({ "eDP-1": panel }, onTheFirst),
            "Virtual-1", [twins, twins]);
        expect("a twin in use not heard yet keeps its place, another screen to its twin gone",
            twinsSoon.map(at => [at.output, at.workspace, at.away?.others ?? null]),
            [["Virtual-1", 1, { "Virtual-2": twin }], ["Virtual-1", 2, { "Virtual-1": twin }]]);
        const twinWaits = { [twin]: [Object.assign({ id: 21 }, twinsSoon[1].away ?? null)] };
        expect("a twin gone doesn't take its twin once that's heard",
            Places.homeward(twinWaits, { "Virtual-1": twin }, onTheFirst),
            { moves: [], waiting: twinWaits });
        // The shell keeps both twins' notes under their one screen.
        const bothWait = { [twin]: [Object.assign({ id: 20 }, twinsSoon[0].away ?? null),
            Object.assign({ id: 21 }, twinsSoon[1].away ?? null)] };
        const bothOnTheFirst = [{ id: 20, output: "Virtual-1" }].concat(onTheFirst);
        expect("twins noted together: the one in use is home, its twin gone waits",
            Places.homeward(bothWait, { "Virtual-1": twin }, bothOnTheFirst),
            { moves: [{ output: "Virtual-1", id: 20, there: true }],
                waiting: { [twin]: [bothWait[twin][1]] } });
        expect("twins noted together: the twin gone goes once it's heard",
            Places.homeward(bothWait, { "Virtual-1": twin, "Virtual-2": twin },
                bothOnTheFirst.concat([{ id: 22, output: "Virtual-2" }])),
            { moves: [{ output: "Virtual-1", id: 20, there: true },
                { output: "Virtual-2", id: 21 }], waiting: {} });
        // Its twin's note alone keeps one off the twin's connector, as when
        // its own was made before that connector was heard as its twin.
        const byTwin = { [twin]: [Object.assign({ id: 20 }, twinsSoon[0].away ?? null),
            { id: 21, workspace: 1, output: "Virtual-2", others: {} }] };
        expect("a twin's note alone keeps the one gone off its connector",
            Places.homeward(byTwin, { "Virtual-1": twin }, bothOnTheFirst),
            { moves: [{ output: "Virtual-1", id: 20, there: true }],
                waiting: { [twin]: [Object.assign({}, byTwin[twin][1],
                    { others: { "Virtual-1": twin } })] } });
        // Names from data are keys like any other, though one is __proto__:
        // a screen so named still waits, and a twin's connector so named
        // still keeps the one held off it.
        const protoWaits = Places.homeward(Places.byName({ ["__proto__"]: [{ id: 21, workspace: 1,
            output: "Virtual-2", others: {} }] }), { "Virtual-1": qemu }, onTheFirst);
        const protoSibling = [{ id: 20, workspace: 1, output: "__proto__",
            others: { "Virtual-2": twin } },
            { id: 21, workspace: 2, output: "Virtual-2", others: {} }];
        const protoHeld = Places.homeward({ [twin]: protoSibling }, { "Virtual-1": twin },
            bothOnTheFirst).waiting[twin] ?? [];
        expect("a screen or a twin's connector named __proto__ is kept by name",
            [Object.keys(protoWaits.waiting), protoHeld.map(one => Object.keys(one.others))],
            [["__proto__"], [["Virtual-1", "__proto__"]]]);
        const three = { [qemu]: [{ id: 21, workspace: 2, output: "Virtual-2",
            others: { "Virtual-1": qemu, "Virtual-3": qemu } }] };
        expect("a third alike screen isn't the one it left",
            homeward(three, { "Virtual-1": qemu, "Virtual-3": qemu },
                [{ id: 21, output: "Virtual-1" }]), { moves: [], waiting: three });
        // A connector connected as it left whose screen wasn't heard yet
        // may have been an alike one, just plugged in, so it isn't taken.
        const unheard = { [qemu]: [{ id: 21, workspace: 2, output: "Virtual-2", others: { "Virtual-1": "" } }] };
        expect("a connector not heard as it left isn't the one it left",
            homeward(unheard, { "Virtual-1": qemu }, [{ id: 21, output: "Virtual-1" }]),
            { moves: [], waiting: unheard });
        // The screen it left can come back alike on a connector that was
        // no other screen as it left, as a dock that numbers them anew does.
        expect("a workspace goes to an alike connector new since it left",
            homeward(left, { "Virtual-1": qemu, "Virtual-3": qemu }, [{ id: 21, output: "Virtual-1" }]),
            { moves: [{ output: "Virtual-3", id: 21 }], waiting: {} });
        // Both alike screens gone at once, as at an undock: each workspace
        // goes to the one it left, one there already left there, and one
        // whose screen is still gone doesn't take its sibling's for it.
        const both = { [qemu]: [{ id: 1, workspace: 1, output: "Virtual-1", others: { "Virtual-2": qemu } },
            { id: 2, workspace: 1, output: "Virtual-2", others: { "Virtual-1": qemu } }] };
        expect("both alike screens back, each takes its own",
            homeward(both, { "Virtual-1": qemu, "Virtual-2": qemu },
                [{ id: 1, output: "Virtual-1" }, { id: 2, output: "Virtual-1" }]), {
                moves: [{ output: "Virtual-1", id: 1, there: true }, { output: "Virtual-2", id: 2 }],
                waiting: {}
            });
        // As comeHome runs it, again on each change: what still waits is
        // fed back, and goes once the screen it left comes.
        const oneBack = [{ id: 1, output: "Virtual-2" }, { id: 2, output: "Virtual-2" }];
        const first = homeward(both, { "Virtual-2": qemu }, oneBack);
        expect("one alike screen back, the other's workspace waits beside it", first, {
            moves: [{ output: "Virtual-2", id: 2, there: true }],
            waiting: { [qemu]: [both[qemu][0]] }
        });
        expect("what waits fed back keeps waiting while its screen is gone",
            homeward(first.waiting, { "Virtual-2": qemu }, oneBack),
            { moves: [], waiting: first.waiting });
        expect("what waits fed back goes once its screen comes",
            homeward(first.waiting, { "Virtual-1": qemu, "Virtual-2": qemu }, oneBack),
            { moves: [{ output: "Virtual-1", id: 1 }], waiting: {} });
        // Back alike on two new connectors, as a dock numbering them anew:
        // each takes its own, rather than both the first.
        expect("two alike screens back on new connectors share them out",
            homeward(both, { "eDP-1": panel, "DP-6": qemu, "DP-7": qemu },
                [{ id: 1, output: "eDP-1" }, { id: 2, output: "eDP-1" }]), {
                moves: [{ output: "DP-6", id: 1 }, { output: "DP-7", id: 2 }], waiting: {}
            });
        // Back one by one: the one still waiting keeps the first's new
        // connector as another screen's, so the next call doesn't take it.
        const offThePanel = [{ id: 1, output: "eDP-1" }, { id: 2, output: "eDP-1" }];
        const oneNew = homeward(both, { "eDP-1": panel, "DP-6": qemu }, offThePanel);
        expect("one alike screen back on a new connector, the other waits knowing it", oneNew, {
            moves: [{ output: "DP-6", id: 1 }],
            waiting: { [qemu]: [Object.assign({}, both[qemu][1],
                { others: { "Virtual-1": qemu, "DP-6": qemu } })] }
        });
        expect("the other alike screen back on a new connector, its workspace takes that",
            homeward(oneNew.waiting, { "eDP-1": panel, "DP-6": qemu, "DP-7": qemu }, offThePanel),
            { moves: [{ output: "DP-7", id: 2 }], waiting: {} });
        // Either was another screen as the other left, as when one went
        // first: the second leaving's note names the first, not the other
        // way, and still neither takes the other's.
        const oneWay = { [qemu]: [{ id: 1, workspace: 1, output: "Virtual-1", others: { "Virtual-2": qemu } },
            { id: 2, workspace: 2, output: "Virtual-2", others: {} }] };
        expect("a sibling noted one way still doesn't take the other's",
            homeward(oneWay, { "DP-6": qemu }, offThePanel), {
                moves: [{ output: "DP-6", id: 1 }],
                waiting: { [qemu]: [Object.assign({}, oneWay[qemu][1],
                    { others: { "DP-6": qemu, "Virtual-1": qemu } })] }
            });
        const otherWay = { [qemu]: [{ id: 1, workspace: 1, output: "Virtual-1", others: {} },
            { id: 2, workspace: 2, output: "Virtual-2", others: { "Virtual-1": qemu } }] };
        expect("a sibling noted the other way still doesn't take the other's",
            homeward(otherWay, { "DP-6": qemu }, offThePanel), {
                moves: [{ output: "DP-6", id: 1 }],
                waiting: { [qemu]: [Object.assign({}, otherWay[qemu][1],
                    { others: { "Virtual-1": qemu, "DP-6": qemu } })] }
            });
        // The one that wasn't noted knowing its twin goes first, and its
        // twin's own screen comes back: it isn't taken for its own.
        const unnotedFirst = { [qemu]: [{ id: 1, workspace: 2, output: "Virtual-1", others: { "Virtual-2": qemu } },
            { id: 2, workspace: 1, output: "Virtual-2", others: {} }] };
        expect("a twin ranked first doesn't take its twin's own screen",
            homeward(unnotedFirst, { "Virtual-1": qemu }, offThePanel), {
                moves: [{ output: "Virtual-1", id: 1 }],
                waiting: { [qemu]: [Object.assign({}, unnotedFirst[qemu][1], { others: { "Virtual-1": qemu } })] }
            });
        // The connectors other screens' as a workspace leaves one, by their
        // descriptions as last heard ("" for one not heard yet): those
        // connected, and those left with it, each once, but the one it left.
        expect("the other screens as a workspace leaves one",
            Places.othersAt("Virtual-2", ["eDP-1", "Virtual-1", "Virtual-1", "Virtual-5"],
                ["Virtual-2", "Virtual-3"], { "eDP-1": panel, "Virtual-1": qemu, "Virtual-2": qemu,
                    "Virtual-3": qemu }),
            { "eDP-1": panel, "Virtual-1": qemu, "Virtual-5": "", "Virtual-3": qemu });

        // Windows that reopen themselves, matched by program and title,
        // else the first of that program, each kept window used once.
        const others = [
            { app: "google-chrome", title: "Docs" },
            { app: "google-chrome", title: "Open · Backwater" },
            { app: "slack", title: "Slack" }
        ];
        expect("a window is the kept one of its program with its title",
            Places.matchOther(others, [], "google-chrome", "Open · Backwater"), 1);
        expect("else the first of its program not used yet",
            Places.matchOther(others, [0], "google-chrome", "New Tab"), 1);
        expect("a program kept nowhere goes nowhere",
            Places.matchOther(others, [], "firefox", "Docs"), -1);
        expect("each kept window is used once",
            Places.matchOther(others, [2], "slack", "Slack"), -1);

        // Put back beside what's back: the session kept with Chrome on the
        // monitor's fifth came back as its fourth, since a workspace below
        // that held only other windows isn't made again.
        // A window Joel opened since sits first there, so it goes by its
        // neighbours, not by a column number.
        const session = (id, workspace, column, at) => ({
            id,
            at: { screen: monitor, output: "DP-4", workspace, column, tile: 1 },
            workspace: { id: 20 + at, idx: at, output: "DP-4" },
            column: column + 1
        });
        const beside = [session(1, 4, 1, 3), session(2, 5, 1, 4), session(3, 5, 3, 4),
            session(4, 5, 2, 4), session(5, 7, 1, 5)];
        const kept5 = column => ({ screen: monitor, output: "DP-4", workspace: 5, column, tile: 1 });
        expect("a window joins the workspace its session came back to, after the nearest left",
            Places.whereBack(kept5(3), beside), { join: 24, after: 4 });
        expect("before the nearest right when it sat first",
            Places.whereBack(kept5(1), beside.slice(2)), { join: 24, before: 4 });
        expect("a workspace that held no session is made after the one below it",
            Places.whereBack({ screen: monitor, output: "DP-4", workspace: 6, column: 1, tile: 1 },
                beside), { make: true, output: "DP-4", index: 5 });
        expect("first on its screen when nothing sat below it",
            Places.whereBack({ screen: panel, output: "eDP-1", workspace: 2, column: 1, tile: 1 },
                beside), { make: true, output: null, index: 1 });
        // One kept below it that opened while every screen was gone sits on
        // a screen standing in for its own, whose numbers say nothing of
        // its own screen: after it there, the second of the monitor's
        // stayed on the laptop's once the monitor came back
        // (screens-keep-places, 2026-11-14).
        const standing = [{ id: 7, at: { screen: monitor, output: "DP-4", workspace: 1, column: 1,
            tile: 1 }, workspace: { id: 31, idx: 1, output: "eDP-1" }, column: 2 }];
        expect("one below it on a screen standing in for its own isn't followed there",
            Places.whereBack({ screen: monitor, output: "DP-4", workspace: 2, column: 1, tile: 1 },
                standing), { make: true, output: null, index: 1 });
        expect("one kept under another goes under it",
            Places.whereBack({ screen: monitor, output: "DP-4", workspace: 5, column: 2, tile: 2 },
                beside), { join: 24, after: 4, under: true });

        // Whether each window back is where it goes already, so the pass
        // after Reopen Them All moves only what Joel's focus or a screen
        // coming and going sent somewhere else.
        const now = (id, idx, column) => ({ workspace: { id: 20 + idx, idx, output: "DP-4" },
            column });
        const after4 = { join: 24, after: 4 };
        expect("a window just right of the one it goes after holds",
            Places.holds(after4, now(3, 4, 4), beside), true);
        expect("one left of it doesn't", Places.holds(after4, now(3, 4, 1), beside), false);
        expect("nor one on another workspace",
            Places.holds(after4, now(3, 3, 4), beside), false);
        expect("one under another holds in its column",
            Places.holds({ join: 24, after: 4, under: true }, now(3, 4, 3), beside), true);
        expect("one just left of the one it goes before holds",
            Places.holds({ join: 24, before: 4 }, now(3, 4, 2), beside), true);
        const made = { make: true, output: "DP-4", index: 5 };
        // A workspace's number is where it stands now, never what it is: one
        // emptied before it, or made, moves every number after it, so a
        // window alone on its own holds whatever number it has (P9R1KI,
        // 2026-11-09: 17 windows moved on screen at the 08:06 boot, chasing
        // a number the workspace before them had taken away).
        expect("one on a workspace of its own holds at its index or after",
            Places.holds(made, now(6, 6, 1), beside), true);
        expect("and before it, once a workspace before it has gone",
            Places.holds(made, now(6, 2, 1), beside), true);
        expect("nor among the others", Places.holds(made, now(6, 5, 1), beside), false);
        expect("a window on the workspace it joins goes just right of the one it follows",
            [Places.columnTo(after4, 1, beside), Places.columnTo(after4, 5, beside)], [3, 4]);
        expect("or just left of the one it goes before",
            [Places.columnTo({ join: 24, before: 4 }, 1, beside),
                Places.columnTo({ join: 24, before: 4 }, 5, beside)], [2, 3]);
        expect("a window opening on the workspace it joins opens just right of the one it follows",
            Places.opensAt(after4, beside), 4);
        expect("or in the column of the one it goes before, which moves right",
            Places.opensAt({ join: 24, before: 4 }, beside), 3);
        expect("one going under another opens just right of it, to be taken in after",
            Places.opensAt({ join: 24, after: 4, under: true }, beside), 4);
        expect("one given a workspace of its own opens at none", Places.opensAt(made, beside),
            null);

        // A session its orchestrator hands over goes where it sat this boot,
        // else where the restored boot kept it.
        const here = { output: "eDP-1", workspace: 1, column: 2, tile: 1 };
        const restoredAt = { output: "DP-4", workspace: 5, column: 1, tile: 1 };
        const keptPlaces = { now: { "01-a": here },
            restored: { "01-a": restoredAt, "01-b": restoredAt } };
        expect("handed over: this boot's, the restored boot's, none",
            ["01-a", "01-b", "01-c"].map(id => Places.keptFor(id, keptPlaces)),
            [here, restoredAt, null]);
        // Which boot's each was, so placed knows which were kept at once.
        expect("handed over from: this boot, the restored boot, none",
            ["01-a", "01-b", "01-c"].map(id => Places.keptFrom(id, keptPlaces)), ["now", "restored", ""]);
        // A session started under an orchestrator opens on the orchestrator's
        // workspace, in title order after it, wherever the session that
        // started it sits; one under it elsewhere doesn't count.
        const lead = { workspace: 7, column: 2, title: "Reef Orchestrator" };
        const under = [{ workspace: 7, column: 3, title: "Anchor Checks" },
            { workspace: 7, column: 4, title: "Kelp Survey" },
            { workspace: 5, column: 1, title: "Buoy Lights" }];
        expect("under an orchestrator, by title: between, first, last, untitled last",
            ["Coral Counts", "Abalone", "Zebra Mussels", ""]
                .map(title => Places.underOrchestrator(title, lead, under)),
            [{ workspace: 7, column: 4 }, { workspace: 7, column: 3 },
                { workspace: 7, column: 5 }, { workspace: 7, column: 5 }]);
        expect("with no orchestrator here, nowhere of its own",
            Places.underOrchestrator("Coral Counts", null, under), null);
        // A session goes home to its orchestrator's workspace, by the
        // address of the top orchestrator over its quest as the harness
        // hands it over, else the orchestrator it names, else the one its
        // place last boot was kept under; never by a word that's no address.
        expect("home: handed over, said, kept, none, and no address",
            [Places.homeOf({ workspace: "REEF", orchestratedBy: "KELP" }, { under: "BUOY" }),
                Places.homeOf({ orchestratedBy: "KELP" }, { under: "BUOY" }),
                Places.homeOf({ id: "01-a" }, { under: "BUOY" }),
                Places.homeOf({ id: "01-a" }, null),
                Places.homeOf({ workspace: "reef; rm" }, null)],
            ["REEF", "KELP", "BUOY", "", ""]);
        // An orchestrator back at its kept place names that workspace for
        // itself, so a session of its own back before its pi says who it is
        // joins it there, rather than making a workspace of its own and
        // staying alone on it (Joel, 2026-11-14 22:36: "why did this window
        // get put on a workspace by itself?").
        const spaces = [{ id: 3, name: null }, { id: 5, name: "KELP" }];
        expect("named for its orchestrator: by address, by what it orchestrates",
            [Places.homeToName({ address: "REEF" }, "REEF", 3, spaces),
                Places.homeToName({ orchestrates: "REEF" }, "REEF", 3, spaces)],
            ["REEF", "REEF"]);
        expect("named for nothing: one it leads, its own name, another's, nowhere, no home",
            [Places.homeToName({ id: "01-a" }, "REEF", 3, spaces),
                Places.homeToName({ address: "KELP" }, "KELP", 3, spaces),
                Places.homeToName({ address: "REEF" }, "REEF", 5, spaces),
                Places.homeToName({ address: "REEF" }, "REEF", null, spaces),
                Places.homeToName({ address: "REEF" }, "", 3, spaces)],
            ["", "", "", "", ""]);
        // After the restart on 2026-11-21, WM4KSZ's eleven sessions came
        // back on workspace 3 by its number, its name gone to an empty
        // fifth: named workspaces come back from a boot in another order.
        expect("kept on a named workspace, it goes back to the one named so now",
            Reopening.namedBack({ workspace: 3, workspaceName: "KELP" }, spaces), { join: 5 });
        expect("none named so now, the workspace it lands on takes the name",
            Reopening.namedBack({ workspace: 3, workspaceName: "REEF" }, spaces),
            { name: "REEF" });
        expect("kept on one named nothing, it goes by its number",
            [Reopening.namedBack({ workspace: 3 }, spaces),
                Reopening.namedBack({ workspace: 3, workspaceName: "" }, spaces),
                Reopening.namedBack(null, spaces)], [null, null, null]);
        // Only the empty workspace it found takes the kept name, and only
        // while unnamed: the last with windows may be one Joel named.
        const emptied = { id: 9 };
        const mine = { id: 9, name: "MINE" };
        expect("the kept name goes only to the empty, unnamed workspace found",
            [Reopening.keptName({ name: "REEF" }, emptied, emptied),
                Reopening.keptName({ name: "REEF" }, { id: 4 }, emptied),
                Reopening.keptName({ name: "REEF" }, { id: 4, name: "MINE" }, null),
                Reopening.keptName({ name: "REEF" }, mine, mine),
                Reopening.keptName({ join: 5 }, emptied, emptied),
                Reopening.keptName(null, emptied, emptied)],
            ["REEF", "", "", "", "", ""]);
        // One sent by name to a workspace on another screen than it was
        // kept on stays there, or placing it would pull it off again.
        expect("one on the workspace named as kept holds there, on any screen",
            [Reopening.onNamed({ output: "DP-4", workspaceName: "KELP" },
                { id: 5, name: "KELP", output: "eDP-1" }),
                Reopening.onNamed({ output: "DP-4", workspaceName: "KELP" },
                    { id: 6, name: "REEF", output: "DP-4" }),
                Reopening.onNamed({ output: "DP-4" }, { id: 7, output: "DP-4" }),
                Reopening.onNamed({ workspaceName: "" }, { id: 8, name: "" }),
                Reopening.onNamed(null, { id: 5, name: "KELP" })],
            [true, false, false, false, false]);
        // One handed over while Reopen Them All already holds it, or has
        // begun it, joins nothing, or two pis would write one log.
        const asked = id => ({ one: { id } });
        expect("handed over again while queued or begun, it isn't asked twice",
            Reopening.queuedOnce([asked("q1"), asked("q2")], [asked("q2"), asked("q3"), asked("q4")],
                ["q4"], { begun: {}, handedBack: {} }).map(entry => entry.one.id),
            ["q1", "q2", "q3"]);
        // Joel's window, as sessions join a walk: the one focused unless it's
        // the walk's own, then where he was as it last settled, then where
        // it began, which the walk never counts as its own; and the line the
        // journal says.
        const own = [7, "60"];
        expect("Joel's window is the one focused, else where he was, else where he began",
            [GivingBack.joelsWindow(95, 90, 90, own), GivingBack.joelsWindow(null, 90, 90, own),
                GivingBack.joelsWindow(7, 95, 90, own), GivingBack.joelsWindow("7", null, 90, own),
                GivingBack.joelsWindow(60, 7, 90, own), GivingBack.joelsWindow(7, null, null, own),
                GivingBack.joelsWindow(7, null, 60, own),
                GivingBack.joelsWindow(50, null, 90, [])],
            [95, null, 95, 90, 90, null, 60, 50]);
        expect("the journal says whose window was focused as sessions joined, and where back goes",
            [GivingBack.joinedSaid(2, 95, 95), GivingBack.joinedSaid(1, 7, 90),
                GivingBack.joinedSaid(1, 7, null), GivingBack.joinedSaid(3, null, null)],
            ["sessions: 2 join a reopening with window 95 focused, taken as Joel's",
                "sessions: 1 join a reopening with window 7 focused, its own, so it gives back "
                    + "to window 90",
                "sessions: 1 join a reopening with window 7 focused, its own, so it gives "
                    + "nothing back",
                "sessions: 3 join a reopening with no window focused, so it gives nothing back"]);
        expect("the journal says a walk begun with no window of Joel's gives nothing back yet",
            [GivingBack.begunSaid(null, null), GivingBack.begunSaid(90, null),
                GivingBack.begunSaid(null, 60)],
            ["sessions: a reopening begins with no window of Joel's focused, so it gives "
                + "nothing back until sessions join it or it settles", "",
                "sessions: a reopening begins in window 60, where the last left the keys, so it "
                    + "gives nothing back while they stay, and focuses it at its end "
                    + "after a move"]);
        expect("the journal says where a walk follows Joel to, and that it gives back there",
            [GivingBack.followedSaid(95), GivingBack.followedSaid(null)],
            ["sessions: Joel went to window 95, none of the reopening's, so it gives the focus "
                + "back there",
                "sessions: Joel went to a workspace with no window, so the reopening gives "
                    + "nothing back"]);
        // His press as a boot's own walk still goes: each that walk holds
        // queued and untold is taken over where it stood, each it began
        // untold is told, and a list that isn't his press takes none. On
        // 2026-12-11 a hand-over's list joining the walk took its entries.
        const bootHeld = id => ({ one: { id, untold: true, quiet: true }, told: "", by: "boot" });
        const pressed = id => ({ one: { id }, told: "carry on", by: "press" });
        const walkHolds = [bootHeld("b1"), bootHeld("b2"), pressed("p0"), bootHeld("b3")];
        const shape = his => [his.queue.map(entry => `${entry.one.id}:${entry.by}`).join(" "),
            his.taken.join(" "), his.tells.map(entry => entry.one.id).join(" ")];
        expect("his press takes over each queued untold where it stood, and tells those begun",
            shape(GivingBack.takenOver(walkHolds, [pressed("b3"), pressed("b0"), pressed("b1"),
                pressed("p0"), pressed("p9")], true, ["b0", "b7"])),
            ["b1:press b2:boot p0:press b3:press", "b1 b3", "b0"]);
        expect("a list that isn't his press takes none over and tells none",
            shape(GivingBack.takenOver(walkHolds, [pressed("b3"), pressed("b0")], false, ["b0"])),
            ["b1:boot b2:boot p0:press b3:boot", "", ""]);
        expect("nor does a list untold itself, as a boot's own walk's",
            shape(GivingBack.takenOver(walkHolds, [bootHeld("b3"), bootHeld("b0")], true, ["b0"])),
            ["b1:boot b2:boot p0:press b3:boot", "", ""]);
        expect("the journal says what his press took over and told, and nothing of neither",
            [GivingBack.tookSaid(["b1", "b3"], ["b0"], id => `<${id}>`),
                GivingBack.tookSaid([], ["b0"], id => id),
                GivingBack.tookSaid(["b1"], [], id => id), GivingBack.tookSaid([], [], id => id)],
            ["sessions: his press joins the boot's own walk, taking over 2 it held queued, each "
                + "opened and told as his press does (<b1>, <b3>), and telling 1 it had begun "
                + "untold to carry on once each runs (<b0>)",
                "sessions: his press joins the boot's own walk, and telling 1 it had begun "
                    + "untold to carry on once each runs (b0)",
                "sessions: his press joins the boot's own walk, taking over 1 it held queued, "
                    + "each opened and told as his press does (b1)", ""]);
        // What Reopen Them All's lists find gone, counted by the walk
        // Sessions joins each to: its own while it may still find one of
        // its tally's folders gone, else one of the list's own. Each
        // reading is what Agents' foot says next.
        const heard = [];
        const hear = now => heard.push(`${now.gone} gone, ${now.reopened} reopened`);
        const walkOf = (tally, queue, looking, begun) => ({ tally, queue, looking,
            begun: begun ?? [] });
        const walked = Reopening.tallyOf(null, ["a", "b", "c"], hear);
        Reopening.foundGone(walked, { id: "a" });
        expect("a list with no walk counts its own", heard, ["1 gone, 2 reopened"]);
        // A second given while the walk still holds sessions joins it, the
        // same sessions counting once and one more among them, told at once
        // since one was told gone already.
        const walking = walkOf(walked, [asked("b")], null);
        expect("given mid-walk, it counts in the walk's tally",
            Reopening.tallyOf(walking, ["a", "b", "c", "d"], hear) === walked, true);
        Reopening.foundGone(walked, { id: "d" });
        Reopening.foundGone(walked, { id: "b" });
        expect("and the walk's count grows by what it adds", heard.slice(1),
            ["1 gone, 3 reopened", "2 gone, 2 reopened", "3 gone, 1 reopened"]);
        expect("given while it holds one started afresh for its own, it joins",
            Reopening.tallyOf(walkOf(walked, [{ one: { id: "fresh", afreshFor: "c" } }], null),
                [], hear) === walked, true);
        expect("given while the walk looks for its last folder, it joins too",
            Reopening.tallyOf(walkOf(walked, [], asked("c")), ["a"], hear) === walked, true);
        // Once every session it asked for is begun, nothing more of its can
        // be found gone, though a window given up on keeps the walk for good
        // or the harness's sessions keep it busy, so a list given then
        // counts afresh (core.nix#6037's F39).
        expect("given while only the harness's sessions keep the walk busy, it counts afresh",
            Reopening.tallyOf(walkOf(walked, [asked("h")], asked("h2")), ["x"], hear)
                === walked, false);
        const after = Reopening.tallyOf(walkOf(walked, [], null), ["a", "b", "c"], hear);
        Reopening.foundGone(after, { id: "a" });
        expect("given once the walk can find no more gone, it counts afresh",
            [after === walked, heard[heard.length - 1]], [false, "1 gone, 2 reopened"]);
        // Counting afresh on a walk that began some of what it's given, it
        // counts none of those, which the walk won't look for again, one
        // found gone among them.
        const later = Reopening.tallyOf(walkOf(walked, [], null, ["a", "b", "c"]),
            ["a", "b", "c", "d"], hear);
        Reopening.foundGone(later, { id: "d" });
        expect("given once the walk began some of it, it counts only the rest",
            heard[heard.length - 1], "1 gone, 0 reopened");
        // Joining a tally still counting, as a press again while one of its
        // sessions waits its turn, it counts none of those either.
        const second = Reopening.tallyOf(walkOf(walked, [], null, ["a", "b", "c"]),
            ["a", "b", "c", "d", "e"], hear);
        const joining = Reopening.tallyOf(walkOf(second, [asked("e")], null, ["a", "b", "c", "d"]),
            ["a", "b", "c", "d", "e"], hear);
        Reopening.foundGone(second, { id: "e" });
        expect("joined while it counts, it counts none the walk is done with",
            [joining === second, heard[heard.length - 1]], [true, "1 gone, 1 reopened"]);
        // One the walk began and can still find gone, its folder looked for
        // now or one queued afresh for it, counts, so its folder gone is told.
        const still = Reopening.tallyOf(walkOf(null, [{ one: { id: "fresh", afreshFor: "y" } }],
            asked("c"), ["c", "y"]), ["c", "y", "x"], hear);
        Reopening.foundGone(still, { id: "c" });
        Reopening.foundGone(still, { id: "fresh", afreshFor: "y" });
        expect("begun and still looked for, or queued afresh, it counts once found gone",
            heard.slice(-2), ["1 gone, 2 reopened", "2 gone, 1 reopened"]);
        // Joining a tally still counting, so too: the harness hands one over,
        // the walk begins it and looks for its folder while the tally's own
        // waits its turn, and a press then gives it.
        const counting = Reopening.tallyOf(null, ["b"], hear);
        const handedOver = Reopening.tallyOf(walkOf(counting, [asked("b")], asked("y"), ["y"]),
            ["y"], hear);
        const toldBefore = heard.length;
        Reopening.foundGone(counting, { id: "y" });
        expect("joined while it counts, one begun and still looked for counts once found gone",
            [handedOver === counting, heard.slice(toldBefore)], [true, ["1 gone, 1 reopened"]]);
        // Its one exception: a list given just after one the walk used up
        // within the same turn counts afresh, none that walk began among
        // them, though the two were pressed as one, since nothing the walk
        // holds says the first's may still be found gone.
        const usedUp = Reopening.tallyOf(null, ["a"], hear);
        const pressedAsOne = Reopening.tallyOf(walkOf(usedUp, [], null, ["a"]), ["a", "b"],
            hear);
        const toldThen = heard.length;
        Reopening.foundGone(pressedAsOne, { id: "b" });
        expect("given just after a list the walk used up in its turn, it counts afresh",
            [pressedAsOne === usedUp, heard.slice(toldThen)], [false, ["1 gone, 0 reopened"]]);
        // A walk the harness began counts nothing, and a list given during
        // it counts the sessions both hold, whichever list queued them.
        const harness = walkOf(null, [asked("h"), asked("a")], null);
        const during = Reopening.tallyOf(harness, ["a", "b"], hear);
        Reopening.foundGone(during, { id: "a" });
        expect("given during the harness's walk, a session it asked for counts once found gone",
            heard[heard.length - 1], "1 gone, 1 reopened");
        // One started afresh counts as the one it stands in for, and one
        // no list asked for counts nowhere, telling nothing.
        const soFar = heard.length;
        Reopening.foundGone(during, { id: "fresh", afreshFor: "b" });
        Reopening.foundGone(during, { id: "h" });
        Reopening.foundGone(null, { id: "a" });
        expect("one started afresh counts as the one it stands for, one not asked nowhere",
            heard.slice(soFar), ["2 gone, 0 reopened"]);
        // Those whose kept place says they led others are begun first, so
        // the sessions they lead have them back to answer to; the rest,
        // those kept nowhere among them, keep their order.
        const queued = (id, leads) => ({ one: { id },
            kept: leads === undefined ? null : Object.assign({ leads }, here) });
        expect("orchestrators first, each part in its order",
            Reopening.leadersFirst([queued("a", false), queued("b", true), queued("c"),
                queued("d", true), queued("e", false)]).map(entry => entry.one.id),
            ["b", "d", "a", "c", "e"]);

        // After the machine reset on 2026-11-20, Reopen Them All gave four
        // sessions kept nowhere, which ran with no window, windows on their
        // orchestrator's workspace, and sent one kept on the second
        // workspace to its orchestrator's third.
        const keptHere = Object.assign({ leads: false }, here);
        // A window goes back by the screen in use as its sessions were
        // placed, while that's connected, else by the one in use now.
        const twoThere = { "eDP-1": panel, "DP-4": monitor };
        expect("a window goes by the screen in use as its sessions were placed",
            Reopening.inUseFor("DP-4", "eDP-1", twoThere), "DP-4");
        expect("a window goes by the screen in use now once that one is gone",
            Reopening.inUseFor("DP-5", "eDP-1", twoThere), "eDP-1");
        expect("with none in use as its sessions were placed, a window goes by the one now",
            [Reopening.inUseFor(null, "eDP-1", twoThere),
                Reopening.inUseFor(undefined, "eDP-1", twoThere)], ["eDP-1", "eDP-1"]);
        expect("a prototype's name is never the screen in use a window goes by",
            Reopening.inUseFor("constructor", "eDP-1", twoThere), "eDP-1");
        expect("kept somewhere, it opens there, not at its orchestrator's",
            Reopening.broughtBack(true, keptHere, true, true), { window: true, home: false });
        expect("kept nowhere, it comes back held without a window",
            Reopening.broughtBack(true, null, true, true), { window: false, home: true });
        // A window the agents daemon saw but couldn't place, one floating
        // or one its kitty drew beside another, is kept as unplaced.
        expect("kept with a window it couldn't place, it comes back in one, going home",
            Reopening.broughtBack(true, { unplaced: true }, true, true),
            { window: true, home: true });
        expect("and opens at no place, one kept somewhere at its own",
            [Reopening.placeOf({ unplaced: true }), Reopening.placeOf(keptHere),
                Reopening.placeOf(null)], [null, keptHere, null]);
        expect("one sat here only as the last boot's",
            [{ way: "boot" }, { way: "carried" }, {}, null].map(Reopening.satHere),
            [true, false, false, false]);
        // Each of the walk's ways opens one at the same place, its workspace's
        // name kept, so none goes back by number alone.
        expect("a place opened at keeps its workspace's name",
            Reopening.atOf({ output: "DP-4", workspace: 3, workspaceName: "KELP", column: 2,
                screen: "HP", leads: true }),
            { output: "DP-4", workspace: 3, workspaceName: "KELP", column: 2, tile: 1 });
        expect("none to open at, none", Reopening.atOf(null), null);
        expect("with no places known, none is taken for windowless",
            Reopening.broughtBack(true, null, false, true), { window: true, home: true });
        expect("carried or given back, never kept here, it opens as it did",
            Reopening.broughtBack(true, null, true, false), { window: true, home: true });
        expect("handed over or started alone, it opens as it did, going home",
            [Reopening.broughtBack(false, null, true, true),
                Reopening.broughtBack(false, keptHere, true, true)],
            [{ window: true, home: true }, { window: true, home: true }]);
        // Nothing says one begun has started until its pi says it runs, so it
        // isn't begun again meanwhile.
        const startedAt = { "held-1": 1000 };
        expect("begun moments ago, it isn't begun again",
            Reopening.begunLately(startedAt, "held-1", 1000 + 60 * 1000), true);
        expect("long since, or never, it may be",
            [Reopening.begunLately(startedAt, "held-1", 1000 + 5 * 60 * 1000),
                Reopening.begunLately(startedAt, "held-2", 2000),
                Reopening.begunLately(undefined, "held-1", 2000)],
            [false, false, false]);
        // Once its pi says it runs here, its presence holds it back, so the
        // mark goes, and the session may be begun once that pi has ended.
        const begunOnes = { "s-a": 1000, "s-b": 2000 };
        const seenHere = [{ here: true, presence: { session: "s-a" } },
            { here: false, presence: { session: "s-b" } }];
        expect("one begun goes once its pi says it runs here, one elsewhere stays",
            Reopening.seenRunning(begunOnes, seenHere, () => "running"), { "s-b": 2000 });
        expect("with none of them seen, the marks are the same object",
            Reopening.seenRunning(begunOnes, seenHere.slice(1), () => "running") === begunOnes,
            true);
        // One begun since its hosted presence is stale, its host's list not
        // naming it, keeps its mark while that presence stays, as it's the
        // presence it was begun past, not its new pi's; once the list names
        // it, it runs.
        // Its owner as a presence gives it, and its host's own list read as
        // Sessions reads it (Places.hostSays), which judges by that shape.
        const staleOwner = { host: "work-background", pid: 4200, startedAt: 500, bootId: "b1",
            startTicks: 9 };
        const staleListed = ids => owner => Places.hostSays(owner, JSON.stringify({ v: 1,
            key: "work-background", owner: { pid: 4200, startedAt: 500, bootId: "b1",
                startTicks: 9 }, sessions: ids.map(id => ({ id, state: "idle" })) }));
        const staleHosted = [{ here: true, presence: { session: "s-a", hosted: true,
            owner: staleOwner } }];
        expect("a stale hosted presence doesn't end the mark of one begun past it",
            Reopening.seenRunning(begunOnes, staleHosted, staleListed(["s-b"])) === begunOnes,
            true);
        expect("its host listing it does",
            Reopening.seenRunning(begunOnes, staleHosted, staleListed(["s-a"])),
            { "s-b": 2000 });
        // A pi that ends as it starts never says it runs, so its ending
        // ends the mark: the node keeps one record for each session, so an
        // ending is its pi's only when the process the presence names
        // started after the mark. A stale presence closing after it was
        // begun past, or a pi that closed before, says nothing of the new one.
        // The stale one's record closed after its mark, as when its presence
        // closes once the new pi begins.
        const endedHere = [{ presence: { session: "s-a", owner: { pid: 4300,
            startedAt: 1200 } }, changed: 1300 },
            { presence: { session: "s-b", owner: staleOwner }, changed: 2500 }];
        expect("one whose pi started since it was begun and ended goes, a stale one stays",
            Reopening.seenEnded(begunOnes, endedHere, {}), { "s-b": 2000 });
        expect("with none ended since, the marks are the same object",
            Reopening.seenEnded(begunOnes, endedHere.slice(1), {}) === begunOnes, true);
        expect("one whose presence names no start keeps its mark",
            Reopening.seenEnded(begunOnes, [{ presence: { session: "s-a" } }], {}) === begunOnes,
            true);
        // One in pi's host names the host as its owner, which started long
        // before, so its pi's start is when the host opened the conversation.
        const hostOwner = { host: "work-background", pid: 4200, startedAt: 500 };
        const closedHosted = opened => [{ presence: { session: "s-a", owner: hostOwner,
            hosted: Object.assign({ host: "work-background", conversation: "s-a" },
                opened === undefined ? {} : { openedAt: opened }) }, changed: 1300 }];
        expect("a hosted one whose host opened it since it was begun and ended goes",
            Reopening.seenEnded(begunOnes, closedHosted(1200), {}), { "s-b": 2000 });
        expect("one its host opened before it was begun stays",
            Reopening.seenEnded(begunOnes, closedHosted(900), {}) === begunOnes, true);
        expect("one naming no opening keeps its mark, its host started before it",
            Reopening.seenEnded(begunOnes, closedHosted(undefined), {}) === begunOnes, true);
        // An ask to begin one meets what's begun and being begun: the walk's
        // own is only the one whose folder it looks for, since it's marked
        // once found, so one it began that has since run or ended may be
        // begun again while the walk goes on.
        const walkLooking = { looking: { one: { id: "s-look" } }, begun: ["s-look", "s-ran"] };
        expect("the one the walk looks for is begun; one begun moments ago is too",
            [Reopening.beginAsked("s-look", { begun: {}, beginning: [], walk: walkLooking },
                2000),
                Reopening.beginAsked("s-a", { begun: begunOnes, beginning: [] }, 2000)],
            ["begun", "begun"]);
        expect("one the walk began that has run since begins again",
            Reopening.beginAsked("s-ran", { begun: {}, beginning: [], walk: walkLooking },
                2000), "begins");
        expect("one another ask looks for waits for it",
            Reopening.beginAsked("s-c", { begun: {}, beginning: ["s-c"] }, 2000), "waits");
        // The walk is let past a mark only by the decider's give-back of
        // that mark, never by what its entry carries, as a restore list's
        // or the give-back's own could.
        expect("the walk leaves alone one begun moments ago, whatever its entry says",
            Reopening.walkBegins({ id: "s-a", decided: true, stayed: "kept out", fresh: true },
                { begun: begunOnes, handedBack: {} }, 2000), false);
        expect("one its decider gave back under its mark is begun",
            Reopening.walkBegins({ id: "s-a" }, { begun: begunOnes, handedBack: { "s-a": 1000 } },
                2000), true);
        expect("one begun since its give-back is left alone again",
            Reopening.walkBegins({ id: "s-b" }, { begun: begunOnes, handedBack: { "s-b": 1500 } },
                2100), false);
        expect("and so is one begun since under a clock stepped back",
            Reopening.walkBegins({ id: "s-a" }, { begun: begunOnes, handedBack: { "s-a": 1800 } },
                2000), false);
        expect("one never begun is begun",
            Reopening.walkBegins({ id: "s-c" }, { begun: begunOnes, handedBack: {} }, 2000), true);
        // One its decider gave back joins a walk that began it once before,
        // and its mark outlasts a closing until the walk begins it.
        const givenOnes = { begun: begunOnes, handedBack: { "s-a": 1000 } };
        expect("a give-back joins a walk that began it before",
            Reopening.queuedOnce([], [asked("s-a"), asked("s-b")], ["s-a", "s-b"], givenOnes)
                .map(entry => entry.one.id), ["s-a"]);
        expect("a hosted closing leaves the mark of one given back to the walk",
            Reopening.seenEnded(begunOnes, closedHosted(1200), givenOnes.handedBack) === begunOnes,
            true);
        // A give-back under a mark a begin has since replaced is none: it
        // joins no walk and keeps no mark, as being listed alone would.
        const staleOnes = { begun: begunOnes, handedBack: { "s-a": 900 } };
        expect("a give-back under an older mark joins no walk that began it",
            Reopening.queuedOnce([], [asked("s-a"), asked("s-b")], ["s-a", "s-b"], staleOnes)
                .map(entry => entry.one.id), []);
        expect("and a hosted closing ends the mark it no longer names",
            Reopening.seenEnded(begunOnes, closedHosted(1200), staleOnes.handedBack),
            { "s-b": 2000 });
        // What's handed back has no default, so a caller leaving it out is
        // told, not passed as holding none, wherever one begun is judged:
        // with none begun nothing is judged and nothing is told. The
        // telling is the engine's own, of reading a name of nothing.
        const throws = judged => {
            try {
                judged();
            } catch (error) {
                return error instanceof TypeError;
            }
            return false;
        };
        expect("an ending or a hand-over judged with no give-backs named throws",
            [throws(() => Reopening.seenEnded(begunOnes, closedHosted(1200))),
                throws(() => Reopening.queuedOnce([], [asked("s-a")], ["s-a"]))],
            [true, true]);
        // An id names a session, where a way in words it for a shell, only
        // as a plain word that is no name every object has: the marks take
        // any, but maps beside them are plain objects.
        expect("a plain word names a session; a shell's word or an object's own doesn't",
            ["s-a", "019f.a_B-7", "", "s a", "s;a", "__proto__", "constructor", "toString"]
                .map(id => Reopening.plainId(id)),
            [true, true, false, false, false, false, false, false]);
        expect("nor does one led by a dash, a dot or a line, or holding a line's end",
            ["-c", "--help", ".hidden", "_s", "s-a\n", "s-a\nb"].map(id => Reopening.plainId(id)),
            [false, false, false, false, false, false]);
        expect("though one the shell mints does", Reopening.plainId(Places.freshId(0, () => 0.5)),
            true);
        expect("and one that is no text names none, the helper's own guard",
            Reopening.plainId(7), false);
        // A hand-over's folder or quest is said quoted, with no line end
        // left whole to start a journal line of its own, no control a
        // terminal acts on and no mark that turns the text's direction, and
        // a long one keeps its head and the tail that names it.
        const forged = "/x\nsessions: A1 opened"
            + "\r\u001b\u2028\u2029\u0085\u009b\u007f\u202e\u2066\"q";
        expect("words from outside are said with no line end, control or turn whole",
            /[\n\r\u001b\u2028\u2029\u0085\u009b\u007f\u202e\u2066]/u
                .test(Viewers.wordsSaid(forged, 80)), false);
        expect("and read back as they were",
            JSON.parse(Viewers.wordsSaid(forged, 80)), forged);
        expect("a plain folder is said quoted", Viewers.wordsSaid("/home/x", 80), "\"/home/x\"");
        // A hand-over's folder or model that's no text is said as its JSON,
        // even one whose own toString is no function, which String() throws
        // on, so one such entry loses none of the others.
        expect("words that are no text are said as their JSON, never their toString",
            [Viewers.wordsSaid(JSON.parse('{"toString":0}'), 80),
                Viewers.wordsSaid(["/home/x"], 80), Viewers.wordsSaid(undefined, 80)],
            ["\"{\\\"toString\\\":0}\"", "\"[\\\"/home/x\\\"]\"", "\"undefined\""]);
        expect("and no words as none", Viewers.wordsSaid("", 80), "\"\"");
        const deep = `/${"a".repeat(150)}/tail-names-it`;
        const said = Viewers.wordsSaid(deep, 80);
        expect("a long one keeps its head and tail, 80 long, the cut outside the quotes",
            [said.length, said.startsWith(`"/${"a".repeat(19)}"..."`),
                said.endsWith("/tail-names-it\"")], [84, true, true]);
        expect("and each piece reads back as it was",
            said.split("...").map(piece => JSON.parse(piece)).join("").length, 77);
        // Counted by UTF-16 unit, as Qt's Array.from would split them: a
        // halved character leaves a piece of odd length.
        const smiles = Viewers.wordsSaid("\u{1F600}".repeat(100), 80).split("...")
            .map(piece => JSON.parse(piece));
        expect("and a cut never halves a character, however the engine splits them",
            [smiles.map(piece => piece.length), smiles.every(piece => piece
                === "\u{1F600}".repeat(piece.length / 2))], [[40, 114], true]);
        // A record's env passes on its plain fence alone, and says what it
        // leaves out quoted, so a name holding a line end can't forge a line.
        const again = SessionLines.startedAgain("A1", { PI_SANDBOX: "fence", PI_SPAWNER: "a b",
            "X\nsessions: A2 opened": "1" }, ["PI_SANDBOX", "PI_SPAWNER"], 80);
        expect("a record's env passes on its plain fence alone", again.kept,
            ["PI_SANDBOX=fence"]);
        expect("and says what it left out in one line, quoted",
            [again.said.includes("\n"), again.said.includes("\"PI_SPAWNER\""),
                again.said.includes("\"X\\nsessions: A2 opened\"")], [false, true, true]);
        expect("and none when it has none", SessionLines.startedAgain("A1", null, [], 80),
            { kept: [], said: "" });
        expect("and none when it gave none, nor when it passes on all it had",
            [SessionLines.startedAgain("A1", undefined, [], 80),
                SessionLines.startedAgain("A1", { PI_SANDBOX: "fence" }, ["PI_SANDBOX"], 80)],
            [{ kept: [], said: "" }, { kept: ["PI_SANDBOX=fence"], said: "" }]);
        expect("its line says it whole", again.said, "sessions: A1 started without "
            + "\"PI_SPAWNER\", \"X\\nsessions: A2 opened\" from its record, since only "
            + "PI_SANDBOX and PI_SPAWNER, each a plain word, are passed on");
        // An env that's no object names only itself, said as its JSON, so
        // one shaped to throw on its toString can't wedge the asks after it;
        // it can't say what fence it ran under, so it comes back strict.
        const shaped = ["X\nsessions: A2 opened", ["PI_SANDBOX"],
            [JSON.parse('{"toString":0}')]].map(env => SessionLines.startedAgain("A1", env,
            ["PI_SANDBOX"], 80));
        expect("an env that's no object passes only the strict fence on, said in one line",
            shaped.map(one => [one.kept, one.said.includes("\n")]),
            [[["PI_SANDBOX=strict"], false], [["PI_SANDBOX=strict"], false],
                [["PI_SANDBOX=strict"], false]]);
        expect("and says so whole", shaped[1].said, "sessions: A1 started without "
            + "\"[\\\"PI_SANDBOX\\\"]\" from its record, since only PI_SANDBOX, each a plain "
            + "word, are passed on; it starts under the strict fence, as its record's env "
            + "can't say its fence");
        // The fence comes back as the harness ran it, never looser: fence
        // and strict as they are, trimmed as it trims them; off, which no
        // pi is started with, left out; any other string, which it read as
        // the fence, the fence; a value that's no string, which no process's
        // environment holds, and an env that's no object, strict.
        const fenceOf = value => SessionLines.startedAgain("A1", { PI_SANDBOX: value },
            ["PI_SANDBOX", "PI_SPAWNER"], 80).kept;
        expect("a record's fence comes back as the harness ran it",
            ["fence", "strict", " strict ", "off", " off", "none", "Strict", "fence x", "",
                null, 0, true, ["none"], JSON.parse('{"toString":0}')].map(fenceOf),
            [["PI_SANDBOX=fence"], ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"], [], [],
                ["PI_SANDBOX=fence"], ["PI_SANDBOX=fence"], ["PI_SANDBOX=fence"],
                ["PI_SANDBOX=fence"], ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"],
                ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"]]);
        // The harness trims by ECMAScript's own white space; Qt's engine's
        // trim may take more (U+0085 among them), and an off it made of a
        // value the harness read as the fence would bring that session back
        // with none.
        expect("and trims as the harness does, not as this engine might",
            ["off\u0085", "\u0085off", "strict\u0085", "\u200boff", "\ufeffstrict\u3000",
                "\u2028off\u00a0", "\u180estrict", "\u2000\u205fstrict\u202f\u1680"]
                .map(fenceOf),
            [["PI_SANDBOX=fence"], ["PI_SANDBOX=fence"], ["PI_SANDBOX=fence"],
                ["PI_SANDBOX=fence"], ["PI_SANDBOX=strict"], [], ["PI_SANDBOX=fence"],
                ["PI_SANDBOX=strict"]]);
        // Each of the 25 the harness trims is taken off both ends, since one
        // missed beside strict would bring it back as the plain fence, looser
        // than it ran; and each just beside them is kept, so it's the fence.
        const whiteSpace = [9, 10, 11, 12, 13, 32, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002,
            0x2003, 0x2004, 0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029,
            0x202f, 0x205f, 0x3000, 0xfeff].map(unit => String.fromCharCode(unit));
        const nearBy = [8, 14, 0x1c, 0x1d, 0x1e, 0x1f, 0x85, 0x180e, 0x200b, 0x2060]
            .map(unit => String.fromCharCode(unit));
        const around = (word, units) => units.map(unit => fenceOf(`${unit}${word}${unit}`));
        expect("each white space the harness trims is trimmed, and none beside it",
            [around("strict", whiteSpace), around("off", whiteSpace),
                around("strict", nearBy).concat(around("off", nearBy))],
            [whiteSpace.map(() => ["PI_SANDBOX=strict"]), whiteSpace.map(() => []),
                nearBy.concat(nearBy).map(() => ["PI_SANDBOX=fence"])]);
        // Only off exactly is off: the harness compares it as it is, so a
        // case or a space inside makes it another string, the fence.
        expect("and off only as it is, inside and out",
            ["OFF", "Off", "o ff", "of\tf", "off x", "off off", "str ict"].map(fenceOf),
            ["OFF", "Off", "o ff", "of\tf", "off x", "off off", "str ict"]
                .map(() => ["PI_SANDBOX=fence"]));
        // A run of white space inside a value costs its length, not its
        // square: 130,000 spaces, about what one environment string holds,
        // took the regular expression it replaced 38 s in this engine.
        const spaced = `x${" ".repeat(130000)}x`;
        const trimBegan = Date.now();
        const spacedFence = fenceOf(spaced);
        const trimTook = Date.now() - trimBegan;
        expect("and a long run of white space inside a value is walked once",
            [spacedFence, trimTook < 1000], [["PI_SANDBOX=fence"], true]);
        expect("and a fence that's no text, and an env that's the fence's name, are named",
            [SessionLines.startedAgain("A1", { PI_SANDBOX: null }, ["PI_SANDBOX"], 80).said,
                SessionLines.startedAgain("A1", "PI_SANDBOX", ["PI_SANDBOX"], 80)],
            ["sessions: A1 starts under the strict fence, as its record's PI_SANDBOX, "
                + "\"null\", is no text", { kept: ["PI_SANDBOX=strict"], said: "sessions: A1 "
                + "started without \"PI_SANDBOX\" from its record, since only PI_SANDBOX, each "
                + "a plain word, are passed on; it starts under the strict fence, as its "
                + "record's env can't say its fence" }]);
        expect("and strict for an env that's no object, whatever its shape",
            [["PI_SANDBOX=fence"], "PI_SANDBOX=fence", "PI_SANDBOX", "", true, 0].map(env =>
                SessionLines.startedAgain("A1", env, ["PI_SANDBOX"], 80).kept),
            [["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"],
                ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"], ["PI_SANDBOX=strict"]]);
        expect("and nothing of a fence when the record names none, or none is passed on",
            [SessionLines.startedAgain("A1", { PI_SPAWNER: "on" }, ["PI_SANDBOX", "PI_SPAWNER"],
                80), SessionLines.startedAgain("A1", { PI_SANDBOX: "a b" }, [], 80),
                SessionLines.startedAgain("A1", "PI_SANDBOX=fence", [], 80)],
            [{ kept: ["PI_SPAWNER=on"], said: "" }, { kept: [], said: "sessions: A1 started "
                + "without \"PI_SANDBOX\" from its record, since none of it is passed on" },
                { kept: [], said: "sessions: A1 started without \"PI_SANDBOX=fence\" from its "
                + "record, since none of it is passed on" }]);
        expect("and the others kept beside it, in the order passed",
            SessionLines.startedAgain("A1", { PI_SPAWNER: "on", PI_SANDBOX: "fence x" },
                ["PI_SANDBOX", "PI_SPAWNER"], 80).kept, ["PI_SANDBOX=fence", "PI_SPAWNER=on"]);
        expect("and each fence that came back otherwise says how, whole",
            ["off", "fence x\nsessions: forged"].map(value => SessionLines.startedAgain("A1",
                { PI_SANDBOX: value }, ["PI_SANDBOX"], 80).said),
            ["sessions: A1 starts as a fresh session would, since PI_SANDBOX=off is never what "
                + "one is started with",
                "sessions: A1 starts under the fence, as the harness read its PI_SANDBOX, "
                    + "\"fence x\\nsessions: forged\""]);
        expect("and names itself as its JSON", shaped.map(one => one.said.split(" without ")[1]
            .split(" from ")[0]), ["\"X\\nsessions: A2 opened\"",
            "\"[\\\"PI_SANDBOX\\\"]\"", "\"[{\\\"toString\\\":0}]\""]);
        const many = {};
        for (let name = 0; name < 2000; name++)
            many[`N${name}`] = "a b";
        expect("a record of many names says the first five and how many more",
            SessionLines.startedAgain("A1", many, [], 80).said.split(" from ")[0],
            "sessions: A1 started without \"N0\", \"N1\", \"N2\", \"N3\", \"N4\" "
                + "and 1995 more");
        expect("and an id that's no plain word quoted",
            SessionLines.startedAgain("a\nb", { X: "1" }, [], 80).said.split(" started ")[0],
            "sessions: \"a\\nb\"");
        // Every mark the journal escapes, one by one, is said escaped and
        // reads back as it was; a pair drawn as a letter stays whole, as do
        // the selectors that pick a glyph's form.
        const marks = [];
        for (const [from, to] of [[0x7f, 0x9f], [0xad, 0xad], [0x61c, 0x61c],
            [0x180e, 0x180e], [0x200b, 0x200f], [0x2028, 0x202e], [0x2060, 0x206f],
            [0xfeff, 0xfeff], [0xfff9, 0xfffb], [0xd800, 0xd800], [0xdc00, 0xdc00]])
            for (let code = from; code <= to; code++)
                marks.push(String.fromCharCode(code));
        marks.push("\udb40\udc00", "\udb40\udc41", "\udb40\udc7f");
        const unescaped = marks.filter(mark => {
            const told = Viewers.wordsSaid(`a${mark}b`, 80);
            return told.includes(mark) || JSON.parse(told) !== `a${mark}b`;
        }).map(mark => mark.split("").map(unit => unit.charCodeAt(0).toString(16)).join(""));
        expect("each mark that hides or turns text is escaped, and reads back", unescaped, []);
        expect("while a pair drawn as a letter, and a glyph's form, stay whole",
            [Viewers.wordsSaid("\u{1F600}", 80), Viewers.wordsSaid("\u2764\ufe0f", 80)],
            ["\"\u{1F600}\"", "\"\u2764\ufe0f\""]);
        expect("80 characters are said whole, 81 cut, 80 pairs whole",
            [Viewers.wordsSaid("a".repeat(80), 80), Viewers.wordsSaid("a".repeat(81), 80),
                Viewers.wordsSaid("\u{1F600}".repeat(80), 80)],
            [`"${"a".repeat(80)}"`, `"${"a".repeat(20)}"..."${"a".repeat(57)}"`,
                `"${"\u{1F600}".repeat(80)}"`]);
        // Cut from as many units at each end as could hold their
        // characters, a halved pair at a slice's end is never said.
        const tailed = Viewers.wordsSaid("\u{1F600}".repeat(100) + "x", 80).split("...")
            .map(piece => JSON.parse(piece));
        expect("a slice that halves a pair at its end says none of it", tailed,
            ["\u{1F600}".repeat(20), "\u{1F600}".repeat(56) + "x"]);
        const headed = Viewers.wordsSaid("x" + "\u{1F600}".repeat(100), 80).split("...")
            .map(piece => JSON.parse(piece));
        expect("nor at its start", headed, ["x" + "\u{1F600}".repeat(19),
            "\u{1F600}".repeat(57)]);
        const hostile = `\u202e\n${"a".repeat(200)}\u2066\r\u001b`;
        expect("a forged one past 80 is cut with its ends still escaped",
            [/[\n\r\u001b\u202e\u2066]/u.test(Viewers.wordsSaid(hostile, 80)),
                Viewers.wordsSaid(hostile, 80).split("...").map(piece => JSON.parse(piece))
                    .join("")],
            [false, hostile.slice(0, 20) + hostile.slice(-57)]);
        expect("a long one's pieces are its own head and tail",
            said.split("...").map(piece => JSON.parse(piece)),
            [deep.slice(0, 20), deep.slice(-57)]);
        expect("a number, a yes or no, and null are said as their JSON, quoted",
            [Viewers.wordsSaid(7, 80), Viewers.wordsSaid(true, 80), Viewers.wordsSaid(null, 80)],
            ["\"7\"", "\"true\"", "\"null\""]);
        const loop = {};
        loop.self = loop;
        expect("and one JSON can't say by its kind and why", Viewers.wordsSaid(loop, 80),
            "\"object with no JSON (TypeError)\"");
        // An id is said bare where it's a plain word, else quoted, and a
        // hand-over's is taken as text without its own toString.
        expect("an id is said bare where it's a plain word, else quoted",
            [Viewers.idSaid("s-a", 80), Viewers.idSaid("a b", 80),
                Viewers.idSaid(JSON.parse('{"toString":0}'), 80)],
            ["s-a", "\"a b\"", "\"{\\\"toString\\\":0}\""]);
        const thrower = JSON.parse('{"toString":0}');
        expect("a hand-over's id is a number's digits, else as it came, or none",
            [Viewers.handedId(7), Viewers.handedId("s-a"), Viewers.handedId(thrower) === thrower,
                Viewers.handedId(undefined), Reopening.plainId(Viewers.handedId(thrower))],
            ["7", "s-a", true, "", false]);
        expect("those left out of a hand-over are said with what the first fell short in",
            [Viewers.leftOutSaid([{ id: thrower, cwd: "/tmp" }], 2, 80),
                Viewers.leftOutSaid([{ id: "s-a", cwd: "x\ny" }, null], 3, 80),
                Viewers.leftOutSaid([null], 1, 80), Viewers.leftOutSaid(["s-a"], 1, 80)],
            ["sessions: 1 of 2 handed over are left out, the first as its id is no plain "
                + "word: \"{\\\"toString\\\":0}\"",
                "sessions: 2 of 3 handed over are left out, the first as its folder is no "
                + "whole path: \"x\\ny\"",
                "sessions: 1 of 1 handed over are left out, the first as its id is no plain "
                + "word: none",
                "sessions: 1 of 1 handed over are left out, the first as its id is no plain "
                + "word: none"]);
        // A decider's lines say its words quoted, and an id or host from
        // it bare only where it's a plain word, so none can start a line.
        expect("a fresh session's decider is said with its words quoted",
            [Viewers.decidedSaid("s-a", "hosted", "opened\nsessions: x", 80),
                Viewers.decidedSaid("s-a", "stayed", "no\nhost", 80),
                Viewers.decidedSaid("a\nb", "late", "", 80),
                Viewers.decidedSaid("s-a", "failed", "", 80)],
            ["sessions: s-a started in pi's host, \"opened\\nsessions: x\"",
                "sessions: s-a opens in a window, since its decider kept it out of a host: "
                + "\"no\\nhost\"",
                "sessions: \"a\\nb\" opens in a window, since its decider said nothing in time",
                "sessions: s-a opens in a window, since its decider failed"]);
        expect("and his own start's, an untold host and id said so",
            [Viewers.unviewedSaid("QEST-A", undefined, undefined, 80),
                Viewers.unviewedSaid("QEST-A", "h\nx", "-flag", 80),
                Viewers.windowStartSaid("QEST-A", "quest-workflow.startHost no\nx", 80)],
            ["sessions: started QEST-A in pi's host unnamed, as no id, but it can't be "
                + "viewed by that host and id",
                "sessions: started QEST-A in pi's host \"h\\nx\", as \"-flag\", but it can't be "
                + "viewed by that host and id",
                "sessions: QEST-A starts in a window, since "
                + "\"quest-workflow.startHost no\\nx\""]);
        expect("and a quest that's no plain word is quoted in both",
            [Viewers.unviewedSaid("Q\nsessions: x", "h", "s", 80).split(" in pi's ")[0],
                Viewers.windowStartSaid("Q\nsessions: x", "no", 80).split(" starts ")[0]],
            ["sessions: started \"Q\\nsessions: x\"", "sessions: \"Q\\nsessions: x\""]);
        // A name left out of what's passed on is always said, first, so a
        // fence dropped after many names is never hidden in the count.
        const fenced = {};
        for (let name = 0; name < 6; name++)
            fenced[`N${name}`] = "a b";
        fenced.PI_SANDBOX = "fence x";
        fenced.PI_SPAWNER = "a b";
        const strictly = SessionLines.startedAgain("A1", fenced, ["PI_SANDBOX", "PI_SPAWNER"],
            80);
        expect("a passed-on name left out is said ahead of the others' count",
            strictly.said.split(" from ")[0],
            "sessions: A1 started without \"PI_SPAWNER\", \"N0\", \"N1\", \"N2\", \"N3\", "
                + "\"N4\" and 1 more");
        // A fence that came back otherwise is said after what was left out.
        expect("and the fence after it, in the same line", [strictly.kept,
            strictly.said.endsWith("are passed on; it starts under the fence, as the harness "
                + "read its PI_SANDBOX, \"fence x\"")], [["PI_SANDBOX=fence"], true]);
        const five = { N0: "a b", N1: "a b", N2: "a b", N3: "a b", N4: "a b" };
        expect("five left out are all said, with no count",
            SessionLines.startedAgain("A1", five, [], 80).said.split(" from ")[0],
            "sessions: A1 started without \"N0\", \"N1\", \"N2\", \"N3\", \"N4\"");
        // Marks from outside the escaped ranges' own list: those that draw
        // as nothing are escaped, and the spaces and dashes beside them,
        // and an emoji's or a symbol's form, stay whole.
        const hidden = ["\u206a", "\u206f", "\u034f", "\u115f", "\u1160", "\u17b4", "\u17b5",
            "\u180b", "\u180c", "\u180d", "\u180f", "\u3164", "\uffa0", "\ufff0", "\ufff8",
            "\u{E0100}",
            "\u{E01EF}", "\u{E0FFF}", "\u{E1000}", "\u{EFFFF}", "\u{1D173}", "\u{1D17A}",
            "\u{1BCA0}", "\u{1BCA3}"];
        expect("a mark that draws as nothing is escaped, past the tags too",
            hidden.filter(mark => {
                const told = Viewers.wordsSaid(`a${mark}b`, 80);
                return told.split("").some(unit => mark.includes(unit))
                    || JSON.parse(told) !== `a${mark}b`;
            }).map(mark => mark.codePointAt(0).toString(16)), []);
        const seen = ["\u200a", "\u2010", "\u202f", "\u205f", "\u3000", "\u{1D172}",
            "\u{1D17B}", "\u034e", "\u0350", "\u115e", "\u1161", "\u17b3", "\u17b6", "\u180a",
            "\u1810", "\u3163", "\u3165", "\uff9f", "\uffa1", "\uffef", "\u{DFFFF}", "\u{F0000}",
            "\u{1BC9F}", "\u{1BCA4}", "\u007e", "\u00a0", "\u00ac", "\u00ae", "\u2027", "\u2070",
            "\ufffc", "\ufffd", "\ufdff", "\ufe10", "\ud7ff", "\ue000"];
        expect("and the marks beside them, that draw, stay whole",
            seen.filter(mark => !Viewers.wordsSaid(`a${mark}b`, 80).includes(mark))
                .map(mark => mark.codePointAt(0).toString(16)), []);
        expect("a selector after the one it changes stays, and one opening or after one goes",
            [Viewers.wordsSaid("\u2764\ufe0f\ufe0e\ufe00b", 80), Viewers.wordsSaid("\ufe0fa", 80),
                Viewers.wordsSaid("\ufe10\ufdff\ufe10\ufe10", 80),
                Viewers.wordsSaid("\ud83d\ude00\ufe0f", 80)],
            ["\"\u2764\ufe0f\\ufe0e\\ufe00b\"", "\"\\ufe0fa\"",
                "\"\ufe10\ufdff\ufe10\ufe10\"", "\"\ud83d\ude00\ufe0f\""]);
        // No letter below U+2000 takes a form, so a selector behind one,
        // or behind a mark escaped as its digits (by a class or one by one),
        // is escaped. Only behind a unit from U+2000 on, or the copyright and
        // registered signs, does the first of a run stay whole, so a
        // lookalike letter below it or a no-break space carries none.
        expect("a selector behind a letter below U+2000, a digit or an escaped mark goes",
            ["\ufeff\ufe0f", "\ud800\ufe0f", "\udb40\udc41\ufe0f"]
                .map(words => Viewers.wordsSaid(words, 80)),
            ["\"\\ufeff\\ufe0f\"", "\"\\ud800\\ufe0f\"", "\"\\udb40\\udc41\\ufe0f\""]);
        // Past U+2000 a letter keeps the first of a run as a symbol does,
        // as chosen: CJK's ideographs take forms, and no table of bases is
        // kept, so a fullwidth or astral lookalike keeps one too.
        expect("and the first behind a letter past U+2000 stays, as chosen",
            ["\uff41\ufe0f\ufe0e", "\ud835\udc1a\ufe0f", "\u8fbb\ufe00"]
                .map(words => Viewers.wordsSaid(words, 80)),
            ["\"\uff41\ufe0f\\ufe0e\"", "\"\ud835\udc1a\ufe0f\"", "\"\u8fbb\ufe00\""]);
        expect("and the same behind an ASCII letter, a digit or a mark below it",
            [Viewers.wordsSaid("a\ufe0fb\ufe0e", 80), Viewers.wordsSaid("1\ufe03", 80),
                Viewers.wordsSaid("\u200b\ufe0f", 80), Viewers.wordsSaid("\u007f\ufe0f", 80),
                Viewers.wordsSaid("\u00a1\ufe0f", 80), Viewers.wordsSaid("\u00e9\ufe0f", 80),
                Viewers.wordsSaid("\u00a0\ufe0f", 80), Viewers.wordsSaid("\u0430\ufe0f", 80),
                Viewers.wordsSaid("\u1fff\ufe0f", 80)],
            ["\"a\\ufe0fb\\ufe0e\"", "\"1\\ufe03\"", "\"\\u200b\\ufe0f\"",
                "\"\\u007f\\ufe0f\"", "\"\u00a1\\ufe0f\"", "\"\u00e9\\ufe0f\"",
                "\"\u00a0\\ufe0f\"", "\"\u0430\\ufe0f\"", "\"\u1fff\\ufe0f\""]);
        expect("and the first behind a symbol stays, the signs among them",
            ["\u00a9\ufe0f", "\u00ae\ufe0f", "\u2000\ufe0f", "\u2122\ufe0f"]
                .map(words => Viewers.wordsSaid(words, 80)),
            ["\"\u00a9\ufe0f\"", "\"\u00ae\ufe0f\"", "\"\u2000\ufe0f\"", "\"\u2122\ufe0f\""]);
        // The session lines whose words come from outside, each whole as
        // Sessions.qml says it: a line end in a word stays in its line, and
        // an id past shown is cut.
        const outside = "x\nsessions: forged";
        const longId = "a".repeat(81);
        expect("each session line from outside words keeps them in it",
            [SessionLines.realmUnnamed(outside, 80),
                SessionLines.folderGone(longId, outside, 80, 512),
                SessionLines.presenceStale(longId, outside, 80),
                SessionLines.causeUnknown(longId, outside, 80),
                SessionLines.causeHeardAgain(longId, 80),
                ...SessionLines.leftOff(["a/b", outside], 80),
                ...SessionLines.noLongerLeftOff([outside], 80),
                SessionLines.wantBellRung(outside, outside, 80),
                SessionLines.wantBellHeld(outside, outside, 80),
                SessionLines.placeUntold(longId, [], 80),
                SessionLines.viewerGivenUp(longId, "no sessions kitty took it", 80),
                SessionLines.realmUnnamed(longId, 80),
                ...SessionLines.leftOff([longId, longId], 80),
                ...SessionLines.noLongerLeftOff([longId], 80),
                SessionLines.wantBellRung(longId, longId, 80),
                SessionLines.wantBellHeld(longId, longId, 80)]
                .filter(line => line.includes("\n") || line.includes(longId)), []);
        // Each whole, so a builder that drops its word, says another's or
        // swaps its two bounds is seen: a folder past the id's 80 is said
        // whole up to the folder's own.
        const heldWord = "\"x\\nsessions: forged\"";
        const cut = `"${"a".repeat(20)}"..."${"a".repeat(57)}"`;
        const folder = `/${"a".repeat(99)}`;
        const addresses = Array.from({ length: 25 }, (unused, at) => `s-${at}`);
        expect("and says each as the journal's readers read it",
            [SessionLines.realmUnnamed(outside, 80),
                SessionLines.folderGone(longId, folder, 80, 512),
                SessionLines.folderGone("x", "/a", 80, 512),
                SessionLines.presenceStale(longId, outside, 80),
                SessionLines.presenceStale("s-1", "h", 80),
                SessionLines.causeUnknown(longId, outside, 80),
                SessionLines.causeHeardAgain(outside, 80),
                ...SessionLines.leftOff(["a/b", outside], 80),
                ...SessionLines.noLongerLeftOff([outside], 80),
                SessionLines.wantBellRung(outside, outside, 80),
                SessionLines.wantBellRung("a/b", null, 80),
                SessionLines.wantBellRung("a/b", undefined, 80),
                SessionLines.wantBellRung("a/b", "ask", 80),
                SessionLines.wantBellHeld(outside, outside, 80),
                SessionLines.wantBellHeld("a/b", null, 80),
                SessionLines.wantBellHeld("a/b", "ask", 80),
                SessionLines.viewerGivenUp(outside, "no sessions kitty took it", 80),
                SessionLines.placeUntold(outside, [null, 92, 93], 80),
                SessionLines.placeUntold("s-1", [], 80)],
            [`sessions: the realm file says ${heldWord}, which names no realm, so sessions start `
                + "unheld",
                `sessions: ${cut} not reopened, since its folder, "${folder}", is gone`,
                "sessions: x not reopened, since its folder, \"/a\", is gone",
                `sessions: ${cut}'s hosted presence is stale, since ${heldWord} doesn't list it, `
                    + "so it's reopened",
                "sessions: s-1's hosted presence is stale, since h doesn't list it, so it's "
                    + "reopened",
                `sessions: ${cut}'s give-up gave a cause it doesn't know, ${heldWord}, so it's `
                    + "taken as untaken",
                `sessions: ${heldWord}'s give-up heard again without its cause, taken once`,
                `sessions: left off what waits on Joel, out of his reach: "a/b" ${heldWord}`,
                `sessions: no longer left off what waits on Joel: ${heldWord}`,
                `sessions: rang the want bell for ${heldWord} (${heldWord})`,
                "sessions: rang the want bell for \"a/b\" (a want)",
                "sessions: rang the want bell for \"a/b\" (a want)",
                "sessions: rang the want bell for \"a/b\" (ask)",
                `sessions: held the want bell for ${heldWord} (${heldWord}), since his desktop `
                    + "marks him away",
                "sessions: held the want bell for \"a/b\" (a want), since his desktop marks him "
                    + "away",
                "sessions: held the want bell for \"a/b\" (ask), since his desktop marks him away",
                `sessions: ${heldWord}'s viewer waited on no more, as no sessions kitty took it`,
                `sessions: ${heldWord}'s place not told focused as its wait ended, behind an empty `
                    + "workspace and window 92 and window 93",
                "sessions: s-1's place not told focused as its wait ended"]);
        // A want that asked for him and made no sound says so, with why, as
        // one rung does: by its session and its kind, outside words kept in
        // the line.
        expect("a want bell not rung says for whom and why, whole",
            [SessionLines.wantBellUnrung("a/b", "approval", 80, "put off"),
                SessionLines.wantBellUnrung("a/b", "", 80, "shown"),
                SessionLines.wantBellUnrung("a/b", "approval", 80, "beneath"),
                SessionLines.wantBellUnrung(outside, outside, 80, "put off")],
            ["sessions: rang no want bell for \"a/b\" (approval), since he put its ask off",
                "sessions: rang no want bell for \"a/b\" (a want), since the window with his "
                    + "keys shows it",
                "sessions: rang no want bell for \"a/b\" (approval), since an ask raised after "
                    + "it was heard first",
                `sessions: rang no want bell for ${heldWord} (${heldWord}), since he put its `
                    + "ask off"]);
        // One a later start of its session said again says so, as the
        // others do. And where what came back says another sum than
        // what went by, or stands under another want than its sum went
        // by under, the journal is told both, so how often a start
        // moves either is counted from it: sums and wants are the
        // daemon's words, kept in the line as any outside word is.
        const wantWas = "approval@2026-12-16T10:30:00.148Z";
        const wantNow = "approval@2026-12-16T10:30:00.000Z";
        const cameBack = (wants, sum, want) =>
            ({ wants: wants, sum: sum, answers: { want: want } });
        expect("an ask a start said again says so, and the journal is told both sums where "
            + "its sum moved and both wants where its want did, whole",
            [SessionLines.wantBellUnrung("a/b", "approval", 80, "again"),
                WantMoves.sumMoved("LIVE01", cameBack("approval", "0123456789abcdef"), 80,
                    "717057cbada7d7c5"),
                WantMoves.sumMoved(outside, cameBack(outside, outside), 80, "a b"),
                WantMoves.sumMoved("a/b", cameBack("", "0123456789abcdef"), 80,
                    "717057cbada7d7c5"),
                WantMoves.wantMoved("LIVE01", cameBack("approval", "717057cbada7d7c5", wantNow),
                    80, wantWas),
                WantMoves.wantMoved(outside, cameBack(undefined, outside, outside), 80, "a b")],
            ["sessions: rang no want bell for \"a/b\" (approval), since its session, started "
                + "again, said again an ask heard before",
                "sessions: an ask of LIVE01 (approval) that a start said again says the sum "
                    + "0123456789abcdef, where the one that went by the want bell said "
                    + "717057cbada7d7c5",
                `sessions: an ask of ${heldWord} (${heldWord}) that a start said again says `
                    + `the sum ${heldWord}, where the one that went by the want bell said "a b"`,
                "sessions: an ask of \"a/b\" (a want) that a start said again says the sum "
                    + "0123456789abcdef, where the one that went by the want bell said "
                    + "717057cbada7d7c5",
                `sessions: an ask of LIVE01 (approval) under the want "${wantNow}" says the `
                    + "sum 717057cbada7d7c5, as one that went by the want bell under "
                    + `"${wantWas}" did`,
                `sessions: an ask of ${heldWord} (a want) under the want ${heldWord} says the `
                    + `sum ${heldWord}, as one that went by the want bell under "a b" did`]);
        // The first raising heard of each want and the newest are kept
        // under its session's address in capitals and its want, so one
        // session's pile is never another's: a lower raising heard after
        // it, one that says no count and a thing that names no want
        // change nothing, and a higher one heard after a lower takes the
        // newest's place and never the first's. An ask is from beneath
        // only where one raised after it was heard of that session's
        // want; at the raising last heard it is none. And it is raised
        // over one heard only where a lower raising of that session's
        // want was the first heard, itself heard since or not: the shell
        // hears what a session asks and rings for it in no set order.
        // A raising is told by its session and its want too, as the
        // daemon names one, so it is the same ask under another name.
        const piled = (want, raised) => ({ answers: Object.assign({ want: want },
            raised === null ? {} : { raised: raised }) });
        const raisings = [piled("approval@pile", 6), piled("approval@pile", 9),
            piled("approval@pile", 7),
            piled("question@one", 3), piled("question@one", null), { answers: null }]
            .reduce((heard, one) => WantRaisings.wantHeard(heard, "live01", one), undefined);
        expect("the first raising heard of each want and the newest are kept, by its session "
            + "and its want",
            raisings, { "LIVE01 approval@pile": { first: 6, newest: 9 },
                "LIVE01 question@one": { first: 3, newest: 3 } });
        expect("a raising is told by its session and its want, and one that says no count "
            + "or names no want by nothing",
            [WantRaisings.wantTold("live01", piled("approval@pile", 9)),
                WantRaisings.wantTold("LIVE01", piled("approval@pile", null)),
                WantRaisings.wantTold("LIVE01", { answers: { raised: 9 } }),
                WantRaisings.wantTold("LIVE01", { answers: null })],
            ["LIVE01 approval@pile raised:9", "", "", ""]);
        // What rings by its raising is known by it, and by the daemon's
        // name where it says no count: the notice of an ask that rang
        // stands while the ask does, whatever the daemon names it next.
        expect("what rang is kept by its raising, and by its name where it counts none",
            [WantRaisings.wantKeptBy("live01", Object.assign({ known: "LIVE01 a raised:9" },
                piled("approval@pile", 9))),
                WantRaisings.wantKeptBy("LIVE01", { known: "LIVE01 question-1", answers: null }),
                WantRaisings.wantKeptBy("LIVE01", {})],
            ["LIVE01 approval@pile raised:9", "LIVE01 question-1", ""]);
        // A session is told by its address in an address's shape alone,
        // as the daemon serves one (modules/agents's address.rs): one
        // out of it names no want and tells no raising, so no letter
        // that capitals turn into another's (the long s reads as S)
        // puts one session's asks under another's name.
        expect("an address in no address's shape names no want and tells no raising",
            ["\u017fkiff", "live 01", "", "ABCDEFGHIJKLM"].map(address =>
                [WantRaisings.wantTold(address, piled("approval@pile", 9)),
                    WantRaisings.wantHeard(undefined, address, piled("approval@pile", 9)),
                    WantRaisings.wantHeard(undefined, address,
                        { wants: "approval", since: "2026-12-12T07:00:00.000Z",
                            answers: null })]),
            [1, 2, 3, 4].map(() => ["", {}, {}]));
        expect("an address of twelve letters, the longest the daemon serves, names its want",
            WantRaisings.wantTold("abcdefghijkl", piled("approval@pile", 9)),
            "ABCDEFGHIJKL approval@pile raised:9");
        // An ask that offers no answers says no count and names no want,
        // yet it is the topmost of one: its kind and its start name that
        // want as the daemon does, to the millisecond. Heard before any
        // count of its want, it is a floor every count is raised over,
        // so a question with choices raised over a kept one from before
        // the shell rings (a council, 2026-12-12). Heard after a count,
        // or saying no kind or no time, it changes nothing.
        const answerless = (kind, since) => ({ wants: kind, since: since, answers: null });
        const stamp = "2026-12-12T07:00:00.000Z";
        const floored = [answerless("question", "2026-12-12T07:00:00Z"),
            answerless("", stamp), answerless("approval", "then"),
            piled(`question@${stamp}`, 4), piled(`approval@${stamp}`, 6),
            answerless("approval", stamp)]
            .reduce((heard, one) => WantRaisings.wantHeard(heard, "live01", one), undefined);
        expect("an ask that counts nothing, heard before any count of its want, is a floor "
            + "the counts of that want are raised over",
            [floored, WantRaisings.wantOver(floored, "LIVE01", piled(`question@${stamp}`, 4)),
                WantRaisings.wantOver(floored, "LIVE01", piled(`approval@${stamp}`, 6))],
            [{ [`LIVE01 question@${stamp}`]: { first: -1, newest: 4 },
                [`LIVE01 approval@${stamp}`]: { first: 6, newest: 6 } }, true, false]);
        // The daemon names a want by its start in UTC whatever offset
        // its session wrote it with, so the floor is named so too: read
        // otherwise, the two never met and the floor held nothing up.
        expect("a start said with an offset names its want as the daemon does, in UTC",
            WantRaisings.wantHeard(undefined, "live01",
                answerless("approval", "2026-12-12T02:00:00.000-05:00")),
            { [`LIVE01 approval@${stamp}`]: { first: -1, newest: -1 } });
        // From beneath is asked of what went by the bell, never of what
        // was only heard: an ask raised over this one that never rang
        // here, put off or out of reach, and then went, left this one
        // read as answered there and silent (a council, 2026-12-12).
        const belled = [piled("approval@pile", 7), piled("approval@pile", 9),
            piled("approval@pile", 8), piled("question@one", 3), piled("approval@new", 5),
            piled("question@one", null), { answers: null }]
            .reduce((heard, one) => WantRaisings.wantBelled(heard, "live01", one, 123), raisings);
        expect("what went by the bell is kept as the highest raising of its want that did, "
            + "beside what was heard, and none is from beneath what was only heard",
            [belled, WantRaisings.wantBeneath(raisings, "LIVE01", piled("approval@pile", 8)),
                WantRaisings.wantHeard(belled, "live01", piled("approval@pile", 12))[
                    "LIVE01 approval@pile"]],
            [{ "LIVE01 approval@pile": { first: 6, newest: 9, belled: 9, belledAt: 123,
                tookAt: 123 },
                "LIVE01 question@one": { first: 3, newest: 3, belled: 3, belledAt: 123 },
                "LIVE01 approval@new": { first: 5, newest: 5, belled: 5, belledAt: 123 } }, false,
                { first: 6, newest: 12, belled: 9, belledAt: 123, tookAt: 123 }]);
        const pile = `approval@${stamp}`;
        const came = WantRaisings.wantBelled(floored, "live01", piled(pile, 6), 123);
        const againBare = WantRaisings.wantBelled(came, "live01", piled(pile, 2006), 456);
        const bare = answerless("approval", stamp);
        expect("only a bare remainder of the same session, kind and start inherits the time "
            + "a counted ask first came to the bell, even across a restart",
            [WantRaisings.bareAfter(againBare, "live01",
                answerless("approval", "2026-12-12T02:00:00.000-05:00")),
                WantRaisings.bareAfter(floored, "LIVE01", bare),
                WantRaisings.bareAfter(came, "OTHER1", bare),
                WantRaisings.bareAfter(came, "LIVE01", answerless("question", stamp)),
                WantRaisings.bareAfter(came, "LIVE01",
                    Object.assign({}, bare, piled(pile, null)))],
            [{ row: `LIVE01 ${pile}`, at: 123 }, null, null, null, null]);
        // A session that asks a second thing while its first stands
        // says it under the first's want, a count higher: his row kept
        // its place and its beginning and took the second's words, so
        // it read as one thing standing (a rerun's row became a
        // merge's nineteen seconds on, his laptop, 2026-12-18). The
        // raisings keep when a count took the place of a lower one
        // that went by the bell, told by the count alone. A third
        // over the second moves that time and stacks nothing; one
        // come up from beneath moves nothing; and a later start
        // saying an ask again takes no place, whether or not one
        // took a place before it.
        const took = "approval@took";
        const tookNone = WantRaisings.wantBelled(undefined, "live01", piled(took, 5), 100);
        const tookOnce = WantRaisings.wantBelled(tookNone, "live01", piled(took, 6), 200);
        const tookTwice = WantRaisings.wantBelled(tookOnce, "live01", piled(took, 8), 300);
        expect("the raisings keep when a count took the place of a lower one that went by "
            + "the bell, moved by a third, and unmoved from beneath or by a later start",
            [tookNone, tookOnce, tookTwice,
                WantRaisings.wantBelled(tookTwice, "live01", piled(took, 6), 400),
                WantRaisings.wantBelled(tookTwice, "live01", piled(took, 1008), 500),
                WantRaisings.wantBelled(tookNone, "live01", piled(took, 1005), 600),
                WantRaisings.wantBelled(floored, "live01", piled(`question@${stamp}`, 4), 700)]
                .map(heard => heard[`LIVE01 ${took}`] ?? heard[`LIVE01 question@${stamp}`]),
            [{ first: 5, newest: 5, belled: 5, belledAt: 100 },
                { first: 5, newest: 6, belled: 6, belledAt: 200, tookAt: 200 },
                { first: 5, newest: 8, belled: 8, belledAt: 300, tookAt: 300 },
                { first: 5, newest: 8, belled: 8, belledAt: 300, tookAt: 300 },
                { first: 5, newest: 1008, belled: 1008, belledAt: 300, tookAt: 300 },
                { first: 5, newest: 1005, belled: 1005, belledAt: 100 },
                { first: -1, newest: 4, belled: 4, belledAt: 700 }]);
        expect("an ask takes another's place by its count alone: raised over a lower one "
            + "that went by the bell and by less than a start puts between two, never "
            + "from beneath, the same again, one that counts nothing or one of a want "
            + "nothing went by of",
            [[tookNone, 6], [tookOnce, 8], [tookNone, 1004], [tookNone, 1005], [tookOnce, 5],
                [tookOnce, 6], [tookOnce, null], [undefined, 6]]
                .map(([heard, raised]) => WantRaisings.wantTakes(heard, "live01",
                    piled(took, raised)))
                .concat(WantRaisings.wantTakes(floored, "live01", piled(`question@${stamp}`, 4))),
            [true, true, true, false, false, false, false, false, false]);
        // The row asks of the very ask it shows: the one that took the
        // place, as a later start says it again too, and never the
        // first leading again once that one is answered.
        const tookAgain = WantRaisings.wantBelled(tookTwice, "live01", piled(took, 1008), 500);
        expect("when an ask took another's place is said of that very ask, as a later "
            + "start says it again too, and of no other",
            [[tookOnce, 6], [tookTwice, 8], [tookAgain, 1008], [tookOnce, 5], [tookTwice, 6],
                [tookNone, 5], [tookOnce, null], [undefined, 6]]
                .map(([heard, raised]) => WantMoves.wantTook(heard, "live01",
                    piled(took, raised)))
                .map(at => Number.isFinite(at) ? at : null),
            [200, 300, 300, null, null, null, null, null]);
        expect("each want that keeps such a time is said with its raising and the time, a "
            + "line each, and no other is",
            [WantMoves.wantsTook(Object.assign({}, tookNone, { "LIVE01 approval@new":
                tookAgain[`LIVE01 ${took}`], "LIVE01 question@one": tookTwice[`LIVE01 ${took}`] })),
                WantMoves.wantsTook(tookNone), WantMoves.wantsTook(undefined)],
            ["LIVE01 approval@new 1008 300\nLIVE01 question@one 8 300", "", ""]);
        // The journal's line of it: how long before it the one whose
        // place it took came to the bell, what came of that bell, and
        // the row both stood on, last. The bell kept of a want is said
        // only where it was that one's own: one shown in its window
        // made no sound, and the bell before it is no bell of its.
        // A later start's count is the same ask, and keeps its bell.
        // The seconds are counted from now, and never fewer than none.
        const taking = raised => Object.assign({ wants: "approval" }, piled(took, raised));
        const takes = taking(6);
        const longAgo = Date.now() - 17400;
        const cameAt = at => WantRaisings.wantBelled(undefined, "live01", piled(took, 5), at);
        const belledAs = bell => WantMoves.sounded(cameAt(longAgo), "live01", piled(took, 5),
            bell);
        const tookLine = "sessions: an ask of LIVE01 (approval) took the place of another "
            + "under one want, which came to the bell ";
        expect("an ask that took another's place says so with how long before it that one "
            + "came to the bell, what came of its bell and their row, and no other says so",
            [WantMoves.tookSaid(belledAs("rung"), "LIVE01", takes, 80),
                WantMoves.tookSaid(belledAs("held"), "LIVE01", takes, 80),
                WantMoves.tookSaid(cameAt(Date.now() + 60000), "LIVE01", takes, 80),
                WantMoves.tookSaid(WantRaisings.wantBelled(belledAs("rung"), "live01",
                    piled(took, 6), longAgo), "LIVE01", taking(7), 80),
                WantMoves.tookSaid(WantRaisings.wantBelled(belledAs("held"), "live01",
                    piled(took, 1005)), "LIVE01", taking(1006), 80),
                WantMoves.tookSaid(tookOnce, "LIVE01", takes, 80),
                WantMoves.tookSaid(tookNone, "LIVE01", taking(1005), 80),
                WantMoves.tookSaid(undefined, "LIVE01", takes, 80)],
            [`${tookLine}17 s before and rang, row "LIVE01 ${took}"`,
                `${tookLine}17 s before and was held, row "LIVE01 ${took}"`,
                `${tookLine}0 s before with no sound kept, row "LIVE01 ${took}"`,
                `${tookLine}17 s before with no sound kept, row "LIVE01 ${took}"`,
                `${tookLine}17 s before and was held, row "LIVE01 ${took}"`, "", "", ""]);
        // An ask went by the bell itself where the highest raising of
        // its want that did is its own. Its names are let go while
        // another ask of its want stands over it, the daemon serving
        // the topmost alone: come up again under one that never went
        // by the bell, it rang a second time (a council, 2026-12-12).
        expect("an ask went by the bell itself where the highest raising of its session's "
            + "want that did is its own, and never where that was only heard",
            [[belled, "LIVE01", 9], [belled, "live01", 9], [belled, "LIVE01", 8],
                [belled, "LIVE01", 10], [belled, "OTHER1", 9], [belled, "LIVE01", null],
                [raisings, "LIVE01", 9], [undefined, "LIVE01", 9]].map(([heard, address, at]) =>
                WantRaisings.wantWent(heard, address, piled("approval@pile", at))),
            [true, true, false, false, false, false, false, false]);
        // A harness keeps what its session asks through a start and
        // says it again under the stamp it had, counted from that
        // start's clock: the same ask under a new name and a higher
        // count, which read as raised over what was heard, and an
        // approval asked at 10:30Z reached the sound again at 12:53Z
        // as its cloud machine took a new harness (K205V7's read at
        // home, 2026-12-16). Its want tells it, and a count that only
        // another start puts so far past the highest that went by the
        // bell of that want, rung or held: never its sum, the daemon's
        // of all an ask says but its count, since asks whose bell was
        // held were judged again at each start and two of them rang
        // hours after they began (his desktop, 2026-12-16), and one
        // bell is all an ask has, sounded or held.
        const sameSum = "717057cbada7d7c5";
        const other = "0123456789abcdef";
        const started = 1797417048910;
        const restarted = 1797425627088;
        const summed = (raised, sum, want = "approval@kept") =>
            Object.assign(piled(want, raised), sum === null ? {} : { sum: sum });
        const sumsBelled = [summed(started, sameSum), summed(started + 1, other),
            summed(started - 1, sameSum), summed(started + 1, ""), summed(started + 1, null)]
            .reduce((heard, one) => WantRaisings.wantBelled(heard, "nw0krt", one, 456), undefined);
        expect("what went by the bell is kept by its sum too, at the highest count that sum "
            + "went by at, and an ask that says no sum keeps none",
            sumsBelled, { "NW0KRT approval@kept": { first: started, newest: started + 1,
                belled: started + 1, belledAt: 456,
                rang: { [sameSum]: started, [other]: started + 1 }, tookAt: 456 } });
        const apart = 1000;
        const wentAt = started + 1;
        expect("an ask of a want that went by the bell, counted again as only a later start "
            + "of its session counts past the highest that did, is an ask said again, "
            + "whatever its sum and with none: never one a few counts on, as the same "
            + "start raises it, one of another want or session, one that says no count, or "
            + "one of a want that was only heard or never",
            [[sumsBelled, "NW0KRT", summed(restarted, sameSum)],
                [sumsBelled, "nw0krt", summed(wentAt + apart, sameSum)],
                [sumsBelled, "NW0KRT", summed(restarted, "fedcba9876543210")],
                [sumsBelled, "NW0KRT", summed(restarted, "constructor")],
                [sumsBelled, "NW0KRT", summed(restarted, "")],
                [sumsBelled, "NW0KRT", summed(restarted, null)],
                [sumsBelled, "NW0KRT", summed(wentAt + apart - 1, sameSum)],
                [sumsBelled, "NW0KRT", summed(wentAt + 1, sameSum)],
                [sumsBelled, "NW0KRT", summed(wentAt, other)],
                [sumsBelled, "NW0KRT", summed(started, sameSum)],
                [sumsBelled, "NW0KRT", summed(null, sameSum)],
                [sumsBelled, "NW0KRT", summed(restarted, sameSum, "approval@other")],
                [sumsBelled, "OTHER1", summed(restarted, sameSum)],
                [raisings, "NW0KRT", summed(restarted, sameSum)],
                [WantRaisings.wantHeard(undefined, "nw0krt", summed(started, sameSum)),
                    "NW0KRT", summed(restarted, sameSum)],
                [undefined, "NW0KRT", summed(restarted, sameSum)]]
                .map(([heard, address, one]) =>
                WantRaisings.wantAgain(heard, address, one)),
            [true, true, true, true, true, true, false, false, false, false, false, false,
                false, false, false, false]);
        // What a start says again may sum otherwise than what went by:
        // the journal is told both sums, since that is how the two
        // that rang late are thought to have missed the sum the bell
        // asked for then, and it was never shown. The sum that went by
        // is the one kept at the highest count of the want that did.
        const unsummed = WantRaisings.wantBelled(sumsBelled, "nw0krt",
            summed(started + 2, ""));
        expect("an ask says which sum went by the bell of its want where it says another: "
            + "none where it says that one or none, where that one is the sum the daemon "
            + "says it had, where the highest that went by said none, or where none of its "
            + "want did",
            [[sumsBelled, "nw0krt", summed(restarted, sameSum)],
                [sumsBelled, "NW0KRT", summed(restarted, "fedcba9876543210")],
                [sumsBelled, "NW0KRT",
                    Object.assign(summed(restarted, sameSum), { sumWas: sameSum })],
                [sumsBelled, "NW0KRT", summed(restarted, other)],
                [sumsBelled, "NW0KRT",
                    Object.assign(summed(restarted, sameSum), { sumWas: other })],
                [sumsBelled, "NW0KRT", summed(restarted, "")],
                [sumsBelled, "NW0KRT", summed(restarted, null)],
                [unsummed, "NW0KRT", summed(restarted, sameSum)],
                [sumsBelled, "NW0KRT", summed(restarted, sameSum, "approval@other")],
                [sumsBelled, "OTHER1", summed(restarted, sameSum)],
                [raisings, "NW0KRT", summed(restarted, sameSum)],
                [undefined, "NW0KRT", summed(restarted, sameSum)]]
                .map(([heard, address, one]) =>
                WantMoves.sumWent(heard, address, one)),
            [other, other, other, "", "", "", "", "", "", "", "", ""]);
        // A start that says an ask again under another stamp names
        // another want, which no raising kept meets: an approval came
        // back so, 148 ms earlier, and was judged for a bell again
        // (DM2UB0's read, 2026-12-17). The stamp is the harness's to
        // keep; the journal is told the want its sum went by under,
        // the newest kept of that session and kind.
        const moved = [summed(started, sameSum, "approval@first"),
            summed(started, sameSum, "approval@second"),
            summed(started, sameSum, "question@kept")]
            .reduce((heard, one) => WantRaisings.wantBelled(heard, "nw0krt", one),
                WantRaisings.wantBelled(sumsBelled, "other1",
                    summed(started, "fedcba9876543210", "approval@theirs")));
        expect("an ask of a want that never went by the bell names the want of its session "
            + "and kind its sum went by under, the newest kept: none where its own want "
            + "went by, where its sum went by under another kind or session or nowhere, or "
            + "where it says no sum or names no want of a kind",
            [[moved, "nw0krt", summed(restarted, sameSum, "approval@moved")],
                [moved, "NW0KRT", summed(restarted, other, "approval@moved")],
                [moved, "NW0KRT", summed(started, sameSum, "question@moved")],
                [moved, "NW0KRT", summed(restarted, sameSum, "approval@first")],
                [moved, "NW0KRT", summed(restarted, "fedcba9876543210", "approval@moved")],
                [moved, "OTHER1", summed(restarted, sameSum, "approval@moved")],
                [moved, "NW0KRT", summed(restarted, "constructor", "approval@moved")],
                [moved, "NW0KRT", summed(restarted, "", "approval@moved")],
                [moved, "NW0KRT", summed(restarted, null, "approval@moved")],
                [moved, "NW0KRT", summed(restarted, sameSum, "")],
                [moved, "NW0KRT", summed(restarted, sameSum, "approval")],
                [raisings, "NW0KRT", summed(restarted, sameSum, "approval@moved")],
                [undefined, "NW0KRT", summed(restarted, sameSum, "approval@moved")]]
                .map(([heard, address, one]) =>
                WantMoves.wantElsewhere(heard, address, one)),
            ["approval@second", "approval@kept", "question@kept", "", "", "", "", "", "", "",
                "", "", ""]);
        // What became of the bell asked for an ask is kept beside its
        // want, so one that sounds for the same act under another want
        // is told as the pain it is: he is rung twice for one act, or
        // first hears now what a bell held then. The machine's count
        // hears each by fixed words (Q7BIQQ's table, 2026-12-18).
        const bellOf = (heard, want, bell) => WantMoves.sounded(heard, "nw0krt",
            summed(started, sameSum, want), bell);
        const sounds = [["approval@first", "rung"], ["approval@second", "locked"],
            ["question@kept", "held"], ["question@kept", "rung"], ["approval@first", ""],
            ["approval@never", "rung"]]
            .reduce((heard, [want, bell]) => bellOf(heard, want, bell), moved);
        expect("what became of an ask's bell is kept beside its want, rung or held, the "
            + "newest of them, beside what was kept of it: nothing where no sound was "
            + "asked, and no want is made of one nothing is kept of",
            [["approval@first", "approval@second", "question@kept", "approval@never"]
                .map(want => sounds[`NW0KRT ${want}`]?.sounded),
                sounds["NW0KRT approval@first"].belled, sounds["OTHER1 approval@theirs"],
                WantMoves.sounded(undefined, "nw0krt", summed(started, sameSum), "rung"),
                bellOf(moved, "approval@first", "") === moved],
            [["rung", "held", "rung", undefined], started, moved["OTHER1 approval@theirs"],
                {}, true]);
        expect("a bell that rang for an ask whose sum went by under another want is a "
            + "held bell rung at a later raising where that one's bell was held, and an "
            + "ask he heard rung again where it rang: none where no sound was asked for "
            + "that one, where nothing is kept of it, for another session's or for none",
            [[sounds, "nw0krt", "approval@second"], [sounds, "NW0KRT", "approval@first"],
                [moved, "NW0KRT", "approval@first"], [sounds, "NW0KRT", "approval@gone"],
                [sounds, "OTHER1", "approval@first"], [sounds, "NW0KRT", ""],
                [undefined, "NW0KRT", "approval@first"]]
                .map(([heard, address, under]) => WantMoves.pain(heard, address, under)),
            ["held", "moved", "", "", "", "", ""]);
        expect("each pain of the bell is said in fixed words that name no session, want "
            + "or sum, and nothing is said of none",
            ["held", "moved", "", "constructor", undefined].map(what =>
                WantMoves.painSaid(what)),
            ["sessions: own pain: A held bell rang at a later raising",
                "sessions: own pain: An ask the person had heard rang again under another "
                + "want", "", "", ""]);
        // A want that stands for days, as a look's does, sees ask after
        // ask raised over it: the sums kept of it are bounded, the
        // newest staying, and one that goes by again is the newest.
        const tenSums = 10;
        const sums = [...Array(tenSums).keys()].map(at => `${at}`.padStart(16, "a"));
        const bounded = sums.concat([sums[2]])
            .reduce((heard, sum, at) =>
                WantRaisings.wantBelled(heard, "nw0krt", summed(at + 1, sum)), undefined);
        expect("the sums kept of one want's asks are the newest eight that went by the bell, "
            + "one that went by again the last of them",
            Object.keys(bounded["NW0KRT approval@kept"].rang),
            sums.slice(3).concat([sums[2]]));
        // The notice of an ask that rang is kept by its raising, which a
        // start counts anew: it goes with the ask to its new count, and
        // stays as it was for any other ask.
        const rangBy = `NW0KRT approval@kept raised:${wentAt}`;
        const rangBeneath = `NW0KRT approval@kept raised:${started}`;
        expect("what the ask the bell last rang for is kept by follows the highest ask of its "
            + "want that went by to the count a later start gives it, whatever its sum, "
            + "and no other ask",
            [[summed(restarted, other), rangBy], [summed(restarted, sameSum), rangBy],
                [summed(wentAt + 2, other), rangBy], [summed(restarted, other), ""],
                [summed(restarted, other), rangBeneath],
                [summed(restarted, other, "approval@other"), rangBy]]
                .map(([one, rung]) => WantRaisings.wantCarried(sumsBelled, "nw0krt", one, rung)),
            [`NW0KRT approval@kept raised:${restarted}`,
                `NW0KRT approval@kept raised:${restarted}`, rangBy, "", rangBeneath, rangBy]);
        // Once he has been at its session from the launcher, gone to it
        // or said or answered something to it, he has been brought to
        // what rang there and it is kept no more: so the ask he
        // answered, said again by its session, puts no notice up.
        // Another session's stays, however its address begins.
        expect("what the ask the bell last rang for is kept by is let go once he has been at "
            + "its session, by a raising or by the daemon's name for it and whatever case "
            + "either spells the address in: never one of another session, one whose "
            + "address only begins the same, one that names none, or at no address",
            [[rangBy, "nw0krt"], ["NW0KRT question-1", "NW0KRT"], ["nw0krt question-1", "NW0KRT"],
                [rangBy, "OTHER1"], [rangBy, "NW0KR"], ["NW0KRT", "NW0KRT"], ["", "NW0KRT"],
                [rangBy, ""], [rangBy, "a/b"], [undefined, "NW0KRT"]]
                .map(([rung, address]) => WantRaisings.wantVisited(rung, address)),
            ["", "", "", rangBy, rangBy, "NW0KRT", "", rangBy, rangBy, ""]);
        // A notice comes up again with the ask it names where that ask
        // stood no longer as what rings was last weighed, or is named
        // so only now by a later start: never while it stands on, nor
        // with another ask, nor where the bell last rang for nothing.
        const rangNext = `NW0KRT approval@kept raised:${restarted}`;
        expect("the notice of what the bell last rang for comes up again with that ask once "
            + "its record left and is back, or as a later start names it anew; never as it "
            + "stands on, with another ask or with nothing rung for",
            [[rangBy, rangBy, false, rangBy], [rangBy, rangNext, true, rangNext],
                [rangBy, rangNext, false, rangNext], [rangBy, rangBy, true, rangBy],
                [rangBy, rangBy, false, rangNext], [rangBy, rangNext, true, rangBy],
                ["", "", false, ""], [rangBy, "", false, ""], [undefined, undefined, false, rangBy],
                ["", rangBy, true, rangBy]]
                .map(([was, rung, stood, kept]) => WantRaisings.wantBack(was, rung, stood, kept)),
            [true, true, true, false, false, false, false, false, false, true]);
        // An answer of his that its session took nothing of waits, by
        // the want it was to, for that ask to stand: whatever raising
        // it stands at then, since its session says it again at a
        // start or raises it anew. One more to a want that waits is
        // counted with it, and the oldest go past the newest few.
        const gaveAt = "2026-12-17T10:00:00.000Z";
        const carried = { why: " it is moving ", open: false, at: ` ${gaveAt} ` };
        const twiceHeard = [carried, { why: "", open: true }].reduce((turns, word) =>
            WantTurns.heard(turns, "nw0krt", "approval@kept", word), undefined);
        const manyHeard = Array.from({ length: 70 }, (_one, at) => `approval@${at}`)
            .reduce((turns, want) => WantTurns.heard(turns, "NW0KRT", want, carried), twiceHeard);
        expect("an answer turned back waits under its session and want with the why its "
            + "session gave, whether the launcher said it and when he gave it, a second to "
            + "that want counted with it; none waits for a want that names none or at no "
            + "address, and the newest sixty-four wait",
            [twiceHeard, WantTurns.heard(twiceHeard, "NW0KRT", "", carried) === twiceHeard,
                WantTurns.heard(undefined, "a/b", "approval@kept", carried),
                Object.keys(manyHeard).length, manyHeard["NW0KRT approval@kept"],
                manyHeard["NW0KRT approval@5"], manyHeard["NW0KRT approval@6"]],
            [{ "NW0KRT approval@kept": { why: "", open: true, at: "", times: 2 } }, true, {},
                64, undefined, undefined,
                { why: "it is moving", open: false, at: gaveAt, times: 1 }]);
        expect("the answer turned back that waits for a thing is the one to its want, at "
            + "whatever count it stands, and none for another want, another session or a "
            + "thing that names no want; met, it waits no more",
            [[twiceHeard, "nw0krt", summed(restarted, other)],
                [twiceHeard, "NW0KRT", summed(restarted, other, "approval@other")],
                [twiceHeard, "OTHER1", summed(restarted, other)], [twiceHeard, "NW0KRT", {}],
                [undefined, "NW0KRT", summed(restarted, other)]]
                .map(([turns, address, one]) => WantTurns.turnOf(turns, address, one))
                .concat([WantTurns.without(twiceHeard, "nw0krt", summed(started, other)),
                    WantTurns.without(twiceHeard, "OTHER1", summed(started, other))]),
            [{ why: "", open: true, at: "", times: 2 }, null, null, null, null, {},
                twiceHeard]);
        // Its row is its session, its want and when it began, as the
        // file keeps it: raised anew under another start it is
        // another row.
        const asksFrom = { since: "2026-12-17T10:30:00.000Z" };
        expect("a row is kept by its session, its want and when it began, by its want alone "
            + "where it says no start, and by nothing where it names no want",
            [WantTurns.rowOf("nw0krt", Object.assign(summed(started, other), asksFrom)),
                WantTurns.rowOf("NW0KRT", summed(started, other)),
                WantTurns.rowOf("NW0KRT", asksFrom), WantTurns.rowOf("a/b", summed(1, other))],
            [`NW0KRT approval@kept ${asksFrom.since}`, "NW0KRT approval@kept", "", ""]);
        // An ask raised anew as its session turns his answer back
        // comes to the bell by itself, sometimes before the word of
        // the answer: the bell was asked for that very raising, so
        // the answer asks no second.
        const askedAt = WantTurns.asked(sumsBelled, "nw0krt", summed(wentAt, other));
        expect("the bell is known to have been asked for the very raising it was asked for, "
            + "and for no other of its want, none of a want nothing went by, and none that "
            + "says no count",
            [askedAt["NW0KRT approval@kept"].asked, askedAt["NW0KRT approval@kept"].belled,
                WantTurns.asked(sumsBelled, "NW0KRT", summed(1, other, "approval@new"))
                    === sumsBelled,
                WantTurns.asked(sumsBelled, "NW0KRT", summed(undefined, other)) === sumsBelled,
                WantTurns.asked(undefined, "NW0KRT", summed(1, other))]
                .concat([[askedAt, summed(wentAt, sameSum)], [askedAt, summed(restarted, other)],
                    [sumsBelled, summed(wentAt, other)], [askedAt, summed(undefined, other)],
                    [undefined, summed(wentAt, other)]]
                    .map(([heard, one]) => WantTurns.rangSince(heard, "nw0krt", one))),
            [wentAt, wentAt, true, true, {}, true, false, false, false, false]);
        // He was at its session since: what the bell asked him then is
        // met, so the ask he answered, back at the count it had, is one
        // the bell has not been asked for.
        const metAt = WantTurns.visited(askedAt, "nw0krt");
        expect("a bell asked for is met once he was at its session: no ask of that session "
            + "is marked then, what else is kept of it stands, and the asks of another "
            + "session, or of none, keep their mark",
            [metAt["NW0KRT approval@kept"].asked, metAt["NW0KRT approval@kept"].belled,
                WantTurns.rangSince(metAt, "NW0KRT", summed(wentAt, other)),
                WantTurns.visited(askedAt, "NW0") === askedAt,
                WantTurns.visited(askedAt, "a/b") === askedAt,
                WantTurns.visited(sumsBelled, "NW0KRT") === sumsBelled,
                WantTurns.visited(undefined, "NW0KRT")],
            [undefined, wentAt, false, true, true, true, {}]);
        // Once for each answer come back. One no newer than one weighed
        // on its row never rings; an ask the bell was asked for already
        // has had its bell; one the launcher said at its foot, open
        // then, or that the window with his keys shows, he has before
        // him. The window is asked only where all else would ring,
        // being a file's read. One the daemon let go comes with no
        // word of its session.
        let looked = 0;
        const shows = shown => () => {
            looked += 1;
            return shown;
        };
        const shut = { why: "", open: false, times: 1 };
        const open = { why: "", open: true, times: 1 };
        expect("an answer come back asks the bell once, where it is newer than each weighed "
            + "on its row, the bell was not asked for that raising, the launcher was shut "
            + "and the window with his keys shows another, with a word of its session or "
            + "none; the window is looked at only then",
            [[true, shut, false, shows(false)], [false, shut, false, shows(false)],
                [true, shut, true, shows(false)], [true, open, false, shows(false)],
                [true, shut, false, shows(true)], [false, open, true, shows(true)],
                [true, null, false, shows(false)], [false, null, false, shows(true)]]
                .map(([newer, turn, rang, shown]) => WantTurns.weighed(newer, turn, rang, shown))
                .concat([looked]),
            ["bell", "older", "rang", "foot", "shown", "older", "bell", "older", 3]);
        // The file's names, read as it says them and no further.
        expect("the names kept are read as the file says them, each with a whole mark above "
            + "nothing, and none from a file that says anything else",
            [WantTurns.read('{"A b c":1,"D e f":3,"g":0,"h":"2","i":1.5,"j":-1}'),
                WantTurns.read(""), WantTurns.read("[1]"), WantTurns.read("null"),
                WantTurns.read('"A b c"')],
            [{ "A b c": 1, "D e f": 3 }, {}, {}, {}, {}]);
        // The journal's count, by which they are read from a desktop:
        // each heard, each bell rung or held, and each that rang for
        // nothing, an older one or one that waited beside another.
        const counts = [["bell", 1], ["older", 1], ["bell", 3], ["older", 2], ["foot", 1]]
            .reduce((so, [what, times]) => WantTurns.tallied(WantTurns.told(so), what, times),
                WantTurns.none());
        const bells = ["rung", "held", "locked", "stilled", "hushed", "called", ""]
            .reduce((so, bell) => WantTurns.belled(so, bell), counts);
        const noneLet = { gone: 0, kindless: 0, again: 0, stood: 0 };
        expect("the journal counts each answer turned back, those the bell rang for, those "
            + "it was held for and each that rang for nothing, being no newer than one "
            + "weighed on its row or waiting with another for one ask",
            [counts, bells, WantTurns.countsSaid(bells)],
            [Object.assign({ all: 5, rang: 0, held: 0, back: 5 }, noneLet),
                Object.assign({ all: 5, rang: 1, held: 5, back: 5 }, noneLet),
                "sessions: answers turned back: 5; rang: 1; held and spent: 5; "
                + "turned back again: 5; let go: 0; no kind: 0; let go again: 0; "
                + "let go before the shell began: 0"]);
        // An answer the agents daemon let go, as its record says it: told
        // by when he answered, a why and the why's kind in the daemon's
        // own word, never by the why's sentence.
        const aged = Object.assign(summed(started, other), asksFrom, {
            answeredAt: 1797420000000, answerRefusedBy: "aged",
            answerRefused: " your yes was more than twelve hours old,\n so it is asked again " });
        const letBy = by => Object.assign({}, aged, { answerRefusedBy: by });
        const agedWhy = "your yes was more than twelve hours old, so it is asked again";
        expect("an ask stands again for an answer the daemon let go where its record says "
            + "when he answered and why, of a kind that leaves it the ask he answered or "
            + "of none said; not one that changed, was raised anew or whose session "
            + "ended, one beside a first, or one that says no time or no why",
            [aged, letBy("node"), letBy(" turned "), letBy(undefined), letBy("a new word"),
                letBy(7), letBy("reworded"), letBy("raised"), letBy("ended"),
                Object.assign({}, aged, { beside: true }),
                Object.assign({}, aged, { answeredAt: undefined }),
                Object.assign({}, aged, { answeredAt: " " }),
                Object.assign({}, aged, { answeredAt: "2026-12-17T10:00:00Z" }),
                Object.assign({}, aged, { answerRefused: undefined }),
                Object.assign({}, aged, { answerRefused: "" }), undefined]
                .map(one => WantTurns.letGo(one)),
            [{ at: "1797420000000", why: agedWhy, by: "aged" },
                { at: "1797420000000", why: agedWhy, by: "node" },
                { at: "1797420000000", why: agedWhy, by: "turned" },
                { at: "1797420000000", why: agedWhy, by: "" },
                { at: "1797420000000", why: agedWhy, by: "" },
                { at: "1797420000000", why: agedWhy, by: "" }, null, null, null, null, null,
                null, { at: "2026-12-17T10:00:00Z", why: agedWhy, by: "aged" }, null,
                { at: "1797420000000", why: "", by: "aged" }, null]);
        const agedRow = `NW0KRT approval@kept ${asksFrom.since} 1797420000000`;
        expect("each answer come back is kept by its row and when he gave it, none where "
            + "either is not known, for a thing that stands for none or one that names no "
            + "want, and kept as weighed once",
            [WantTurns.letRow("nw0krt", aged), WantTurns.letRow("NW0KRT", letBy("raised")),
                WantTurns.letRow("a/b", aged), WantTurns.answerRow("A b c", gaveAt),
                WantTurns.answerRow("", gaveAt), WantTurns.answerRow("A b c", ""),
                WantTurns.weighedAt({ "A b c": 2 }, [agedRow, "", "A b c"]),
                WantTurns.weighedAt(undefined, [])],
            [agedRow, "", "", `A b c ${gaveAt}`, "", "", { "A b c": 1, [agedRow]: 1 }, {}]);
        // A second answer to one row, come back in its turn, is news
        // after a new act of his: it is told from one that comes late
        // by when he gave it, against those the file keeps on that row
        // alone, whichever told of each.
        const keptOn = { "A b c": 2, "A b c 1797420000000": 1, "A b c 1797420000005": 1,
            "A b cd 1797420000009": 1, "A b c 2026-12-16T10:00:00Z": 1,
            "answers let go are weighed": 1 };
        expect("an answer come back is newer than each one weighed on its row where he gave "
            + "it after them all, by the daemon's count or a written time; one given "
            + "before one of them, or at its moment, is not; one whose moment can't be "
            + "read, or that says none, is taken as newer; and a row that holds none, or "
            + "no file, holds none older",
            [WantTurns.answerNewer(keptOn, "A b c", "1797420000006"),
                WantTurns.answerNewer(keptOn, "A b c", 1797420000006),
                WantTurns.answerNewer(keptOn, "A b c", "2026-12-17T10:00:00.007Z"),
                WantTurns.answerNewer(keptOn, "A b c", "1797420000005"),
                WantTurns.answerNewer(keptOn, "A b c", "1797420000003"),
                WantTurns.answerNewer(keptOn, "A b c", "2026-12-16T09:59:59Z"),
                WantTurns.answerNewer(keptOn, "A b c", "some day"),
                WantTurns.answerNewer(keptOn, "A b c", ""),
                WantTurns.answerNewer(keptOn, "A b c", undefined),
                WantTurns.answerNewer(keptOn, "A b cd", "1797420000008"),
                WantTurns.answerNewer(keptOn, "D e f", "1"),
                WantTurns.answerNewer(undefined, "A b c", "1")],
            [true, true, true, false, false, false, true, true, true, false, true, true]);
        // The file says once a shell weighs them, so a later shell tells
        // one let go while none stood from those the first one found.
        const weighs = WantTurns.begunWith({ "A b c": 2 }, [agedRow, ""]);
        const letRows = Array.from({ length: 300 }, (_, at) => `G ${at}`)
            .reduce((rows, row) => WantTurns.weighedAt(rows, [row]), weighs);
        const keptOf = WantTurns.rowsKept(letRows, ["G 0"]);
        expect("the file says from the first shell that weighs answers let go that one "
            + "does, beside what stood then; a file that says nothing of it, or anything "
            + "else there, is of no such shell; and its word is kept, with what stands, "
            + "however many rows are let go",
            [weighs, WantTurns.begun(weighs), WantTurns.begun({ "A b c": 2 }),
                WantTurns.begun(undefined),
                WantTurns.begun({ "answers let go are weighed": 2 }),
                WantTurns.begun(WantTurns.read(JSON.stringify(weighs))),
                [Object.keys(keptOf).length, WantTurns.begun(keptOf), keptOf["G 0"],
                    keptOf["A b c"], keptOf["G 299"]],
                WantTurns.begun(WantTurns.rowsKept({}, []))],
            [{ "A b c": 2, [agedRow]: 1, "answers let go are weighed": 1 }, true, false,
                false, false, true, [258, true, 1, undefined, 1], false]);
        // One turning back told twice, by its session's word and by the
        // daemon's letting go, is one: the second to come meets the first.
        const wordWaits = WantTurns.paired({ "D e f": -1 }, "A b c", 1);
        expect("a telling of a turning back waits for its other by its row, a word for the "
            + "daemon's and the daemon's for a word; the other meets it and none waits "
            + "after; two of a kind wait as two; and no row holds none",
            [wordWaits, WantTurns.paired(wordWaits.pairs, "A b c", -1),
                WantTurns.paired(wordWaits.pairs, "A b c", 1),
                WantTurns.paired(wordWaits.pairs, "D e f", 1),
                WantTurns.paired(wordWaits.pairs, "D e f", -1),
                WantTurns.paired(undefined, "", 1), WantTurns.paired(undefined, "A b c", -1)],
            [{ met: false, pairs: { "D e f": -1, "A b c": 1 } },
                { met: true, pairs: { "D e f": -1 } },
                { met: false, pairs: { "D e f": -1, "A b c": 2 } },
                { met: true, pairs: { "A b c": 1 } },
                { met: false, pairs: { "A b c": 1, "D e f": -2 } },
                { met: false, pairs: {} }, { met: false, pairs: { "A b c": -1 } }]);
        const letCounts = [["bell", "aged"], ["older", "node"], ["shown", ""],
            ["paired", "turned"], ["rang", "turned"]]
            .reduce((so, [what, by]) => WantTurns.letTallied(so, what, by), WantTurns.none());
        expect("the journal counts each answer let go that no word of its session told "
            + "before, those of no kind, those no newer than one weighed on their row "
            + "and those that stood so as the shell began",
            [letCounts, WantTurns.stoodSo(letCounts, 2), WantTurns.stoodSo(letCounts, 0)
                === letCounts, WantTurns.countsSaid(WantTurns.stoodSo(letCounts, 2))],
            [{ all: 0, rang: 0, held: 0, back: 0, gone: 4, kindless: 1, again: 1, stood: 0 },
                { all: 0, rang: 0, held: 0, back: 0, gone: 4, kindless: 1, again: 1, stood: 2 },
                true, "sessions: answers turned back: 0; rang: 0; held and spent: 0; "
                + "turned back again: 0; let go: 4; no kind: 1; let go again: 1; "
                + "let go before the shell began: 2"]);
        const letOf = (what, by) => WantTurns.letSaid("NW0KRT",
            Object.assign(letBy(by), { wants: "approval" }), 80, what);
        const letLine = by => `sessions: an answer of his to NW0KRT (approval) was let go `
            + `by the agents daemon (${by}): `;
        expect("the journal says what came of each answer let go, by its session, the kind "
            + "of its ask and the kind of its why as the daemon words it, a kind that is "
            + "none of the daemon's said as none",
            [letOf("bell", "aged"), letOf("older", "node"),
                letOf("shown", undefined), letOf("paired", "turned"),
                letOf("no such", "a new\nword"),
                WantTurns.weighedSaid("NW0KRT", { wants: "approval" }, 80, "paired")],
            [`${letLine("aged")}its ask stands again, so the want bell is asked for it once`,
                `${letLine("node")}it is an older answer than one to that ask already come `
                + "back, so no want bell is asked",
                `${letLine("no kind")}the window with his keys shows it, so no want bell is `
                + "asked",
                `${letLine("turned")}its session's own word of it came before, so nothing `
                + "more is asked",
                `${letLine("no kind")}its ask stands again, so the want bell is asked for it `
                + "once",
                "sessions: an answer of his to NW0KRT (approval) was turned back by its "
                + "session: the agents daemon, letting it go, said so before, so nothing "
                + "more is asked"]);
        const turnedOf = what => WantTurns.weighedSaid("NW0KRT",
            { wants: "approval" }, 80, what);
        const turnedSaid = "sessions: an answer of his to NW0KRT (approval) was turned back "
            + "by its session: ";
        expect("the journal says what came of each answer turned back, by its session and "
            + "the kind of its ask, outside words kept in the line",
            [turnedOf("bell"), turnedOf("older"), turnedOf("rang"), turnedOf("foot"),
                turnedOf("shown"), turnedOf("no such"),
                WantTurns.weighedSaid(outside, { wants: outside }, 80, "bell").includes("\n"),
                WantTurns.weighedSaid("NW0KRT", {}, 80, "shown")],
            [`${turnedSaid}its ask stands again, so the want bell is asked for it once`,
                `${turnedSaid}it is an older answer than one to that ask already come back, `
                + "so no want bell is asked",
                `${turnedSaid}its ask, raised anew, came to the want bell by itself, so no `
                + "second is asked",
                `${turnedSaid}the launcher, open then, said so at its foot, so no want bell `
                + "is asked",
                `${turnedSaid}the window with his keys shows it, so no want bell is asked`,
                `${turnedSaid}its ask stands again, so the want bell is asked for it once`,
                false, "sessions: an answer of his to NW0KRT (a want) was turned back by its "
                + "session: the window with his keys shows it, so no want bell is asked"]);
        // Its notice, in the shell's words, with the why its session
        // gave whole and as it said it: a why is a session's words, so
        // nothing in one is read as a pattern.
        const backWords = { askBack: "back \u00b7 it took nothing of your answer",
            askBackBecause: "back \u00b7 it took nothing of your answer: {why}" };
        expect("the notice of an ask back for an answer turned back says so, with the why "
            + "its session gave where it gave one, whole, and nothing where the shell has "
            + "no words for it",
            [WantTurns.cardSaid(backWords, ""), WantTurns.cardSaid(backWords, " it moved "),
                WantTurns.cardSaid(backWords, "cost $& and $1 {why}"),
                WantTurns.cardSaid(backWords, undefined), WantTurns.cardSaid({}, "it moved"),
                WantTurns.cardSaid(undefined, "")],
            ["back \u00b7 it took nothing of your answer",
                "back \u00b7 it took nothing of your answer: it moved",
                "back \u00b7 it took nothing of your answer: cost $& and $1 {why}",
                "back \u00b7 it took nothing of your answer", "", ""]);
        const letWords = { askLetGo: "back \u00b7 your answer could not be given",
            askLetGoBecause: "back \u00b7 your answer could not be given: {why}" };
        expect("the notice of an ask back for an answer the daemon let go says so, with "
            + "the why the daemon gave, whole, and nothing where the shell has no words",
            [WantTurns.letCardSaid(letWords, agedWhy), WantTurns.letCardSaid(letWords, " "),
                WantTurns.letCardSaid(letWords, "cost $& {why}"),
                WantTurns.letCardSaid({}, agedWhy), WantTurns.letCardSaid(undefined, undefined)],
            [`back \u00b7 your answer could not be given: ${agedWhy}`,
                "back \u00b7 your answer could not be given",
                "back \u00b7 your answer could not be given: cost $& {why}", "", ""]);
        // What is kept of asks no record asks now is bounded, the
        // newest staying, and what one asks now is kept whatever its
        // age and put last: an ask whose record leaves for a moment,
        // as a presence replaced by rename does, is then the newest
        // of what is gone and the last let go, however long it stood.
        // With nothing asked at all nothing is let go, and what is
        // kept is handed back as it is: a whole answer with no want in
        // it read every ask standing as gone at once, the oldest of
        // many let go and rung for again as the records came back
        // (HBZALA's reading, 2026-12-12). A kept name alike a member
        // every object has is no name that stands.
        const fiveKept = { a: 1, b: 2, c: 3, d: 4, e: 5 };
        const noneAsked = WantRaisings.wantsKept(fiveKept, [], 2);
        expect("of what is kept of asks gone the newest few stay, with whatever stands now, "
            + "what stood last is the newest of them, and nothing goes while nothing is asked",
            [WantRaisings.wantsKept(fiveKept, ["a", "x"], 2),
                Object.keys(WantRaisings.wantsKept(
                    WantRaisings.wantsKept(fiveKept, ["a"], 4), ["x"], 4)),
                Object.keys(WantRaisings.wantsKept(fiveKept, ["x"], 4)),
                WantRaisings.wantsKept(undefined, ["a"], 2),
                WantRaisings.wantsKept({ toString: 1, e: 5 }, ["e"], 0),
                noneAsked === fiveKept, WantRaisings.wantsKept(undefined, [], 2)],
            [{ d: 4, e: 5, a: 1 }, ["c", "d", "e", "a"], ["b", "c", "d", "e"], {}, { e: 5 },
                true, {}]);
        expect("what stands now is each thing's name, its raising and its want, counted "
            + "or not",
            [WantRaisings.wantNames("live01", Object.assign({ known: "LIVE01 a" },
                piled("approval@pile", 9))),
                WantRaisings.wantNames("LIVE01", Object.assign({ known: "LIVE01 q" },
                    answerless("question", stamp))),
                WantRaisings.wantNames("LIVE01", {})],
            [["LIVE01 a", "LIVE01 approval@pile raised:9", "LIVE01 approval@pile"],
                ["LIVE01 q", `LIVE01 question@${stamp}`], []]);
        // The line for an ask he put off is said once by its name and
        // its raising, and never for one that rang. One held to be an
        // ask he put off under another name says it for a few names of
        // that ask and no more, the last of them saying it is the
        // last: a session naming its ask anew at each making left a
        // line for every one, with nothing to end it, and the lines
        // stopping read as the asks stopping (two councils,
        // 2026-12-12).
        const hushedAsk = (known, raised) => Object.assign({ address: "live01", known: known },
            raised === null ? { answers: null } : piled("approval@pile", raised));
        const hushedOnce = WantRaisings.wantHushed(undefined, hushedAsk("LIVE01 a", 9),
            "LIVE01 a", false);
        expect("an ask he put off says its line once by its name and its raising, and none "
            + "where it rang",
            [hushedOnce, WantRaisings.wantHushed(hushedOnce.kept, hushedAsk("LIVE01 b", 9),
                "LIVE01 a", false).says,
                WantRaisings.wantHushed(hushedOnce.kept, hushedAsk("LIVE01 a", 10), "LIVE01 a",
                    false).says,
                WantRaisings.wantHushed(undefined, hushedAsk("LIVE01 a", 9), "LIVE01 a", true)],
            [{ kept: { "LIVE01 a": true, "LIVE01 approval@pile raised:9": true }, says: true,
                last: false },
                false, false,
                { kept: { "LIVE01 a": true, "LIVE01 approval@pile raised:9": true },
                    says: false, last: false }]);
        // The names one ask he put off comes back under, each said in
        // its turn: what each said, which said it was the last, and
        // what was kept at the end. `asked` makes the ask of each turn.
        const heldAs = (turns, asked) => turns.reduce((was, at) => {
            const next = WantRaisings.wantHushed(was.kept, asked(at), "LIVE01 q-0", false);
            return { kept: next.kept, said: was.said.concat([next.says]),
                last: was.last.concat([next.last]) };
        }, { kept: {}, said: [], last: [] });
        const hushedAnew = heldAs([1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            at => hushedAsk(`LIVE01 q-${at}`, null));
        expect("one that counts no raising, held to be an ask he put off under another "
            + "name, says the line for eight names of that ask and no more, the eighth "
            + "alone saying it is the last; under its own name, or held to be none, it "
            + "says it once",
            [hushedAnew.said, hushedAnew.last.indexOf(true), hushedAnew.last.lastIndexOf(true),
                hushedAnew.kept["\nLIVE01 q-0"],
                WantRaisings.wantHushed({}, hushedAsk("LIVE01 q-0", null), "LIVE01 q-0",
                    false).says,
                WantRaisings.wantHushed({ "LIVE01 q-0": true }, hushedAsk("LIVE01 q-0", null),
                    "LIVE01 q-0", false).says,
                WantRaisings.wantHushed(hushedAnew.kept, hushedAsk("LIVE01 q-11", null), "",
                    false).says],
            [[true, true, true, true, true, true, true, true, false, false], 7, 7, 8, true,
                false, true]);
        // Held under another name, a name said says nothing again and
        // spends none of the few, nor does one that rang. And the few
        // are for asks that count a raising too: one raised anew with
        // a higher count at each making, which the daemon sums as the
        // ask it was, said its line every time with nothing to end it
        // (a council, 2026-12-12). The same raising under a new name
        // is the ask already said, and spends none.
        const saidTwice = WantRaisings.wantHushed(WantRaisings.wantHushed({},
            hushedAsk("LIVE01 q-3", null), "LIVE01 q-0", false).kept,
            hushedAsk("LIVE01 q-3", null), "LIVE01 q-0", false);
        const counted = heldAs([1, 2, 3, 4, 5, 6, 7, 8, 9],
            at => hushedAsk(`LIVE01 c-${at}`, at));
        const renamedRaising = heldAs([1, 2], at => hushedAsk(`LIVE01 c-${at}`, 1));
        expect("held under another name, a name said twice says its line once and counts "
            + "once, one that rang says none and counts nothing, asks that count a raising "
            + "say theirs for eight raisings and no more, the eighth saying it is the last, "
            + "and one raising under two names says it once and counts once",
            [saidTwice.says, saidTwice.kept[WantRaisings.wantCount("LIVE01 q-0")],
                WantRaisings.wantHushed({}, hushedAsk("LIVE01 q-3", null), "LIVE01 q-0", true),
                counted.said, counted.last.indexOf(true),
                counted.kept[WantRaisings.wantCount("LIVE01 q-0")],
                renamedRaising.said, renamedRaising.kept[WantRaisings.wantCount("LIVE01 q-0")]],
            [false, 1, { kept: { "LIVE01 q-3": true }, says: false, last: false },
                [true, true, true, true, true, true, true, true, false], 7, 8,
                [true, false], 1]);
        // The count stands as long as its ask is put off: no record
        // names it, so it read as gone from its making and was let go
        // under the very names it counted, and the line began again
        // (a council, 2026-12-12). Three hundred names of one ask, each
        // let go as the next is served, say the line for eight.
        const renamed = Array.from({ length: 300 }, (_, at) => `LIVE01 q-${at + 1}`)
            .reduce((was, known) => {
                const next = WantRaisings.wantHushed(was.kept, hushedAsk(known, null),
                    "LIVE01 q-0", false);
                return { said: was.said + (next.says ? 1 : 0),
                    kept: WantRaisings.wantLinesKept(next.kept, [known], ["LIVE01 q-0"], 2) };
            }, { kept: {}, said: 0 });
        expect("the count of an ask still put off stands through every name let go, so "
            + "three hundred names of it say the line for eight; with nothing asked "
            + "nothing is let go, and the count of one no longer put off goes as a name does",
            [renamed.said, renamed.kept,
                WantRaisings.wantLinesKept(renamed.kept, [], ["LIVE01 q-0"], 0)
                    === renamed.kept,
                WantRaisings.wantLinesKept(renamed.kept, ["LIVE01 q-300"], [], 0)],
            [8, { "LIVE01 q-298": true, "LIVE01 q-299": true, "\nLIVE01 q-0": 8,
                "LIVE01 q-300": true }, true, { "LIVE01 q-300": true }]);
        expect("an ask is from beneath only where one raised after it went by the bell, of "
            + "its session's want",
            [["LIVE01", "approval@pile", 8], ["live01", "approval@pile", 8],
                ["OTHER1", "approval@pile", 8], ["LIVE01", "approval@pile", 9],
                ["LIVE01", "approval@pile", 10], ["LIVE01", "approval@pile", null],
                ["LIVE01", "question@one", 2], ["LIVE01", "approval@else", 2]]
                .map(([address, want, raised]) =>
                    WantRaisings.wantBeneath(belled, address, piled(want, raised)))
                .concat([WantRaisings.wantBeneath(undefined, "LIVE01",
                    piled("approval@pile", 8))]),
            [true, true, false, false, false, false, true, false, false]);
        expect("an ask is raised over one heard only where a lower raising was the first "
            + "heard of its session's want",
            [["LIVE01", "approval@pile", 10], ["live01", "approval@pile", 10],
                ["LIVE01", "approval@pile", 9], ["LIVE01", "approval@pile", 7],
                ["LIVE01", "approval@pile", 6], ["LIVE01", "approval@pile", 5],
                ["LIVE01", "approval@pile", null], ["OTHER1", "approval@pile", 10],
                ["LIVE01", "approval@else", 10]]
                .map(([address, want, raised]) =>
                    WantRaisings.wantOver(raisings, address, piled(want, raised)))
                .concat([WantRaisings.wantOver(undefined, "LIVE01",
                    piled("approval@pile", 10)),
                    WantRaisings.wantOver(raisings, "LIVE01", { answers: null })]),
            [true, true, true, true, false, false, false, false, false, false, false]);
        // He's marked away only by the word "away" on this machine's own
        // record, which the node says as here or the shell knows by name:
        // another machine's mark, a word the node doesn't say, a record
        // with no mark, one that isn't a record, or no record is him here.
        const mark = word => ({ mark: word, written: 1796879175938 });
        const marked = (records, machine) => SessionLines.markedAway(records, machine);
        expect("only this machine's own record marked away says Joel is away",
            [marked([{ name: "dory", here: true, here_mark: mark("away") }], ""),
                marked([{ name: "dory", here_mark: mark("away") }], "dory"),
                marked([{ name: "reef", here_mark: mark("here") },
                    { name: "dory", here: true, here_mark: mark("away") }], "dory"),
                marked([{ name: "dory", here: true, here_mark: mark("here") }], "dory"),
                marked([{ name: "reef", here_mark: mark("away") },
                    { name: "dory", here: true, here_mark: mark("here") }], "dory"),
                marked([{ name: "reef", here_mark: mark("away") }], "dory"),
                marked([{ name: "", here_mark: mark("away") }], ""),
                marked([{ name: "dory", here: "true", here_mark: mark("away") }], ""),
                marked([{ name: "dory", here: true }], "dory"),
                marked([{ name: "dory", here: true, here_mark: null }], "dory"),
                marked([{ name: "dory", here: true, here_mark: "away" }], "dory"),
                marked([{ name: "dory", here: true, here_mark: mark("Away") }], "dory"),
                marked([{ name: "dory", here: true, here_mark: mark("gone") }], "dory"),
                marked([null, undefined, "dory", 7], "dory"),
                marked([], "dory")],
            [true, true, true, false, false, false, false, false, false, false, false, false,
                false, false, false]);
        // Since when is when that mark's word was said, as the node carries
        // it, and nothing where no mark says him away or its time is none:
        // the margin says it, and never a day in 1970: a time before 2020
        // is none, as one carried in seconds is, or a file's time set back
        // to nought and a little. A time that's no number is none, though
        // it compares as one: digits in a string and a truth are both past
        // nought, and a number past every number is one JSON can say. The
        // floor refuses those two by itself now, so a string of digits
        // past it is what holds that only a number is a time (a council,
        // 2026-12-12).
        const since = (records, machine) => SessionLines.markedSince(records, machine);
        const dory = written => ({ name: "dory", here: true,
            here_mark: { mark: "away", written } });
        expect("he's marked away since the mark that says so was written, or since nothing",
            [since([{ name: "dory", here: true, here_mark: mark("away") }], ""),
                since([{ name: "reef", here_mark: mark("away") }, dory(1700000000000)], "dory"),
                since([{ name: "dory", here: true, here_mark: mark("here") }], "dory"),
                since([{ name: "reef", here_mark: mark("away") }], "dory"),
                since([dory(undefined)], "dory"), since([dory("soon")], "dory"),
                since([dory(-1)], "dory"), since([dory(0)], "dory"), since([], "dory"),
                since([dory("7")], "dory"), since([dory(true)], "dory"),
                since([dory(7)], "dory"), since([dory(1796879175)], "dory"),
                since([dory(1577836799999)], "dory"), since([dory(1577836800000)], "dory"),
                since([dory(Infinity)], "dory"), since([dory("1796879175938")], "dory")],
            [1796879175938, 1700000000000, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1577836800000, 0,
                0]);
        // The bell rings unless he's marked away, his screen is locked or
        // the shell itself says his keys an hour still: the mark's word
        // first where several do, then the lock's, which is certain where
        // still keys are a reading.
        // Held notices outrank both and say so in their own word, since a
        // bell they hushed with nothing said read as a ring lost; with no
        // sound set it's neither rung nor said held, so a line never says
        // a bell held that was never going to ring.
        expect("the want bell is rung, hushed, held while he's away, or never due",
            [SessionLines.wantBell("bell.oga", false, false),
                SessionLines.wantBell("bell.oga", false, true),
                SessionLines.wantBell("bell.oga", true, false),
                SessionLines.wantBell("bell.oga", true, true),
                SessionLines.wantBell("", false, false),
                SessionLines.wantBell("", false, true),
                SessionLines.wantBell("bell.oga", false, false, ""),
                SessionLines.wantBell("bell.oga", false, false, "still"),
                SessionLines.wantBell("bell.oga", false, true, "still"),
                SessionLines.wantBell("bell.oga", true, false, "still"),
                SessionLines.wantBell("", false, false, "still")],
            ["rung", "held", "hushed", "hushed", "", "", "rung", "stilled", "held", "hushed",
                ""]);
        expect("nor is one hushed where no sound is set, whatever else holds",
            [SessionLines.wantBell("", true, false),
                SessionLines.wantBell("", true, true, "still")],
            ["", ""]);
        // His screen locked holds it too (Joel, 2026-12-11: "my machine
        // being locked would be another example"), said in its own word
        // under his mark's and the held notices', and over still keys.
        expect("the want bell is held while his screen is locked, said as the lock's",
            [SessionLines.wantBell("bell.oga", false, false, "locked"),
                SessionLines.wantBell("bell.oga", false, true, "locked"),
                SessionLines.wantBell("bell.oga", true, false, "locked"),
                SessionLines.wantBell("", false, false, "locked"),
                SessionLines.shellSays(true, false), SessionLines.shellSays(true, true),
                SessionLines.shellSays(false, true), SessionLines.shellSays(false, false)],
            ["locked", "held", "hushed", "", "locked", "locked", "still", ""]);
        // A call holds one free to ring (Joel, 2026-12-15: "silence the
        // bell in calls for sure"), by the calls program's end: 0 says one
        // is on and nothing else does, so a program that couldn't tell, ran
        // into a signal, couldn't be run or never answered rings, each
        // behind a line of its own. What holds a bell already keeps its own
        // word whatever the program says, and no sound stays none.
        expect("the want bell free to ring is held by a call, and by nothing short of one",
            [0, 1, 69, -1, null, undefined].map(ended =>
                WantRaisings.wantBellInCall("rung", ended)).concat(
                ["held", "hushed", "locked", "stilled", ""].map(bell =>
                    WantRaisings.wantBellInCall(bell, 0))),
            ["called", "rung", "rung", "rung", "rung", "rung", "held", "hushed", "locked",
                "stilled", ""]);
        const untold = "sessions: the calls program didn't say whether a call is on, since ";
        const asNone = ", so a sound is made as with none on";
        expect("a calls program that didn't say is said, with why, and one that said is not",
            [0, 1, 69, 2, -1, null, undefined].map(ended => WantRaisings.callUntold(ended)),
            ["", "", `${untold}it ended with status 69${asNone}`,
                `${untold}it ended with status 2${asNone}`,
                `${untold}a signal ended it${asNone}`, `${untold}it couldn't be run${asNone}`,
                `${untold}it gave no answer in time${asNone}`]);
        expect("a sound held by a call says so, the bell's and an answer's",
            [SessionLines.heldSince("called"),
                SessionLines.wantSounded("called", "a/b", { kind: "ask" }, 80),
                SessionLines.wantSounded("called", "a/b", { kind: "question", answer: true },
                    80)],
            ["since a call is on",
                "sessions: held the want bell for \"a/b\" (ask), since a call is on",
                "sessions: held the answer's sound for \"a/b\", since a call is on"]);
        // An answer he didn't wait for makes its own sound, only where the
        // harness marks it exactly so, and the journal says it apart, so
        // the two sounds can be counted.
        const set = { wants: "bell.oga", answered: "answer.oga" };
        const reply = { kind: "question", answer: true };
        const sinceAway = ", since his desktop marks him away";
        const sinceStill = ", since his desktop's keys have been still";
        const sinceQuiet = ", since notices are held";
        const sinceLocked = ", since his screen is locked";
        expect("an answer he didn't wait for makes its own sound, said apart",
            [SessionLines.wantSound(reply, set),
                SessionLines.wantSound({ kind: "question" }, set),
                SessionLines.wantSound({ kind: "question", answer: "true" }, set),
                SessionLines.wantSound(undefined, set),
                SessionLines.wantSound(reply, { wants: "bell.oga" }),
                SessionLines.wantSounded("rung", "a/b", reply, 80),
                SessionLines.wantSounded("held", "a/b", reply, 80),
                SessionLines.wantSounded("rung", "a/b", { kind: "ask" }, 80),
                SessionLines.wantSounded("held", "a/b", undefined, 80),
                SessionLines.wantSounded("stilled", "a/b", reply, 80),
                SessionLines.wantSounded("stilled", "a/b", { kind: "ask" }, 80),
                SessionLines.wantSounded("hushed", "a/b", reply, 80),
                SessionLines.wantSounded("hushed", "a/b", { kind: "ask" }, 80),
                SessionLines.wantSounded("locked", "a/b", reply, 80),
                SessionLines.wantSounded("locked", "a/b", { kind: "ask" }, 80),
                SessionLines.wantSounded("", "a/b", reply, 80)],
            ["answer.oga", "bell.oga", "bell.oga", "bell.oga", "",
                "sessions: sounded an answer for \"a/b\", in the want bell's place",
                `sessions: held the answer's sound for "a/b"${sinceAway}`,
                "sessions: rang the want bell for \"a/b\" (ask)",
                `sessions: held the want bell for "a/b" (a want)${sinceAway}`,
                `sessions: held the answer's sound for "a/b"${sinceStill}`,
                `sessions: held the want bell for "a/b" (ask)${sinceStill}`,
                `sessions: held the answer's sound for "a/b"${sinceQuiet}`,
                `sessions: held the want bell for "a/b" (ask)${sinceQuiet}`,
                `sessions: held the answer's sound for "a/b"${sinceLocked}`,
                `sessions: held the want bell for "a/b" (ask)${sinceLocked}`,
                ""]);
        // And on a question alone: any other kind that carries the mark,
        // or none, rings as an ask does.
        expect("an answer's mark is believed on a question alone",
            ["approval", "action", "blocked", undefined].map(kind =>
                SessionLines.wantSound({ kind: kind, answer: true }, set)),
            ["bell.oga", "bell.oga", "bell.oga", "bell.oga"]);
        // Its mark is believed only of the want that rang, by its stamp:
        // the presence's own where they agree, and its mark put out
        // where they differ or it says no stamp, the rest as it was.
        const stamped = Object.assign({ since: "2026-12-11T04:00:00.000Z" }, reply);
        expect("an answer's mark is believed only of the want that rang",
            [SessionLines.wantRung(stamped, stamped.since) === stamped,
                SessionLines.wantRung(stamped, "2026-12-11T04:00:01.000Z"),
                SessionLines.wantSound(SessionLines.wantRung(reply, stamped.since), set),
                SessionLines.wantRung(undefined, stamped.since) === undefined],
            [true, { since: stamped.since, kind: "question", answer: false }, "bell.oga", true]);
        // What the presence says of one thing a session asks: of the first,
        // what it leads with where that bears the thing's stamp; of one
        // beside it, the one it lists as his with that stamp and kind; and
        // the thing's own kind and stamp alone where the presence says no
        // such, so the bell's line names the thing rung for, never the
        // first's kind nor no kind at all. The daemon's record rang with
        // the presence read here a pace behind it, and the line said
        // "(a want)" for a question (his desktop, 18 of 443 ring lines
        // from 4 to 12 December).
        const look = { beside: true, wants: "approval", since: "2026-12-12T01:26:11.000Z" };
        const listed = { kind: "approval", since: look.since, said: "Look: The tide table",
            forPerson: true };
        const presence = { wants: stamped, wanting: [stamped,
            { kind: "approval", since: stamped.since },
            { kind: "question", since: look.since, forPerson: true },
            { kind: "approval", since: look.since, answer: true }, listed] };
        const ahead = { wants: "approval", since: look.since };
        expect("what a presence a pace behind says of the first isn't taken for it",
            [SessionLines.wantStood(presence, ahead),
                SessionLines.wantStood({ wants: { kind: "question" } }, ahead),
                SessionLines.wantStood(undefined, ahead),
                SessionLines.wantStood(presence, { since: look.since }) === stamped,
                SessionLines.wantSounded("rung", "a/b", SessionLines.wantRung(
                    SessionLines.wantStood(undefined, ahead), ahead.since), 80)],
            [{ kind: "approval", since: look.since }, { kind: "approval", since: look.since },
                { kind: "approval", since: look.since }, true,
                "sessions: rang the want bell for \"a/b\" (approval)"]);
        expect("what a presence says of a thing asked is said of that very thing",
            [SessionLines.wantStood(presence, { wants: "question", since: stamped.since })
                === stamped,
                SessionLines.wantStood(presence, look) === listed,
                SessionLines.wantStood({ wants: stamped }, look),
                SessionLines.wantStood({ wants: stamped, wanting: "look" }, look),
                SessionLines.wantStood(undefined, look),
                SessionLines.wantStood(undefined, {}) === undefined,
                SessionLines.wantSounded("rung", "a/b", SessionLines.wantRung(
                    SessionLines.wantStood({ wants: stamped }, look), look.since), 80)],
            [true, true, { kind: "approval", since: look.since },
                { kind: "approval", since: look.since },
                { kind: "approval", since: look.since }, true,
                "sessions: rang the want bell for \"a/b\" (approval)"]);
        // Every address is said, twenty to a line, so none past the
        // twentieth is only a count; one line says no part.
        const offLine = "sessions: left off what waits on Joel, out of his reach: ";
        const backLine = "sessions: no longer left off what waits on Joel: ";
        expect("and says every address left off or back, twenty to a line",
            [SessionLines.leftOff(addresses, 80), SessionLines.noLongerLeftOff(addresses, 80),
                SessionLines.leftOff(addresses.slice(0, 20), 80),
                SessionLines.noLongerLeftOff(addresses.slice(0, 21), 80),
                SessionLines.leftOff([], 80)],
            [[`${offLine}${addresses.slice(0, 20).join(" ")} (1 of 2)`,
                `${offLine}${addresses.slice(20).join(" ")} (2 of 2)`],
                [`${backLine}${addresses.slice(0, 20).join(" ")} (1 of 2)`,
                    `${backLine}${addresses.slice(20).join(" ")} (2 of 2)`],
                [`${offLine}${addresses.slice(0, 20).join(" ")}`],
                [`${backLine}${addresses.slice(0, 20).join(" ")} (1 of 2)`,
                    `${backLine}s-20 (2 of 2)`], []]);
        // The watch of the asks he answered, refused: said for a refusal alone, the
        // daemon's words quoted and kept on the line, its code where it gives none.
        const unwatched = "sessions: the agents daemon refused the watch of the asks it holds "
            + "an answer to, so until a daemon that serves it starts, an ask the person "
            + "answered may wait on them again while its session has yet to take the answer: ";
        const refusing = error => WantTurns.answersHeldUnwatched({ id: "all", error }, 80);
        expect("a refused watch of the asks he answered is said, and no other telling",
            [refusing({ code: "unknown-kind", message: outside }),
                refusing({ code: "unknown-kind" }), refusing(null), refusing(undefined),
                WantTurns.answersHeldUnwatched({ id: "hello" }, 80),
                WantTurns.answersHeldUnwatched({ id: "all", records: [] }, 80),
                WantTurns.answersHeldUnwatched({ id: 7, error: { code: "no" } }, 80),
                WantTurns.answersHeldUnwatched(null, 80)],
            [`${unwatched}${heldWord}`, `${unwatched}"unknown-kind"`, "", "", "", "", "", ""]);
        expect("a plain id is said bare up to shown, and cut past it",
            [Viewers.idSaid("a".repeat(80), 80), Viewers.idSaid("a".repeat(81), 80)],
            ["a".repeat(80), `"${"a".repeat(20)}"..."${"a".repeat(57)}"`]);
        expect("a shown too small for a tail keeps none, and stays bounded",
            [Viewers.wordsSaid("abcdefgh", 4), Viewers.wordsSaid("abcdefgh", 3),
                Viewers.wordsSaid("abcdefgh", 0)],
            ["\"a\"...\"\"", "\"\"...\"\"", "\"\"...\"\""]);
        expect("a boolean id is none of a hand-over's, so it's left out",
            [Viewers.handedId(true), Reopening.plainId(Viewers.handedId(true))], [true, false]);
        // A viewer's name is its session's id after the mark, and only one
        // whole is taken from outside, so none says more than it carries.
        expect("a viewer's name is had only whole",
            [Viewers.viewerNamed("s-a"), Viewers.viewerNamed("-flag"), Viewers.viewerNamed(7),
                Viewers.aViewersName("pi-hosted.s-a"),
                Viewers.aViewersName("pi-hosted.x\nsessions: forged"),
                Viewers.aViewersName("pi-hosted.a.b"), Viewers.aViewersName("pi-hosted."),
                Viewers.aViewersName("pi-hosted.-x"), Viewers.aViewersName("harbour:JOIN"),
                Viewers.aViewersName(thrower)],
            ["pi-hosted.s-a", "", "", true, false, false, false, false, false, false]);
        expect("and outside words handed on are text, or their JSON",
            [Viewers.asText("s;worded"), Viewers.asText(thrower), Viewers.asText(7)],
            ["s;worded", "{\"toString\":0}", "7"]);
        // The marks themselves take an id of any name, whatever a way in
        // asks of one before it words it: marked again, handed back and
        // kept past another's going.
        const dunder = Reopening.handingBack({ begun: {}, handedBack: {} }, "__proto__", 1000,
            2500);
        expect("one named __proto__ is marked and handed back as any other",
            [Reopening.begunLately(dunder.begun, "__proto__", 2600),
                Reopening.givenBack(dunder, "__proto__"),
                Reopening.begunLately(Reopening.without(Reopening.handingBack(dunder, "s-a",
                    1000, 2500).begun, ["s-a"]), "__proto__", 2600)],
            [true, true, true]);
        // The decider hands back only the mark its ask set: still standing,
        // that one; gone as its host's pi closed, a fresh one, so a second
        // hand-over is still left alone; replaced by a begin since, none.
        expect("a give-back hands the walk the mark its ask set",
            Reopening.handingBack({ begun: begunOnes, handedBack: {} }, "s-a", 1000, 2500),
            { begun: begunOnes, handedBack: { "s-a": 1000 } });
        expect("one whose mark went is marked again and handed that",
            Reopening.handingBack({ begun: { "s-b": 2000 }, handedBack: {} }, "s-a", 1000, 2500),
            { begun: { "s-b": 2000, "s-a": 2500 }, handedBack: { "s-a": 2500 } });
        expect("one marked again by a begin since is handed nothing",
            Reopening.handingBack({ begun: { "s-a": 1800 }, handedBack: { "s-a": 900 } }, "s-a",
                1000, 2500), { begun: { "s-a": 1800 }, handedBack: {} });
        expect("an older decider settling after a newer one leaves the newer give-back",
            Reopening.handingBack({ begun: { "s-a": 1800 }, handedBack: { "s-a": 1800 } },
                "s-a", 1000, 2500), { begun: { "s-a": 1800 }, handedBack: { "s-a": 1800 } });
        // The walk passing one by, its pi running here, lets go only the
        // mark its give-back handed it: one a begin since set is opening
        // that session, and one never given back is another ask's.
        expect("a pass-by lets go the mark its give-back handed the walk",
            Reopening.passedBy({ begun: { "s-a": 2500, "s-b": 2000 },
                handedBack: { "s-a": 2500 } }, "s-a"), { "s-b": 2000 });
        expect("and leaves one a begin since set",
            Reopening.passedBy({ begun: { "s-a": 1800 }, handedBack: { "s-a": 900 } }, "s-a"),
            { "s-a": 1800 });
        expect("and one never given back, the same object",
            Reopening.passedBy({ begun: begunOnes, handedBack: {} }, "s-a") === begunOnes, true);

        // Reopen Them All begins the next session only while the machine has
        // room for it, as the machine queue judges it, so eighty sessions
        // never start into a machine already short of memory or disk.
        const queue = (over, io, heartbeat) => JSON.stringify({ v: 1,
            heartbeat: heartbeat ?? 5000,
            machine: { over, pressure: { cpu: 30, memory: 2, io } } });
        expect("room: the next begins", Reopening.mayBegin(queue([], 10), 5010), true);
        expect("memory over: it waits", Reopening.mayBegin(queue(["memory"], 10), 5010), false);
        expect("processors over: it waits", Reopening.mayBegin(queue(["cpu"], 10), 5010), false);
        expect("the disk stalling: it waits", Reopening.mayBegin(queue([], 60), 5010), false);
        // A queue that isn't heard from says nothing of the machine, so it
        // never holds a reopening for good.
        expect("a queue gone quiet holds nothing",
            Reopening.mayBegin(queue(["memory"], 90, 5000), 5000 + 121), true);
        expect("no queue holds nothing",
            [Reopening.mayBegin("", 5010), Reopening.mayBegin("{", 5010)], [true, true]);

        // Thirty reopened at once each open as before, but are told to
        // carry on only as the uplink has room, since a session told to
        // carry on is what sends: on 2026-11-14 seventy-two told at once
        // filled the home line's upload for a quarter of an hour.
        {
        const thirty = Array.from({ length: 30 }, (_, at) => ({ id: `01-${at}`,
            address: `S${at}`, carried: at === 20 ? { from: "far", at: "1" } : undefined,
            leads: at === 25 }));
        const sending = (mbit, heartbeat) => JSON.stringify({ v: 1, heartbeat: heartbeat ?? 5000,
            machine: { over: [], pressure: { io: 1 }, uplink: mbit === undefined ? undefined
                : { sentMbit: mbit } } });
        const ids = told => told.map(one => one.id);
        const due = (text, told) => Reopening.carryOnsDue(thirty, told, text, 5010);
        expect("the line full: none is told yet", ids(due(sending(6.1), [])), []);
        expect("the line with room: one at a time", due(sending(2.0), []).length, 1);
        // Those waiting on Joel first, then one carried in, then a leader.
        const wanting = thirty.map(one => Object.assign({}, one, { wants: one.id === "01-7" }));
        expect("waiting on Joel, then carried in, then leaders, then the rest",
            ids(Reopening.carryOnsDue(wanting, [], sending(undefined), 5010)),
            ["01-7", "01-20", "01-25", "01-0"]);
        // With no uplink said yet, four at a time, the next once one has
        // gone idle or a minute has passed since it was told.
        const told = (at, idle) => thirty.slice(0, 4).map(one => ({ id: one.id, at, idle }));
        expect("four working: none more", due(sending(undefined), told(5000, false)).length, 0);
        expect("one gone idle: one more", due(sending(undefined),
            told(5000, false).map((one, at) => at === 0 ? Object.assign({}, one, { idle: true })
                : one)).length, 1);
        expect("a minute on: four more", due(sending(undefined), told(4940, false)).length, 4);
        // A queue not heard from says nothing of the line, so all are told.
        expect("a queue gone quiet: all told at once",
            due(sending(6.1, 5010 - 121), []).length, 30);
        expect("no queue: all told at once", Reopening.carryOnsDue(thirty, [], "", 5010)
            .length, 30);
        // Before the line has room again, no more than the few allowed go:
        // thirty pending through ten looks at a full line, none told.
        let sent = [];
        for (let look = 0; look < 10; look += 1)
            sent = sent.concat(due(sending(5.0), sent));
        expect("thirty reopened, the line full: none told before room returns", sent.length, 0);
        let few = [];
        for (let look = 0; look < 10; look += 1)
            few = few.concat(due(sending(undefined), few)
                .map(one => ({ id: one.id, at: 5010, idle: false })));
        expect("thirty reopened, no uplink said: four told until one is done", few.length, 4);
        }

        // A session moving onto pi's host keeps where its window was, as
        // the windows daemon's record of it says, so its viewer opens there
        // once it runs hosted; one with no window, or none laid out yet,
        // keeps nothing.
        const laid = (workspace, column) => ({ id: 7, workspace, column, down: 1 });
        expect("a window's place kept", Viewers.placeOf(laid(4, 3), 100),
            { workspace: 4, column: 3, at: 100 });
        expect("a window floating keeps its workspace alone",
            Viewers.placeOf(laid(4, null), 100), { workspace: 4, column: null, at: 100 });
        expect("no window keeps nothing", [Viewers.placeOf(null, 100),
            Viewers.placeOf(laid(null, null), 100)], [null, null]);

        // A viewer's window is titled as pi's host will title it, from the
        // first moment, never for the command it runs: what the session's
        // record says, else its quest's name and its folder, or its folder
        // alone where its name is its folder, as one with no quest is named.
        expect("a viewer titled as its record says",
            Viewers.viewerTitle("\u03c0 - Reef - harbour", "Shoal", "/home/skiff/keel"),
            "\u03c0 - Reef - harbour");
        expect("a viewer titled by its quest and folder",
            Viewers.viewerTitle(undefined, "Reef", "/home/skiff/harbour/"),
            "\u03c0 - Reef - harbour");
        expect("a viewer named for its folder titled by its folder once",
            Viewers.viewerTitle("", "harbour", "/home/skiff/harbour"), "\u03c0 - harbour");
        expect("a record's title that isn't pi's is no viewer's",
            Viewers.viewerTitle("mycelium", "Reef", "/home/skiff/harbour"),
            "\u03c0 - Reef - harbour");
        // The slashes a path ends in name no folder, and are walked from
        // its end: a run of two million inside a path, or ending it, is
        // read at once, where a pattern tried from each slash of the run
        // inside would outlast this check.
        const run = "/".repeat(2000000);
        expect("only the slashes a path ends in are taken off",
            ["/home/skiff/harbour///", "/home//harbour", "///", ""].map(Viewers.unslashed),
            ["/home/skiff/harbour", "/home//harbour", "", ""]);
        expect("a long run of slashes inside a path or ending it is walked once",
            [Viewers.viewerTitle("", "Reef", `/home/skiff${run}harbour`),
                Viewers.viewerTitle("", "Reef", `/home/skiff/harbour${run}`)],
            ["\u03c0 - Reef - harbour", "\u03c0 - Reef - harbour"]);
        expect("words titled first, the title one word, said to nothing but the title",
            Viewers.titled("\u03c0 - Reef\u001b]2;x\u0007\u007f\u009b\u00a0",
                ["mycelium", "attach"]),
            ["sh", "-c", 'printf "\\033]2;%s\\007" "$0"; exec "$@"',
                "\u03c0 - Reef ]2;x   \u00a0", "mycelium", "attach"]);
        // A hosted session's restore entry says the words its viewer runs
        // while its host isn't serving it yet; an entry an older harness
        // wrote says none, and words not whole are none.
        const viewWords = ["node", "/lasting/host-join.ts", "--view", "--session", "s-a"];
        expect("a hosted entry's view words", Viewers.waitingWords({ view: viewWords }),
            viewWords);
        expect("no view words, or none whole, are none", [Viewers.waitingWords({}),
            Viewers.waitingWords({ view: [] }), Viewers.waitingWords({ view: ["node", 3] }),
            Viewers.waitingWords(null)], [null, null, null, null]);
        // A row's Reopen is said by the row's name as the daemon words it,
        // its id only where the row has no name to say.
        expect("a row is said by its name", Viewers.rowSaid("s-a", { name: "Reef" }),
            { address: "Reef", machine: "" });
        expect("one with an empty name, or none, by its id", [Viewers.rowSaid("s-a",
            { name: "" }).address, Viewers.rowSaid("s-a", {}).address,
            Viewers.rowSaid("s-a", undefined).address], ["s-a", "s-a", "s-a"]);

        // Each kept place is one viewer to open once its session runs
        // hosted with words to view it by, and then kept no more; one whose
        // viewer is open already is let go, and one a day old lapses, as
        // one whose session never moved would.
        const day = 24 * 60 * 60 * 1000;
        const hosted = (id, window) => ({ window: window ?? null, attach: ["attach", id],
            presence: { session: id, hosted: { host: "harbour-attended" } } });
        const plain = id => ({ window: laid(1, 1), attach: null, presence: { session: id } });
        const moving = { moved: { workspace: 4, column: 3, at: 0 },
            moving: { workspace: 5, column: 1, at: 0 },
            viewed: { workspace: 6, column: 2, at: 0 },
            stale: { workspace: 7, column: 1, at: -day } };
        // niri's workspaces by id: Joel on 9 of the monitor, the laptop's
        // 4 to 7 behind it, and the empty one niri keeps last on each.
        const workspace = (id, idx, output, windowId) => ({ id, idx, output,
            is_focused: false, is_active: false, active_window_id: windowId });
        const on = (focusedId, all) => {
            const now = {};
            for (const one of Object.values(all))
                now[one.id] = Object.assign({}, one, { is_focused: one.id === focusedId });
            return now;
        };
        const screens = on(9, {
            4: workspace(4, 1, "eDP-1", 40), 5: workspace(5, 2, "eDP-1", 50),
            6: workspace(6, 3, "eDP-1", 60), 7: workspace(7, 4, "eDP-1", 70),
            8: workspace(8, 5, "eDP-1", null),
            9: workspace(9, 1, "DP-2", 90), 10: workspace(10, 2, "DP-2", null) });
        // Kept since the shell started a day ago, with Joel away, unless a
        // case says otherwise.
        const gone = (all, said) => Object.assign({ workspaces: all, since: -day, away: true },
            said ?? {});
        const due = Viewers.viewersDue(moving, [hosted("moved"), plain("moving"),
            hosted("viewed", laid(6, 2)), hosted("stale")], 10, gone(screens));
        expect("the moved one's viewer opens where it was",
            due.open.map(one => [one.session.presence.session, one.into]),
            [["moved", { workspace: 4, column: 3 }]]);
        expect("only the one still moving stays kept", due.kept,
            { moving: { workspace: 5, column: 1, at: 0 } });
        expect("one hosted with no words waits", Viewers.viewersDue(moving,
            [Object.assign(hosted("moved"), { attach: [] })], 10, gone(screens)).kept.moved,
            { workspace: 4, column: 3, at: 0 });
        expect("nothing kept, nothing to open", Viewers.viewersDue({}, [hosted("moved")], 10,
            gone(screens)), { open: [], kept: {} });

        // Nothing opens by itself while Joel is at the machine, nothing kept
        // before this shell started, as one restarted by a switch finds,
        // and nothing parked in its host, which viewing would wake: each
        // waits, kept (OSPHT4 [0762284c], 13:41:38 on 11 November).
        const alone = { moved: { workspace: 4, column: 3, at: 0 } };
        expect("with Joel there it waits", Viewers.viewersDue(alone, [hosted("moved")], 10,
            gone(screens, { away: false })), { open: [], kept: alone });
        expect("kept before the shell started, it waits", Viewers.viewersDue(alone,
            [hosted("moved")], 10, gone(screens, { since: 5 })), { open: [], kept: alone });
        const parked = Object.assign(hosted("moved"), { presence: Object.assign(
            {}, hosted("moved").presence, { parked: { since: "2026-11-11T09:00:00Z" } }) });
        expect("parked in its host, it waits", Viewers.viewersDue(alone, [parked], 10,
            gone(screens)), { open: [], kept: alone });
        expect("its viewer open, it is let go however Joel is", Viewers.viewersDue(alone,
            [hosted("moved", laid(4, 3))], 10, gone(screens, { away: false })),
            { open: [], kept: {} });
        // A window the windows daemon's index still names, which niri, its
        // list trusted, no longer lists, as in a gap of the daemon's, is no
        // viewer open (Sessions.qml's listedNow): its viewer opens.
        // Niri lists every window but the session's own (7, as laid), and
        // no window is never listed, as listedNow says.
        const unlisted = gone(screens, { listed: window => Boolean(window) && window.id !== 7 });
        expect("its window named by the index alone, it opens", Viewers.viewersDue(alone,
            [hosted("moved", laid(4, 3))], 10, unlisted).open.map(one => one.into),
            [{ workspace: 4, column: 3 }]);
        const woken = { moved: { workspace: 4, column: 3, at: 0, slept: true, asleep: true,
            asked: true } };
        expect("a sleeper woken, its window named by the index alone, opens",
            Viewers.viewersDue(woken, [hosted("moved", laid(4, 3))], 5, unlisted).open
                .map(one => one.into), [{ workspace: 4, column: 3 }]);

        // One Reopen Them All kept while Joel was on its workspace, with
        // words to wait for its host by, opens by them once he isn't
        // there, its host serving it or not, him away or not, since he
        // asked for it; not where he is, nor if kept before this shell
        // started (20 November: kept for its host alone, it opened by
        // itself nearly two hours later).
        const words = ["node", "/lasting/scripts/host-join.ts", "--view", "--session", "held"];
        const keptAsked = (workspace, more) => ({ held: Object.assign({ workspace, column: 2,
            at: 0, waiting: words, named: "pi-hosted.held", title: "\u03c0 - Reef" },
            more ?? {}) });
        expect("its host away and Joel elsewhere, it opens by its words",
            Viewers.viewersDue(keptAsked(4), [], 10, gone(screens, { away: false })),
            { open: [{ id: "held", place: keptAsked(4).held, into: { workspace: 4, column: 2 } }],
                kept: {} });
        expect("on Joel's workspace it waits", Viewers.viewersDue(keptAsked(9), [], 10,
            gone(screens)), { open: [], kept: keptAsked(9) });
        expect("kept before the shell started, it waits", Viewers.viewersDue(keptAsked(4), [], 10,
            gone(screens, { since: 5 })), { open: [], kept: keptAsked(4) });
        expect("words that aren't all words, it waits for its host",
            Viewers.viewersDue(keptAsked(4, { waiting: ["node", 7] }), [], 10, gone(screens)),
            { open: [], kept: keptAsked(4, { waiting: ["node", 7] }) });
        expect("its host serving it, it opens as any served one",
            Viewers.viewersDue(keptAsked(4), [hosted("held")], 10, gone(screens)).open
                .map(one => [one.session.presence.session, one.into]),
            [["held", { workspace: 4, column: 2 }]]);
        expect("its host back before Joel left, it opens by its session's words, him not away",
            Viewers.viewersDue(keptAsked(4), [hosted("held")], 10,
                gone(screens, { away: false })).open
                .map(one => [one.session.presence.session, one.into]),
            [["held", { workspace: 4, column: 2 }]]);
        const napped = hosted("held");
        napped.presence.parked = { since: "then" };
        expect("parked in its host, it waits, since viewing it would wake it",
            Viewers.viewersDue(keptAsked(4), [napped], 10, gone(screens)),
            { open: [], kept: keptAsked(4) });
        expect("asked past ASKED_FOR, it opens none and is let go",
            Viewers.viewersDue(keptAsked(4), [], Viewers.ASKED_FOR + 1, gone(screens)),
            { open: [], kept: {} });
        expect("back as a plain pi, whose window it would never be, it's let go",
            Viewers.viewersDue(keptAsked(4), [plain("held")], 10, gone(screens)),
            { open: [], kept: {} });
        // Kept while Joel was on its workspace, ASKED_FOR doesn't run while he
        // stays there, since he may work there for hours: once he leaves,
        // it opens, served or not and him away or not, or ASKED_FOR runs
        // from then if nothing can open it yet.
        const keptThere = (workspace, more) => keptAsked(workspace,
            Object.assign({ asked: true, there: true }, more ?? {}));
        const lateLeft = Viewers.ASKED_FOR + 1;
        expect("Joel on its workspace past ASKED_FOR, it waits",
            Viewers.viewersDue(keptThere(9), [], lateLeft, gone(screens)),
            { open: [], kept: keptThere(9) });
        expect("and once he leaves, however late, it opens by its words",
            Viewers.viewersDue(keptThere(4), [], lateLeft, gone(screens, { away: false }))
                .open.map(one => one.into), [{ workspace: 4, column: 2 }]);
        expect("served, with no words of its own, it opens by its session's once he leaves",
            Viewers.viewersDue({ held: { workspace: 4, column: 2, at: 0, asked: true,
                there: true } }, [hosted("held")], lateLeft, gone(screens, { away: false }))
                .open.map(one => [one.session.presence.session, one.into]),
            [["held", { workspace: 4, column: 2 }]]);
        const leftUnviewable = Viewers.viewersDue({ held: { workspace: 4, column: 2, at: 0,
            asked: true, there: true } }, [], lateLeft, gone(screens)).kept.held;
        expect("left with nothing to open it by yet, ASKED_FOR runs from then",
            [leftUnviewable?.at, leftUnviewable?.there], [lateLeft, undefined]);
        expect("parked in its host, it's viewed once he leaves, which wakes it, as he asked",
            Viewers.viewersDue(keptThere(4), [napped], lateLeft, gone(screens)).open
                .map(one => [one.session.presence.session, one.into]),
            [["held", { workspace: 4, column: 2 }]]);
        expect("kept by a shell before this one, it lapses from the ask all the same",
            Viewers.viewersDue(keptThere(9), [], lateLeft, gone(screens, { since: 5 })),
            { open: [], kept: {} });

        // A viewer never opens where Joel is, so it never takes his focus
        // or flashes beside him: on the workspace he's on it waits until he
        // leaves, and one whose workspace went with its window waits rather
        // than taking another (OSPHT4 [0762284c]).
        const place = (workspace, column) => ({ moved: { workspace, column, at: 0 } });
        const opened = (kept, all) => Viewers.viewersDue(kept, [hosted("moved")], 10, gone(all));
        expect("on Joel's workspace it waits", opened(place(9, 2), screens),
            { open: [], kept: place(9, 2) });
        expect("once he leaves, it opens there",
            opened(place(9, 2), on(4, screens)).open.map(one => one.into),
            [{ workspace: 9, column: 2 }]);
        expect("its workspace gone, it waits", opened(place(3, 1), screens),
            { open: [], kept: place(3, 1) });
        expect("no workspaces known, it waits", opened(place(4, 3), {}).kept, place(4, 3));

        // A session put to sleep has no window, and waking it opens none:
        // a window opens only when Joel asks for one (Joel, 16 November:
        // "i would love for any mycelial node to not require a live
        // window"). Only Reopen Them All asks, so a sleeper it wakes opens
        // where it was, in pi's host or in its holder, with Joel there too,
        // but never on his workspace, never while it sleeps, and only
        // within ASKED_FOR of his asking. Kept just before its window
        // closes, it waits to be seen asleep, and lapses in a day if it
        // never is; once seen, it's kept however long it sleeps, unless it
        // was asked for, which lapses ASKED_FOR after the ask.
        const slept = { napper: { workspace: 4, column: 3, at: 0, slept: true } };
        const asleep = { napper: { workspace: 4, column: 3, at: 0, slept: true, asleep: true } };
        const reopened = { napper: { workspace: 4, column: 3, at: 0, slept: true, asleep: true,
            asked: true } };
        // Joel at the machine, with the shell started after the place was kept.
        const there = gone(screens, { away: false, since: 5 });
        const napping = (session, extra) => Object.assign(session, { presence: Object.assign(
            {}, session.presence, extra) });
        const hostedNapping = napping(hosted("napper"), { parked: { since: "2026-11-14" } });
        const held = (window, state) => ({ window: window ?? null, attach: null, held: "h1",
            presence: { session: "napper", state } });
        expect("its window still open, not yet asleep, it waits", Viewers.viewersDue(slept,
            [hosted("napper", laid(4, 3))], 10, there), { open: [], kept: slept });
        expect("its window gone before the host parked it, it waits", Viewers.viewersDue(slept,
            [hosted("napper")], 10, there), { open: [], kept: slept });
        expect("asleep in its host, it's marked so and waits", Viewers.viewersDue(slept,
            [hostedNapping], 10, there), { open: [], kept: asleep });
        expect("asleep in its holder, the same", Viewers.viewersDue(slept,
            [held(null, "parked")], 10, there), { open: [], kept: asleep });
        expect("woken in its host, unasked, it opens no window and is let go",
            Viewers.viewersDue(asleep, [hosted("napper")], 10, there), { open: [], kept: {} });
        expect("woken in its holder, unasked, the same", Viewers.viewersDue(asleep,
            [held(null, "listening")], 10, there), { open: [], kept: {} });
        expect("woken by Reopen Them All in its host, it opens where it was",
            Viewers.viewersDue(reopened, [hosted("napper")], 10, there).open
                .map(one => [one.session.presence.session, one.into]),
            [["napper", { workspace: 4, column: 3 }]]);
        expect("woken by Reopen Them All in its holder, the same", Viewers.viewersDue(reopened,
            [held(null, "listening")], 10, there).open.map(one => [one.session.held, one.into]),
            [["h1", { workspace: 4, column: 3 }]]);
        expect("woken past ASKED_FOR of the ask, it opens none and is let go",
            Viewers.viewersDue(reopened, [held(null, "listening")], Viewers.ASKED_FOR + 1, there),
            { open: [], kept: {} });
        expect("asked and still asleep past ASKED_FOR, it's let go", Viewers.viewersDue(reopened,
            [hostedNapping], Viewers.ASKED_FOR + 1, there), { open: [], kept: {} });
        const askedLater = { napper: Object.assign({}, reopened.napper, { at: 5000 }) };
        expect("asked later, ASKED_FOR runs from the ask, not from nothing",
            Viewers.viewersDue(askedLater, [held(null, "listening")], 5000 + Viewers.ASKED_FOR,
                there).open.length, 1);
        expect("and past it from the ask, it's let go", Viewers.viewersDue(askedLater,
            [held(null, "listening")], 5001 + Viewers.ASKED_FOR, there), { open: [], kept: {} });
        const askedWhenUnread = { napper: Object.assign({}, reopened.napper, { at: "soon" }) };
        expect("asked when nobody can read, it opens none and is let go",
            Viewers.viewersDue(askedWhenUnread, [held(null, "listening")], 10, there),
            { open: [], kept: {} });
        expect("woken while Joel is on its workspace, it waits", Viewers.viewersDue(reopened,
            [hosted("napper")], 10, gone(on(4, screens), { away: false })),
            { open: [], kept: reopened });
        expect("woken with no words to view it by yet, it waits", Viewers.viewersDue(reopened,
            [Object.assign(hosted("napper"), { attach: [] })], 10, there),
            { open: [], kept: reopened });
        expect("woken and opened already, as by Go To, it's let go", Viewers.viewersDue(reopened,
            [hosted("napper", laid(5, 1))], 10, there), { open: [], kept: {} });
        expect("asleep two days, it's still kept", Viewers.viewersDue(asleep,
            [hostedNapping], 2 * day, there).kept, asleep);
        expect("asleep and unlisted, as its host starts again, it's kept",
            Viewers.viewersDue(asleep, [], 2 * day, there).kept, asleep);
        expect("never seen asleep, it lapses in a day", Viewers.viewersDue(slept,
            [hosted("napper")], 2 * day, there), { open: [], kept: {} });

        // Reopen Them All begins no session a pi runs here, wakes one
        // parked here, and believes a hosted presence only while its host's
        // own list names it (OSPHT4 [58d7fa8e], 15 November).
        const owner = { pid: 4100, startedAt: 17, bootId: "b1", startTicks: 7,
            host: "work-background", session: "s-a" };
        const list = (fields, ids) => JSON.stringify(Object.assign({ v: 1,
            key: "work-background", owner: { pid: 4100, startedAt: 17, bootId: "b1",
                startTicks: 7 }, sessions: ids.map(id => ({ id, state: "idle" })) }, fields));
        expect("a host's list named by its pid and start ticks", Places.hostListOf(owner),
            "4100-7.json");
        expect("by its start, without ticks", Places.hostListOf({ pid: 4100, startedAt: 17 }),
            "4100-17.json");
        expect("no host process, no list", Places.hostListOf({ host: "work-background" }), "");
        expect("its host lists it", Places.hostSays(owner, list({}, ["s-b", "s-a"])),
            "running");
        expect("its host lists others", Places.hostSays(owner, list({}, ["s-b"])), "gone");
        expect("no list says nothing", Places.hostSays(owner, ""), "unknown");
        expect("another host's list says nothing", Places.hostSays(owner,
            list({ key: "work-attended" }, [])), "unknown");
        expect("another start's list says nothing", Places.hostSays(owner,
            list({ owner: { pid: 4100, startedAt: 18, bootId: "b1", startTicks: 9 } }, [])),
            "unknown");
        const pi = (id, presence) => ({ here: true, address: id.toUpperCase(),
            presence: Object.assign({ session: id }, presence) });
        const hostedHere = pi("s-a", { hosted: { host: "work-background" }, owner });
        const found = (id, running, parked, says) => {
            const at = Places.foundHere(id, running, parked, () => says);
            return [at.as, at.session?.address ?? null];
        };
        expect("one a pi runs here is found running", found("s-a", [pi("s-a")], [], "gone"),
            ["running", "S-A"]);
        expect("one parked here is found parked", found("s-a", [], [pi("s-a")], "gone"),
            ["parked", "S-A"]);
        expect("one elsewhere isn't here", found("s-a",
            [Object.assign(pi("s-a"), { here: false })], [], "gone"), ["", null]);
        expect("one hosted its host lists runs", found("s-a", [hostedHere], [], "running"),
            ["running", "S-A"]);
        expect("one hosted its host doesn't list is stale",
            found("s-a", [hostedHere], [], "gone"), ["stale", "S-A"]);
        expect("one hosted with its host's list unread runs",
            found("s-a", [hostedHere], [], "unknown"), ["running", "S-A"]);
        expect("none", found("s-a", [pi("s-b")], [pi("s-c")], "gone"), ["", null]);

        // A session whose folder is gone starts afresh on its quest, in the
        // folder the harness's quest index says a new one starts in.
        const index = JSON.stringify({ quests: [
            { id: "QEST-REEF", start: "/home/skiff/harbour" },
            { id: "QEST-KEEL", start: "harbour" },
            { id: "QEST-HULL" }] });
        expect("a quest's start", Places.questStart(index, "QEST-REEF"), "/home/skiff/harbour");
        expect("a start not a whole path is none", Places.questStart(index, "QEST-KEEL"), "");
        expect("a quest saying no start has none", Places.questStart(index, "QEST-HULL"), "");
        expect("a quest not held has none", Places.questStart(index, "QEST-MAST"), "");
        expect("no index says none", Places.questStart("", "QEST-REEF"), "");
        let rolled = 0;
        const rolls = [0, 0.5, 0.99];
        const roll = () => rolls[rolled++ % rolls.length];
        const minted = Places.freshId(0x019a1b2c3d4e, roll);
        const version7 = /^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/u;
        expect("a fresh id is a UUID version 7", version7.test(minted), true);
        expect("a fresh id begins with when", minted.slice(0, 13), "019a1b2c-3d4e");
        expect("two fresh ids differ", Places.freshId(1, Math.random)
            === Places.freshId(1, Math.random), false);
        const lost = { id: "s-a", cwd: "/gone", quest: "QEST-REEF", title: "Reef" };
        expect("afresh starts anew in its quest's start", Places.afresh(lost, "/home/skiff/harbour",
            "s-new"), { id: "s-new", cwd: "/home/skiff/harbour", quest: "QEST-REEF",
            title: "Reef", fresh: true, afreshFor: "s-a" });
        expect("afresh leaves the one lost as it was", lost.id, "s-a");

        // The word a login shell starts a session's pi by: its name where
        // none is named, or the path the machine names as one word,
        // whatever it holds, and what resumes a session with it.
        expect("no pi named starts pi by its name",
            [undefined, null, ""].map(named => SessionStarts.program(named)), ["pi", "pi", "pi"]);
        expect("a start is kept by its realm's holder, or run as it is where there's none",
            [SessionStarts.kept("harbour", "pi"), SessionStarts.kept("", "'/a=b/pi' -- \"$0\"")],
            ["exec mycelium --realm harbour holds add -- pi",
                "exec env -u MYCELIUM_APP_ID sh -c 'exec \"$@\"' sh '/a=b/pi' -- \"$0\""]);
        expect("a pi named is tried as a file the account may run, never a folder",
            SessionStarts.trying("/a b/pi"),
            ["sh", "-c", "[ -f \"$1\" ] && [ -x \"$1\" ]", "tried", "/a b/pi"]);
        expect("the journal says which pi the sessions start, and one named that can't be run",
            [SessionStarts.said("", null), SessionStarts.said(undefined, false),
                SessionStarts.said("/a b/pi", null), SessionStarts.said("/a b/pi", true),
                SessionStarts.said("/a b/pi", false)],
            ["sessions: each starts pi by its name, no path being told",
                "sessions: each starts pi by its name, no path being told",
                "sessions: each starts /a b/pi", "sessions: each starts /a b/pi",
                "sessions: the pi this machine names, /a b/pi, is no file this account can "
                + "run, so each start that runs it will fail"]);
        expect("a named pi is one word to a shell, whatever it holds",
            ["/run/sw/bin/pi", "/a/machine's own/$pi"].map(named => SessionStarts.program(named)),
            ["'/run/sw/bin/pi'", "'/a/machine'\\''s own/$pi'"]);
        expect("a session resumed by the pi named, a fresh one under its id, on its model",
            [SessionStarts.resuming("'/a b/pi'", "s-1", false, ""),
                SessionStarts.resuming("pi", "s-2", true, "m-1:high")],
            ["'/a b/pi' --session s-1", "pi --session-id s-2 --model m-1:high"]);

        // Which of the last boot's sessions the shell's start brings back
        // by itself (Sessions.qml's bootBrings): those held here, once,
        // opened unfocused, as it first starts in a boot; null while
        // nothing is decided, and none once it is decided with none to bring.
        const ended = [{ id: "s-sat", way: "boot" }, { id: "s-adrift", way: "boot" },
            { id: "s-held", way: "boot", focused: true },
            { id: "s-far", way: "boot", machine: "lighthouse" }];
        const booted = fields => SessionStarts.bootsOwn(Object.assign({ before: "b-1",
            boot: "b-2", done: false, heard: true, lost: ended, counted: 4,
            rows: { "s-adrift": { gone: true } }, restoring: "b-1",
            kept: { "s-sat": { workspace: 1 } } }, fields));
        const none = { go: [], waits: "" };
        expect("a first start in a boot brings back what the boot before ended, each "
            + "unfocused, told nothing and as none he asked for, whatever its entry says, but one "
            + "whose folder is gone and one another machine holds", booted({}),
            { go: [{ id: "s-sat", way: "boot", quiet: true, focused: false, untold: true },
                { id: "s-held", way: "boot", focused: false, quiet: true, untold: true }],
                waits: "" });
        expect("and leaves each as it was listed", ended[0], { id: "s-sat", way: "boot" });
        expect("a shell started again in the same boot decides nothing",
            booted({ before: "b-2" }), null);
        expect("nor the first shell to note a boot, which found none noted",
            booted({ before: "" }), null);
        expect("nor one that can't say which boot this is", booted({ boot: "" }), null);
        expect("nor one that decided already", booted({ done: true }), null);
        expect("nor one the node hasn't answered, which knows none running or parked here",
            booted({ heard: false }), null);
        expect("nor one the daemon hasn't named the boot it restores to, with any or none, "
            + "nor one it names another boot than the one noted to",
            [booted({ restoring: "" }), booted({ restoring: "", lost: [], counted: undefined }),
                booted({ restoring: "b-0" })], [null, null, null]);
        expect("while the daemon's list is still arriving, short or uncounted, none is decided",
            [booted({ counted: 5 }), booted({ counted: undefined }),
                booted({ lost: ended.slice(0, 2) })], [null, null, null]);
        expect("with none of the boot's left it is decided that none comes, whatever was kept, "
            + "so one listed later isn't brought",
            [booted({ lost: [], counted: 0 }), booted({ lost: [], counted: undefined }),
                booted({ lost: [], counted: 0, kept: {} })], [none, none, none]);
        expect("as it is with every folder gone",
            booted({ lost: ended.slice(1, 2), counted: 1 }), none);
        const unkept = { go: [], waits: "the boot before this one kept no places" };
        expect("where the boot before kept no places they wait for his press, which is said",
            [booted({ kept: {} }), booted({ kept: undefined })], [unkept, unkept]);

        // Who brings each back, by what its node says of its return as the
        // agents daemon lays it on its entry (SessionReturns.js): the shell
        // by itself only one its node leaves to it that ran in no fence, his
        // press also one that ran in a fence, and nothing here one whose
        // node and record don't agree on a fence.
        const returns = by => ({ id: `s-${by}`, way: "boot", returning: { state: "waits", by } });
        // A return with no verdict the shell knows is nothing's to begin,
        // where until #9897's round it was begun as if no return were
        // said: one let go, an empty one, a verdict from a newer daemon.
        const each = [returns("node"), returns("shell"), returns("press"), returns("none"),
            returns("both"), { id: "s-unsaid", way: "boot" },
            { id: "s-let-go", way: "boot", returning: { state: "let-go" } },
            { id: "s-empty", way: "boot", returning: {} }, returns("hold")];
        expect("who brings each back is read as one of five, as nothing's where its return "
            + "says none of them, and as nobody's word only where no return is said",
            each.map(one => SessionReturns.by(one)),
            ["node", "shell", "press", "none", "none", "", "none", "none", "hold"]);
        expect("a boot's own walk brings none that waits for his press and none nothing here "
            + "may begin", each.map(one => SessionReturns.comes(one, false)),
            [true, true, false, false, false, true, false, false, true]);
        expect("his press brings one that waits for it too, and still none nothing here "
            + "may begin", each.map(one => SessionReturns.comes(one, true)),
            [true, true, true, false, false, true, false, false, true]);
        expect("only one its node begins, or whose row names a hold, is asked no start",
            each.map(one => SessionReturns.nodes(one)),
            [true, false, false, false, false, false, false, false, true]);
        // A fence is said only of one whose row says it ran in one: a hand's
        // row that ran in none waits for his press where its state is a
        // word unknown, and the journal says no fence of it.
        const pressFor = ran => ({ id: `s-${ran}`, way: "boot",
            returning: { state: "waits", begins: "hand", ran, by: "press" } });
        expect("one left says why, by which of the three it is",
            [SessionReturns.left(pressFor("fence")), SessionReturns.left(pressFor("strict")),
                SessionReturns.left(pressFor("none")), SessionReturns.left(returns("press")),
                SessionReturns.left(returns("none"))],
            ["it ran in a fence, which only his press begins it in again",
                "it ran in a fence, which only his press begins it in again",
                "only his press begins it again, as its row says",
                "only his press begins it again, as its row says",
                "nothing here may begin it, its node and its record not saying one fence it "
                + "ran in, as its row says"]);
        // Its node's first look of the boot: read off this machine's record
        // alone, found as here or by its name, and waited on while its node
        // hasn't said its machines, or says the look isn't over and one the
        // boot ended here says no return yet.
        const overSaid = (machines, machine) => {
            const over = SessionReturns.lookOver(machines, machine);
            return over === undefined ? "unsaid" : over === null ? "unheard" : over;
        };
        expect("the first look is this machine's node's word, or nobody's",
            [overSaid([{ name: "reef", first_look_over: true },
                { name: "dory", here: true, first_look_over: false }], ""),
                overSaid([{ name: "dory", here: true, first_look_over: true }], ""),
                overSaid([{ name: "dory", first_look_over: true }], "dory"),
                overSaid([{ name: "dory", here: true }], "dory"),
                overSaid([{ name: "dory", here: true, first_look_over: "no" }], ""),
                overSaid([{ name: "reef", first_look_over: false }], "dory"),
                overSaid([{ name: "", first_look_over: false }], ""),
                overSaid([], "dory"), overSaid(null, "dory")],
            [false, true, true, "unsaid", "unsaid", "unsaid", "unsaid", "unsaid", "unheard"]);
        const unsaidHere = [returns("shell"), { id: "s-unsaid", way: "boot" }];
        const unsaidFar = [returns("shell"),
            { id: "s-far", way: "boot", machine: "lighthouse" }];
        const unheld = [returns("shell"), returns("node")];
        const heldNow = [{ id: "s-held", way: "boot",
            returning: { state: "asked", by: "node", hold: "h-new" } }];
        expect("a boot's walk waits on a look not over while one here says no return, or is "
            + "its node's to begin and names no hold yet, and on nothing once it is over, "
            + "where its node says neither, where only one held elsewhere says none, or "
            + "where each its node begins names its hold; and on a node that hasn't said "
            + "its machines, whatever the boot ended",
            [SessionReturns.awaited(false, unsaidHere), SessionReturns.awaited(true, unsaidHere),
                SessionReturns.awaited(undefined, unsaidHere),
                SessionReturns.awaited(false, unsaidFar), SessionReturns.awaited(false, []),
                SessionReturns.awaited(null, unsaidFar), SessionReturns.awaited(null, []),
                SessionReturns.awaited(false, unheld), SessionReturns.awaited(true, unheld),
                SessionReturns.awaited(false, heldNow)],
            [true, false, false, false, false, true, true, true, false, false]);

        // What the node is asked where a session is begun again through
        // it, and how its answers and its holds are read (Sessions.qml's
        // begunAgain).
        expect("the node is given a session's words each its own, by the pi named, bare",
            [SessionStarts.resumingWords("/a b/pi", "s-1", false, ""),
                SessionStarts.resumingWords(undefined, "s-2", true, "m-1:high")],
            [["/a b/pi", "--session", "s-1"],
                ["pi", "--session-id", "s-2", "--model", "m-1:high"]]);
        expect("a start is asked of the realm's node, held on this machine, in its folder",
            SessionStarts.throughNode("harbour", "skiff", "/a b", ["env", "A=b", "pi"]),
            ["mycelium", "--realm", "harbour", "start", "--need", "machine=skiff",
                "--folder", "/a b", "--", "env", "A=b", "pi"]);
        expect("the holds here are asked of the realm, and one is joined by its id",
            [SessionStarts.holdsAsked("harbour"), SessionStarts.joining("harbour", "h-7")],
            [["mycelium", "--realm", "harbour", "holds"],
                ["zsh", "-lic", "exec mycelium --realm \"$0\" attach \"$1\"", "harbour", "h-7"]]);
        // Joel's own, 10 December 2026: a store path's pi, told its log.
        const logged = "/home/joel/.pi/agent/sessions/--home-joel-src--/"
            + "2026-11-30T18-12-07-028Z_01a22da8-30f3-763c-a199-99f6dbcf9629.jsonl";
        const holdsListed = ["not a record",
            { id: "h-1", command: ["pi", "--session", "s-other"] },
            { id: "h-2", command: ["env", "A=b", "/a/pi", "--session", "s-plain"], joined: 0 },
            { id: "h-3", command: ["sh", "-c", "exec pi --session-id 's-script' --model m"],
                joined: 2 },
            { id: "h-4", command: ["pi", "--session=s-equals"] },
            { id: "h-5", command: ["/nix/store/x-pi/bin/pi", "--session", logged, "--model", "m"] },
            { id: "", command: ["pi", "--session", "s-unnamed"] },
            { id: "h-7", command: "pi --session s-text" },
            { id: "h-8", command: ["pi", "--session", "/logs/s-stem.jsonl"] },
            { id: "h-9", command: ["pi", "--model", "s-model"] },
            { id: "h-10", command: ["env", "FIRST_TEXT=fix --session s-said", "pi"] },
            { id: "h-11", command: ["pi", "--session", "/logs/a b/s-spaced.jsonl"] },
            { id: "h-12", command: ["mycelium", "--realm", "harbour", "attach", "--host", "skiff",
                "--session", "s-viewed"] },
            { id: "h-13", command: ["/bin/zsh", "-lic", "exec pi --session=\"${1}\" --model $0;",
                "m", "s-given"] },
            { id: "h-14", command: ["pi", "-c", "x --session s-pis-own"] },
            { id: "--host", command: ["pi", "--session", "s-dashed"] },
            { id: "h-16", command: ["zsh", "-lic",
                "exec pi --session '/logs/my docs/2026_s-quoted.jsonl' --model \"a b\""] },
            { id: "h-17", command: ["zsh", "-lic", "exec pi --session $1 -- \"$2\" '$3'", "zsh",
                "s-param", "fix --session s-in-value", "s-unexpanded"] },
            { id: "h-18", command: ["env", "A=b", "zsh", "-l", "-c",
                "exec pi --session s-later-shell"] },
            { id: "h-19", command: ["node", "/lasting/scripts/host-join.ts", "--view",
                "--session", "s-waiting", "--", "pi", "--session", "s-waiting"] }]
            .map(one => typeof one === "string" ? one : JSON.stringify(one)).join("\n");
        expect("a hold resumes the session its command names, by id or by its log's path",
            ["s-plain", "s-script", "s-equals", "01a22da8-30f3-763c-a199-99f6dbcf9629", "s-stem",
                "s-spaced", "s-given", "s-pla", "30f3-763c-a199-99f6dbcf9629", "s-text",
                "s-model", "s-dashed", "s-unnamed", ""]
                .map(id => SessionStarts.holdResuming(holdsListed, id)),
            [{ id: "h-2", windowed: false }, { id: "h-3", windowed: true },
                { id: "h-4", windowed: false }, { id: "h-5", windowed: false },
                { id: "h-8", windowed: false }, { id: "h-11", windowed: false },
                { id: "h-13", windowed: false }]
                .concat(Array(4).fill({ id: "", windowed: false }),
                    [{ id: "", windowed: false, unnamed: true, said: "--host" },
                        { id: "", windowed: false, unnamed: true, said: "" },
                        { id: "", windowed: false }]));
        expect("a hold nothing may join, listed first, hides none a window can join",
            SessionStarts.holdResuming([{ id: "--x", command: ["pi", "--session", "s-twice"] },
                { command: ["pi", "--session", "s-twice"] },
                { id: "h-ok", command: ["pi", "--session", "s-twice"], joined: 1 }]
                .map(one => JSON.stringify(one)).join("\n"), "s-twice"),
            { id: "h-ok", windowed: true });
        expect("only a shell's script is read by its words: a person's words, and pi's own "
            + "-c, name none",
            ["s-said", "s-pis-own"].map(id => SessionStarts.holdResuming(holdsListed, id).id),
            ["", ""]);
        expect("a script's words are read as the node reads them: what quotes hold stays "
            + "one word, a parameter's value stays whole, and none is filled within "
            + "single quotes; a shell after other words is still one",
            ["s-quoted", "s-param", "s-in-value", "s-later-shell"]
                .map(id => SessionStarts.holdResuming(holdsListed, id).id)
                .concat([SessionStarts.resumes(["sh", "-c", "pi --session '$1'", "sh", "s-x"],
                    "s-x")]),
            ["h-16", "h-17", "", "h-18", false]);
        expect("the harness's waiting join is read as a pi's hold, since with no host it "
            + "runs that pi",
            [undefined, { seated: {}, hosts: () => false }]
                .map(here => SessionStarts.holdResuming(holdsListed, "s-waiting", here).id),
            ["h-19", "h-19"]);
        // Joel's own again: a hold whose pi moved on to another session.
        const seats = [
            { here: true, held: "h-2", presence: { session: "s-moved-on" } },
            { here: true, held: "h-3", presence: { session: "s-script" } },
            { here: false, held: "h-4", presence: { session: "s-far" } },
            { here: true, held: null, presence: { session: "s-unheld" } },
            { here: true, held: "h-8", presence: {} }, null];
        const seated = { seated: SessionStarts.seatedIn(seats), hosts: () => false };
        expect("a hold another session sits in resumes none, whatever its command names",
            ["s-plain", "s-script", "s-equals", "s-stem", "s-moved-on"]
                .map(id => SessionStarts.holdResuming(holdsListed, id, seated).id),
            ["", "h-3", "h-4", "h-8", ""]);
        // A viewer's hold joins a host's conversation and runs no pi.
        const hosting = [{ here: true, presence: { session: "s-viewed", hosted: true } },
            { here: false, presence: { session: "s-far", hosted: true } },
            { here: true, presence: { session: "s-plain" } }, null,
            { here: true, presence: { session: "s-outlived", hosted: true,
                owner: { host: "h-bg", pid: 7 } } },
            { here: true, presence: { session: "s-unread", hosted: true,
                owner: { host: "h-bg", pid: 7 } } },
            { here: true, presence: { session: "s-unowned", hosted: true, owner: { pid: 7 } } }];
        const hostLists = [];
        expect("the sessions a host here runs are those hosted here, less each its host's "
            + "own list says is gone",
            [SessionStarts.hostedIn(hosting, owner => {
                hostLists.push(owner);
                return owner.session === "s-outlived" ? "gone" : "unknown";
            }), hostLists],
            [["s-viewed", "s-unread", "s-unowned"],
                [{ session: "s-outlived", host: "h-bg", pid: 7 },
                    { session: "s-unread", host: "h-bg", pid: 7 }]]);
        expect("a viewer's hold resumes its session only while a host here runs it, or it "
            + "sits in the hold itself",
            [undefined, { seated: {}, hosts: () => false }, { seated: {}, hosts: () => true },
                { seated: { "h-12": "s-viewed" }, hosts: () => false },
                { seated: { "h-12": "s-other" }, hosts: () => true }]
                .map(here => SessionStarts.holdResuming(holdsListed, "s-viewed", here).id),
            ["", "", "h-12", "h-12", "h-12"]);
        // Its answer is read from a host's list on disk, the shell
        // standing still as it is.
        const hostsAsked = [];
        const asking = held => ({ seated: held, hosts: id => {
            hostsAsked.push(id);
            return true;
        } });
        expect("whether a host runs a session is asked only for a viewer's hold of it "
            + "that it doesn't sit in itself",
            [["s-plain", "s-script", "s-waiting", "s-none", "s-viewed"]
                .map(id => SessionStarts.holdResuming(holdsListed, id, asking({})).id),
                SessionStarts.holdResuming(holdsListed, "s-viewed",
                    asking({ "h-12": "s-viewed" })).id, hostsAsked],
            [["h-2", "h-3", "h-19", "", "h-12"], "h-12", ["s-viewed"]]);
        expect("nothing listed resumes nothing",
            [SessionStarts.holdResuming("", "s-1"), SessionStarts.holdResuming(undefined, "s-1")],
            [{ id: "", windowed: false }, { id: "", windowed: false }]);
        expect("a listing with no answer, or one that failed, tells nothing of what is held",
            [[null, undefined], [null, 0], ["", 77], ["{}", 1], ["", -1], ["", 0], ["", undefined]]
                .map(([listed, ended]) => HeldListing.unlisted(listed, ended)),
            ["what is held here listed to no answer", "what is held here listed to no answer",
                "the listing of what is held here failed, ending 77",
                "the listing of what is held here failed, ending 1",
                "the listing of what is held here failed, ending -1", "", ""]);
        // Which of a program's end and its streams' closes Quickshell
        // says first is not promised, and a case that runs a program
        // sees only the order it happens to give. The halves are fed
        // here in each order, with nothing printed and an end as done
        // among them, the answer a node that is well gives most, then
        // with one unsaid, each said twice, and one of no name.
        const joined = fed => {
            const told = [];
            const half = HeldListing.joiner((printed, ended, said) =>
                told.push([printed, ended, said]));
            fed.forEach(([name, value]) => half(name, value));
            return told;
        };
        expect("an ask's program is told once, when the last of what it printed, how it ended "
            + "and what it wrote of its failing is known, whichever comes first",
            [[["printed", ""], ["ended", 0], ["said", ""]],
                [["said", ""], ["ended", 0], ["printed", ""]],
                [["ended", 77], ["said", "why"], ["printed", "held"]],
                [["printed", "held"], ["said", "why"]], [["ended", 0], ["printed", ""]],
                [["printed", "a"], ["printed", "b"], ["ended", 0], ["ended", 1], ["said", ""],
                    ["said", "late"]],
                [["other", 1], ["printed", ""], ["ended", -1], ["said", ""]]].map(joined),
            [[["", 0, ""]], [["", 0, ""]], [["held", 77, "why"]], [], [], [["a", 0, ""]],
                [["", -1, ""]]]);
        // A listing that couldn't be run at all prints nothing and says
        // no end. Read by its words it tells that nothing is held, which
        // is right before a begin and wrong where a hold named once is
        // looked for: there only one that ran and ended as done is
        // read, by its shape, an end with no words refused as well.
        expect("a listing ran and ended as done only where it printed words and said the end 0",
            [["", 0], ["held", 0], ["", undefined], ["held", undefined], [null, 0], ["", 77],
                ["", -1], [null, undefined], [undefined, 0]]
                .map(([listed, ended]) => HeldListing.ran(listed, ended)),
            [true, true, false, false, false, false, false, false, false]);
        expect("a listing's holds are read by each one's own id, a line that is no record "
            + "of a hold naming none",
            [HeldListing.ids(["{\"id\":\"h-1\",\"command\":[\"pi\",\"--session\",\"s-9\"]}",
                "no record", "{\"id\":7}", "null", "{\"id\":\"h-2\"}"].join("\n")),
                HeldListing.ids(""), HeldListing.ids(null)],
            [["h-1", "h-2"], [], []]);
        expect("the node is asked of one hold by its id",
            HeldListing.oneAsked("harbour", "h-1"),
            ["mycelium", "--realm", "harbour", "holds", "h-1"]);
        // The node's word of a hold its listing passed over is the
        // same as of one never held, so only its word of how one ended
        // says it ended, and of that hold alone. That how it ended
        // can't be read is said wherever the kept end won't open, one
        // being there or not, so it says no end; one whose last words
        // hold those very words ended all the same.
        expect("the node says a hold ended only by its word of how that hold ended",
            ["mycelium: nothing is held as h-1: it exited 1 at 2026-12-01T19:00:01Z, showing "
                + "nothing\n",
                "mycelium: nothing is held as h-1: it ended, but how can't be read: denied\n",
                "a warning\nmycelium: nothing is held as h-1: it was killed by signal 9 at "
                    + "2026-12-01T19:00:01Z, showing nothing\n",
                "mycelium: nothing is held as h-1; `mycelium holds` lists what is\n",
                "mycelium: nothing is held as h-12: it exited 0 at 2026-12-01T19:00:01Z\n",
                "", null, undefined,
                "mycelium: nothing is held as h-1: it exited 1 at 2026-12-01T19:00:01Z, its "
                    + "last words: \"nothing is held as h-1: it ended, but how can't be "
                    + "read\"\n"].map(said => HeldListing.endedSaid(said, "h-1")),
            [true, false, true, false, false, false, false, false, true]);
        // One whose mark only went is looked for still: a pi that
        // says it ended as it started takes its mark with it.
        expect("one begun with no window is looked for until a later begin lays a mark of "
            + "its own",
            HeldListing.unmarked({ kept: { mark: 5 }, gone: { mark: 5 }, anew: { mark: 5 },
                never: {}, since: {} }, { kept: 5, anew: 6, since: 7 }),
            ["anew", "since"]);
        expect("the node's answer to a start says what it began, that it stands, or why not",
            [{ Ok: { Started: { machine: "skiff", held: "h-9", attach: [] } } },
                { Err: "s-1 is held on skiff already, so it isn't reopened" },
                { Err: "s-1 is still live on skiff, so it isn't reopened" },
                { Err: "s-1 is being reopened on skiff already" },
                { Err: "no machine can take it" }, { Err: "it isn't reopened, said midway" },
                { Err: "s-2 is held on skiff already, so it isn't reopened" },
                { Err: "/a/s-1 is being reopened on skiff already" },
                { Err: "s-1 is held on skiff already, so it isn't reopened, said midway" },
                { Err: "s-10 is held on skiff already, so it isn't reopened" },
                { Ok: { Started: { held: "" } } }, { Ok: "taken" },
                { Ok: { Started: { held: "--host" } } }, { Err: 7 }, { Ok: null }]
                .map(said => SessionStarts.begunSaid(JSON.stringify(said), "s-1"))
                .concat(["", "mycelium: no node", undefined, null]
                    .map(said => SessionStarts.begunSaid(said, "s-1"))),
            [{ began: "h-9" },
                { stands: "s-1 is held on skiff already, so it isn't reopened", racing: false },
                { stands: "s-1 is still live on skiff, so it isn't reopened", racing: false },
                { stands: "s-1 is being reopened on skiff already", racing: true },
                { failed: "no machine can take it" },
                { failed: "it isn't reopened, said midway" },
                { failed: "s-2 is held on skiff already, so it isn't reopened" },
                { failed: "/a/s-1 is being reopened on skiff already" },
                { failed: "s-1 is held on skiff already, so it isn't reopened, said midway" },
                { failed: "s-10 is held on skiff already, so it isn't reopened" },
                { began: "" }, { began: "" }, { began: "" }]
                .concat([true, true, false, true, false].map(unread => unread
                    ? { failed: "its node didn't answer", unread: true }
                    : { failed: "its node didn't answer" }),
                    [{ failed: "its node gave no answer in time", late: true }]));
        expect("a start ended unanswered waits its 75 s, looks once more where the listing "
            + "that would end its wait had no answer, and then ends",
            [[-2000, false, false], [74999, false, false], [74999, true, true],
                [75000, false, false], [75000, true, false], [75000, true, true],
                [90000, false, true]]
                .map(([waited, unanswered, looked]) =>
                    SessionStarts.lateAt(waited, unanswered, looked)),
            ["waits", "waits", "waits", "ends", "looks", "ends", "ends"]);
        expect("an ask is said by its words up to the program's own",
            [["mycelium", "--realm", "harbour", "start", "--folder", "/a b", "--", "pi", "--",
                "told"], ["mycelium", "--realm", "harbour", "holds"]]
                .map(command => SessionStarts.askSaid(command)),
            ["mycelium --realm harbour start --folder /a b", "mycelium --realm harbour holds"]);
        expect("one running here held, in no window or kitty, is what a window joins",
            [{ held: "h-1", window: null, kitty: null }, { held: "h-1", window: { id: 4 } },
                { held: "h-1", kitty: { window: 2 } }, { held: null }, { held: 7 }, null,
                { held: "--host" }, { held: "h 1" }]
                .map(session => SessionStarts.heldUnjoined(session)),
            ["h-1", "", "", "", "", "", "", ""]);

        // A hand-over may ask that its session open no window, as the
        // portal's u does for a cell closed there: only by the word
        // itself, so every hand-over that says nothing of it, or says it
        // some other way, opens a window as it did.
        expect("only a hand-over saying window false asks for no window",
            [{ window: false }, {}, { window: true }, { window: "false" }, { window: 0 },
                { window: null }, null, undefined].map(SessionStarts.opensNone),
            [true, false, false, false, false, false, false, false]);
        const byWalk = { window: true, home: false };
        expect("one handed over to open none comes back held, whatever was kept for it",
            [SessionStarts.backFor({ windowless: true }, byWalk),
                SessionStarts.backFor({ windowless: true }, { window: true, home: true })],
            [{ window: false, home: true, asked: true },
                { window: false, home: true, asked: true }]);
        expect("any other comes back as the walk reads it",
            [{ windowless: false }, {}, { windowless: "true" }, null]
                .map(one => SessionStarts.backFor(one, byWalk)),
            [byWalk, byWalk, byWalk, byWalk]);
        const worded = { id: "s-3", cwd: "/tmp", fresh: true, windowless: true };
        expect("one whose word is left comes back as the walk reads it, all else of it kept,"
            + " and the entry given is left as it was",
            [SessionStarts.backFor(SessionStarts.wordLeft(worded), byWalk),
                SessionStarts.wordLeft(worded), worded.windowless,
                SessionStarts.wordLeft({ id: "s-4" }), SessionStarts.wordLeft(undefined)],
            [byWalk, { id: "s-3", cwd: "/tmp", fresh: true, windowless: false }, true,
                { id: "s-4", windowless: false }, { windowless: false }]);
        expect("one begun with no window says whose word that was",
            [SessionLines.heldWithout("s-1", true, 80), SessionLines.heldWithout("s-1", false, 80)],
            ["sessions: reopening s-1 without a window, since it was handed over to open none",
                "sessions: reopening s-1 without a window, since the boot kept none for it"]);
        expect("one never saved, handed over to open none, is said left to its decider",
            SessionLines.freshDecides("s-2", 80),
            "sessions: s-2 was handed over to open no window, but it was never saved, so its "
            + "decider says where it starts");
        // What becomes of the word as the walk takes its session up: kept
        // where a realm holds it, and left, said so, where its session is
        // parked here or no realm holds starts. With no word given nothing
        // is said, whatever the boot kept.
        const toOpenNone = { window: false, home: true, asked: true };
        expect("a hand-over's word is kept where a realm holds it, and left for one parked "
            + "here or with no realm",
            [SessionStarts.wordBecomes(toOpenNone, null, true),
                SessionStarts.wordBecomes(toOpenNone, "stale", true),
                SessionStarts.wordBecomes(toOpenNone, "parked", true),
                SessionStarts.wordBecomes(toOpenNone, "parked", false),
                SessionStarts.wordBecomes(toOpenNone, null, false)],
            ["kept", "kept", "parked", "parked", "realm"]);
        expect("and with no word given there's none to become anything",
            [{ window: false, home: true }, byWalk, { asked: "true" }, null, undefined]
                .map(back => [SessionStarts.wordBecomes(back, "parked", true),
                    SessionStarts.wordBecomes(back, null, false)].join()),
            [",", ",", ",", ",", ","]);
        expect("a word left for one parked here, or for no realm, says which",
            [SessionLines.wordUnkept("s-5", "parked", 80),
                SessionLines.wordUnkept("s-5", "realm", 80)],
            ["sessions: s-5 was handed over to open no window, but it's parked here, so it's "
                + "woken as it is, its window with it",
                "sessions: s-5 was handed over to open no window, but no realm here holds it, "
                + "so it opens one"]);
        // One comes held with no window only where it comes back with none
        // and a realm holds starts here: the walk's act, the word said of it
        // and what a joining list is told all read this one step.
        const bootKeptNone = { window: false, home: true };
        expect("one comes held where it comes back with no window and a realm holds it",
            [toOpenNone, bootKeptNone, byWalk, { window: "false" }, null, undefined]
                .map(back => [true, false, "harbour", undefined]
                    .map(holds => SessionStarts.comesHeld(back, holds)).join()),
            ["true,false,false,false", "true,false,false,false", "false,false,false,false",
                "false,false,false,false", "false,false,false,false", "false,false,false,false"]);
        // One of a list joining a walk that the walk has another way stays
        // as the walk has it, and is named once with how that is: queued or
        // begun with no window where the list's would have opened one, and
        // queued or begun in one where the list's was to open none. Had the
        // same way, whoever's word it was, nothing is left, so one the walk
        // began held by its hand-over's word, handed over with the word
        // again, isn't said begun against it, as it was (a council,
        // 2026-12-09); nor for one the walk takes; nor for one begun with no
        // word of its hand-over's, though its id be a name every object has.
        const entryOf = (id, back) => ({ one: { id }, back });
        const walkHas = [entryOf("s-a", byWalk), entryOf("s-b", toOpenNone),
            entryOf("s-c", bootKeptNone), entryOf("s-d", byWalk)];
        const listBrings = [entryOf("s-a", toOpenNone), entryOf("s-b", byWalk),
            entryOf("s-c", toOpenNone), entryOf("s-d", { window: true, home: true }),
            entryOf("s-e", toOpenNone), entryOf("constructor", byWalk),
            entryOf("s-b", undefined), entryOf("s-f", toOpenNone), entryOf("s-g", byWalk),
            entryOf("s-h", bootKeptNone), entryOf("s-i", byWalk), entryOf("s-j", toOpenNone),
            entryOf("s-k", byWalk), entryOf("s-i", byWalk)];
        // The walk began the last seven: s-h, s-i and s-j held with no
        // window, and s-k's folder is looked for now, to be held too.
        const walkBegan = ["constructor", "s-f", "s-g", "s-h", "s-i", "s-j", "s-k"];
        const walkWith = (begunHeld, looking) => ({ queue: walkHas, begun: walkBegan,
            begunHeld: Object.assign(Object.create(null), begunHeld), looking });
        const inRealm = walkWith({ "s-h": true, "s-i": true, "s-j": true },
            entryOf("s-k", toOpenNone));
        // As Reopening.js's queuedOnce joins them.
        const walkTakes = Reopening.queuedOnce(walkHas, listBrings, walkBegan,
            { begun: {}, handedBack: {} });
        expect("the walk takes only those it neither queued nor began",
            walkTakes.slice(walkHas.length).map(one => one.one.id), ["s-e"]);
        expect("one the walk has another way is named once, with how the walk has it",
            SessionStarts.leftByWalk(inRealm, listBrings, walkTakes, true),
            [{ id: "s-a", why: "windowed" }, { id: "s-b", why: "held" },
                { id: "s-f", why: "begun" }, { id: "s-i", why: "begunHeld" },
                { id: "s-k", why: "begunHeld" }]);
        // With no realm nothing is held, so nothing is said to keep a window
        // shut: only a word to open none is left, queued or begun.
        expect("and with no realm only a word to open none is left, for every one in a window",
            SessionStarts.leftByWalk(walkWith({}, null), listBrings, walkTakes, false),
            [{ id: "s-a", why: "windowed" }, { id: "s-c", why: "windowed" },
                { id: "s-f", why: "begun" }, { id: "s-j", why: "begun" }]);
        // A look naming no session, as the case over a walk's focus stands
        // one in, has none by it: read for its session's id, the joining
        // threw (tests/sessions-reopen-gives-back.qml).
        expect("and a look that names no session is read as none",
            SessionStarts.leftByWalk(walkWith({}, []), listBrings, walkTakes, false),
            [{ id: "s-a", why: "windowed" }, { id: "s-c", why: "windowed" },
                { id: "s-f", why: "begun" }, { id: "s-j", why: "begun" }]);
        expect("and with nothing joining, or all of it taken, none is",
            [SessionStarts.leftByWalk(inRealm, [], walkHas, true),
                SessionStarts.leftByWalk({ queue: [], begun: [], begunHeld: {}, looking: null },
                    listBrings, listBrings, true)],
            [[], []]);
        expect("what a walk leaves of a list's word says how the walk has that one",
            ["held", "begunHeld", "windowed", "begun"]
                .map(why => SessionLines.walkLeaves("s-6", why, 80)),
            ["sessions: s-6 would have opened a window, but it's queued to reopen with none "
                + "already, so it opens none",
                "sessions: s-6 would have opened a window, but this walk began it with none "
                + "already, so it opens none",
                "sessions: s-6 was to open no window, but it's queued to reopen in one "
                + "already, so that's left",
                "sessions: s-6 was handed over to open no window, but this walk began it "
                + "already, so that's left"]);
        // A start asked of the node: a folder is named only where one is given, since a
        // machine that hasn't the folder named is to refuse the start, and a room has none.
        // Each word apart, as the command is run: joined by spaces, a folder with a space
        // in it read as two words and the case couldn't tell (a council, 2026-12-10). The
        // four shapes the launcher asks: a quest's row for one of his own machines and
        // for a room, Wherever It Fits, and Machines' start, on another realm's machine.
        const reef = "/home/anchor/my quests/reef";
        const loads = ["env", "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-1", "pi"];
        expect("a start elsewhere names a machine, a folder and a quest only where each is given",
            [SessionStarts.elsewhere({ realm: "home", on: "tern" }, "QEST-1", reef, []),
                SessionStarts.elsewhere({ realm: "home", on: "room" }, "QEST-1", "", []),
                SessionStarts.elsewhere({ realm: "home", on: "" }, "QEST-1", reef, []),
                SessionStarts.elsewhere({ realm: "work", on: "room" }, "", "", []),
                SessionStarts.elsewhere({ realm: "work", on: "" }, "", "", [])],
            [["mycelium", "--realm", "home", "start", "--need", "machine=tern", "--folder", reef,
                "--"].concat(loads),
                ["mycelium", "--realm", "home", "start", "--need", "machine=room", "--"]
                    .concat(loads),
                ["mycelium", "--realm", "home", "start", "--folder", reef, "--"].concat(loads),
                ["mycelium", "--realm", "work", "start", "--need", "machine=room", "--", "pi"],
                ["mycelium", "--realm", "work", "start", "--", "pi"]]);
        // What his start says of its realm goes to the pi the node begins, after the quest
        // it loads and with no quest alike (Sessions.qml's chose).
        const chose = ["PI_REALM_CHOSEN_BY=launcher"];
        expect("a start elsewhere leaves its pi the word that he chose its realm, where given one",
            [SessionStarts.elsewhere({ realm: "home", on: "tern" }, "QEST-1", "", chose),
                SessionStarts.elsewhere({ realm: "home", on: "" }, "", "", chose)],
            [["mycelium", "--realm", "home", "start", "--need", "machine=tern", "--", "env",
                "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-1", chose[0], "pi"],
                ["mycelium", "--realm", "home", "start", "--", "env", chose[0], "pi"]]);
        // A start on a hypha a session holds already starts none: the decider names that
        // session on its last line, and its row is the one gone to (Sessions.qml's
        // holderGoneTo). Any other line names nobody, so the start goes on as it was asked.
        expect("the decider's last line names the session holding a hypha, running or parked,"
            + " a dash for what it can't say",
            ["held KELPAA tern s-1 live", "held REEFBB - s-2 parked", "held - skiff s-3 live"]
                .map(last => StartHolder.said(last)),
            [{ address: "KELPAA", machine: "tern", id: "s-1", parked: false },
                { address: "REEFBB", machine: "", id: "s-2", parked: true },
                { address: "", machine: "skiff", id: "s-3", parked: false }]);
        expect("and any other line, or one out of that shape, names nobody",
            ["hosted harbour-attended s-1", "opening harbour-attended", "", undefined,
                "held KELPAA tern s-1", "held KELPAA tern s-1 asleep",
                "held KELPAA  tern s-1 live", "held KELPAA tern s-1 live more",
                "it is held KELPAA tern s-1 live"].map(last => StartHolder.said(last)),
            [null, null, null, null, null, null, null, null, null]);
        const holders = [{ address: "KELPAA", presence: { session: "s-1" } },
            { address: "TWINCC", presence: { session: "s-4" } }];
        const sleepers = [{ address: "REEFBB", presence: { session: "s-2" } },
            { address: "TWINCC", presence: { session: "s-5" } }, { address: "BAREDD" }];
        const among = held => StartHolder.among(holders, sleepers, Object.assign(
            { address: "", machine: "", id: "", parked: false }, held));
        expect("the row gone to is the one at the address named, one running before one parked"
            + " whatever the decider said it was, and a parked one is the row woken first",
            [among({ address: "KELPAA", id: "s-9" }), among({ address: "REEFBB", id: "s-9" }),
                among({ address: "TWINCC", id: "s-5", parked: true })],
            [{ session: holders[0], resting: null }, { session: sleepers[0], resting: sleepers[0] },
                { session: holders[1], resting: null }]);
        expect("one named by no address, or by one no row is at, is found by its session's id",
            [among({ id: "s-1" }), among({ address: "GONEEE", id: "s-2" })],
            [{ session: holders[0], resting: null },
                { session: sleepers[0], resting: sleepers[0] }]);
        expect("and one no row is, by address or id, or named by neither, is no row",
            [among({ address: "GONEEE", id: "s-9" }), among({}), among({ id: "s-9" })],
            [null, null, null]);
        expect("who holds a hypha is asked of the decider alone, for a start on another machine",
            StartHolder.asked(["node", "/a b/spawn-decide.ts"], "QEST-1"),
            ["env", "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-1", "node", "/a b/spawn-decide.ts",
                "--holder"]);
        // Where two or more realms are linked a start's row draws the realm it starts in,
        // first in its note, and the start says he chose it only where the row he pressed
        // showed that realm there, as it was drawn (Sessions.qml's realmDrawn and chose).
        expect("a start's row draws its realm only while two or more are linked",
            [0, 1, 2, 3].map(linked => StartRealm.drawn(linked, "work")),
            ["", "", "work", "work"]);
        expect("with one realm linked a start of his says he chose it whatever its row showed,"
            + " as before, and with none linked none does",
            [[1, "", "work"], [1, "this machine", "work"], [0, "work", "work"], [0, "", ""]]
                .map(([linked, noted, into]) => StartRealm.chose(linked, noted, into)),
            [chose, chose, [], []]);
        expect("with two linked a start says he chose its realm only where his row showed it"
            + " first and whole: not given way, not another's, not after another item",
            ["work", "work \u00b7 this machine", "", "this machine", "home \u00b7 this machine",
                "this machine \u00b7 work", "works", "wor"]
                .map(noted => StartRealm.chose(2, noted, "work")),
            [chose, chose, [], [], [], [], [], []]);
        expect("and none where the start goes into no realm, whatever its row showed",
            [StartRealm.chose(2, "", ""), StartRealm.chose(2, "work", "")], [[], []]);
        expect("the word is the one the harness reads", StartRealm.choseWord(), chose);
        if (failures.length > 0) {
            for (const failure of failures)
                console.warn(failure);
            // Qt.exit only asks the engine to stop once this returns.
            Qt.exit(1);
            return;
        }
        console.info("every place holds");
        Qt.exit(0);
    }
}
