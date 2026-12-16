/** When a session at rest takes a harness laid since it last reloaded. */

import { lutimesSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	lastReloadAt,
	linkLaidAt,
	noteReload,
	noteRun,
	REST_MS,
	ranSince,
	takesLaid,
} from "../../../../lib/internal/reload/rest.ts";

const MINUTE = 60_000;
const RELOADED = Date.parse("2026-12-16T19:00:00Z");
const at = (minutes: number) => RELOADED + minutes * MINUTE;

describe("a session at rest and a harness laid", () => {
	it("takes it now where it has made a run since it last reloaded", () => {
		expect(
			takesLaid({ laidAt: at(5), reloadedAt: RELOADED, ranSince: true }, at(6)),
		).toBe("now");
	});

	it("looks again an hour after the lay where it has made none", () => {
		expect(
			takesLaid(
				{ laidAt: at(5), reloadedAt: RELOADED, ranSince: false },
				at(6),
			),
		).toBe(at(65));
	});

	it("keeps to the first lay it lacks through a second and a third", () => {
		const rest = { laidAt: at(5), reloadedAt: RELOADED, ranSince: false };
		// Lays at 25 and 45 minutes move nothing: the lay it lacks is the first.
		expect(takesLaid(rest, at(25))).toBe(at(65));
		expect(takesLaid(rest, at(45))).toBe(at(65));
		expect(takesLaid(rest, at(65) - 1)).toBe(at(65));
	});

	it("takes it at the hour", () => {
		expect(
			takesLaid(
				{ laidAt: at(5), reloadedAt: RELOADED, ranSince: false },
				at(65),
			),
		).toBe("now");
	});

	it("counts the hour from its last reload where the lay reads as older", () => {
		// A lay misread, or a reload that didn't take it: still once an hour.
		expect(
			takesLaid(
				{ laidAt: at(-30), reloadedAt: RELOADED, ranSince: false },
				at(40),
			),
		).toBe(at(60));
		expect(
			takesLaid(
				{ laidAt: at(-30), reloadedAt: RELOADED, ranSince: false },
				at(60),
			),
		).toBe("now");
	});

	it("rests the time it is given, where one is", () => {
		const rest = { laidAt: at(0), reloadedAt: at(-10), ranSince: false };
		expect(takesLaid(rest, at(1), 0)).toBe("now");
		expect(takesLaid(rest, at(1), 5 * MINUTE)).toBe(at(5));
	});

	it("rests an hour", () => {
		expect(REST_MS).toBe(60 * MINUTE);
	});
});

describe("whether a session made a run since", () => {
	const session = {} as never;
	afterEach(() => noteRun(session, 0));

	it("made none where none was noted since", () => {
		noteRun(session, at(1));
		expect(
			ranSince(session, at(2)),
			"a run noted before then is none since",
		).toBe(false);
	});

	it("made one where one was noted at or after", () => {
		noteRun(session, at(3));
		expect(
			ranSince(session, at(2)),
			"a run noted after then is one since",
		).toBe(true);
		expect(
			ranSince(session, at(3)),
			"a run noted at that very time is one since",
		).toBe(true);
	});
});

describe("when a session last reloaded", () => {
	const session = {} as never;
	afterEach(() => noteReload(session, 0));

	it("is when its code was loaded where it never reloaded in place", () => {
		expect(lastReloadAt(session, at(1))).toBe(at(1));
	});

	it("is the reload noted for it where that is later, as in a host whose conversations share their code", () => {
		noteReload(session, at(9));
		expect(lastReloadAt(session, at(1))).toBe(at(9));
	});

	it("is when its code was loaded where that is later than a reload noted", () => {
		noteReload(session, at(1));
		expect(lastReloadAt(session, at(9))).toBe(at(9));
	});
});

describe("when a link was laid", () => {
	const made: string[] = [];
	afterEach(() => {
		for (const dir of made.splice(0)) rmSync(dir, { recursive: true });
	});

	it("is the link's own time, not its target's", () => {
		const dir = mkdtempSync(join(tmpdir(), "laid-"));
		made.push(dir);
		const link = join(dir, "harness");
		symlinkSync(dir, link);
		lutimesSync(link, at(7) / 1000, at(7) / 1000);
		expect(linkLaidAt(link)).toBe(at(7));
	});

	it("is nothing where no link is there", () => {
		expect(linkLaidAt("/nonexistent/harness")).toBeUndefined();
	});
});
