import { describe, expect, it } from "vitest";
import { formatIdleCells, idleCells } from "../../scripts/idle-cells.ts";
import {
	readRealm,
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
			// A parked session holds no process, which its node says as ended.
			row("osprey", "parked", "ended"),
			row("osprey", "parked", "ended"),
			row("osprey", "paused"),
			row("skiff", "parked", "ended"),
			// Nobody knows how a session stands on a machine that doesn't answer.
			row("tern", "listening", "unreachable"),
			{ id: "no-presence", machine: "tern", state: "idle" },
		],
	},
};

describe("idle cells across the realm, as its sessions stand now", () => {
	it("counts each machine's cells at rest and those of them that hold no process", () => {
		expect(realmIdle(SAID)).toEqual({
			idle: 6,
			parked: 3,
			unreachable: 1,
			machines: [
				{ machine: "kestrel", idle: 2, parked: 0 },
				{ machine: "osprey", idle: 3, parked: 2 },
				{ machine: "skiff", idle: 1, parked: 1 },
			],
		});
	});

	it("reads no realm from an answer that lists no sessions", () => {
		expect(
			[realmIdle({ Ok: {} }), realmIdle({ Err: "no" }), realmIdle("x")],
			"each is no list of sessions",
		).toEqual([undefined, undefined, undefined]);
	});

	it("says the share that hold no process, and the machines holding most first", () => {
		expect(realmLine(realmIdle(SAID))).toBe(
			"- **Across the realm now:** 3 of 6 idle cells on 3 machines hold no process (50%). Holding a process, by machine: kestrel 2 of 2, osprey 1 of 3, skiff 0 of 1. 1 cell on a machine that doesn't answer is left out.",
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
		expect(realmLine(realmIdle(many))).toBe(
			"- **Across the realm now:** 0 of 55 idle cells on 10 machines hold no process (0%). Holding a process, by machine: m9 10 of 10, m8 9 of 9, m7 8 of 8, m6 7 of 7, and 6 more machines.",
		);
	});

	it("asks the node for its sessions, and says why where it couldn't be read", () => {
		const asked: string[][] = [];
		const realm = readRealm((program, words) => {
			asked.push([program, ...words]);
			return { status: 0, stdout: JSON.stringify(SAID) };
		});
		expect(asked).toEqual([["mycelium", "sessions", "-o", "json"]]);
		expect(typeof realm === "string" ? realm : realm.idle).toBe(6);
		expect(
			[
				readRealm(() => ({ status: 1, stdout: "" })),
				readRealm(() => ({ status: null, stdout: "", failed: "ENOENT" })),
				readRealm(() => ({ status: 0, stdout: "not json" })),
				readRealm(() => ({ status: 0, stdout: '{"Ok":{}}' })),
			].map((why) =>
				typeof why === "string" ? why.replace(/ \(.*\)$/, " (why)") : why,
			),
			"each says why, and none throws",
		).toEqual([
			"the node didn't list the realm's sessions (why)",
			"the node didn't list the realm's sessions (why)",
			"the node's list of sessions couldn't be read (why)",
			"the node's answer lists no sessions",
		]);
		expect(readRealm(() => ({ status: 1, stdout: "" }))).toBe(
			"the node didn't list the realm's sessions (exit 1)",
		);
		expect(
			readRealm(() => ({ status: null, stdout: "", failed: "ENOENT" })),
		).toBe("the node didn't list the realm's sessions (ENOENT)");
		expect(realmLine("the node's answer lists no sessions")).toBe(
			"- **Across the realm now:** not read: the node's answer lists no sessions.",
		);
	});

	it("puts the realm's line in the section after this machine's own", () => {
		const count = idleCells({
			day: "2026-11-12",
			now: Date.parse("2026-11-13T12:00:00.000Z"),
			machine: "kestrel",
			logs: new Map(),
			live: [{ session: "one", state: "listening" }],
			realm: realmIdle(SAID),
		});
		const lines = formatIdleCells(count).split("\n");
		const here = lines.findIndex((line) => line.startsWith("- **Now:**"));
		expect(lines[here + 1]).toMatch(
			/^- \*\*Across the realm now:\*\* 3 of 6 idle cells on 3 machines/,
		);
		expect(count.realm, "and in the count as data").toMatchObject({ idle: 6 });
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
});
