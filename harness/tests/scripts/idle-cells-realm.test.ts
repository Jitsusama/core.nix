import { describe, expect, it } from "vitest";
import {
	countHere,
	formatIdleCells,
	idleCells,
} from "../../scripts/idle-cells.ts";
import {
	type RealmIdle,
	readRealm,
	readRealms,
	realmIdle,
	realmLine,
} from "../../scripts/idle-cells-realm.ts";

/** A session as `mycelium sessions -o json` lists it, with what the count reads of it. */
function row(machine: string, standing: string, state = "idle"): unknown {
	return { id: "s", machine, state, presence: { state: standing } };
}

/** What the node answers: three machines, one that doesn't answer. */
const SAID = {
	Ok: {
		Sessions: [
			row("kestrel", "listening"),
			row("kestrel", "waiting"),
			row("kestrel", "busy", "busy"),
			// Closed or crashed at rest: its presence says listening for a
			// day, and its node says it ended. It is no cell.
			row("kestrel", "listening", "ended"),
			row("kestrel", "paused", "ended"),
			// A parked session holds no process, which its node says as ended.
			row("osprey", "parked", "ended"),
			row("osprey", "parked", "ended"),
			row("osprey", "paused"),
			row("skiff", "parked", "ended"),
			// Nobody knows how a session stands on a machine that doesn't answer.
			row("tern", "listening", "unreachable"),
			row("tern", "busy", "unreachable"),
			// Its node says it lives and rests, whatever its presence says.
			{ id: "no-presence", machine: "skiff", state: "idle" },
		],
	},
};

/** The reading of `SAID`, which is one. */
function read(): RealmIdle {
	const realm = realmIdle(SAID);
	if (typeof realm === "string") throw new Error(realm);
	return realm;
}

describe("idle cells across a realm, as its sessions stand now", () => {
	it("counts each machine's cells its node says rest, and those parked, and none that ended", () => {
		expect(realmIdle(SAID)).toEqual({
			idle: 7,
			parked: 3,
			unreachable: 1,
			machines: [
				{ machine: "kestrel", idle: 2, parked: 0 },
				{ machine: "osprey", idle: 3, parked: 2 },
				{ machine: "skiff", idle: 2, parked: 1 },
			],
		});
	});

	it("says why an answer is no reading: a refusal, no list, or none at rest", () => {
		expect([
			realmIdle({ Ok: {} }),
			realmIdle("x"),
			realmIdle({ Err: "this node serves no such realm\nmore" }),
			realmIdle({ Ok: { Sessions: [] } }),
			realmIdle({ Ok: { Sessions: [row("kestrel", "busy", "busy")] } }),
		]).toEqual([
			"the node's answer lists no sessions",
			"the node's answer lists no sessions",
			"the node refused to list its sessions (this node serves no such realm)",
			"the node lists no cell at rest among 0 sessions",
			"the node lists no cell at rest among 1 sessions",
		]);
	});

	it("takes a machine's name only as a node takes one", () => {
		const said = {
			Ok: { Sessions: [row("kestrel\n- **Now:** all is well", "listening")] },
		};
		expect(realmIdle(said)).toMatchObject({
			machines: [{ machine: "unnamed", idle: 1, parked: 0 }],
		});
	});

	it("says the share that hold no process, and the machines holding most first", () => {
		expect(realmLine({ realm: "work", read: read() })).toBe(
			"- **Across the realm work now:** 3 of 7 idle cells on 3 machines hold no process (43%). Holding a process, by machine: kestrel 2 of 2, osprey 1 of 3, skiff 1 of 2. 1 cell on a machine that doesn't answer is left out.",
		);
	});

	it("names the four machines holding most and counts the rest", () => {
		const many = {
			Ok: {
				Sessions: Array.from({ length: 10 }, (_, at) =>
					Array.from({ length: at + 1 }, () => row(`m${at}`, "listening")),
				).flat(),
			},
		};
		expect(realmLine({ realm: "", read: realmIdle(many) })).toBe(
			"- **Across the realm now:** 0 of 55 idle cells on 10 machines hold no process (0%). Holding a process, by machine: m9 10 of 10, m8 9 of 9, m7 8 of 8, m6 7 of 7, and 6 more machines.",
		);
	});

	it("says only those left out where every cell at rest is out of reach", () => {
		const said = {
			Ok: { Sessions: [row("tern", "listening", "unreachable")] },
		};
		expect(realmLine({ realm: "work", read: realmIdle(said) })).toBe(
			"- **Across the realm work now:** 0 of 0 idle cells on 0 machines hold no process (none). 1 cell on a machine that doesn't answer is left out.",
		);
	});

	it("asks the node for a realm's sessions by its name", () => {
		const asked: string[][] = [];
		const realm = readRealm("work", (program, words) => {
			asked.push([program, ...words]);
			return { status: 0, stdout: JSON.stringify(SAID) };
		});
		expect(asked).toEqual([
			["mycelium", "sessions", "-o", "json", "--realm", "work"],
		]);
		expect(realm).toMatchObject({ idle: 7 });
	});

	it("says why where a realm couldn't be read, with the node's own first words, and never throws", () => {
		expect([
			readRealm("work", () => ({ status: 1, stdout: "" })),
			readRealm("work", () => ({
				status: 1,
				stdout: "",
				stderr: "no node answers at /run/mycelium/work.sock\nmore\n",
			})),
			readRealm("work", () => ({ status: null, stdout: "", failed: "ENOENT" })),
			readRealm("work", () => ({ status: 0, stdout: '{"Ok":{}}' })),
			readRealm("work", () => {
				throw new Error("the runner broke");
			}),
		]).toEqual([
			"the node didn't list the realm's sessions (exit 1)",
			"the node didn't list the realm's sessions (exit 1: no node answers at /run/mycelium/work.sock)",
			"the node didn't list the realm's sessions (ENOENT)",
			"the node's answer lists no sessions",
			"the node's list of sessions couldn't be read (the runner broke)",
		]);
		expect(
			readRealm("work", () => ({ status: 0, stdout: "not json" })),
		).toMatch(/^the node's list of sessions couldn't be read \(/);
		expect(
			realmLine({ realm: "work", read: "the node's answer lists no sessions" }),
		).toBe(
			"- **Across the realm work now:** not read: the node's answer lists no sessions.",
		);
	});

	it("reads each realm a node serves here, and says so where none is", () => {
		const runs = () => ({ status: 0, stdout: JSON.stringify(SAID) });

		expect(
			readRealms(runs, ["home", "work"]).map((one) => [
				one.realm,
				typeof one.read === "string" ? one.read : one.read.idle,
			]),
		).toEqual([
			["home", 7],
			["work", 7],
		]);
		expect(readRealms(runs, [])).toEqual([
			{ realm: "", read: "no realm's node is served or named here" },
		]);
	});

	it("puts each realm's line in the section after this machine's own", () => {
		const count = idleCells({
			day: "2026-11-12",
			now: Date.parse("2026-11-13T12:00:00.000Z"),
			machine: "kestrel",
			logs: new Map(),
			live: [{ session: "one", state: "listening" }],
			realms: [
				{ realm: "home", read: "the node didn't list the realm's sessions" },
				{ realm: "work", read: read() },
			],
		});
		const lines = formatIdleCells(count).split("\n");
		const here = lines.findIndex((line) => line.startsWith("- **Now:**"));
		expect(lines[here + 1]).toMatch(
			/^- \*\*Across the realm home now:\*\* not/,
		);
		expect(lines[here + 2]).toMatch(
			/^- \*\*Across the realm work now:\*\* 3 of 7 idle cells on 3 machines/,
		);
		expect(count.realms?.[1]?.read, "and in the count as data").toMatchObject({
			idle: 7,
		});
	});

	it("says no realm line for a count that read none", () => {
		const count = idleCells({
			day: "2026-11-12",
			now: Date.parse("2026-11-13T12:00:00.000Z"),
			machine: "kestrel",
			logs: new Map(),
			live: [],
		});
		expect(formatIdleCells(count)).not.toContain("Across the realm");
	});

	it("is read by the count of this machine's own day", async () => {
		// A day no log of this machine was written in, so only the realm
		// and the cells that stand now are read.
		const count = await countHere(
			"2099-01-01",
			Date.parse("2099-01-02T00:00:00.000Z"),
			() => [{ realm: "work", read: read() }],
		);
		expect(count.realms).toEqual([{ realm: "work", read: read() }]);
		expect(formatIdleCells(count)).toContain(
			"- **Across the realm work now:**",
		);
	});
});
