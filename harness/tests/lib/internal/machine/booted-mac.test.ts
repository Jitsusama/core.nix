/**
 * When a Mac booted, which it says through `sysctl` and not `/proc`.
 *
 * Until 16 December 2026 a Mac said nothing, so every reader of the
 * boot's time judged nothing by it there: that day one held 48 park
 * markers, 43 of them of earlier boots, each keeping its session's
 * trees. The line read here is the one that Mac's kernel gave.
 */

import { describe, expect, it } from "vitest";
import {
	BOOT_TIME_AGAIN_MS,
	bootReadOnce,
	boottimeSaid,
	macBootReader,
} from "../../../../lib/internal/machine/booted.ts";

/** What `sysctl -n kern.boottime` said on the Mac, 16 December 2026. */
const SAID = "{ sec = 1796442559, usec = 815170 } Fri Dec  4 22:49:19 2026\n";
const BOOTED = 1796442559000;

/** A failure carrying `code`, as a read of a missing file throws. */
function failure(code: string): Error {
	return Object.assign(new Error(code), { code });
}

const noProc = (): string => {
	throw failure("ENOENT");
};

describe("the boot time a Mac's kernel says", () => {
	it("is the whole seconds after its first sec, in milliseconds", () => {
		expect(boottimeSaid(SAID)).toBe(BOOTED);
	});

	it.each([
		["nothing", ""],
		["no seconds at all", "{ usec = 815170 } Fri Dec  4 22:49:19 2026"],
		["seconds that are no number", "{ sec = soon, usec = 815170 }"],
		["seconds below nothing", "{ sec = -5, usec = 815170 }"],
		["no such key", "sysctl: unknown oid 'kern.boottime'"],
		[
			"more seconds than a number holds",
			"{ sec = 99999999999999999, usec = 0 }",
		],
	])("is nothing for a line that says %s", (_, said) => {
		expect(boottimeSaid(said)).toBeUndefined();
	});
});

describe("a reader of a Mac's boot time", () => {
	it("answers what the kernel says each time it is asked", () => {
		let asks = 0;
		const booted = macBootReader(
			() => {
				asks += 1;
				return SAID;
			},
			() => 0,
		);

		expect({ said: [booted(), booted()], asks }).toEqual({
			said: [BOOTED, BOOTED],
			asks: 2,
		});
	});

	it.each([
		[
			"fails to answer",
			() => {
				throw new Error("spawnSync /usr/sbin/sysctl ETIMEDOUT");
			},
		],
		["says no seconds", () => "sysctl: unknown oid 'kern.boottime'"],
	])(
		"says no boot time where the kernel %s, and lets it be for 30 s before asking again",
		(_, miss) => {
			let asks = 0;
			let now = 1000;
			let answer: () => string = miss;
			const booted = macBootReader(
				() => {
					asks += 1;
					return answer();
				},
				() => now,
			);

			const missed = booted();
			answer = () => SAID;
			now += BOOT_TIME_AGAIN_MS - 1;
			const soonAfter = booted();
			const asksWithin = asks;
			now += 1;
			const later = booted();

			expect({ missed, soonAfter, asksWithin, later, asks }).toEqual({
				missed: undefined,
				soonAfter: undefined,
				asksWithin: 1,
				later: BOOTED,
				asks: 2,
			});
		},
	);
});

describe("a boot time read once, on a machine with somewhere else to ask", () => {
	it("asks there where there is no /proc, and keeps what it hears", () => {
		let asks = 0;
		const booted = bootReadOnce(
			noProc,
			() => 0,
			() => {
				asks += 1;
				return BOOTED;
			},
		);

		expect({ said: [booted(), booted(), booted()], asks }).toEqual({
			said: [BOOTED, BOOTED, BOOTED],
			asks: 1,
		});
	});

	it("says no boot time while there says none, never keeping that, and the time once it is said", () => {
		const heard: (number | undefined)[] = [undefined, undefined, BOOTED];
		let asks = 0;
		const booted = bootReadOnce(
			noProc,
			() => 0,
			() => heard[asks++],
		);

		expect({ said: [booted(), booted(), booted(), booted()], asks }).toEqual({
			said: [undefined, undefined, BOOTED, BOOTED],
			asks: 3,
		});
	});

	it("asks there again once the wall clock is stepped, taking the boot it then says", () => {
		let clock = 0;
		let said = BOOTED;
		const booted = bootReadOnce(
			noProc,
			() => clock,
			() => said,
		);

		const before = booted();
		clock += 60_000;
		said = BOOTED + 60_000;

		expect({ before, after: booted() }).toEqual({
			before: BOOTED,
			after: BOOTED + 60_000,
		});
	});

	it("says no boot time, never the one it knew, where a stepped clock is met by none said", () => {
		let clock = 0;
		let said: number | undefined = BOOTED;
		const booted = bootReadOnce(
			noProc,
			() => clock,
			() => said,
		);

		const before = booted();
		clock += 60_000;
		said = undefined;
		const missed = booted();
		said = BOOTED + 60_000;

		expect({ before, missed, after: booted() }).toEqual({
			before: BOOTED,
			missed: undefined,
			after: BOOTED + 60_000,
		});
	});

	it.each([
		["the kernel's file says when", () => "btime 1792864593\n", 1792864593000],
		["the kernel's file says no boot time", () => "cpu  1 2 3\n", undefined],
		[
			"the kernel's file can't be read for now",
			() => {
				throw failure("EMFILE");
			},
			undefined,
		],
	])("never asks there where %s", (_, read, at) => {
		let asks = 0;
		const booted = bootReadOnce(
			read,
			() => 0,
			() => {
				asks += 1;
				return BOOTED;
			},
		);

		expect({ said: booted(), asks }).toEqual({ said: at, asks: 0 });
	});
});
