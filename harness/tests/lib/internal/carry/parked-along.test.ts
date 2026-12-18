/**
 * What of a park goes with a parked session carried with no pi: the
 * fields of its marker that mean the same on another machine, its
 * cache carry and the warms sent while it was parked, each staged as
 * it lay to be placed with the done file, and a timed wake as the
 * instant it names.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	addPendingWarm,
	type WarmingCarry,
	writeWarmingCarry,
} from "../../../../lib/internal/cache/warming-carry.ts";
import {
	PARK_STAYS_WHILE_WARMED_MS,
	type ParkedFrom,
	ParkStays,
	parkedAlong,
	parkFilesOf,
} from "../../../../lib/internal/carry/parked-along.ts";
import type { Parked } from "../../../../lib/internal/session/park-marker.ts";
import { keepWill } from "../../../../lib/mesh/own-wake.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-parked-along";
const NOW = Date.parse("2026-12-18T15:00:00.000Z");

const made: string[] = [];
afterEach(() => removeAll(made));

/** A marker as a parking pi on a worker seat leaves one. */
function marker(over: Partial<Parked> = {}): Parked {
	return {
		session: SESSION,
		sessionFile: "/store/its.jsonl",
		cwd: "/work",
		addresses: ["ALONG1", "0A1B2C3D"],
		quest: "QEST-20261107-CARRY1",
		parkedAt: "2026-12-18T14:40:00.000Z",
		afterMs: 120_000,
		pid: 4242,
		wake: "/run/held/abc.wake",
		boot: "boot-1",
		...over,
	};
}

/** A carry as a parking session writes one, refreshed at `refreshedAt`. */
function carry(refreshedAt: number): WarmingCarry {
	return {
		sessionId: SESSION,
		payload: { messages: ["the last request, as sent"] },
		headers: { "anthropic-beta": "x" },
		provider: "anthropic",
		modelId: "claude",
		at: refreshedAt - 60_000,
		refreshedAt,
		warms: 3,
		drawsOn: null,
	};
}

/** This machine's folders a park is read from, and the staging folder it is staged in. */
function machine(): { from: ParkedFrom; into: string } {
	const state = folder(made, "state");
	const from: ParkedFrom = {
		warming: join(state, "warming"),
		pending: join(state, "warming-pending"),
		claims: join(state, "warming-claims"),
		flow: join(state, "fallow"),
		now: () => NOW,
	};
	const into = join(folder(made, "scratch"), "handover", "kestrel");
	mkdirSync(into, { recursive: true });
	return { from, into };
}

/** Lays `carried` as the session's cache carry, its file's time `at`. */
function warmed(from: ParkedFrom, carried: WarmingCarry, at: number): string {
	writeWarmingCarry(from.warming, carried);
	const file = join(from.warming, `${SESSION}.json.gz`);
	utimesSync(file, at / 1000, at / 1000);
	return file;
}

describe("what a done file says of a park", () => {
	it("is the marker's fields that mean the same on another machine", () => {
		const { from, into } = machine();

		const along = parkedAlong(marker({ goesOn: true }), from, into);

		expect(along.said.landsParked, "it says it lands parked").toBe(true);
		expect(along.said.parked, "the travelling fields and no other").toEqual({
			addresses: ["ALONG1", "0A1B2C3D"],
			parkedAt: "2026-12-18T14:40:00.000Z",
			afterMs: 120_000,
			goesOn: true,
			wake: "/run/held/abc.wake",
		});
	});

	it("leaves out an idle limit and a going on the marker never said", () => {
		const { from, into } = machine();
		const { afterMs: _limit, ...plain } = marker();

		const along = parkedAlong(plain, from, into);

		expect(along.said.parked, "nothing it didn't hold").toEqual({
			addresses: ["ALONG1", "0A1B2C3D"],
			parkedAt: "2026-12-18T14:40:00.000Z",
			wake: "/run/held/abc.wake",
		});
	});

	it("names a timed wake as the instant the session's will holds", () => {
		const { from, into } = machine();
		const kept = keepWill(from.flow, {
			session: SESSION,
			cell: "ALONG1",
			since: NOW - 1000,
			wakes_at: "2026-12-18T17:30:00.000Z",
		});

		const along = parkedAlong(marker(), from, into);

		expect(kept, "the will was kept").toBe(true);
		expect(along.said.parked?.wakesAt, "the same instant").toBe(
			"2026-12-18T17:30:00.000Z",
		);
	});

	// A start at that instant is told it was its timed wake only by a
	// will on the machine it starts on, which holds these two as well.
	it("names the rest of that will, so the landing can keep it whole", () => {
		const { from, into } = machine();
		keepWill(from.flow, {
			session: SESSION,
			cell: "ALONG1",
			since: NOW - 1000,
			wakes_at: "2026-12-18T17:30:00.000Z",
		});

		const along = parkedAlong(marker(), from, into);

		expect(
			along.said.parked,
			"the cell it signs with and its last flow",
		).toMatchObject({
			willCell: "ALONG1",
			willSince: NOW - 1000,
		});
	});

	it("names nothing of a will where the session keeps none", () => {
		const { from, into } = machine();

		const { parked } = parkedAlong(marker(), from, into).said;

		expect(
			[parked.wakesAt, parked.willCell, parked.willSince],
			"no timed wake, and nothing of one",
		).toEqual([undefined, undefined, undefined]);
	});
});

describe("a parked session's cache carry", () => {
	it("goes beside the done file byte for byte, with its own fields", () => {
		const { from, into } = machine();
		const lay = warmed(from, carry(NOW - 600_000), NOW - 600_000);

		const along = parkedAlong(marker(), from, into);

		const name = along.said.parked?.warm ?? "";
		expect(name, "the done file names it").toBe(`${SESSION}.warm.json.gz`);
		expect(along.said.parked?.warmBytes, "and says how many bytes it is").toBe(
			statSync(lay).size,
		);
		expect(
			readFileSync(join(into, name)).equals(readFileSync(lay)),
			"the copy is the carry as it lay",
		).toBe(true);
		// A node of another account shares the handover, and passes over
		// a file it may not read; the carry as it lay is its owner's alone.
		expect(
			statSync(join(into, name)).mode & 0o777,
			"whoever reads the done file beside it reads it",
		).toBe(0o666 & ~process.umask());
		expect(existsSync(lay), "the pack removes nothing").toBe(true);
	});

	it("is left unnamed where the session kept none", () => {
		const { from, into } = machine();

		const along = parkedAlong(marker(), from, into);

		expect(along.said.parked, "no carry is named").not.toHaveProperty("warm");
		expect(readdirSync(into), "and nothing is written").toEqual([]);
	});

	it("stays, with the session, while a neighbour sends its warm", () => {
		const { from, into } = machine();
		const at = NOW - 3_600_000;
		warmed(from, carry(at), at);
		mkdirSync(from.claims, { recursive: true });
		const claim = join(from.claims, `${SESSION}.json.gz.${at}._`);
		writeFileSync(claim, "");
		utimesSync(claim, (NOW - 5_000) / 1000, (NOW - 5_000) / 1000);

		const packed = () => parkedAlong(marker(), from, into);

		expect(packed, "a warm is out, which rewrites the carry").toThrow(
			ParkStays,
		);
		expect(readdirSync(into), "nothing was written").toEqual([]);
	});

	it("goes where a claim on it is one no send can still hold", () => {
		const { from, into } = machine();
		const at = NOW - 3_600_000;
		warmed(from, carry(at), at);
		mkdirSync(from.claims, { recursive: true });
		const claim = join(from.claims, `${SESSION}.json.gz.${at}._`);
		writeFileSync(claim, "");
		const old = (NOW - PARK_STAYS_WHILE_WARMED_MS - 1_000) / 1000;
		utimesSync(claim, old, old);

		const along = parkedAlong(marker(), from, into);

		expect(along.said.parked?.warm, "a carry nobody can warm still goes").toBe(
			`${SESSION}.warm.json.gz`,
		);
	});

	it("goes where a claim is on an earlier writing of it", () => {
		const { from, into } = machine();
		const at = NOW - 600_000;
		warmed(from, carry(at), at);
		mkdirSync(from.claims, { recursive: true });
		writeFileSync(
			join(from.claims, `${SESSION}.json.gz.${at - 3_600_000}._`),
			"",
		);

		const along = parkedAlong(marker(), from, into);

		expect(
			along.said.parked?.warm,
			"that warm came back and wrote this one",
		).toBe(`${SESSION}.warm.json.gz`);
	});
});

describe("the warms sent while a session was parked", () => {
	it("go beside the done file as they lay", () => {
		const { from, into } = machine();
		addPendingWarm(from.pending, SESSION, { warm: 4, sentAt: NOW - 1000 });

		const along = parkedAlong(marker(), from, into);

		const name = along.said.parked?.pendingWarms ?? "";
		expect(name, "the done file names them").toBe(
			`${SESSION}.warms-pending.jsonl`,
		);
		expect(along.said.parked?.pendingWarmsBytes, "and how many bytes").toBe(
			statSync(join(from.pending, `${SESSION}.jsonl`)).size,
		);
		expect(
			readFileSync(join(into, name), "utf8"),
			"each line as it was kept",
		).toBe(readFileSync(join(from.pending, `${SESSION}.jsonl`), "utf8"));
	});
});

describe("what is staged of a park", () => {
	it("is named to be placed with the done file, and nothing else", () => {
		const { from, into } = machine();
		warmed(from, carry(NOW - 600_000), NOW - 600_000);
		addPendingWarm(from.pending, SESSION, { warm: 4, sentAt: NOW - 1000 });

		const along = parkedAlong(marker(), from, into);

		expect([...along.placed].sort(), "the two files it staged").toEqual(
			readdirSync(into).sort(),
		);
		expect(
			[...along.placed].sort(),
			"under the names an earlier carry's are taken out by",
		).toEqual(parkFilesOf(SESSION).sort());
	});

	it("places nothing where the park kept no file", () => {
		const { from, into } = machine();

		const along = parkedAlong(marker(), from, into);

		expect(along.placed, "nothing to place").toEqual([]);
	});

	it("keeps the session here where its cache carry is more than the share takes", () => {
		const { from, into } = machine();
		const lay = warmed(from, carry(NOW - 600_000), NOW - 600_000);

		const packed = () =>
			parkedAlong(marker(), from, into, statSync(lay).size - 1);

		expect(packed, "a done file would name a file that never arrives").toThrow(
			ParkStays,
		);
		expect(readdirSync(into), "nothing was staged").toEqual([]);
	});

	it("never writes through a file already at its name", () => {
		const { from, into } = machine();
		warmed(from, carry(NOW - 600_000), NOW - 600_000);
		writeFileSync(join(into, `${SESSION}.warm.json.gz`), "planted\n");

		const packed = () => parkedAlong(marker(), from, into);

		expect(
			packed,
			"a staging folder is fresh, so one there is planted",
		).toThrow(/EEXIST/);
		expect(
			readFileSync(join(into, `${SESSION}.warm.json.gz`), "utf8"),
			"and it is left as it was",
		).toBe("planted\n");
	});
});
