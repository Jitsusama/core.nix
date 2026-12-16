/**
 * The line a hypha's Journey keeps of what its cell asked the person
 * as its session ended for good, and whether its record says the
 * session chose that end.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { KEY_QUITS } from "../../../lib/internal/session/quit-asker.ts";
import {
	asksEndedLine,
	asksNamed,
	endWasChosen,
} from "../../../lib/mesh/asks-ended.ts";

const made: string[] = [];
afterEach(() => {
	for (const dir of made.splice(0)) {
		rmSync(dir, { recursive: true, force: true });
	}
});

/** A folder of session records holding `kestrel`'s, as `over` ends it. */
function records(over: Record<string, unknown> | string): string {
	const dir = mkdtempSync(join(tmpdir(), "asks-ended-"));
	made.push(dir);
	writeFileSync(
		join(dir, "kestrel.json"),
		typeof over === "string"
			? over
			: JSON.stringify({
					sessionId: "kestrel",
					instanceId: "tern-1",
					cwd: dir,
					openedAt: "2026-12-16T16:00:00.000Z",
					...over,
				}),
	);
	return dir;
}

const CLOSED = { closedAt: "2026-12-16T18:00:00.000Z" };

/**
 * Whether `session` chose its end by the records in `sessions`: a
 * plain pi the person's /quit asked to quit, unless `over` says
 * otherwise.
 */
function chose(
	session: string,
	sessions: string,
	over: {
		readonly asker?: string | undefined;
		readonly hosted?: boolean;
		readonly carried?: boolean;
	} = {},
): boolean {
	return endWasChosen({
		session,
		sessions,
		asker: KEY_QUITS.command,
		hosted: false,
		carried: false,
		...over,
	});
}

describe("whether a session chose its end, by who asked its quit", () => {
	it("did where the person's keys, a mesh_end, a Close or its hypha's end asked", () => {
		for (const asker of [
			...Object.values(KEY_QUITS),
			"mesh_end from KESTRL, of itself",
			"Close from outside its window, steered by the launcher",
			"itself, having concluded its quest QEST-1",
		]) {
			expect(chose("kestrel", records({}), { asker }), asker).toBe(true);
		}
	});

	it("did not where nobody named the quit, as a held pi's unasked one", () => {
		expect(
			chose("kestrel", records({}), { asker: undefined }),
			"a quit nobody named is no choice",
		).toBe(false);
	});

	it("did not where a signal, a carry, a park or a hand of its window asked", () => {
		for (const asker of [
			"a SIGTERM",
			"a carry to osprey from outside its window, steered by tern",
			"park-workflow, parking",
			"park-workflow, restarting onto fresh code",
			"one-writer, handing its window to the view",
		]) {
			expect(chose("kestrel", records({}), { asker }), asker).toBe(false);
		}
	});

	it("did not where the session carried, whoever asked its close", () => {
		expect(
			chose("kestrel", records({}), { carried: true }),
			"a plain pi that carried",
		).toBe(false);
		expect(
			chose("kestrel", records({ ...CLOSED, endReason: "quit" }), {
				hosted: true,
				carried: true,
			}),
			"on a host",
		).toBe(false);
	});

	it("did on a host only where its record says it was closed", () => {
		const on = { hosted: true, asker: undefined };
		expect(
			chose("kestrel", records({ ...CLOSED, endReason: "quit" }), on),
			"closed",
		).toBe(true);
		expect(chose("kestrel", records({}), on), "a stop not yet stamped").toBe(
			false,
		);
		expect(
			chose("kestrel", records({ ...CLOSED, endReason: "signalled" }), on),
			"a host's stop",
		).toBe(false);
	});
});

describe("whether a session chose its end, by its record", () => {
	it("did where the record stands open or says it quit", () => {
		expect(chose("kestrel", records({})), "open").toBe(true);
		expect(
			chose("kestrel", records({ ...CLOSED, endReason: "quit" })),
			"quit",
		).toBe(true);
	});

	it("did not where a signal, a park or anything else ended it", () => {
		for (const endReason of ["signalled", "parked", "swapped", "died"]) {
			expect(
				chose("kestrel", records({ ...CLOSED, endReason })),
				endReason,
			).toBe(false);
		}
	});

	it("did not where no record can be read", () => {
		expect(chose("osprey", records({})), "none kept").toBe(false);
		expect(chose("kestrel", records("{")), "torn").toBe(false);
		expect(
			chose("kestrel", records('{"quest":"QEST-1"}')),
			"no record's shape",
		).toBe(false);
	});
});

const HELD = {
	kind: "approval",
	said: "Held for your word: conclude the tide table",
	since: "2026-12-16T16:36:30.000Z",
} as const;

const ASKED = {
	kind: "question",
	said: "Which ferry?",
	since: "2026-12-16T17:24:20.000Z",
} as const;

describe("what a session asked its person, as it ends for good", () => {
	it("names each ask in its own words and since when, to the minute", () => {
		expect(asksNamed([HELD, ASKED])).toBe(
			"«Held for your word: conclude the tide table» (asked 2026-12-16T16:36Z) | «Which ferry?» (asked 2026-12-16T17:24Z)",
		);
	});

	it("says which cell ended, how many it asked and why they left the list", () => {
		expect(asksEndedLine("SKIFF1", [HELD])).toBe(
			"Its cell SKIFF1 ended for good while it asked the person 1 thing, which left their list with it, since no session is left to take an answer: «Held for your word: conclude the tide table» (asked 2026-12-16T16:36Z).",
		);
		expect(asksEndedLine("SKIFF1", [HELD, ASKED])).toContain(
			"asked the person 2 things",
		);
	});

	it("keeps no line where it asked nothing", () => {
		expect(asksEndedLine("SKIFF1", [])).toBeUndefined();
	});
});
