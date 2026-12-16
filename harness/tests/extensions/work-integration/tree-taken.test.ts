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
	mkdtempSync,
	readdirSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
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
import {
	clearParked,
	writeParked,
} from "../../../lib/internal/session/park.ts";
import { presenceFileName } from "../../../lib/mesh/presence.ts";
import {
	disposeAll,
	landed,
	settle,
	setUp,
} from "../../core/work/support/sweep-live.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import { presence } from "../../support/worker-node.ts";

let home: string;

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "tree-taken-told-"));
	vi.stubEnv("XDG_STATE_HOME", join(home, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(home, "data"));
});

afterEach(() => {
	disposeAll();
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

const DAY_MS = 24 * 60 * 60 * 1000;

/** The session parked in every case. */
const PARKED = "01a2-parked";

/** Nothing on the machine works in any tree asked of. */
const nobodyStands = async () => new Set<string>();

/** Start `session` in `folder`, as pi tells every extension. */
function start(pi: FakePi, folder: string, session = PARKED): void {
	for (const handler of pi.recorded.handlers.get("session_start") ?? []) {
		handler(
			{ type: "session_start", reason: "resume" },
			{ cwd: folder, sessionManager: { getSessionId: () => session } },
		);
	}
}

/** This test's own state folder for `slug`, as the harness names it. */
const stateOf = (slug: string) =>
	join(home, "state", "pi", "agentic-harness.pi", slug);

/**
 * Show {@link PARKED} on the mesh as parked `daysAgo` in `folder`: its
 * presence, its park's marker and the log it starts again from.
 */
function parkShown(folder: string, daysAgo: number): void {
	const shown = join(stateOf("mesh-workflow"), "presence");
	mkdirSync(shown, { recursive: true });
	writeFileSync(
		join(shown, presenceFileName(PARKED)),
		JSON.stringify({ ...presence(PARKED), state: "parked", cwd: folder }),
	);
	const sessionFile = join(home, "parked.jsonl");
	writeFileSync(sessionFile, "");
	writeParked({
		session: PARKED,
		sessionFile,
		cwd: folder,
		addresses: ["W0RK3R"],
		parkedAt: new Date(Date.now() - daysAgo * DAY_MS).toISOString(),
		pid: 1,
		wake: "",
	});
}

/**
 * A tree on a pushed branch that only a park of eight days stands in,
 * swept as a run sweeps: by the run's own signs, which hear of the
 * park, and with the folder it stood in tended as the run ends.
 */
async function takenFromUnderAPark(stoodBelow?: string) {
	const live = await setUp();
	const tree = await landed(live.cut, "parked-work");
	await settle(tree);
	const stoodIn = stoodBelow === undefined ? tree : join(tree, stoodBelow);
	mkdirSync(stoodIn, { recursive: true });
	parkShown(stoodIn, SWEEP_NUMBERS.parkedFolderDays + 1);
	const passed: ParkedPassed = new Map();
	const { sessionFolders } = useSigns(machineBooted, passed);
	const outcome = await live.sweep([], undefined, {
		...(sessionFolders === undefined ? {} : { sessionFolders }),
	});
	const line = await tendLeftFolders(
		outcome.taken,
		agedParks(passed),
		nobodyStands,
	);
	return { ...live, tree, stoodIn, outcome, line, passed };
}

it("tells a session woken where the sweep took its tree where its work is, before its turn and starting none", async () => {
	const { tree, outcome, line, passed } = await takenFromUnderAPark();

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
		[PARKED, { why: "aged", stoodIn: tree, stood: { branch: "parked-work" } }],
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

	// The session it woke stands there until it ends; then the folder goes.
	const stoodIn = await tendLeftFolders(
		[],
		[],
		async (paths) => new Set(paths),
	);
	const left = await tendLeftFolders([], [], nobodyStands);

	expect(stoodIn, "while the session stands in it").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});
	expect(left, "once nothing stands in it").toEqual({
		treeTaken: { made: 0, stand: 0, went: [tree] },
	});
	expect(
		await tendLeftFolders([], [], nobodyStands),
		"a run on a machine with no folder made again",
	).toEqual({});
});

it.each([
	{
		once: "its park has ended or been cleared, as a boot clears every marker",
		ends: () => clearParked(PARKED),
	},
	{
		once: "the log a wake would start it from is gone",
		ends: () => rmSync(join(home, "parked.jsonl")),
	},
])("takes the folder away unread once $once", async ({ ends }) => {
	const { tree } = await takenFromUnderAPark("docs");

	expect(
		await tendLeftFolders([], [], nobodyStands),
		"while its park stands and can be woken",
	).toEqual({ treeTaken: { made: 0, stand: 1, went: [] } });

	ends();

	expect(
		await tendLeftFolders([], [], nobodyStands),
		"with nothing left to wake there",
	).toEqual({ treeTaken: { made: 0, stand: 0, went: [tree] } });
	expect(existsSync(tree), "the folder, and the way to it").toBe(false);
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
	const { tree } = await takenFromUnderAPark();
	rmSync(join(home, "parked.jsonl"));

	const tended = await tendLeftFolders([], [], async () => undefined);

	expect(tended, "with no park left and a machine that can't say").toEqual({
		treeTaken: { made: 0, stand: 1, went: [] },
	});
	expect(readdirSync(tree), "the folder as it was left").toEqual([TREE_TAKEN]);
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
