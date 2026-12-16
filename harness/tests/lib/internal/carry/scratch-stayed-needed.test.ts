/**
 * What of a scratch stayed, as a record says it to whoever decides
 * whether its machine may go: each named with whether it is needed,
 * the needed counted whole, and its names held to a bound in bytes.
 */

import { describe, expect, it } from "vitest";
import {
	BOUNDS,
	saidOf,
	WHY,
} from "../../../../lib/internal/carry/scratch-goes.ts";

/** A path of 198 control characters and its number, by `at`. */
const unprintable = (at: number) =>
	`${String.fromCharCode(1 + (at % 26)).repeat(198)}${String(at).padStart(2, "0")}`;

describe("what of a scratch stayed, as a record says it", () => {
	it("says of each whether it is needed: all but what its packing found made again", () => {
		const said = saidOf([
			{ path: "tmp/", why: WHY.tmp, needed: false },
			{ path: "labs/target/", why: WHY.built, needed: false },
			{ path: "labs/result-1.json", why: WHY.built, needed: true },
			{ path: "handover", why: WHY.kept },
			{ path: ".env", why: WHY.hidden },
			{ path: "big.bin", why: WHY.large(BOUNDS) },
			{ path: "clone/", why: WHY.checkout },
			{ path: "to-a-file", why: WHY.link },
		]);

		expect(said.stayed).toEqual([
			{ path: ".env", why: "a hidden name", needed: true },
			{ path: "big.bin", why: "larger than 64 MiB", needed: true },
			{ path: "clone/", why: "a git checkout", needed: true },
			{ path: "handover", why: "a name the harness keeps", needed: true },
			{ path: "labs/result-1.json", why: "build output", needed: true },
			{ path: "to-a-file", why: "a link", needed: true },
			{ path: "labs/target/", why: "build output", needed: false },
			{ path: "tmp/", why: "the quest's temporary folder", needed: false },
		]);
		expect(said).toHaveProperty("stayedNeeded", 6);
	});

	it("counts none needed where none is, and says the count all the same", () => {
		expect(saidOf([])).toEqual({ stayed: [], stayedNeeded: 0 });
		expect(saidOf([{ path: "tmp/", why: WHY.tmp, needed: false }])).toEqual({
			stayed: [
				{ path: "tmp/", why: "the quest's temporary folder", needed: false },
			],
			stayedNeeded: 0,
		});
	});

	it("names the needed first and counts those it doesn't name among them", () => {
		const built = Array.from({ length: 60 }, (_, at) => ({
			path: `a/${String(at).padStart(2, "0")}/target/`,
			why: WHY.built,
			needed: false,
		}));
		const secrets = Array.from({ length: 70 }, (_, at) => ({
			path: `z/${String(at).padStart(2, "0")}.key`,
			why: WHY.secret,
		}));

		const mixed = saidOf([...built, ...secrets.slice(0, 10)]);
		const many = saidOf(secrets);

		expect(mixed.stayed.slice(0, 10).map(({ path }) => path)).toEqual(
			secrets.slice(0, 10).map(({ path }) => path),
		);
		expect(mixed.stayed[10]).toEqual({
			path: "a/00/target/",
			why: "build output",
			needed: false,
		});
		expect(mixed).toMatchObject({ more: 6, stayedNeeded: 10 });
		expect(many.stayed).toHaveLength(64);
		expect(many).toMatchObject({ more: 6, stayedNeeded: 70 });
	});

	// Home reads at most 64 KiB of an arrival's word, which holds two
	// such lists, and a name of control characters is written as codes.
	it("holds its names to 24 KiB as they are written, counting those it has no room for", () => {
		const stayed = Array.from({ length: 64 }, (_, at) => ({
			path: unprintable(at),
			why: WHY.hidden,
		}));

		const said = saidOf(stayed);

		expect(
			Buffer.byteLength(JSON.stringify(said.stayed)),
			"the bytes its names take",
		).toBeLessThanOrEqual(24 * 1024);
		expect(said.stayed.length, "names said").toBeGreaterThan(8);
		expect(said.stayed.length + (said.more ?? 0), "named and counted").toBe(64);
		expect(said).toHaveProperty("stayedNeeded", 64);
	});
});
