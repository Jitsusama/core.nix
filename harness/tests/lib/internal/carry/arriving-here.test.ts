/**
 * What the machine's pi-carry hands an arrival that only a room
 * exercises, driven through a room made here and real git: whether a
 * pi runs the arriving session is read from its record with an
 * unknown counted as running, a folder moved is told of before its
 * tree's line is said, every line is kept for the end, and a tree
 * that came is listed in its quest's record for this machine.
 */

import {
	existsSync,
	readdirSync,
	readFileSync,
	renameSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type ArrivalLine,
	arrive,
} from "../../../../lib/internal/carry/arrive.ts";
import { arrivingHere } from "../../../../lib/internal/carry/arriving-here.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../lib/mesh/steer.ts";
import { listsAs } from "./support/along.ts";
import { fakeClock, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { printOf, returningTo, TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A session's record whose pi ended and is gone from this machine. */
const ENDED = {
	sessionId: SESSION,
	instanceId: "i-here",
	cwd: "/home/w/wharf/trees/app/src",
	openedAt: "2026-01-01T00:00:00.000Z",
	closedAt: "2026-01-02T00:00:00.000Z",
	process: {
		hostId: hostname(),
		// Past any pid a kernel gives.
		pid: 2 ** 22 + 7,
		startToken: "Thu Jan  1 00:00:00 2026",
	},
};

/** The steers waiting on the session, taken as it would take them. */
function steersOf(root: string): readonly string[] {
	return takeSteers(inboxOf(root, sessionAddress(SESSION)), "1").steers.map(
		({ text }) => text,
	);
}

/** The trees the carried quest's README among `quests` lists. */
function listedIn(quests: string) {
	const readme = readFileSync(join(quests, QUEST, "README.md"), "utf8");
	return parseQuestFrontMatter(readme)?.frontMatter.trees ?? [];
}

/**
 * A session carried back to a room where the tree it left stands, and
 * what the machine hands its arrival, made from folders of this test:
 * a registry holding `record` as the session's, where it is given,
 * and `quests` as the machine's quests.
 */
async function returning(record?: string, quests = folder(made, "quests")) {
	const back = await returningTo(made);
	const registry = folder(made, "registry");
	if (record !== undefined) {
		writeFileSync(join(registry, `${SESSION}.json`), record);
	}
	const steers = folder(made, "steer");
	const heard: ArrivalLine[] = [];
	const warned: string[] = [];
	/** The steers that waited on the session as each tree's line was said. */
	const toldBy: (readonly string[])[] = [];
	const { trees, store, making, aside } = back.room;
	const here = arrivingHere({
		session: SESSION,
		quest: join(quests, QUEST),
		registry,
		steers,
		records: back.records,
		room: { trees, store, making, aside },
		say: (line) => {
			heard.push(line);
			if (line.kind === "tree") toldBy.push(steersOf(steers));
		},
		warn: (line) => warned.push(line),
	});
	/** Arrives with what the machine hands it, origin out of reach. */
	const arrives = async () => {
		const away = `${back.room.origin}.away`;
		renameSync(back.room.origin, away);
		try {
			return await arrive({
				exec,
				from: back.from,
				session: SESSION,
				home: back.room.home,
				scratch: scratchOf(back.from),
				sessions: folder(made, "store"),
				clock: fakeClock(),
				timed: () => {},
				takeNotes: async (_quest, notes) => notes.length,
				trees: join(back.room.home, TREES),
				records: back.records,
				working: () => [],
				...here.arriving,
			});
		} finally {
			renameSync(away, back.room.origin);
		}
	};
	return { ...back, here, arrives, heard, warned, toldBy, steers };
}

describe("what the machine hands an arrival on a room", () => {
	it("has the tree a session left put aside, and the session told of it before its tree's line is said, where its record says its pi is gone", async () => {
		const { room, here, arrives, heard, warned, toldBy, steers, stood } =
			await returning(JSON.stringify(ENDED));

		const whole = await arrives();

		const [kept] = readdirSync(room.aside);
		const aside = join(room.aside, kept ?? "");
		expect(whole, "it arrived whole").toBe(true);
		expect(heard.find((line) => line.kind === "tree")).toMatchObject({
			did: "cloned",
			earlier: aside,
		});
		expect(printOf(aside), "everything in the tree put aside").toBe(stood);
		expect(toldBy, "what it was told by the time its line was said").toEqual([
			[expect.stringContaining(`is kept at "${aside}"`)],
		]);
		expect(here.said, "the lines kept for the end").toEqual(heard);
		expect(here.ended(true), "what was left to tell").toEqual([]);
		expect(steersOf(steers), "told of once").toEqual([]);
		expect(warned).toEqual([]);
	});

	it("has that tree put aside where the session has no record here, as one no pi here ever ran", async () => {
		const { room, arrives } = await returning();

		const whole = await arrives();

		expect(whole, "it arrived whole").toBe(true);
		expect(readdirSync(room.aside), "what was put aside").toHaveLength(1);
	});

	it.each([
		["is half written", '{"sessionId": "01a1'],
		[
			"names no process and no close",
			JSON.stringify({ ...ENDED, process: undefined, closedAt: undefined }),
		],
		[
			"names a process on a machine this one can't ask of",
			JSON.stringify({
				...ENDED,
				process: { ...ENDED.process, hostId: "another-machine" },
				closedAt: undefined,
			}),
		],
	])(
		"leaves that tree where it stands, as one a pi may run, where the session's record %s",
		async (_what, record) => {
			const { room, tree, stood, arrives, heard, toldBy } =
				await returning(record);

			const whole = await arrives();

			expect(whole, "it arrived whole").toBe(false);
			expect(heard.find((line) => line.kind === "tree")).toMatchObject({
				did: "refused",
				why: expect.stringContaining(
					"a pi on this machine runs this session by now",
				),
			});
			expect(printOf(tree), "everything in the tree").toBe(stood);
			expect(
				existsSync(room.aside) ? readdirSync(room.aside) : [],
				"what was put aside",
			).toEqual([]);
			expect(toldBy, "nothing was moved, so nothing told").toEqual([[]]);
		},
	);

	it("lists the tree that came in its quest's record for this machine, where the quest lists it on the machine it left", async () => {
		const quests = folder(made, "quests");
		const { tree, arrives, warned, here } = await returning(undefined, quests);
		// Wharf names the folder its checkout's `src` stands in.
		const named = dirname(tree);
		listsAs({ quests }, QUEST, [
			{ path: named, providerId: "room-tree", host: "kestrel" },
		]);

		const whole = await arrives();

		expect(whole, "it arrived whole").toBe(true);
		expect(listedIn(quests).at(-1)).toEqual({
			path: named,
			providerId: "room-tree",
			branch: "topic",
			origin: "adopted",
			host: hostname(),
		});
		expect(here.laid(), "what its record keeps").toEqual({ listed: [named] });
		expect(warned).toEqual([]);
	});

	it("lists once, as it first says which sessions stand here, the trees that came and the records name the session on", () => {
		const quests = folder(made, "quests");
		const [came, refused, unheld, late] = ["a", "b", "c", "d"].map((name) =>
			folder(made, name),
		);
		listsAs(
			{ quests },
			QUEST,
			[came, refused, unheld, late].map((path) => ({
				path: path ?? "",
				providerId: "p",
				host: "kestrel",
			})),
		);
		const here = arrivingHere({
			session: SESSION,
			quest: join(quests, QUEST),
			registry: folder(made, "registry"),
			steers: folder(made, "steer"),
			records: join(folder(made, "records"), "cut"),
			room: undefined,
			say: () => {},
			warn: () => {},
		});
		const line = (path: string | undefined) =>
			({ kind: "tree", path: path ?? "", branch: "topic" }) as const;
		const listedHere = () =>
			listedIn(quests)
				.filter(({ host }) => host === hostname())
				.map(({ path }) => path);

		here.arriving.say({ ...line(came), did: "cloned" });
		here.arriving.say({ ...line(refused), did: "refused", why: "In the way." });
		here.arriving.say({
			...line(unheld),
			did: "fetched",
			unheld: "Stood here.",
		});
		expect(listedHere(), "before the sessions are said").toEqual([]);

		here.arriving.say({ kind: "sessions", sessions: [] });
		expect(listedHere(), "as the sessions are said").toEqual([came]);
		expect(here.laid()).toEqual({ listed: [came] });

		here.arriving.say({ ...line(late), did: "cloned" });
		here.arriving.say({ kind: "sessions", sessions: [] });
		expect(listedHere(), "as they are said again").toEqual([came]);
	});

	it("warns of the trees whose quest's record it couldn't read, and keeps them for its record", () => {
		const quests = folder(made, "quests");
		const path = folder(made, "tree");
		listsAs({ quests }, QUEST, [{ path, providerId: "p", host: "kestrel" }]);
		// A README that reads as no quest's says nothing of its trees.
		writeFileSync(join(quests, QUEST, "README.md"), "# No front matter\n");
		const warned: string[] = [];
		const here = arrivingHere({
			session: SESSION,
			quest: join(quests, QUEST),
			registry: folder(made, "registry"),
			steers: folder(made, "steer"),
			records: join(folder(made, "records"), "cut"),
			room: undefined,
			say: () => {},
			warn: (line) => warned.push(line),
		});

		here.arriving.say({ kind: "tree", path, branch: "topic", did: "cloned" });
		here.arriving.say({ kind: "sessions", sessions: [] });

		expect(warned).toEqual([expect.stringContaining(`"${path}"`)]);
		expect(here.laid()).toEqual({
			unlisted: { why: expect.any(String), of: [path] },
		});
	});

	it("hands on the room it is given, and none on a machine that is no room", () => {
		const room = { trees: "/t", store: "/s", making: "/m", aside: "/a" };
		const given = {
			session: SESSION,
			quest: folder(made, "quest"),
			registry: folder(made, "registry"),
			steers: folder(made, "steer"),
			records: join(folder(made, "records"), "cut"),
			say: () => {},
			warn: () => {},
		};

		expect(arrivingHere({ ...given, room }).arriving.room).toBe(room);
		expect(
			arrivingHere({ ...given, room: undefined }).arriving.room,
		).toBeUndefined();
	});

	it("keeps what of its quest's scratch was laid for the arrival's records, and warns of what stayed", () => {
		const warned: string[] = [];
		const here = arrivingHere({
			session: SESSION,
			quest: folder(made, "quest"),
			registry: folder(made, "registry"),
			steers: folder(made, "steer"),
			records: join(folder(made, "records"), "cut"),
			room: undefined,
			say: () => {},
			warn: (line) => warned.push(line),
		});
		const laid = {
			laid: true,
			files: 2,
			bytes: 8,
			stayed: [{ path: "notes.md", why: "newer here", needed: true }],
			stayedNeeded: 1,
		};

		expect(here.laid(), "none named, none said").toEqual({});
		here.arriving.scratchLaid?.(laid, "skiff");

		expect(here.laid()).toEqual({ scratch: laid });
		expect(warned).toEqual([
			"its hypha's scratch was laid but for these, which stay as they stand here: notes.md (newer here)",
		]);
	});

	it("keeps what an earlier arrival's record said of the scratch's parts taken, for this one's records", () => {
		const here = arrivingHere({
			session: SESSION,
			quest: folder(made, "quest"),
			registry: folder(made, "registry"),
			steers: folder(made, "steer"),
			records: join(folder(made, "records"), "cut"),
			room: undefined,
			say: () => {},
			warn: () => {},
		});
		const taken = {
			parts: 2,
			bytes: 4096,
			sha256: "a".repeat(64),
			at: "2026-12-16T12:05:00.000Z",
		};

		here.arriving.partsTaken?.(taken);

		expect(here.laid()).toEqual({ scratchPartsTaken: taken });
	});

	it("keeps each line it says, and tells as it ends of a tree the records don't name the session on", () => {
		const steers = folder(made, "steer");
		const heard: ArrivalLine[] = [];
		const here = arrivingHere({
			session: SESSION,
			quest: folder(made, "quest"),
			registry: folder(made, "registry"),
			steers,
			records: join(folder(made, "records"), "cut"),
			room: undefined,
			say: (line) => heard.push(line),
			warn: () => {},
		});
		const line: ArrivalLine = {
			kind: "tree",
			path: "/home/w/src/lib",
			branch: "topic",
			did: "fetched",
			unheld: "It stood here before.",
		};

		here.arriving.say(line);

		expect(heard, "said where its lines go").toEqual([line]);
		expect(steersOf(steers), "before the arrival ends").toEqual([]);
		// A tree on this machine is told of whichever copy answers, so
		// where the trees a carry left are withheld this one still goes.
		expect(here.ended(false), "the steers written").toHaveLength(1);
		expect(steersOf(steers)).toEqual([
			expect.stringContaining('"/home/w/src/lib": It stood here before.'),
		]);
	});
});
