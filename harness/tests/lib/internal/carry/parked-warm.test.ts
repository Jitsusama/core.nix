/**
 * A parked session's cache carry laid where it lands: through the
 * carry's own reader and writer, its fields as they stood, its file
 * its owner's alone and timed at its last refresh, with the warms sent
 * while it was parked; and nothing laid from what a fenced command
 * could have put in the handover in a carry's place.
 */

import { execFileSync } from "node:child_process";
import {
	mkdirSync,
	rmSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import {
	addPendingWarm,
	readWarmingCarry,
	takePendingWarms,
	type WarmingCarry,
	warmingCarryFile,
	writeWarmingCarry,
} from "../../../../lib/internal/cache/warming-carry.ts";
import { layWarm } from "../../../../lib/internal/carry/parked-warm.ts";
import { folder, lies, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-pi-warm";
const WARM = `${SESSION}.warm.json.gz`;
const PENDING = `${SESSION}.warms-pending.jsonl`;

const made: string[] = [];
afterEach(() => removeAll(made));

/** A carry as a session no host runs leaves it: warmed three times, on a budget. */
const carry = (more: Partial<WarmingCarry> = {}): WarmingCarry => ({
	sessionId: SESSION,
	payload: { messages: [{ role: "user", content: "go on" }] },
	headers: { "anthropic-beta": "context-1m" },
	provider: "anthropic",
	modelId: "claude-opus-5-5",
	at: Date.parse("2026-12-18T13:00:00.000Z"),
	refreshedAt: Date.parse("2026-12-18T14:30:00.000Z"),
	warms: 3,
	drawsOn: "team-budget",
	...more,
});

/** The moment the landing lays them: half an hour after the carry's last refresh. */
const NOW = Date.parse("2026-12-18T15:00:00.000Z");

/**
 * A handover folder, the two folders a landing lays into, the moment,
 * and a machine where a live session draws on the carry's own budget
 * and looks for parked neighbours to warm.
 */
function landing() {
	const top = folder(made, "warm");
	const handover = join(top, "handover");
	mkdirSync(handover);
	const asked: (string | null)[] = [];
	return {
		handover,
		warming: join(top, "state", "warming"),
		pending: join(top, "state", "warming-pending"),
		now: NOW,
		looks: (drawsOn: string | null) => {
			asked.push(drawsOn);
			return drawsOn === "team-budget";
		},
		/** Each budget the landing asked a looker of. */
		asked,
	};
}

/** `held`'s file as it would lie with `field` said as the number `written`. */
function withNumber(
	held: WarmingCarry,
	field: "at" | "refreshedAt" | "warms",
	written: string,
): Buffer {
	const said = JSON.stringify(held).replace(
		`"${field}":${held[field]}`,
		`"${field}":${written}`,
	);
	return gzipSync(said);
}

/** Whether anything was laid in either folder of `at`. */
function laidAny(at: { warming: string; pending: string }): boolean {
	return lies(at.warming) === "there" || lies(at.pending) === "there";
}

/** The bytes of `held`'s file exactly as it lay on the machine left. */
function asItLay(held: WarmingCarry): Buffer {
	return gzipSync(JSON.stringify(held));
}

const warm = { file: WARM };
const pendingWarms = { file: PENDING };

describe("a parked session's cache carry, laid where it lands", () => {
	it("lays the carry with its own fields, timed at its last refresh, its owner's alone", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), asItLay(carry()));

		const laid = layWarm({ ...at, session: SESSION, parked: { warm } });

		expect(laid).toEqual({ kind: "laid", carry: true, warms: 0 });
		const read = readWarmingCarry(at.warming, SESSION);
		expect(
			{
				refreshedAt: read?.refreshedAt,
				warms: read?.warms,
				drawsOn: read?.drawsOn,
				at: read?.at,
				payload: read?.payload,
				modelId: read?.modelId,
			},
			"its refresh, its count of warms and its budget travel as they were",
		).toEqual({
			refreshedAt: carry().refreshedAt,
			warms: 3,
			drawsOn: "team-budget",
			at: carry().at,
			payload: carry().payload,
			modelId: "claude-opus-5-5",
		});
		const file = statSync(warmingCarryFile(at.warming, SESSION));
		expect(
			file.mtimeMs,
			"a neighbour learns it is due from the folder's listing",
		).toBe(carry().refreshedAt);
		expect(file.mode & 0o777, "it is the conversation").toBe(0o600);
	});

	// A parked session's entry is warmed by a live neighbour on the same
	// budget, and by nobody where none is: a warm sent on another key
	// writes the whole prompt anew and stands the machine's lookers
	// down. So the carry is laid only where one would warm it, and the
	// warms it has had, which its log has yet to record, are laid still.
	it("lays no carry where no live session here draws on its budget, and says so", () => {
		const at = landing();
		writeFileSync(
			join(at.handover, WARM),
			asItLay(carry({ drawsOn: "another-budget" })),
		);
		writeFileSync(join(at.handover, PENDING), '{"at":1}\n{"at":2}\n');

		const laid = layWarm({
			...at,
			session: SESSION,
			parked: { warm, pendingWarms },
		});

		expect(laid).toEqual({
			kind: "laid",
			carry: false,
			unwarmed: "none here draws on it",
			warms: 2,
		});
		expect(readWarmingCarry(at.warming, SESSION)).toBeNull();
		expect(
			takePendingWarms(at.pending, SESSION),
			"spend its log must still record",
		).toEqual([{ at: 1 }, { at: 2 }]);
	});

	// A machine's default budget has no name another machine can hold
	// its own against: two defaults are one budget only between two
	// worker machines of one maker, which only this machine's node can
	// say, so a default is never taken for the one here on a pack's word.
	it("lays a carry that names its machine's default where its node says the two are one maker's, and one here looks", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), asItLay(carry({ drawsOn: null })));

		const laid = layWarm({
			...at,
			looks: (drawsOn) => drawsOn === null,
			madeAlike: true,
			session: SESSION,
			parked: { warm },
		});

		expect(laid).toEqual({ kind: "laid", carry: true, warms: 0 });
		expect(readWarmingCarry(at.warming, SESSION)?.drawsOn).toBeNull();
	});

	it("lays no carry that names its machine's default where none here draws on this machine's", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), asItLay(carry({ drawsOn: null })));

		const laid = layWarm({
			...at,
			madeAlike: true,
			session: SESSION,
			parked: { warm },
		});

		expect(laid).toEqual({
			kind: "laid",
			carry: false,
			unwarmed: "none here draws on it",
			warms: 0,
		});
		expect(at.asked, "the default was asked of, by no name").toEqual([null]);
		expect(readWarmingCarry(at.warming, SESSION)).toBeNull();
	});

	it.each<[string, Partial<WarmingCarry>, string]>([
		[
			"the default of the machine it left",
			{ drawsOn: null },
			"not one maker's rooms",
		],
		[
			"none, as a carry its host warmed says none",
			{ drawsOn: undefined },
			"names none",
		],
	])(
		"lays no carry that names %s as its budget, asking of no looker",
		(_what, more, unwarmed) => {
			const at = landing();
			writeFileSync(join(at.handover, WARM), asItLay(carry(more)));

			const laid = layWarm({ ...at, session: SESSION, parked: { warm } });

			expect(laid).toEqual({
				kind: "laid",
				carry: false,
				unwarmed,
				warms: 0,
			});
			expect(at.asked).toEqual([]);
			expect(laidAny(at), "nothing was laid in either folder").toBe(false);
		},
	);

	// The carry's own writer leaves these out, and a fenced command of
	// the hypha can write the file: a neighbour's pi sends its headers.
	it("lays no header that could carry a credential", () => {
		const at = landing();
		const headers = {
			"anthropic-beta": "context-1m",
			"x-api-key": "k",
			Authorization: "Bearer abc",
			"x-session-token": null,
		};
		writeFileSync(join(at.handover, WARM), asItLay(carry({ headers })));

		layWarm({ ...at, session: SESSION, parked: { warm } });

		const laid = readWarmingCarry(at.warming, SESSION)?.headers ?? {};
		expect(laid, "what says how the request is read stays").toMatchObject({
			"anthropic-beta": "context-1m",
		});
		expect(
			Object.keys(laid).filter((name) => Object.hasOwn(headers, name)),
			"of those its file held",
		).toEqual(["anthropic-beta"]);
	});

	it("lays the warms sent while it was parked in place of what the folder held", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), asItLay(carry()));
		writeFileSync(
			join(at.handover, PENDING),
			'{"at":1,"cacheRead":10}\n{"at":2,"cacheRead":20}\n{"at":3,"cache',
		);
		// A warm of an earlier stay here, which the one that came holds too.
		addPendingWarm(at.pending, SESSION, { at: 1, cacheRead: 10 });

		const laid = layWarm({
			...at,
			session: SESSION,
			parked: { warm, pendingWarms },
		});

		expect(laid, "a line cut short is passed over").toEqual({
			kind: "laid",
			carry: true,
			warms: 2,
		});
		expect(
			takePendingWarms(at.pending, SESSION),
			"its next start records each once",
		).toEqual([
			{ at: 1, cacheRead: 10 },
			{ at: 2, cacheRead: 20 },
		]);
	});

	it("lays nothing, and refuses nothing, for a park that kept no carry", () => {
		const at = landing();

		expect(layWarm({ ...at, session: SESSION, parked: {} })).toEqual({
			kind: "laid",
			carry: false,
			warms: 0,
		});
		expect(
			statSync(at.warming, { throwIfNoEntry: false }),
			"no folder is made for nothing",
		).toBeUndefined();
	});

	it("leaves a carry that stood here in place of one that wouldn't read", () => {
		const at = landing();
		writeWarmingCarry(at.warming, carry({ warms: 1 }));
		writeFileSync(join(at.handover, WARM), "not a gzip");

		const laid = layWarm({ ...at, session: SESSION, parked: { warm } });

		expect(laid.kind, "what came is refused").toBe("refused");
		expect(
			readWarmingCarry(at.warming, SESSION)?.warms,
			"and nothing was written over",
		).toBe(1);
	});

	it("says a file that hasn't landed, or hasn't landed whole, is still to come", () => {
		const at = landing();
		const bytes = asItLay(carry());

		const none = layWarm({ ...at, session: SESSION, parked: { warm } });
		writeFileSync(join(at.handover, WARM), bytes.subarray(0, 20));
		const half = layWarm({
			...at,
			session: SESSION,
			parked: { warm: { file: WARM, bytes: bytes.length } },
		});
		writeFileSync(join(at.handover, WARM), bytes);
		const whole = layWarm({
			...at,
			session: SESSION,
			parked: { warm: { file: WARM, bytes: bytes.length } },
		});

		expect([none, half], "neither is refused: a look again finds it").toEqual([
			{ kind: "lacking", file: WARM },
			{ kind: "lacking", file: WARM },
		]);
		expect(whole.kind, "and whole, it is laid").toBe("laid");
	});

	it("lays neither where the warms sent while parked haven't landed, though the carry has", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), asItLay(carry()));

		const laid = layWarm({
			...at,
			session: SESSION,
			parked: { warm, pendingWarms },
		});

		expect(laid).toEqual({ kind: "lacking", file: PENDING });
		expect(
			readWarmingCarry(at.warming, SESSION),
			"a session never wakes on half of what its park kept",
		).toBeNull();
	});

	// A landing looks four times a second for a file still to come, and
	// a carry unzips to the size of a request: each look is a stat of
	// the two, and neither is read until both have landed.
	it("reads neither file while one of them hasn't landed", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), "what would be refused, once read");

		const laid = layWarm({
			...at,
			session: SESSION,
			parked: { warm, pendingWarms },
		});

		expect(laid).toEqual({ kind: "lacking", file: PENDING });
	});

	it.each([
		[
			"another session's carry",
			asItLay(carry({ sessionId: "01a19111-pi-other" })),
			undefined,
			"no cache carry of session",
		],
		[
			"a file longer than its done file says",
			Buffer.concat([asItLay(carry()), Buffer.from("more")]),
			asItLay(carry()).length,
			"bytes where its done file says",
		],
		[
			"what is no gzip",
			Buffer.from("{}"),
			undefined,
			"no cache carry of session",
		],
		[
			"a gzip of what is no carry",
			gzipSync(JSON.stringify({ sessionId: SESSION })),
			undefined,
			"no cache carry of session",
		],
		[
			"a carry refreshed at no moment a clock holds",
			withNumber(carry(), "refreshedAt", "1e400"),
			undefined,
			"times",
		],
		[
			"a carry refreshed after it landed",
			asItLay(carry({ refreshedAt: NOW + 3_600_000 })),
			undefined,
			"times",
		],
		[
			"a carry sent after it was last refreshed",
			asItLay(carry({ at: carry().refreshedAt + 1 })),
			undefined,
			"times",
		],
		[
			"a carry that counts no whole number of warms",
			withNumber(carry(), "warms", "-1.5"),
			undefined,
			"times",
		],
	])("refuses %s, laying nothing", (_what, holds, bytes, says) => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), holds);
		writeFileSync(join(at.handover, PENDING), '{"at":1}\n');

		const laid = layWarm({
			...at,
			session: SESSION,
			parked: {
				warm: { file: WARM, ...(bytes === undefined ? {} : { bytes }) },
				pendingWarms,
			},
		});

		expect(laid.kind === "refused" ? laid.why : laid.kind).toContain(says);
		expect(laidAny(at), "nothing was laid in either folder").toBe(false);
	});

	it("refuses more warms than a park can have had, laying nothing", () => {
		const at = landing();
		writeFileSync(join(at.handover, WARM), asItLay(carry()));
		writeFileSync(join(at.handover, PENDING), '{"at":1}\n'.repeat(1025));

		const laid = layWarm({
			...at,
			session: SESSION,
			parked: { warm, pendingWarms },
		});

		expect(laid.kind === "refused" ? laid.why : laid.kind).toContain(
			"more warms than",
		);
		expect(laidAny(at), "nothing was laid in either folder").toBe(false);
	});

	it("reads nothing through a handover folder made a link", () => {
		const at = landing();
		const led = join(at.handover, "..", "led-to");
		mkdirSync(led);
		writeFileSync(join(led, WARM), asItLay(carry()));
		rmSync(at.handover, { recursive: true });
		symlinkSync(led, at.handover);

		const laid = layWarm({ ...at, session: SESSION, parked: { warm } });

		expect(laid.kind === "refused" ? laid.why : laid.kind).toContain(
			"is a link or no folder",
		);
		expect(laidAny(at), "what the link led to was never laid").toBe(false);
	});

	// A fenced command of the hypha can write its handover: a link there
	// would have the landing read a file of the account's own, and a
	// pipe would hold it for ever.
	it("reads no link and waits on no pipe where a carry's file should stand", () => {
		const at = landing();
		const elsewhere = join(at.handover, "..", "anothers.json.gz");
		writeFileSync(elsewhere, asItLay(carry()));
		symlinkSync(elsewhere, join(at.handover, WARM));
		execFileSync("mkfifo", [join(at.handover, PENDING)]);

		const linked = layWarm({ ...at, session: SESSION, parked: { warm } });
		const piped = layWarm({
			...at,
			session: SESSION,
			parked: { pendingWarms },
		});

		expect(linked.kind === "refused" ? linked.why : linked.kind).toContain(
			"is no plain file",
		);
		expect(piped.kind === "refused" ? piped.why : piped.kind).toContain(
			"is no plain file",
		);
		expect(laidAny(at), "what the link led to was never laid").toBe(false);
	});
});
