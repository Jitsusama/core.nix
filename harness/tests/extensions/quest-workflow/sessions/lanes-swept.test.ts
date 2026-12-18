/**
 * Which sessions this machine's records name as having begun in a
 * folder under a room's trees, for the sweep's pass over them: by a
 * hypha's README, by a session's own record, and by the end of its
 * id; read whole, or said why not. Which arguments ask the sweeper
 * for that pass alone, and which runs keep apart from the room's
 * folders for keeping their state apart from their account's. What
 * keeps a folder from a take whoever's it is: a mount lying in it,
 * and tree records that can't be read. What keeps the git work of a
 * folder set aside from being kept: a disk without the room. And a
 * pass that may take, made
 * alone under the room's lock. And a folder set aside given back to
 * a living session that asks: under that lock, who asked kept and
 * read from then on as a session of the folder.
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
	askedBackAt,
	heldUnread,
	laneBack,
	laneBackAsked,
	lanesAsked,
	mountedUnder,
	noRoomAt,
	passAlone,
	sessionsNamed,
	stateApart,
} from "../../../../extensions/quest-workflow/sessions/lanes-swept.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { RecordSeen } from "../../../../lib/internal/quest/sessions/last-living.ts";
import type { SessionRecord } from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { setAside } from "../../../../lib/internal/room/lane-aside.ts";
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

describe("a mount lying in a folder, which a take would empty", () => {
	const table = (...points: string[]) =>
		points
			.map((point) => `36 25 0:32 / ${point} rw,relatime - tmpfs tmpfs rw`)
			.join("\n");

	it("keeps the folder it lies under, and the folder it is", () => {
		const mounts = () => table("/", `${FOLDER}/repo/mnt`, NAMED);

		expect(mountedUnder(FOLDER, mounts)).toBe(
			`a mount lies in it at ${FOLDER}/repo/mnt, which a take would empty`,
		);
		expect(mountedUnder(NAMED, mounts)).toContain(`at ${NAMED},`);
	});

	it("reads a mount point as the table writes a space in one", () => {
		expect(
			mountedUnder(FOLDER, () => table(`${FOLDER}/my\\040disk`)),
		).toContain(`at ${FOLDER}/my disk,`);
	});

	it("keeps no folder for a mount beside it or over it", () => {
		expect(
			mountedUnder(FOLDER, () => table("/", "/room", `${FOLDER}-more`)),
		).toBeUndefined();
	});

	it("keeps the folder where the mounts can't be read", () => {
		expect(
			mountedUnder(FOLDER, () => {
				throw new Error("EACCES: permission denied");
			}),
		).toContain("this machine's mounts couldn't be read (EACCES");
	});
});

describe("the room a disk has for the keep of a folder's git work", () => {
	const disk = (blocks: number, bfree: number) => () => ({ blocks, bfree });

	it("is there while the disk is under four fifths full, the place for keeps made", () => {
		const place = join(root, ".pi-work", ".lanes-kept");

		expect(noRoomAt(place, disk(1000, 201))).toBeUndefined();
		expect(lies(place)).toBe("there");
	});

	it("is not there from four fifths full, said with how full it is", () => {
		expect(noRoomAt(root, disk(1000, 200))).toBe(
			`the disk ${root} lies on is 80% full, and a keep is made only under 80%`,
		);
	});

	it("is not there on a disk that can't be asked, or says it holds nothing", () => {
		expect(
			noRoomAt(root, () => {
				throw new Error("ENOSYS: not implemented");
			}),
		).toContain("couldn't be asked (ENOSYS");
		expect(noRoomAt(root, disk(0, 0))).toContain("is 100% full");
	});

	it("is asked of this machine's own disk unless told", () => {
		expect(noRoomAt(root) ?? "room").toMatch(/^room$|% full/);
	});
});

describe("the records of who holds which tree, before a take", () => {
	it("keep no folder where none was ever written", () => {
		expect(heldUnread(join(root, "never"))).toBeUndefined();
	});

	it("keep no folder where they can be listed", () => {
		expect(heldUnread(root)).toBeUndefined();
	});

	it("keep every folder where they can't be listed", () => {
		const file = join(root, "records");
		writeFileSync(file, "");

		expect(heldUnread(file)).toContain(
			`the tree records in ${file} couldn't be read (ENOTDIR`,
		);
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
