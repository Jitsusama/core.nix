/**
 * The harness's files in a carry an orchestrator orders, as mycelium
 * reads them: the refusal beside the done file, and the steer that tells
 * an arriving session who carried it and why.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	carriedBy,
	refusedFileOf,
	tellCarried,
	writeRefused,
} from "../../../../lib/internal/carry/ordered.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../lib/mesh/steer.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a1e0b5-43d1-7577-8e53-a727363da9a8";
/** The quest the session is on, whose address, SEAT01, it goes by. */
const QUEST = "QEST-20261209-SEAT01";

describe("refusing an ordered carry", () => {
	it("writes the session, why and when beside where its done file would go, and nothing else", () => {
		const handover = join(folder(made, "scratch"), "handover", "osprey");

		const file = writeRefused(handover, {
			session: SESSION,
			why: "a work job is out (j3: push in the held tree)",
			at: new Date("2026-11-15T15:30:00.000Z"),
		});

		expect(file).toBe(refusedFileOf(handover, SESSION));
		expect(file).toBe(join(handover, `${SESSION}.refused.json`));
		expect(JSON.parse(readFileSync(file, "utf8"))).toEqual({
			session: SESSION,
			why: "a work job is out (j3: push in the held tree)",
			at: "2026-11-15T15:30:00.000Z",
		});
		expect(
			readdirSync(handover).filter((name) => !name.startsWith(".")),
			"written whole, leaving nothing beside but the folder it was written in",
		).toEqual([`${SESSION}.refused.json`]);
	});

	it("leaves a newer refusal where it is, so one landing late never hides a later carry's", () => {
		const handover = join(folder(made, "scratch"), "handover", "osprey");
		const later = {
			session: SESSION,
			why: "a work job is out",
			at: new Date("2026-11-15T15:31:00.000Z"),
		};
		const now = Date.parse("2026-11-15T15:35:00.000Z");
		writeRefused(handover, later, now);

		const file = writeRefused(
			handover,
			{
				session: SESSION,
				why: "its run didn't end in time",
				at: new Date("2026-11-15T15:30:00.000Z"),
			},
			now,
		);

		expect(JSON.parse(readFileSync(file, "utf8"))).toEqual({
			...later,
			at: "2026-11-15T15:31:00.000Z",
		});

		writeRefused(
			handover,
			{
				session: SESSION,
				why: "it holds a lease",
				at: new Date("2026-11-15T15:32:00.000Z"),
			},
			now,
		);
		expect(
			JSON.parse(readFileSync(file, "utf8")).why,
			"a newer one replaces it",
		).toBe("it holds a lease");
	});

	// Its own stamp is the end of its steer's millisecond, so one written
	// a moment ago may be just ahead of now, and must still stand.
	it("leaves a newer refusal just ahead of now where it is, and replaces one further ahead", () => {
		const handover = join(folder(made, "scratch"), "handover", "osprey");
		const now = Date.parse("2026-11-19T14:00:00.000Z");
		const older = { session: SESSION, why: "its run didn't end in time" };
		const file = writeRefused(
			handover,
			{ session: SESSION, why: "a work job is out", at: new Date(now + 1) },
			now,
		);
		writeRefused(handover, { ...older, at: new Date(now - 1_000) }, now);
		expect(
			JSON.parse(readFileSync(file, "utf8")).why,
			"1 ms ahead stands",
		).toBe("a work job is out");

		writeRefused(
			handover,
			{ session: SESSION, why: "a work job is out", at: new Date(now + 1_001) },
			now,
		);
		writeRefused(handover, { ...older, at: new Date(now - 1_000) }, now);
		expect(
			JSON.parse(readFileSync(file, "utf8")).why,
			"over a second ahead is replaced",
		).toBe("its run didn't end in time");
	});

	// A clock stepped back, or a steer named ahead, could leave one dated
	// ahead, which would otherwise stand over every refusal after it.
	it("replaces a refusal dated ahead of now, so none stands over every later one", () => {
		const handover = join(folder(made, "scratch"), "handover", "osprey");
		const now = Date.parse("2026-11-19T14:00:00.000Z");
		writeRefused(
			handover,
			{
				session: SESSION,
				why: "a work job is out",
				at: new Date("2286-11-20T17:46:40.000Z"),
			},
			now,
		);

		const file = writeRefused(
			handover,
			{
				session: SESSION,
				why: "it holds a lease",
				at: new Date(now),
			},
			now,
		);

		expect(JSON.parse(readFileSync(file, "utf8"))).toEqual({
			session: SESSION,
			why: "it holds a lease",
			at: "2026-11-19T14:00:00.000Z",
		});
	});
});

describe("telling an arriving session who carried it", () => {
	// Another session's own address is an orchestrator's like any other:
	// one on no quest signs with it.
	it.each([
		["a quest's address", "WCJQSG"],
		["another session's own address", "A727363D"],
	])(
		"steers it as the machine's pi-carry, never as the person, naming who and why: %s",
		(_whose, by) => {
			const root = folder(made, "steer");

			tellCarried(root, {
				session: SESSION,
				from: "osprey",
				by,
				why: "its camera work needs the Mac",
			});

			const [steer, ...more] = takeSteers(
				inboxOf(root, sessionAddress(SESSION)),
				"1",
			).steers;
			expect(more).toEqual([]);
			expect(steer).toMatchObject({ from: "machine", by: "pi-carry" });
			expect(steer).not.toHaveProperty("act");
			expect(steer?.text).toBe(
				`This session was carried here from osprey by ${by}, for its camera work needs the Mac. The person didn't carry it: ${by}, the orchestrator above its quest, ordered it, and the mycelium node checked that it may. Carry on where you left off.`,
			);
		},
	);

	// ISXEG8's condition 3: a carry the node chose is said as the node's.
	it("says a node's own carry as that node's, never an orchestrator's", () => {
		const root = folder(made, "steer");

		tellCarried(root, {
			session: SESSION,
			from: "osprey",
			by: "node@osprey",
			why: "osprey has stalled for ten minutes and skiff has room",
		});

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer).toMatchObject({ from: "machine", by: "pi-carry" });
		// The reason is the node's own, said once; nothing more is claimed.
		expect(steer?.text).toBe(
			"This session was carried here from osprey by node@osprey, for osprey has stalled for ten minutes and skiff has room. The person didn't carry it, and no orchestrator ordered it: the mycelium node on osprey chose to, on its own. Carry on where you left off.",
		);
	});

	// A carry a program asked a node for is stamped as that node's, its
	// reason opening with who asked: the node chose nothing, and saying
	// it did tells the session a machine judged what a program wanted.
	it("says a carry a program asked a node for as at that program's asking, never the node's choice", () => {
		const root = folder(made, "steer");

		tellCarried(root, {
			session: SESSION,
			from: "osprey",
			by: "node@osprey",
			why: "asked by mover.service on heron: osprey is being put away",
		});

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer).toMatchObject({ from: "machine", by: "pi-carry" });
		expect(steer?.text).toBe(
			"This session was carried here from osprey at the asking of mover.service on heron, for osprey is being put away. The person didn't carry it, and no orchestrator ordered it: a program on heron that gave its name as mover.service asked the mycelium node on osprey to, and the node checked that the ask came from heron and that it may. Carry on where you left off.",
		);
	});

	// The node holds a unit's name to no space, trims none of the
	// program's words, and a unit's name may hold a slash or a colon.
	it.each([
		[
			"a unit whose name holds a space",
			"asked by mover job on heron: osprey is being put away",
			"mover job",
		],
		[
			"words that open with a space",
			"asked by mover.service on heron:  osprey is being put away",
			"mover.service",
		],
		[
			"a unit in a slice, its name holding a colon",
			"asked by background.slice/agents:1.service on heron: osprey is being put away",
			"background.slice/agents:1.service",
		],
		[
			"a unit whose name holds « on »",
			"asked by lights on timer on heron: osprey is being put away",
			"lights on timer",
		],
	])("reads the program that asked from %s", (_which, why, unit) => {
		const root = folder(made, "steer");

		tellCarried(root, {
			session: SESSION,
			from: "osprey",
			by: "node@osprey",
			why,
		});

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer?.text).toBe(
			`This session was carried here from osprey at the asking of ${unit} on heron, for osprey is being put away. The person didn't carry it, and no orchestrator ordered it: a program on heron that gave its name as ${unit} asked the mycelium node on osprey to, and the node checked that the ask came from heron and that it may. Carry on where you left off.`,
		);
	});

	// A pin: the words a program gave are its own, « on » and colon too.
	it("leaves the program's own words whole where they name a machine as the stamp does", () => {
		const root = folder(made, "steer");

		tellCarried(root, {
			session: SESSION,
			from: "osprey",
			by: "node@osprey",
			why: "asked by mover.service on heron: it runs on tern: more room",
		});

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer?.text).toContain(
			"at the asking of mover.service on heron, for it runs on tern: more room. ",
		);
	});

	// A pin: only a node stamps who asked; another's reason is its own.
	it("reads no program from an orchestrator's reason that opens as a node's stamp does", () => {
		const root = folder(made, "steer");

		tellCarried(root, {
			session: SESSION,
			from: "osprey",
			by: "WCJQSG",
			why: "asked by mover.service on heron: osprey is being put away",
		});

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer?.text).toBe(
			"This session was carried here from osprey by WCJQSG, for asked by mover.service on heron: osprey is being put away. The person didn't carry it: WCJQSG, the orchestrator above its quest, ordered it, and the mycelium node checked that it may. Carry on where you left off.",
		);
	});

	// A pin: a reason that only begins that way names no program.
	it("says a node's carry as its own where its reason names no program whole", () => {
		const root = folder(made, "steer");

		tellCarried(root, {
			session: SESSION,
			from: "osprey",
			by: "node@osprey",
			why: "asked by nobody it could name",
		});

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer?.text).toBe(
			"This session was carried here from osprey by node@osprey, for asked by nobody it could name. The person didn't carry it, and no orchestrator ordered it: the mycelium node on osprey chose to, on its own. Carry on where you left off.",
		);
	});

	// A session that asks its own carry is stamped with its own address.
	it.each([
		["as the node stamps it", sessionAddress(SESSION)],
		["in small letters", sessionAddress(SESSION).toLowerCase()],
	])(
		"says a session's own carry as its own, never an orchestrator's, its address %s",
		(_how, by) => {
			const root = folder(made, "steer");

			tellCarried(root, {
				session: SESSION,
				from: "osprey",
				by,
				why: "its build needs more cores",
			});

			const [steer] = takeSteers(
				inboxOf(root, sessionAddress(SESSION)),
				"1",
			).steers;
			expect(steer).toMatchObject({ from: "machine", by: "pi-carry" });
			expect(steer?.text).toBe(
				"This session was carried here from osprey at its own asking, for its build needs more cores. The person didn't carry it, and no orchestrator ordered it: this session asked to be carried itself, and the mycelium node checked that it was the one asking. Carry on where you left off.",
			);
		},
	);

	// A session on a quest goes by its quest's address, and the node
	// stamps the carry it asked of itself with the address it goes by.
	// Read as an order, it told the session that the orchestrator above
	// its quest ordered a carry nobody ordered.
	it.each([
		["as the node stamps it", "SEAT01"],
		["in small letters", "seat01"],
	])(
		"says a carry stamped with its quest's address as its own, never an order: %s",
		(_how, by) => {
			const root = folder(made, "steer");

			tellCarried(root, {
				session: SESSION,
				quest: QUEST,
				from: "osprey",
				by,
				why: "its build needs more cores",
			});

			const [steer, ...more] = takeSteers(
				inboxOf(root, sessionAddress(SESSION)),
				"1",
			).steers;
			expect(more).toEqual([]);
			expect(steer?.text).toBe(
				"This session was carried here from osprey at its own asking, for its build needs more cores. The person didn't carry it, and no orchestrator ordered it: this session asked to be carried itself, and the mycelium node checked that it was the one asking. Carry on where you left off.",
			);
		},
	);

	// An orchestrator's quest sits above the session's, so its address
	// is never the one the session goes by.
	it.each([
		["a quest above its own", "WCJQSG", QUEST],
		["its quest's address, where no quest is said", "SEAT01", undefined],
	])(
		"says an order as an order for a session on a quest: %s",
		(_whose, by, quest) => {
			const root = folder(made, "steer");

			tellCarried(root, {
				session: SESSION,
				...(quest === undefined ? {} : { quest }),
				from: "osprey",
				by,
				why: "its camera work needs the Mac",
			});

			const [steer] = takeSteers(
				inboxOf(root, sessionAddress(SESSION)),
				"1",
			).steers;
			expect(steer?.text).toBe(
				`This session was carried here from osprey by ${by}, for its camera work needs the Mac. The person didn't carry it: ${by}, the orchestrator above its quest, ordered it, and the mycelium node checked that it may. Carry on where you left off.`,
			);
		},
	);
});

describe("who an arrival says carried it", () => {
	it("an orchestrator's address in capitals, or the node of the machine it left as written", () => {
		expect(carriedBy("wcjqsg", "osprey")).toBe("WCJQSG");
		expect(carriedBy("node@osprey", "osprey")).toBe("node@osprey");
		expect(carriedBy("node@Osprey-2", "Osprey-2")).toBe("node@Osprey-2");
	});

	it("no other node, no other letters, and nothing that isn't an address", () => {
		for (const [said, by] of [
			["another machine's node", "node@skiff"],
			["the node in other letters", "NODE@osprey"],
			["its machine in other letters", "node@Osprey"],
			["the person", "person"],
			["the machine", "MACHINE"],
			["a node of no machine", "node@"],
			["no address", "../x"],
			["too long an address", "WCJQSGWCJ"],
		] as const) {
			expect(carriedBy(by, "osprey"), said).toBeUndefined();
		}
	});
});
