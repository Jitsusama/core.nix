/**
 * The take-up /host starts: it waits for its one session's move note,
 * has the host adopt that log once its pi has gone, and leaves every
 * other session's note alone.
 */
import { describe, expect, it } from "vitest";
import type { MoveFacts } from "../../../host/cutover/cutover.ts";
import {
	type Standing,
	type TakeUpFacts,
	takeUp,
} from "../../../host/cutover/take-up.ts";
import type { HostKind } from "../../../host/service/address.ts";
import type { MoveNote } from "../../../lib/internal/session/move.ts";

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;

const note = (session: string, to: HostKind | "pi"): MoveNote => ({
	session,
	sessionFile: `/logs/${session}.jsonl`,
	cwd: "/work",
	to,
	at: "2026-11-11T21:00:00.000Z",
	addresses: [session.toUpperCase()],
	pid: 4242,
});

/**
 * A machine where the session stands as `standings` says at each look,
 * its note written at the look `notedAt` names, and its pi gone a look
 * after.
 */
function machine(script: {
	standings: Standing[];
	notedAt?: number;
	to?: HostKind | "pi";
	others?: MoveNote[];
	/** Why the host refuses the log at each ask; absent, it adopts. */
	refuses?: string;
	/** How many refusals in, the session's own window takes its move back. */
	takenBackAfter?: number;
	/** Whether another cutover holds the note once it is given back. */
	claimedElsewhere?: boolean;
}) {
	const notes = new Map(
		(script.others ?? []).map((one) => [one.session, one] as const),
	);
	const adopted: string[] = [];
	const said: string[] = [];
	const claimed = new Map<string, MoveNote>();
	let refusals = 0;
	let elsewhere = false;
	let looks = 0;
	let clock = 0;
	let notedLook: number | undefined;
	const held = new Map<string, string>();
	const unused = (): never => {
		throw new Error("a take-up tells no session and keeps no place");
	};
	const facts: TakeUpFacts = {
		standing: async () => {
			const at = looks;
			looks += 1;
			if (at === script.notedAt) {
				notes.set("01a1", note("01a1", script.to ?? "background"));
				notedLook = at;
			}
			return (
				script.standings[Math.min(at, script.standings.length - 1)] ?? "moving"
			);
		},
		keepPlace: unused,
		windowNow: unused,
		tell: unused,
		wake: unused,
		notes: () => [...notes.values()],
		removeNote: (session) => {
			notes.delete(session);
		},
		claim: (session) => {
			const one = notes.get(session);
			notes.delete(session);
			if (one !== undefined) claimed.set(session, one);
			return one;
		},
		giveBack: (session) => {
			const one = claimed.get(session);
			claimed.delete(session);
			if (one === undefined) return;
			// Given back, the note is anyone's: its window's join takes the
			// move back, or another cutover claims it, before the next look.
			if (script.claimedElsewhere) elsewhere = true;
			else if (refusals < (script.takenBackAfter ?? Number.POSITIVE_INFINITY))
				notes.set(session, one);
		},
		noted: (session) => {
			if (notes.has(session)) return "waiting";
			return elsewhere || claimed.has(session) ? "claimed" : "none";
		},
		kept: async () => false,
		running: async () => notedLook !== undefined && looks <= notedLook + 1,
		held: async () => {
			looks += 1;
			return held;
		},
		adopt: async (one, to) => {
			if (script.refuses !== undefined) {
				refusals += 1;
				return script.refuses;
			}
			adopted.push(`${one.session}>${to}`);
			held.set(one.session, `work-${to}`);
			return undefined;
		},
		holds: async () => undefined,
		calledOff: async () => undefined,
		now: () => clock,
		pause: async (ms) => {
			clock += ms;
		},
		say: (line) => said.push(line),
	} satisfies MoveFacts & TakeUpFacts;
	return { facts, adopted, said, notes, clock: () => clock };
}

describe("taking up a /host move", () => {
	it("waits for its session's note, then has the host adopt it once its pi has gone", async () => {
		const other = note("0b2c", "attended");
		const one = machine({
			standings: ["moving", "moving", "moving"],
			notedAt: 2,
			others: [other],
		});
		expect(await takeUp("01a1", one.facts, 60_000)).toBe("moved");
		expect(one.adopted).toEqual(["01a1>background"]);
		expect(one.notes.get("0b2c"), "another session's note left be").toEqual(
			other,
		);
	});

	it("ends with nothing adopted when the move is called off", async () => {
		const one = machine({ standings: ["moving", "off"] });
		expect(await takeUp("01a1", one.facts, 60_000)).toBe("called off");
		expect(one.adopted).toEqual([]);
	});

	it("ends when its pi has gone leaving no note", async () => {
		const one = machine({ standings: ["gone"] });
		expect(await takeUp("01a1", one.facts, 60_000)).toBe("gone");
		expect(one.adopted).toEqual([]);
	});

	it("gives up at its deadline with no note", async () => {
		const one = machine({ standings: ["moving"] });
		expect(await takeUp("01a1", one.facts, 10_000)).toBe("unfinished");
		expect(one.adopted).toEqual([]);
	});

	it("ends, saying why, once its window took back a move the host refused", async () => {
		const one = machine({
			standings: ["moving"],
			notedAt: 0,
			refuses: "the work-background host refused: full",
			takenBackAfter: 2,
		});
		expect(await takeUp("01a1", one.facts, HOUR_MS)).toBe("taken back");
		expect(one.clock(), "long before its deadline").toBeLessThan(MINUTE_MS);
		expect(one.said.at(-1)).toBe(
			"01A1 left nothing to adopt, its note gone and no host holding it: taken back in its own window",
		);
	});

	it("waits on while another cutover holds its note", async () => {
		const one = machine({
			standings: ["moving"],
			notedAt: 0,
			refuses: "the work-background host refused: full",
			claimedElsewhere: true,
		});
		expect(await takeUp("01a1", one.facts, MINUTE_MS)).toBe("refused");
		expect(one.clock(), "its whole deadline").toBeGreaterThanOrEqual(MINUTE_MS);
	});

	it("leaves a release's note to the release", async () => {
		const one = machine({ standings: ["moving", "off"], notedAt: 0, to: "pi" });
		expect(await takeUp("01a1", one.facts, 60_000)).toBe("called off");
		expect(one.adopted).toEqual([]);
	});
});
