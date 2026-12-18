/**
 * The presence a parked landing says for a session no pi runs: the
 * one its log keeps as its last, read from the log's end, only as
 * this session's, untaken, from the machine it left; and said here
 * with nothing of that machine in it.
 */

import { appendFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	KEPT_WITHIN,
	keptPresenceIn,
	presenceLanded,
} from "../../../../lib/internal/carry/parked-presence.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";
import { PRESENCE_KEPT } from "../../../../lib/mesh/worker-presences.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-pi-presence";
const made: string[] = [];
let log: string;

beforeEach(() => {
	log = join(folder(made, "presence"), `2026-12-18_${SESSION}.jsonl`);
	writeFileSync(log, `${JSON.stringify({ type: "session", id: SESSION })}\n`);
});
afterEach(() => removeAll(made));

/** The session's presence as it last said it, where it parked on osprey. */
const said = (over: Partial<Presence> = {}): Presence => ({
	session: SESSION,
	addresses: ["HU14ZQ"],
	groups: ["#quest/hu14zq", "#harness"],
	worksOn: "the landing of a move at rest",
	owns: [],
	busy: false,
	at: "2026-12-18T14:00:00.000Z",
	state: "parked",
	...over,
});

/** Appends one entry to the log, a line as pi writes it. */
function logs(entry: unknown): void {
	appendFileSync(log, `${JSON.stringify(entry)}\n`);
}

/** Appends an entry keeping `presence` as kept on `machine`. */
function keeps(presence: unknown, machine = "osprey"): void {
	logs({
		type: "custom",
		customType: PRESENCE_KEPT,
		data: { presence, at: "2026-12-18T14:00:01.000Z", machine },
	});
}

/** Appends the mark a start leaves once it has taken what was kept. */
function taken(): void {
	logs({ type: "custom", customType: PRESENCE_KEPT, data: { taken: true } });
}

describe("the presence a session's log keeps, as its landing reads it", () => {
	it("is the newest one kept, whatever was kept or said before it", () => {
		keeps(said({ worksOn: "an earlier park" }));
		logs({ type: "message", message: { role: "user", content: "go on" } });
		keeps(said());
		logs({ type: "custom", customType: "park-noted", data: {} });

		expect(keptPresenceIn(log, SESSION, "osprey")).toEqual(said());
	});

	it("is none once a start marked it taken: that run said its own since", () => {
		keeps(said());
		taken();

		expect(keptPresenceIn(log, SESSION, "osprey")).toBeUndefined();
	});

	it("is none where it was kept on another machine than the one it came from", () => {
		keeps(said(), "kestrel");

		expect(
			keptPresenceIn(log, SESSION, "osprey"),
			"a park two machines back",
		).toBeUndefined();
		expect(keptPresenceIn(log, SESSION, "kestrel"), "as kept").toEqual(said());
	});

	it("is none where it names another session, or is no presence", () => {
		keeps(said({ session: "01a19111-pi-another" }));
		expect(keptPresenceIn(log, SESSION, "osprey"), "another's").toBeUndefined();

		keeps({ session: SESSION });
		expect(keptPresenceIn(log, SESSION, "osprey"), "none").toBeUndefined();
	});

	it("is none in a log that keeps none, or that isn't there", () => {
		expect(keptPresenceIn(log, SESSION, "osprey"), "none kept").toBeUndefined();
		expect(
			keptPresenceIn(`${log}.gone`, SESSION, "osprey"),
			"no log",
		).toBeUndefined();
	});

	it("is not mistaken for a line that only says the entry's name", () => {
		keeps(said());
		// A tool's output quoting an entry, written after the real one.
		logs({
			type: "message",
			message: {
				role: "toolResult",
				content: JSON.stringify({
					type: "custom",
					customType: PRESENCE_KEPT,
					data: { presence: said({ worksOn: "quoted" }), machine: "osprey" },
				}),
			},
		});
		appendFileSync(log, `{"customType":"${PRESENCE_KEPT}","data":{"pres`);

		expect(
			keptPresenceIn(log, SESSION, "osprey")?.worksOn,
			"the entry itself is read, not the quote nor the line cut short",
		).toBe(said().worksOn);
	});

	it("is found across the pieces the log's end is read in", () => {
		keeps(said());
		// More than one piece of other lines after it, none a line's whole piece.
		const line = `${JSON.stringify({ type: "message", text: "x".repeat(4000) })}\n`;
		appendFileSync(log, line.repeat(200));

		expect(keptPresenceIn(log, SESSION, "osprey")).toEqual(said());
	});

	it("is looked for only near the log's end", () => {
		keeps(said());
		const line = `${JSON.stringify({ type: "message", text: "x".repeat(65_000) })}\n`;
		appendFileSync(log, line.repeat(Math.ceil(KEPT_WITHIN / line.length) + 1));

		expect(
			keptPresenceIn(log, SESSION, "osprey"),
			"a session leaves it as its runtime ends, so further back is another run's",
		).toBeUndefined();
	});
});

describe("a kept presence, as its landing says it here", () => {
	const at = {
		cwd: "/home/tern/work",
		now: Date.parse("2026-12-18T15:00:00Z"),
	};

	it("says it is parked here, now, in the folder it landed in", () => {
		const landed = presenceLanded(
			{ ...said({ busy: true, state: "busy", cwd: "/home/osprey/work" }) },
			at,
		);

		expect(landed).toEqual({
			session: SESSION,
			addresses: ["HU14ZQ"],
			groups: ["#quest/hu14zq", "#harness"],
			worksOn: "the landing of a move at rest",
			owns: [],
			busy: false,
			state: "parked",
			cwd: "/home/tern/work",
			at: "2026-12-18T15:00:00.000Z",
		});
	});

	it("says nothing of the machine it left, nor that it ended there", () => {
		const landed = presenceLanded(
			{
				...said(),
				owner: { pid: 77, startedAt: 2 },
				machine: "osprey",
				wake: "/run/holds/abc.wake",
				boot: "b-1",
				ended: "2026-12-18T14:00:01.000Z",
				hosted: true,
				terminal: "kitty",
				workspace: 3,
				screen: "left",
				ownWindow: true,
				moving: "tern",
				moveOff: true,
				carry: { to: "tern" },
				carryLeaves: ["a tree"],
				carryFailedSteps: ["x"],
				refusesCarry: "busy",
				refusesRooms: true,
				load: 2,
				code: "abc123",
				leases: [{ kind: "changing" }],
				waits: [{ on: "a job" }],
				heldAs: "seat",
				startedByAs: "node",
				relayedFrom: "kestrel",
				unreachableSince: "2026-12-18T13:00:00.000Z",
			},
			at,
		);

		expect(Object.keys(landed).sort()).toEqual(
			[
				"addresses",
				"at",
				"busy",
				"cwd",
				"groups",
				"owns",
				"session",
				"state",
				"worksOn",
			].sort(),
		);
	});

	// A presence says a pause as its state while its pi runs, and as
	// `paused` beside a parked state: one said parked with neither reads
	// as free, and the first question put to it would wake it.
	it("keeps a pause as one it parked with, whoever holds it, and says none of a session that had none", () => {
		const held = presenceLanded(
			{ ...said({ state: "paused", pausedBy: "KP0L6A" }) },
			at,
		);
		const asParked = presenceLanded({ ...said({ paused: true }) }, at);
		const free = presenceLanded({ ...said({ state: "waiting" }) }, at);

		expect(held).toMatchObject({
			state: "parked",
			paused: true,
			pausedBy: "KP0L6A",
		});
		expect(asParked).toMatchObject({ state: "parked", paused: true });
		expect(Object.keys(free)).not.toContain("paused");
	});

	it("keeps what is the session's own: its fence as said, its stops, what it waits on its person for", () => {
		const own = {
			fence: "strict",
			stops: [{ from: "KP0L6A", until: "2026-12-19T00:00:00.000Z" }],
			wanting: "a yes on the merge",
			trees: ["core.nix:land-parked-arrival"],
			quest: "QEST-20261218-HU14ZQ",
			mission: "the landing",
		};

		const landed = presenceLanded({ ...said(), ...own }, at);

		expect(landed).toMatchObject(own);
	});
});
