/**
 * Which sessions this machine's records name as having begun in a
 * folder under a room's trees, for the sweep's pass over them: by a
 * hypha's README, by a session's own record, and by the end of its
 * id; read whole, or said why not. Which arguments ask the sweeper
 * for that pass alone, and which runs keep apart from the room's
 * folders for keeping their state apart from their account's. What
 * keeps the git work of a folder set aside from being kept: a disk
 * without the room. And a
 * pass that may take, made
 * alone under the room's lock. And a folder set aside given back to
 * a living session that asks: under that lock, who asked kept and
 * read from then on as a session of the folder. And a folder no
 * record speaks for: the line a pass says it would be set aside in,
 * after the pass's own, the line every pass says of one a session
 * asked back; what a pass reads of this machine for one is in
 * `lanes-swept-unrecorded.test.ts`.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	laneBack,
	laneBackAsked,
	lanesAsked,
	passAlone,
	passListing,
	sessionsNamed,
	stateApart,
} from "../../../../extensions/quest-workflow/sessions/lanes-swept.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { RecordSeen } from "../../../../lib/internal/quest/sessions/last-living.ts";
import type { SessionRecord } from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { setAside } from "../../../../lib/internal/room/lane-aside.ts";
import { askedBackAt } from "../../../../lib/internal/room/lane-asked-back.ts";
import { missedLines } from "../../../../lib/internal/room/lane-missed.ts";
import type { LanesPassAsk } from "../../../../lib/internal/room/lanes-pass.ts";
import { lies } from "../../../lib/internal/carry/support/machines.ts";
import { writeHypha } from "../support/listed-hypha.ts";

const STARTED = "2026-12-05T08:28:22.516Z";
const LISTED = "01a24551-25de-7528-af05-ab00eba482f1";
const RECORDED = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const SEALED = "QEST-20261101-AAAAAA";
const LIVE = "QEST-20261101-BBBBBB";
const FOLDER = "/room/trees/aaaaaa-1205082752-3b885b54";
const NAMED = "/room/trees/aaaaaa-1210011829-92a86aed";

let root: string;

beforeEach(() => {
	clearDiscoveryCache();
	root = mkdtempSync(join(tmpdir(), "lanes-swept-"));
});

afterEach(() => {
	clearDiscoveryCache();
	rmSync(root, { recursive: true, force: true });
});

/** A session's own record, begun in `cwd`. */
const record = (
	sessionId: string,
	cwd: string,
	over: Partial<SessionRecord> = {},
): RecordSeen => ({
	record: { sessionId, instanceId: "i", cwd, openedAt: STARTED, ...over },
});

/** The reading over the hyphae written under the root and the records `seen`. */
function read(
	folders: readonly string[],
	seen: readonly RecordSeen[] = [],
	unreadAt = Number.NEGATIVE_INFINITY,
) {
	return sessionsNamed(folders, {
		unlisted: () => undefined,
		records: () => ({ seen: [...seen], unreadAt }),
		questsRoot: async () => root,
		askedBack: () => new Map(),
	});
}

describe("the sessions a machine's records name for a folder under its trees", () => {
	it("names the session a hypha's README lists with the folder, with each hypha that names it and whether it is sealed", async () => {
		const listed = [{ id: LISTED, started: STARTED, cwd: FOLDER }];
		writeHypha(root, SEALED, listed, [], "concluded");
		writeHypha(root, LIVE, [{ id: LISTED, started: STARTED }], []);

		const named = await read([FOLDER]);

		expect(typeof named).toBe("object");
		if (typeof named === "string") return;
		const [session] = named.beganIn.get(FOLDER) ?? [];
		expect(session?.id).toBe(LISTED);
		expect(
			[...(session?.harness.hyphae ?? [])].sort((a, b) =>
				a.id.localeCompare(b.id),
			),
		).toEqual([
			{ id: SEALED, sealed: true },
			{ id: LIVE, sealed: false },
		]);
		expect(named.records.get(SEALED)).toBe(join(root, SEALED));
	});

	it.each([
		["open", {}],
		["parked", { closedAt: STARTED, endReason: "parked" }],
		["closed", { closedAt: STARTED, endReason: "quit" }],
	] as const)(
		"names the session whose own record began in the folder, that record %s",
		async (stands, over) => {
			const named = await read([FOLDER], [record(RECORDED, FOLDER, over)]);

			expect(
				typeof named === "string" ? named : named.beganIn.get(FOLDER),
			).toEqual([{ id: RECORDED, harness: { hyphae: [], record: stands } }]);
		},
	);

	it.each([
		["its closed record read first", [{ closedAt: STARTED }, {}]],
		["its open record read first", [{}, { closedAt: STARTED }]],
	] as const)(
		"reads a session with an open record and a closed one as open, %s",
		async (_, overs) => {
			const named = await read(
				[FOLDER],
				overs.map((over) => record(RECORDED, FOLDER, over)),
			);

			expect(
				typeof named === "string"
					? named
					: named.beganIn.get(FOLDER)?.[0]?.harness.record,
			).toBe("open");
		},
	);

	it("names a session for every folder whose name ends as its id does", async () => {
		const twin = "/room/trees/bbbbbb-1211090000-92a86aed";

		const named = await read([NAMED, twin], [record(RECORDED, "/elsewhere")]);

		expect(
			typeof named === "string"
				? named
				: [NAMED, twin].map((one) => named.beganIn.get(one)?.[0]?.id),
		).toEqual([RECORDED, RECORDED]);
	});

	it("names a session whose id ends as the folder's name does, whatever folder its record names", async () => {
		const named = await read([NAMED], [record(RECORDED, "/elsewhere")]);

		expect(
			typeof named === "string" ? named : named.beganIn.get(NAMED)?.[0]?.id,
		).toBe(RECORDED);
	});

	it("names no session for a folder no record names", async () => {
		writeHypha(root, LIVE, [{ id: LISTED, started: STARTED }], []);

		const named = await read([FOLDER], [record(RECORDED, "/elsewhere")]);

		expect(typeof named === "string" ? named : named.beganIn.size).toBe(0);
	});

	it.each([
		["was never closed", {}, "has a record here that was never closed"],
		[
			"says it is parked",
			{ closedAt: STARTED, endReason: "parked" },
			"has a record here that says it is parked",
		],
	] as const)(
		"says a record speaks for a session that began in a folder under it, whose own record %s, and names it no session of the folder's",
		async (_, over, speaks) => {
			const within = `${FOLDER}/src`;

			const named = await read([FOLDER], [record(RECORDED, within, over)]);

			expect(typeof named === "string" ? named : named.beganIn.size).toBe(0);
			expect(typeof named === "string" ? named : named.under.get(FOLDER)).toBe(
				`session ${RECORDED}, which began in ${within} under it, ${speaks}`,
			);
		},
	);

	it("says a record speaks for a session that ran in a folder under it and that a hypha not sealed names", async () => {
		const within = `${FOLDER}/src`;
		writeHypha(root, LIVE, [{ id: LISTED, started: STARTED, cwd: within }], []);

		const named = await read(
			[FOLDER],
			[record(LISTED, "/elsewhere", { closedAt: STARTED, ranIn: within })],
		);

		expect(typeof named === "string" ? named : named.under.get(FOLDER)).toBe(
			`session ${LISTED}, which began in ${within} under it, is named by ${LIVE}, a hypha that is not sealed`,
		);
	});

	it("says no record speaks for a session under it whose own record is closed and whose hyphae are sealed, nor for one in a folder beside it", async () => {
		writeHypha(
			root,
			SEALED,
			[{ id: LISTED, started: STARTED, cwd: `${FOLDER}/src` }],
			[],
			"concluded",
		);

		const named = await read(
			[FOLDER],
			[
				record(LISTED, `${FOLDER}/src`, { closedAt: STARTED }),
				record(RECORDED, `${FOLDER}-beside/src`),
			],
		);

		expect(typeof named === "string" ? named : named.under.size).toBe(0);
	});

	it("names every session a record has with a folder under it, whether or not a record still speaks for it, for the node to be asked of", async () => {
		writeHypha(
			root,
			SEALED,
			[{ id: LISTED, started: STARTED, cwd: `${FOLDER}/src` }],
			[],
			"concluded",
		);

		const named = await read(
			[FOLDER],
			[
				record(RECORDED, "/elsewhere", {
					closedAt: STARTED,
					ranIn: `${FOLDER}/a/b`,
				}),
				record("01a25d87-c885-7bb6-b577-000000000001", `${FOLDER}-beside`),
			],
		);

		expect(typeof named === "string" ? named : [...named.below]).toEqual([
			[FOLDER, [LISTED, RECORDED]],
		]);
		expect(typeof named === "string" ? named : named.beganIn.size).toBe(0);
	});

	it("says why, naming no session, where a session's record wouldn't read", async () => {
		expect(await read([FOLDER], [], 0)).toContain(
			"a session's record on this machine couldn't be read",
		);
	});
});

describe("a run that keeps its state apart from its account's own home", () => {
	const ACCOUNT = "/home/skiff";

	it("is none where neither a home nor a state folder is named apart", () => {
		expect(stateApart({}, ACCOUNT)).toBeUndefined();
		expect(stateApart({ HOME: ACCOUNT }, ACCOUNT)).toBeUndefined();
		expect(
			stateApart({ XDG_STATE_HOME: "/home/skiff/.local/state/" }, ACCOUNT),
		).toBeUndefined();
	});

	it("is a run with a home of its own, which would read every folder as nobody's", () => {
		expect(stateApart({ HOME: "/tmp/a-test" }, ACCOUNT)).toBe(
			"/tmp/a-test/.local/state",
		);
	});

	it("is a run with a state folder of its own, though its home is the account's", () => {
		expect(
			stateApart(
				{ HOME: ACCOUNT, XDG_STATE_HOME: "/tmp/a-test/state" },
				ACCOUNT,
			),
		).toBe("/tmp/a-test/state");
	});
});

describe("a pass that may take, made alone under the room's lock", () => {
	/** A room whose last pass was cut short with a folder moved aside, and a pass over it. */
	function cutShort(standsDown?: string) {
		const trees = join(root, "trees");
		const work = join(trees, ".pi-work");
		const aside = join(work, ".lanes-ended");
		const left = join(aside, "aaaaaa-1205082752-3b885b54");
		mkdirSync(left, { recursive: true });
		const ask: LanesPassAsk = {
			trees,
			listAt: join(root, "sweep-lanes.txt"),
			toldAt: join(root, "sweep-lanes-told.json"),
			machine: "kestrel",
			sessions: async () => new Map(),
			node: async () => new Map(),
			busy: async () => new Set<string>(),
			standsIn: async () => undefined,
			measured: async () => ({ bytes: 0, more: false }),
			take: async () => ({ kind: "stays", why: "never asked", said: false }),
			say: async () => undefined,
			standsDown: async () => standsDown,
		};
		const back = join(trees, "aaaaaa-1205082752-3b885b54");
		return { work, aside, left, back, ask };
	}

	it("settles what a pass cut short left, lists, and lets its lock go", async () => {
		const at = cutShort();

		const lines = await passAlone(at.work, at.aside, at.ask);

		expect(lines).toHaveLength(2);
		expect(lines[0]).toContain(`put ${at.back} back from ${at.left}`);
		expect(lines[1]).toContain("session folders: 1 listed in ");
		expect(lies(join(at.work, ".lanes-pass.lock"))).toBe("gone");
	});

	it("moves and lists nothing while another pass holds the lock", async () => {
		const at = cutShort();
		writeFileSync(join(at.work, ".lanes-pass.lock"), String(process.pid));

		const lines = await passAlone(at.work, at.aside, at.ask);

		expect(lines).toEqual([
			`session folders: none listed: another pass over ${at.ask.trees} runs now, and two never move the same folder; a pass after that one ends lists them`,
		]);
		expect(lies(at.left)).toBe("there");
		expect(lies(join(at.work, ".lanes-pass.lock"))).toBe("there");
	});

	it("takes over a lock whose holder has ended", async () => {
		const at = cutShort();
		writeFileSync(join(at.work, ".lanes-pass.lock"), "2147483646");

		const lines = await passAlone(at.work, at.aside, at.ask);

		expect(lines).toHaveLength(2);
		expect(lies(join(at.work, ".lanes-pass.lock"))).toBe("gone");
	});

	it("settles nothing while it stands down", async () => {
		const at = cutShort("the person is on a call");

		const lines = await passAlone(at.work, at.aside, at.ask);

		expect(lines).toHaveLength(1);
		expect(lies(at.left)).toBe("there");
	});

	const NOW = Date.parse("2026-12-18T17:24:40Z");

	/** The pass of `at` reading the folders no record speaks for, each last written when `newest` says. */
	const unrecording = (
		at: ReturnType<typeof cutShort>,
		newest = Date.parse("2026-12-03T18:55:57Z"),
	): LanesPassAsk & { unrecorded: { knownAt: string } } => ({
		...at.ask,
		now: () => NOW,
		measured: async () => ({ bytes: 1_470_505_071, more: false }),
		unrecorded: {
			knownAt: join(root, "sweep-lanes-unrecorded.json"),
			nodeAnswers: async () => undefined,
			trees: at.ask.trees,
			place: join(at.work, ".lanes-aside"),
			machine: "kestrel",
			record: () => undefined,
			standsIn: async () => undefined,
			held: async () => [],
			spokenUnder: () => undefined,
			nodeSpeaks: async () => undefined,
			newest: async () => ({ at: newest, whole: true }),
			journal: () => true,
			goes: "once its quiet days have passed",
			back: (name) => `Ask for ${name}.`,
			now: () => NOW,
		},
	});

	it("writes nothing of what it read of the folders no record speaks for where it only lists, under no lock", async () => {
		const at = cutShort();
		const said = unrecording(at);
		await passAlone(at.work, at.aside, said);
		const kept = readFileSync(said.unrecorded.knownAt, "utf8");
		const listing = {
			...unrecording(at, NOW),
			standsDown: async () => "it was asked only to list",
		};

		const lines = await passListing(listing);

		expect(lines).toHaveLength(1);
		expect(lines[0]).toContain("1 kept where they stand");
		expect(kept).toContain('"said"');
		expect(readFileSync(said.unrecorded.knownAt, "utf8")).toBe(kept);
	});

	it("says after its own line, in a line of its own, each folder no record speaks for that it would set aside", async () => {
		const at = cutShort();
		const quiet = join(at.ask.trees, "aaaaaa-1203185557-69af73e7");
		mkdirSync(quiet);
		const ask = unrecording(at);

		const lines = await passAlone(at.work, at.aside, ask);

		const would = (folder: string) =>
			`session folders: would set aside ${folder}, holding 1470505071 bytes: no record on this machine speaks for it (no record on this machine names a session that began in it), nothing was written in it since 2026-12-03T18:55:57.000Z, over 7 days, and nothing stands in it; this pass is the first to find it so and only says it, and a pass on a later day (UTC) sets it aside where every pass until then still reads it so`;
		expect(lines[1]).toContain("session folders: 2 listed in ");
		expect(lines.slice(2)).toEqual([would(quiet), would(at.back)]);
		expect(lies(quiet)).toBe("there");
	});
});

describe("a folder set aside, asked back by a session", () => {
	const NAME = "aaaaaa-1205082752-3b885b54";

	/** A room with one folder set aside, and the asking for it by RECORDED as the node says it stands. */
	function setAsideRoom(stands: "runs" | "parked" | "ended" | "unknown") {
		const trees = join(root, "trees");
		const work = join(trees, ".pi-work");
		const stood = join(trees, NAME);
		mkdirSync(stood, { recursive: true });
		writeFileSync(join(stood, "build.bin"), "whole\n");
		const at = "2026-12-18T12:00:00.000Z";
		const set = setAside(stood, join(work, ".lanes-aside"), NAME, {
			stood,
			machine: "kestrel",
			session: LISTED,
			whose: "its hypha has ended",
			why: "more than 400 files lie in it",
			movedAt: at,
			quietSince: at,
			back: "Ask for it by its name.",
		});
		if ("why" in set) throw new Error(set.why);
		const backAt = join(root, "sweep-lanes-back.json");
		const asking = {
			work,
			trees,
			backAt,
			name: NAME,
			asker: RECORDED,
			node: async () => new Map([[RECORDED, stands]]),
		};
		return { stood, set: set.at, backAt, asking };
	}

	it("is not given back where the file of who asked doesn't read, which is left as it was: written anew it would forget the living askers of other folders", async () => {
		const at = setAsideRoom("runs");
		writeFileSync(at.backAt, "{not whole");

		const back = await laneBack(at.asking);

		expect(back).toMatchObject({ given: false });
		expect(back.line).toContain("doesn't read");
		expect(readFileSync(at.backAt, "utf8")).toBe("{not whole");
		expect(lies(at.set)).toBe("there");
	});

	it("is given back whole to a session the node says runs, who asked kept beside the list", async () => {
		const at = setAsideRoom("runs");

		const back = await laneBack(at.asking);

		expect(back).toMatchObject({ given: true });
		expect(back.line).toContain(
			`session folders: ${at.stood} is given back whole to session ${RECORDED}`,
		);
		expect(readFileSync(join(at.stood, "build.bin"), "utf8")).toBe("whole\n");
		expect(lies(at.set)).toBe("gone");
		expect(askedBackAt(at.backAt)).toEqual(new Map([[at.stood, [RECORDED]]]));
		expect(lies(join(at.asking.work, ".lanes-pass.lock"))).toBe("gone");
	});

	it.each(["ended", "unknown"] as const)(
		"stays aside for a session the node says is %s, and nobody is kept as having asked",
		async (stands) => {
			const at = setAsideRoom(stands);

			const back = await laneBack(at.asking);

			expect(back).toMatchObject({ given: false });
			expect(back.line).toContain(`${NAME} wasn't given back: session`);
			expect(lies(at.set)).toBe("there");
			expect(lies(at.stood)).toBe("gone");
			expect(lies(at.backAt)).toBe("gone");
		},
	);

	it("stays aside where the node's word can't be read", async () => {
		const at = setAsideRoom("runs");

		const back = await laneBack({
			...at.asking,
			node: async () => "no node's socket stands on this machine",
		});

		expect(back).toEqual({
			given: false,
			line: `session folders: ${NAME} wasn't given back: session ${RECORDED} is no living session here (no node's socket stands on this machine), and only a living session is given a folder back`,
		});
		expect(lies(at.set)).toBe("there");
	});

	it("stays aside while a pass holds the lock", async () => {
		const at = setAsideRoom("runs");
		writeFileSync(
			join(at.asking.work, ".lanes-pass.lock"),
			String(process.pid),
		);

		const back = await laneBack(at.asking);

		expect(back).toMatchObject({ given: false });
		expect(back.line).toContain("a pass over");
		expect(lies(at.set)).toBe("there");
	});

	it("is read from then on as a folder its asker began in, so it stays while the asker lives", async () => {
		const named = await sessionsNamed([FOLDER], {
			unlisted: () => undefined,
			records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
			questsRoot: async () => root,
			askedBack: () => new Map([[FOLDER, [RECORDED]]]),
		});

		expect(
			typeof named === "string" ? named : named.beganIn.get(FOLDER),
		).toEqual([{ id: RECORDED, harness: { hyphae: [] } }]);
	});

	it("leaves every folder not known where the file of who asked doesn't read", async () => {
		const backAt = join(root, "sweep-lanes-back.json");
		writeFileSync(backAt, "{ half a file");

		const named = await sessionsNamed([FOLDER], {
			unlisted: () => undefined,
			records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
			questsRoot: async () => root,
			askedBack: () => askedBackAt(backAt),
		});

		expect(named).toMatch(
			/^the file of who asked for a folder back, \S+, doesn't read/,
		);
		expect(askedBackAt(join(root, "none.json"))).toEqual(new Map());
	});

	it("is kept, where it was set aside as a folder no record spoke for, as the sign of a living session's record missed, and said by every pass while it stands again", async () => {
		const trees = join(root, "trees");
		const stood = join(trees, NAME);
		mkdirSync(stood, { recursive: true });
		const at = "2026-12-18T12:00:00.000Z";
		const set = setAside(stood, join(trees, ".pi-work", ".lanes-aside"), NAME, {
			stood,
			machine: "kestrel",
			session: "",
			whose: "no record on this machine names a session that began in it",
			why: "nothing was written in it for over 7 days",
			movedAt: at,
			quietSince: at,
			back: "Ask for it by its name.",
			unrecorded: true,
		});
		if ("why" in set) throw new Error(set.why);
		const missed = join(root, "sweep-lanes-missed.json");

		const back = await laneBack({
			work: join(trees, ".pi-work"),
			trees,
			backAt: join(root, "sweep-lanes-back.json"),
			missedAt: missed,
			name: NAME,
			asker: RECORDED,
			node: async () => new Map([[RECORDED, "runs" as const]]),
			now: () => Date.parse("2026-12-19T09:00:00Z"),
		});

		expect(back).toMatchObject({ given: true });
		expect(back.line).toContain(
			"It was set aside as a folder no record spoke for, so a record of a living session was missed, which this machine's sweep says at each pass while the folder stands",
		);
		expect(missedLines(missed)).toEqual([
			`session folders: ${stood} was set aside on ${at} as a folder no record spoke for, and session ${RECORDED} asked for it back on 2026-12-19T09:00:00.000Z: a living session's folder was set aside, which whoever keeps the rule that set it aside is owed word of`,
		]);
		rmSync(stood, { recursive: true });
		expect(missedLines(missed)).toEqual([]);
	});

	it("keeps no such sign of a folder set aside as an ended session's", async () => {
		const at = setAsideRoom("runs");
		const missed = join(root, "sweep-lanes-missed.json");

		const back = await laneBack({ ...at.asking, missedAt: missed });

		expect(back).toMatchObject({ given: true });
		expect(back.line).not.toContain("no record spoke for");
		expect(lies(missed)).toBe("gone");
		expect(missedLines(missed)).toEqual([]);
	});

	it("is asked for by its name after the sweeper's argument", () => {
		expect(laneBackAsked([`--session-folders-back=${NAME}`])).toBe(NAME);
		expect(laneBackAsked(["--session-folders"])).toBeUndefined();
		expect(lanesAsked([`--session-folders-back=${NAME}`])).toBeUndefined();
	});
});

describe("the arguments that ask the sweeper for the pass over session folders alone", () => {
	it("ask for the pass, or for it only to list, and otherwise for a sweep", () => {
		expect(lanesAsked(["--session-folders"])).toEqual({ listOnly: false });
		expect(lanesAsked(["--session-folders=list"])).toEqual({ listOnly: true });
		expect(lanesAsked([])).toBeUndefined();
		expect(lanesAsked(["--folders"])).toBeUndefined();
	});
});
