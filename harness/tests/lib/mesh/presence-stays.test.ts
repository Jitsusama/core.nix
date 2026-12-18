/**
 * Why a session stays on the machine it was started on, as its presence
 * says it: the sentence its start gave, held to its shape, the same
 * through a reload and through every way back into the same session on
 * its machine, nothing on a machine it was carried to, and taken only
 * while the machine has fewer than its most.
 */
import { describe, expect, it } from "vitest";
import { localPeer } from "../../../lib/mesh/peer.ts";
import { presenceFrom } from "../../../lib/mesh/presence.ts";
import {
	MOST_STAYING,
	STAYS_VARIABLE,
	type Staying,
	type Stays,
	staysGivenOf,
	staysHandedOn,
	staysSaid,
	staysSettled,
	staysTold,
	takeStays,
	WHY_MOST,
	whyOf,
} from "../../../lib/mesh/presence-stays.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";
import {
	presence,
	session,
	surroundingsAt,
} from "./presence/support/presences.ts";

const root = scratchFolder("mesh-stays-");

/** A word as a session took it from the cell that started it. */
const word: Stays = {
	why: "it asks root of the cloud machines by a key kept here",
	by: "7M6JKG",
	at: "2026-12-18T09:00:00.000Z",
};

/** An environment as a session holds its own, which a take changes. */
const environment = (values: Record<string, string>) => {
	const held = new Map(Object.entries(values));
	return {
		get: (name: string) => held.get(name),
		delete: (name: string) => {
			held.delete(name);
		},
		holds: (name: string) => held.has(name),
	};
};

describe("a why, as a start gives it", () => {
	it("is its sentence on one line", () => {
		expect(whyOf("  it reads\n the key\tkept here ")).toBe(
			"it reads the key kept here",
		);
	});

	it("is taken at the most characters a why may have, uncut", () => {
		const longest = `a${"b".repeat(WHY_MOST - 1)}`;

		expect(whyOf(longest)).toBe(longest);
	});

	it.each([
		["empty", ""],
		["only spaces", " \n\t "],
		["without a letter", "--- 12 ..."],
		["one character past the most", `a${"b".repeat(WHY_MOST)}`],
		["a count", 3],
		["a yes", true],
		["a list", ["it stays"]],
	])("is nothing where it is %s", (_, value) => {
		expect(whyOf(value)).toBeUndefined();
	});
});

describe("what a start hands on", () => {
	it("names the cell that gave the word", () => {
		expect(staysGivenOf({ why: "the key is here", by: "7M6JKG" })).toEqual({
			why: "the key is here",
			by: "7M6JKG",
		});
	});

	it.each([
		["none is said", undefined],
		["it is the person's name", "person"],
		["it is a sentence", "the cell that asked"],
		["it is a count", 7],
	])("names no cell where %s", (_, by) => {
		expect(staysGivenOf({ why: "the key is here", by })).toEqual({
			why: "the key is here",
		});
	});

	it.each([
		["a sentence alone", "the key is here"],
		["nothing", undefined],
		["a why that is no sentence", { why: "...", by: "7M6JKG" }],
	])("is nothing where it is %s", (_, value) => {
		expect(staysGivenOf(value)).toBeUndefined();
	});
});

describe("why it stays, as a presence read from disk says it", () => {
	it("is kept as it was said", () => {
		expect(presenceFrom(presence({ stays: word }))?.stays).toEqual(word);
	});

	it("keeps a word no cell gave, naming none", () => {
		const { by: _, ...unnamed } = word;

		expect(staysSaid({ stays: unnamed })).toEqual({ stays: unnamed });
	});

	it.each([
		["a sentence alone", "the key is here"],
		["a yes", true],
		["a why past the most", { ...word, why: "b".repeat(WHY_MOST + 1) }],
		["a why with no letter", { ...word, why: "??" }],
		["no time", { why: word.why, by: word.by }],
		["a time that is none", { ...word, at: "this morning" }],
	])("is left out where it is %s", (_, stays) => {
		expect(staysSaid({ stays })).toEqual({});
	});
});

describe("why it stays, as this session's peer says it", () => {
	const here = () => ({
		...surroundingsAt(root()),
		owner: { pid: 4100, startedAt: 1000 },
	});
	const said = (at: ReturnType<typeof here>) => at.presences.of(session)?.stays;

	it("says the word its start gave", () => {
		const at = { ...here(), stays: () => word };

		localPeer(at);

		expect(said(at)).toEqual(word);
	});

	it("says nothing where its start gave none", () => {
		const at = here();

		localPeer(at);

		expect(at.presences.of(session)).toBeDefined();
		expect(at.presences.of(session)).not.toHaveProperty("stays");
	});

	it("says a word that comes after its first write, at its next", () => {
		let given: Stays | undefined;
		const at = { ...here(), stays: () => given };
		const peer = localPeer(at);
		expect(said(at), "before the word").toBeUndefined();

		given = word;
		peer.refresh();

		expect(said(at)).toEqual(word);
	});

	it("keeps it through a reload, whose start finds no word", () => {
		const at = here();
		localPeer({ ...at, stays: () => word });

		localPeer(at);

		expect(said(at)).toEqual(word);
	});

	it("says it while it is parked", () => {
		const at = here();

		localPeer({ ...at, stays: () => word }).park();

		expect(said(at)).toEqual(word);
	});

	// Each is a new run, which the machine's bound is counted for
	// again: the word is then its start's to hand on, read from the
	// session's own log (stays-kept.ts), and never the presence's.
	it.each([
		[
			"a wake from a park in the process that parked it",
			(peer: ReturnType<typeof localPeer>) => peer.park(),
			{ pid: 4100, startedAt: 1000 },
		],
		[
			"another process starting it again in place",
			() => {},
			{ pid: 5200, startedAt: 2000 },
		],
		[
			"its own process taking it up again once it ended",
			(peer: ReturnType<typeof localPeer>) => peer.end(),
			{ pid: 4100, startedAt: 1000 },
		],
	])("hands on none from its presence at %s", (_, leaves, owner) => {
		const at = here();
		leaves(localPeer({ ...at, stays: () => word }));

		localPeer({ ...at, owner });

		expect(at.presences.of(session)).toBeDefined();
		expect(said(at)).toBeUndefined();
	});

	it("keeps it through a log rolled over in its own process", () => {
		const at = here();
		localPeer({ ...at, session: "s-rolled", stays: () => word });

		localPeer({ ...at, previous: "s-rolled" });

		expect(said(at)).toEqual(word);
	});

	it("hands another session's start nothing", () => {
		const at = here();
		localPeer({ ...at, stays: () => word });
		const other = "02b26a4b-3366-7574-8a1a-b0b735c136ff";

		localPeer({ ...at, session: other, owner: { pid: 5200, startedAt: 2000 } });

		expect(at.presences.of(other)?.stays).toBeUndefined();
		expect(said(at), "the one beside it").toEqual(word);
	});

	it("says nothing on a machine it was carried to", () => {
		const at = here();
		// Carried away, its presence here is the node's word of what it
		// says there, and a carry back starts it with none: the word was
		// for the machine it started on.
		at.presences.publish(
			presence({ session, machine: "kestrel", stays: word }),
		);

		localPeer(at);

		expect(said(at)).toBeUndefined();
	});
});

describe("the word a starter left in a session's environment", () => {
	it("is taken once, and out of what the session hands its children", () => {
		const env = environment(staysHandedOn(word.why, word.by));

		expect(takeStays(env)).toEqual({ why: word.why, by: word.by });
		expect(env.holds(STAYS_VARIABLE), "left for a child").toBe(false);
		expect(takeStays(env), "taken again").toBeUndefined();
	});

	it("is nothing where no starter left one", () => {
		expect(takeStays(environment({}))).toBeUndefined();
	});

	it.each([
		["no JSON", "it stays"],
		["a why that is no sentence", JSON.stringify({ why: "" })],
	])("reads %s as none, says it once and passes none on", (_, left) => {
		const env = environment({ [STAYS_VARIABLE]: left });
		const misshapen: string[] = [];
		const told = (said: string) => misshapen.push(said);

		expect(takeStays(env, told)).toBeUndefined();
		expect(takeStays(env, told)).toBeUndefined();

		expect(misshapen).toEqual([left]);
		expect(env.holds(STAYS_VARIABLE), "left for a child").toBe(false);
	});
});

describe("what a starter hands the session it starts", () => {
	it("is its sentence and its own address", () => {
		const handed = staysHandedOn("  the key\nis here ", "7M6JKG");

		expect(JSON.parse(handed[STAYS_VARIABLE] ?? "")).toEqual({
			why: "the key is here",
			by: "7M6JKG",
		});
	});

	it("names no cell where none starts it", () => {
		const handed = staysHandedOn("the key is here", undefined);

		expect(JSON.parse(handed[STAYS_VARIABLE] ?? "")).toEqual({
			why: "the key is here",
		});
	});

	it("is nothing where the why is no sentence", () => {
		expect(staysHandedOn("...", "7M6JKG")).toEqual({});
	});
});

describe("what comes of a start's word", () => {
	const now = new Date("2026-12-18T09:00:00.000Z");
	const given = { why: word.why, by: "7M6JKG" };
	/** `count` other sessions here that stay by a start's word. */
	const staying = (count: number): Staying[] =>
		Array.from({ length: count }, (_, at) => ({
			...word,
			address: `STAY0${at}`,
		}));

	it("is taken where the machine has fewer than its most", () => {
		const came = staysSettled(given, {
			machine: "osprey",
			room: false,
			staying: staying(MOST_STAYING - 1),
			now,
		});

		expect(came).toEqual({ stays: { ...given, at: now.toISOString() } });
	});

	it("is not taken where the machine has its most, naming each that stays", () => {
		const came = staysSettled(given, {
			machine: "osprey",
			room: false,
			staying: staying(MOST_STAYING),
			now,
		});

		expect(came).toEqual({ untaken: expect.any(String) });
		const { untaken } = came as { untaken: string };
		expect(untaken).toContain(`osprey already has ${MOST_STAYING} sessions`);
		expect(untaken).toContain(
			`STAY00 (by 7M6JKG, a why of ${word.why.length} characters)`,
		);
		expect(untaken).toContain("STAY03");
		expect(untaken, "another session's why is its own to say").not.toContain(
			word.why,
		);
		expect(untaken).toContain("Tell 7M6JKG now");
	});

	it("says of one that stays by no cell's word that none is named", () => {
		const typed = "a line he typed of his own realm";
		const came = staysSettled(given, {
			machine: "osprey",
			room: false,
			staying: [
				...staying(MOST_STAYING - 1),
				{ why: typed, at: word.at, address: "TYPIST" },
			],
			now,
		});

		const { untaken } = came as { untaken: string };
		expect(untaken).toContain(
			`TYPIST (by no cell named, a why of ${typed.length} characters)`,
		);
		expect(untaken).not.toContain(typed);
	});

	it("is not taken on a cloud machine, however few stay there", () => {
		const came = staysSettled(given, {
			machine: "skiff",
			room: true,
			staying: [],
			now,
		});

		const { untaken } = came as { untaken: string };
		expect(untaken).toContain("skiff is a cloud machine");
		expect(untaken).toContain("tell 7M6JKG now");
	});

	it("names whoever started it where no cell gave the word", () => {
		const came = staysSettled(
			{ why: word.why },
			{ machine: "skiff", room: true, staying: [], now },
		);

		expect((came as { untaken: string }).untaken).toContain(
			"tell whoever started it now",
		);
	});
});

describe("what a session is told once its word is taken", () => {
	it("names its machine, its giver and its why", () => {
		const told = staysTold(word, "osprey");

		expect(told).toContain("This session stays on osprey");
		expect(told).toContain("by 7M6JKG");
		expect(told).toContain(word.why);
		expect(told).toContain(`at most ${MOST_STAYING}`);
	});

	it("says what its own harness does, and of no table another program keeps", () => {
		const told = staysTold(word, "osprey");

		expect(told).toContain("Its presence says so from now on");
		expect(told).toContain("refuses a carry a node or another cell orders");
		expect(told).not.toContain("table");
	});
});
