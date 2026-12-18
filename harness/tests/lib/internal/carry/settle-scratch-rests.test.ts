/**
 * What a landing's word gives the machine a session left to rest a
 * letting-go on: the machine landed on and the archive it took, only
 * where the word and the carry's done file each say all that makes
 * the scratch whole there, and why not for every other reading.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	restsOn,
	unlaidIn,
} from "../../../../lib/internal/carry/settle-scratch-rests.ts";
import {
	doneAnew,
	doneIn,
	type Handed,
	landed,
	left,
	machine,
	saidOver,
} from "./support/left-scratch.ts";
import { removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A carry's done file and what osprey hands of it. */
async function carry() {
	const { from } = await left(machine(made));
	return { done: doneIn(from), handed: landed(from), from };
}

/** A time `ms` after the done file `at` was written, as a harness writes one. */
const after = (at: unknown, ms: number): string =>
	new Date(Date.parse(String(at)) + ms).toISOString();

describe("what a landing's word gives a letting-go to rest on", () => {
	it("is the machine landed on and the archive it took, where the word is of this carry laid whole", async () => {
		const { done, handed } = await carry();

		expect(restsOn(done, handed, "kestrel")).toEqual({
			on: "osprey",
			taken: handed.arrival.scratchTaken,
		});
	});

	it("is so for a word stamped up to a minute before the done file, as two clocks differ, and no earlier", async () => {
		const { done, handed } = await carry();
		const stamped = (ms: number) =>
			restsOn(done, saidOver(handed, { at: after(done.at, ms) }), "kestrel");

		expect(stamped(-59_000)).toMatchObject({ on: "osprey" });
		expect(stamped(-61_000)).toEqual({
			why: "What osprey said is stamped before this carry's done file was written, so it is of an earlier carry.",
		});
	});

	it.each([
		["names no machine", () => ({ arrival: {} }), /names no machine/],
		[
			"is of another session",
			(h: Handed) => saidOver(h, { session: "s-2" }),
			/isn't that this session arrived there whole/,
		],
		[
			"is of an arrival that didn't come whole",
			(h: Handed) => saidOver(h, { whole: false }),
			/isn't that this session arrived there whole/,
		],
		[
			"names no machine it came from, as an older harness's doesn't",
			(h: Handed) => saidOver(h, { from: undefined }),
			/doesn't name this machine as the one the session came from/,
		],
		[
			"names another machine it came from",
			(h: Handed) => saidOver(h, { from: "skiff" }),
			/doesn't name this machine as the one the session came from/,
		],
		[
			"bears no time",
			(h: Handed) => saidOver(h, { at: undefined }),
			/bears no time as a harness writes one/,
		],
		[
			"bears a time no harness writes",
			(h: Handed) => saidOver(h, { at: "3026" }),
			/bears no time as a harness writes one/,
		],
		[
			"says the scratch wasn't laid",
			(h: Handed) => saidOver(h, { scratch: { laid: false, stayed: [] } }),
			/doesn't say the scratch was laid whole there/,
		],
		[
			"says more of the scratch is still to come",
			(h: Handed) =>
				saidOver(h, {
					scratch: { laid: true, stayed: [], more: { bytes: 1 } },
				}),
			/doesn't say the scratch was laid whole there/,
		],
		[
			"names a file left unlaid by a path from the root",
			(h: Handed) =>
				saidOver(h, {
					scratch: {
						laid: true,
						stayed: [{ path: "/etc/hosts", why: "newer here" }],
					},
				}),
			/names a file it left unlaid in no way that places it in this scratch/,
		],
		[
			"names no archive taken",
			(h: Handed) => saidOver(h, { scratchTaken: undefined }),
			/doesn't say it held the archive against the scratch it laid and took it away/,
		],
		[
			"names an archive taken by no SHA-256",
			(h: Handed) =>
				saidOver(h, {
					scratchTaken: { ...h.arrival.scratchTaken, sha256: "abc" },
				}),
			/doesn't say it held the archive against the scratch it laid and took it away/,
		],
		[
			"names an archive taken at no time a harness writes, however long",
			(h: Handed) =>
				saidOver(h, {
					scratchTaken: { ...h.arrival.scratchTaken, at: "x".repeat(4096) },
				}),
			/doesn't say it held the archive against the scratch it laid and took it away/,
		],
		[
			"names an archive of another name taken",
			(h: Handed) =>
				saidOver(h, {
					scratchTaken: {
						...h.arrival.scratchTaken,
						file: "s-2.scratch.tar",
					},
				}),
			/took an archive of another name/,
		],
	])("is nothing where the word %s", async (_what, change, why) => {
		const { done, handed } = await carry();

		const rests = restsOn(done, change(handed), "kestrel");

		expect(rests).toEqual({ why: expect.stringMatching(why) });
	});

	it.each([
		[
			"says part of the scratch crossed ahead",
			(scratch: Record<string, unknown>) => ({
				...scratch,
				ahead: { files: 1 },
			}),
			/crossed ahead of the carry/,
		],
		[
			"names no one archive, as a scratch in parts doesn't",
			({ file: _file, ...scratch }: Record<string, unknown>) => scratch,
			/names no one archive the scratch went in/,
		],
		[
			"doesn't say what stayed",
			({ stayed: _stayed, ...scratch }: Record<string, unknown>) => scratch,
			/doesn't say what of the scratch stayed here/,
		],
		[
			"names something needed that stayed",
			(scratch: Record<string, unknown>) => ({
				...scratch,
				stayed: [{ path: "big.bin", why: "too large", needed: true }],
				stayedNeeded: 1,
			}),
			/says "big.bin" stayed here and is needed/,
		],
		[
			"counts something needed that stayed without naming it",
			(scratch: Record<string, unknown>) => ({ ...scratch, stayedNeeded: 2 }),
			/counts 2 needed that stayed here without naming them/,
		],
	])("is nothing where the done file %s", async (_what, change, why) => {
		const { from, handed } = await carry();
		doneAnew(from, (done) => ({
			...done,
			scratch: change(done.scratch as Record<string, unknown>),
		}));

		const rests = restsOn(doneIn(from), handed, "kestrel");

		expect(rests).toEqual({ why: expect.stringMatching(why) });
	});
});

describe("the files a landing says it left unlaid", () => {
	it("are each as it lies in a scratch, a folder's without its slash", () => {
		const stayed = [
			{ path: "runs/one/log.txt", why: "newer here" },
			{ path: "labs/", why: "newer here" },
		];

		expect(unlaidIn({ laid: true, stayed })).toEqual([
			"runs/one/log.txt",
			"labs",
		]);
	});

	it.each([
		["says none", { laid: true }],
		["names one by no path", { stayed: [{ why: "newer here" }] }],
		["names one by nothing but slashes", { stayed: [{ path: "//" }] }],
		["names the scratch's own folder", { stayed: [{ path: "./" }] }],
		["names one from the disk's top", { stayed: [{ path: "/etc/motd" }] }],
		["names one by a step up", { stayed: [{ path: "runs/../labs/a" }] }],
		["names one by a step out", { stayed: [{ path: "../other/a.txt" }] }],
		["names one by a step nowhere", { stayed: [{ path: "runs/./a" }] }],
		["names one by an empty step", { stayed: [{ path: "runs//a" }] }],
	])("are not to be placed where the word %s", (_what, scratch) => {
		expect(unlaidIn(scratch)).toBeUndefined();
	});
});
