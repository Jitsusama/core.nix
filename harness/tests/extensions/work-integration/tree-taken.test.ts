/**
 * A session woken where the sweep took its tree starts and is told,
 * and a run tends the folders it made again.
 *
 * The tree is a real one, cut and taken as the sweep's live tests do
 * (../../core/work/support/sweep-live.ts), so the folder made again
 * is the one a real take leaves; the session's start is pi's
 * `session_start` handed to the handler the extension registers.
 */

import {
	accessSync,
	constants,
	existsSync,
	mkdirSync,
	readdirSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
	TREE_TAKEN_TOLD,
	tellTakenTrees,
	tendLeftFolders,
} from "../../../extensions/work-integration/tree-taken.ts";
import {
	agedParks,
	type ParkedPassed,
	parkedSaid,
	useSigns,
} from "../../../extensions/work-integration/use-signs.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import { ENDED_ON_BRANCH } from "../../../lib/core/work/sweep-why.ts";
import { TREE_TAKEN } from "../../../lib/core/work/tree-taken-file.ts";
import { machineBooted } from "../../../lib/internal/machine/booted.ts";
import { clearDiscoveryCache } from "../../../lib/internal/quest/discovery/discovery.ts";
import { clearParked } from "../../../lib/internal/session/park.ts";
import {
	disposeAll,
	landed,
	settle,
	setUp,
} from "../../core/work/support/sweep-live.ts";
import { questIn } from "../../lib/internal/quest/support/discovery-tree.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";
import { PARKED, parkedLog, parkShown as shownUnder } from "./park-shown.ts";

const scratch = scratchFolder("tree-taken-told-");
let home: string;

beforeEach(() => {
	home = scratch();
	vi.stubEnv("XDG_STATE_HOME", join(home, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(home, "data"));
});

afterEach(() => {
	disposeAll();
	clearDiscoveryCache();
	vi.unstubAllEnvs();
});

/** Nothing on the machine works in any tree asked of. */
const nobodyStands = async () => new Set<string>();

/**
 * Start `session` in `folder`, as pi tells every extension, with no
 * run going unless `idle` says one began before the start was reached.
 */
function start(
	pi: FakePi,
	folder: string,
	session = PARKED,
	idle = true,
): void {
	for (const handler of pi.recorded.handlers.get("session_start") ?? []) {
		handler(
			{ type: "session_start", reason: "resume" },
			{
				cwd: folder,
				sessionManager: { getSessionId: () => session },
				isIdle: () => idle,
			},
		);
	}
}

/** Show {@link PARKED} parked `daysAgo` in `folder` (park-shown.ts). */
const parkShown = (folder: string, daysAgo: number, quest?: string) =>
	shownUnder(home, folder, daysAgo, quest);

/** The folder the work tool's trees are cut in, in each case its state's. */
const among = (live: { state: string }) => ({ within: [live.state] });

/**
 * A tree on a pushed branch that only a park of eight days stands in,
 * swept as a run sweeps: by the run's own signs, which hear of the
 * park, and with the folder it stood in tended as the run ends.
 */
async function takenFromUnderAPark(
	stoodBelow?: string,
	park: { daysAgo?: number; quest?: string } = {},
) {
	const live = await setUp();
	const tree = await landed(live.cut, "parked-work");
	await settle(tree);
	const stoodIn = stoodBelow === undefined ? tree : join(tree, stoodBelow);
	mkdirSync(stoodIn, { recursive: true });
	parkShown(
		stoodIn,
		park.daysAgo ?? SWEEP_NUMBERS.parkedFolderDays + 1,
		park.quest,
	);
	const passed: ParkedPassed = new Map();
	const { sessionFolders } = useSigns(machineBooted, passed);
	const outcome = await live.sweep([], undefined, {
		...(sessionFolders === undefined ? {} : { sessionFolders }),
	});
	const line = await tendLeftFolders(
		outcome.taken,
		agedParks(passed),
		nobodyStands,
		among(live),
	);
	return { ...live, tree, stoodIn, outcome, line, passed };
}

/** The line a run on that machine writes with nothing taken or aged. */
const tended = (
	live: { state: string },
	busyAmong: Parameters<typeof tendLeftFolders>[2] = nobodyStands,
) => tendLeftFolders([], [], busyAmong, among(live));

it("tells a session woken where the sweep took its tree where its work is, before its turn and starting none", async () => {
	const live = await takenFromUnderAPark();
	const { tree, outcome, line, passed } = live;

	expect(
		outcome.taken,
		"the tree, its work on a branch a remote holds",
	).toEqual([
		{
			path: tree,
			branch: "parked-work",
			remote: "origin/parked-work",
			why: ENDED_ON_BRANCH,
		},
	]);
	expect([...passed], "the park the run's signs heard of").toEqual([
		[
			PARKED,
			{
				why: "aged",
				stoodIn: tree,
				stood: { top: tree, branch: "parked-work" },
			},
		],
	]);
	expect(line, "what the run's line says of the folder").toEqual({
		treeTaken: { made: 1, folders: [tree], stand: 1, went: [] },
	});
	// All an unattended start asks of the folder its session was made
	// in: that it is a folder the account may enter.
	expect(statSync(tree).isDirectory(), "a folder to start in").toBe(true);
	expect(
		() => accessSync(tree, constants.X_OK),
		"one it may enter",
	).not.toThrow();
	expect(readdirSync(tree), "holding its one file").toEqual([TREE_TAKEN]);

	const pi = fakePi();
	tellTakenTrees(pi);
	start(pi, tree);

	expect(pi.recorded.sentWith, "what the woken session is told").toEqual([
		{
			message: {
				customType: TREE_TAKEN_TOLD,
				content: expect.stringContaining("parked-work"),
				display: true,
				details: { tree, at: expect.any(String) },
			},
			options: { triggerTurn: false },
		},
	]);
	const [told] = pi.recorded.sent;
	expect(
		String(told?.content).split("\n")[0],
		"where the words are said to come from, said first",
	).toBe(
		`Read from ${TREE_TAKEN} in this session's folder, which the work tool's sweep writes where a parked session's tree has gone:`,
	);
	expect(told?.content, "what took the tree").toContain(
		"The work tool's sweep took the tree this session stood in",
	);
	expect(told?.content, "where its work is").toContain("origin/parked-work");
	expect(told?.content, "how to cut it again").toContain(
		"ask the work tool for a tree at parked-work",
	);
	expect(readdirSync(tree), "the file once its one session read it").toEqual(
		[],
	);

	// Started again, as after a reload: nothing is said twice.
	start(pi, tree);
	expect(pi.recorded.sent.length, "tellings after a second start").toBe(1);

	// The session it woke is parked no more and stands there until it
	// ends; then the folder goes.
	clearParked(PARKED);
	const stoodIn = await tended(live, async (paths) => new Set(paths));
	const left = await tended(live);

	expect(stoodIn, "while the session stands in it").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});
	expect(left, "once nothing stands in it").toEqual({
		treeTaken: { made: 0, stand: 0, went: [tree] },
	});
	expect(
		await tended(live),
		"a run on a machine with no folder made again",
	).toEqual({});
});

it("keeps the folder while the session it told is parked there again, whoever stands in it", async () => {
	const live = await takenFromUnderAPark("docs");
	const pi = fakePi();
	tellTakenTrees(pi);
	start(pi, live.stoodIn);

	// Told, its name struck, and parked again where it started: its
	// marker stands and no process of its own does.
	expect(readdirSync(live.stoodIn), "the file once read").toEqual([]);
	expect(await tended(live), "with its park standing there again").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});
	expect(existsSync(live.stoodIn), "the folder its next wake starts in").toBe(
		true,
	);

	clearParked(PARKED);

	expect(await tended(live), "once that park has ended").toEqual({
		treeTaken: { made: 0, stand: 0, went: [live.tree] },
	});
});

it("steers the words into a run that began before the start was reached", async () => {
	// Words only stored while a run goes on are read after it ends.
	const { tree } = await takenFromUnderAPark();
	const pi = fakePi();
	tellTakenTrees(pi);

	start(pi, tree, PARKED, false);

	expect(
		pi.recorded.sentWith.map((one) => one.options),
		"how the words were sent",
	).toEqual([{ triggerTurn: true, deliverAs: "steer" }]);
});

it("makes again the folder of a park found gone among the work tool's trees, by a run that took nothing", async () => {
	// A run that ended after its take and before its line, a reclaim or
	// a release leaves the park's folder gone with nothing to say why.
	const live = await setUp();
	const tree = await live.cut("worktree-released", [
		"-b",
		"released",
		"@",
		"main",
	]);
	parkShown(tree, SWEEP_NUMBERS.parkedFolderDays + 1);
	rmSync(tree, { recursive: true });
	const passed: ParkedPassed = new Map();
	const { sessionFolders } = useSigns(machineBooted, passed);

	await sessionFolders?.();
	const line = await tendLeftFolders(
		[],
		agedParks(passed),
		nobodyStands,
		among(live),
	);

	expect(line, "what the run's line says").toEqual({
		treeTaken: { made: 1, folders: [tree], stand: 1, went: [] },
	});
	const pi = fakePi();
	tellTakenTrees(pi);
	start(pi, tree);
	expect(pi.recorded.sent[0]?.content, "what its session is told").toContain(
		"Nothing here recorded what took it",
	);
});

it("says in the run's line a folder it couldn't make again", async () => {
	const live = await setUp();
	const tree = await landed(live.cut, "parked-work");
	await settle(tree);
	parkShown(tree, SWEEP_NUMBERS.parkedFolderDays + 1);
	const passed: ParkedPassed = new Map();
	const { sessionFolders } = useSigns(machineBooted, passed);
	const outcome = await live.sweep([], undefined, {
		...(sessionFolders === undefined ? {} : { sessionFolders }),
	});
	// Something else put a file where the tree stood before the run ended.
	writeFileSync(tree, "not a folder\n");

	const line = await tendLeftFolders(
		outcome.taken,
		agedParks(passed),
		nobodyStands,
		among(live),
	);

	expect(line).toEqual({
		treeTaken: { made: 0, unmade: 1, unmadeAt: [tree], stand: 0, went: [] },
	});
});

it("takes the tree of a finished quest's park and makes no folder, saying it in the run's line", async () => {
	// Sealing a quest wakes each session parked with it, which ends
	// itself; one still shown parked has no wake left to start it here.
	const done = "QEST-20261201-AAAAAA";
	questIn(join(home, "data"), done, "concluded");

	const { tree, outcome, line, passed } = await takenFromUnderAPark(undefined, {
		daysAgo: 1,
		quest: done,
	});

	expect(
		outcome.taken.map((one) => one.path),
		"the tree a park of one day stood in",
	).toEqual([tree]);
	expect(parkedSaid(passed), "what the run's line says of the park").toEqual({
		parkedFolders: {
			heldDays: 7,
			aged: 0,
			sealed: 1,
			sessions: [PARKED],
			shownParked: 1,
			shownSessions: [PARKED],
		},
	});
	expect(line, "of a folder made again").toEqual({});
	expect(existsSync(tree), "anything at the tree's place").toBe(false);
});

it("still keeps for an aged park the tree its record names, which only its folder stopped keeping", async () => {
	// Every session the mesh shows counts as live, parked or not, so a
	// tree whose record names a parked session stays however long ago
	// it parked; this change lets go only the keeping by its folder.
	const live = await setUp();
	const named = await landed(live.cut, "named-by-its-record");
	const unnamed = await landed(live.cut, "named-by-nothing");
	await settle(named);
	await settle(unnamed);
	const [record] = live.memory.recall().filter((one) => one.path === named);
	if (record !== undefined) {
		live.memory.remember({ ...record, sessions: [PARKED] });
	}
	parkShown(join(home, "elsewhere"), SWEEP_NUMBERS.parkedFolderDays + 30);
	const { liveSessions } = useSigns(machineBooted);

	const outcome = await live.sweepKnowing({
		...(liveSessions === undefined ? {} : { liveSessions }),
	});

	expect(
		outcome.taken.map((one) => one.path),
		"the trees taken",
	).toEqual([unnamed]);
	expect(existsSync(join(named, ".git")), "the tree its record names").toBe(
		true,
	);
});

it.each([
	{
		once: "its park has ended or been cleared, as a boot clears every marker",
		ends: () => clearParked(PARKED),
	},
	{
		once: "the log a wake would start it from is gone",
		ends: () => rmSync(parkedLog(home)),
	},
])("takes the folder away unread once $once", async ({ ends }) => {
	const live = await takenFromUnderAPark("docs");

	expect(await tended(live), "while its park stands and can be woken").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});

	ends();

	expect(await tended(live), "with nothing left to wake there").toEqual({
		treeTaken: { made: 0, stand: 0, went: [live.tree] },
	});
	expect(existsSync(live.tree), "the folder, and the way to it").toBe(false);
});

it("tells only a session the file names, and keeps the file for the one it is for", async () => {
	const { stoodIn } = await takenFromUnderAPark("docs");
	const pi = fakePi();
	tellTakenTrees(pi);

	start(pi, stoodIn, "01a2-another");

	expect(pi.recorded.sent, "said to a session it isn't for").toEqual([]);
	expect(readdirSync(stoodIn), "the file, unread").toEqual([TREE_TAKEN]);
});

it("keeps every folder made again where the machine can't say who stands in one", async () => {
	const live = await takenFromUnderAPark();
	const { tree } = live;
	rmSync(parkedLog(home));

	const kept = await tended(live, async () => undefined);

	expect(kept, "with no park left and a machine that can't say").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});
	expect(readdirSync(tree), "the folder as it was left").toEqual([TREE_TAKEN]);
});

// A run out of file handles read a park's marker as none, and took away
// the folder its session's next wake starts in. Here the marker is gone,
// which a run that reads it takes the folder for: one that can't read
// it has nothing saying so.
it("keeps every folder made again while a fault of the moment keeps a park's marker unread", async () => {
	const live = await takenFromUnderAPark();
	const { tree } = live;
	clearParked(PARKED);
	const unread = () => {
		throw Object.assign(new Error("EMFILE"), { code: "EMFILE" });
	};

	const kept = await tendLeftFolders([], [], nobodyStands, {
		...among(live),
		park: unread,
	});

	expect(kept, "with its park unread and nobody standing there").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});
	expect(readdirSync(tree), "the folder as it was left").toEqual([TREE_TAKEN]);
	expect(await tended(live), "once its marker reads as gone").toEqual({
		treeTaken: { made: 0, stand: 0, went: [tree] },
	});
});

it("names in a run's line the parks the mesh still showed, beside those their records left out", () => {
	const passed: ParkedPassed = new Map([
		["by-its-record", { why: "aged" }],
		["shown-and-aged", { why: "aged", stoodIn: "/work/a" }],
		["shown-and-sealed", { why: "sealed", stoodIn: "/work/b" }],
	]);

	expect(parkedSaid(passed)).toEqual({
		parkedFolders: {
			heldDays: 7,
			aged: 2,
			sealed: 1,
			sessions: ["by-its-record", "shown-and-aged", "shown-and-sealed"],
			shownParked: 2,
			shownSessions: ["shown-and-aged", "shown-and-sealed"],
		},
	});
	expect(agedParks(passed), "those a folder is made again for").toEqual([
		{ session: "shown-and-aged", stoodIn: "/work/a" },
	]);
});
