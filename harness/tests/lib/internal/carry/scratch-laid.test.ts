/**
 * A carried scratch's archive laid where its session lands
 * (lib/internal/carry/scratch-laid.ts), from archives the cases
 * write themselves: what the harness packs, and what it never would.
 */

import { execFileSync } from "node:child_process";
import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	laidSaid,
	layScratch,
} from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	archiveOf,
	blocksOf,
	linked,
	type RawEntry,
	writtenAt,
	wrote,
} from "./support/scratch-archive.ts";

const NAME = "0199aaaa-0000-7000-8000-00000000000a.scratch.tar";

/** The landing machine's clock, and times before it, in seconds. */
const NOW = 1_797_350_000;
const EARLIER = NOW - 3600;
const LATER = NOW - 60;

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch where a session lands, and where its archive lies. */
function landing(): { readonly scratch: string; readonly archive: string } {
	const at = folder(made, "landing");
	const scratch = join(at, "QEST-20261215-SCRTCH");
	mkdirSync(join(scratch, "handover", "skiff"), { recursive: true });
	return { scratch, archive: join(scratch, "handover", "skiff", NAME) };
}

/** Lays the archive of `entries` into a scratch `stood` wrote in first. */
function laidOf(
	entries: readonly RawEntry[],
	stood: (scratch: string) => void = () => {},
	bounds?: { archiveBytes: number; fileBytes: number; entries: number },
) {
	const at = landing();
	stood(at.scratch);
	archiveOf(at.archive, entries);
	const said = layScratch({ ...at, now: NOW * 1000, bounds });
	return { ...at, said };
}

/** What a laying said that ended before the archive's end. */
const notLaid = (why: RegExp | string) => ({
	laid: false,
	stayed: [{ path: NAME, why: expect.stringMatching(why) }],
});

describe("a carried scratch's archive, laid where its session lands", () => {
	it("lays what a carry packed, whole, under the folders it lay in", async () => {
		const from = folder(made, "left");
		wrote(from, "scratch/notes.md", "what was read\n");
		wrote(from, "scratch/labs/run/out.txt", "ran\n");
		mkdirSync(join(from, "scratch/labs/empty"));
		const at = landing();
		await packScratch({
			scratch: join(from, "scratch"),
			into: join(at.archive, ".."),
			name: NAME,
			taken: [],
		});

		expect(layScratch({ ...at, now: Date.now() })).toEqual({
			laid: true,
			files: 2,
			bytes: 18,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(readFileSync(join(at.scratch, "notes.md"), "utf8")).toBe(
			"what was read\n",
		);
		expect(readFileSync(join(at.scratch, "labs/run/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(readdirSync(join(at.scratch, "labs/empty"))).toEqual([]);
	});

	it("says on the arrival's own streams what stayed, and nothing where all of it was laid", () => {
		const stayed = [
			{ path: "notes.md", why: "newer here", needed: true },
			{ path: "labs/", why: "a link stands in its way here", needed: true },
		];
		const all = { laid: true, files: 3, bytes: 9, stayed: [], stayedNeeded: 0 };

		expect(laidSaid(all, "skiff")).toBeUndefined();
		expect(
			laidSaid({ ...all, stayed, more: 2, stayedNeeded: 4 }, "skiff"),
		).toBe(
			"its quest's scratch was laid but for these, which stay as they stand here: notes.md (newer here); labs/ (a link stands in its way here), and 2 more",
		);
		expect(
			laidSaid(
				{
					laid: false,
					files: 0,
					bytes: 0,
					stayed: [{ path: NAME, why: "the archive isn't here", needed: true }],
					stayedNeeded: 1,
				},
				"skiff",
			),
		).toBe(
			`its quest's scratch wasn't laid whole: ${NAME} (the archive isn't here); what wasn't laid is on skiff while that machine stands`,
		);
		expect(
			laidSaid(
				{
					laid: false,
					files: 1,
					bytes: 4,
					stayed: [{ path: "bulk/skiff/a.tar", why: "a link", needed: true }],
					stayedNeeded: 1,
					partsHere: true,
				},
				"skiff",
			),
		).toBe(
			"its quest's scratch wasn't laid whole: bulk/skiff/a.tar (a link); what wasn't laid is in the parts that stay here, and an arrival of it asked again lays on from them",
		);
	});

	it("says it wasn't laid, naming the archive, where it isn't there", () => {
		const at = landing();

		expect(layScratch({ ...at, now: NOW * 1000 })).toEqual({
			laid: false,
			files: 0,
			bytes: 0,
			stayed: [{ path: NAME, why: "the archive isn't here", needed: true }],
			stayedNeeded: 1,
		});
	});

	it("ends at an entry that is neither a plain file nor a folder, laying none after", () => {
		const { scratch, said } = laidOf([
			{ path: "first.txt", holds: "1\n" },
			{ path: "to-passwd", type: "2", link: "/etc/passwd" },
			{ path: "after.txt", holds: "2\n" },
		]);

		expect(said).toMatchObject({
			files: 1,
			bytes: 2,
			...notLaid(
				/^entry 2 of the archive can't be laid \(an entry is neither a plain file nor a folder \(type "2"\)\), so nothing after it was read$/,
			),
		});
		expect(readdirSync(scratch).sort()).toEqual(["first.txt", "handover"]);
	});

	it.each([
		["climbs", "../outside.txt", /a path that climbs/],
		["climbs from inside", "labs/../../outside.txt", /a path that climbs/],
		["starts at the root", "/etc/cron.d/x", /a path from the root/],
		["is hidden", ".bashrc", /a hidden name/],
		[
			"lies under a hidden folder",
			"labs/.git/hooks/post-merge",
			/a hidden name/,
		],
		["lies in the harness's cache", "tmp/jiti/x", /the harness keeps/],
		[
			"lies in a cache the harness set aside",
			"tmp/jiti.old-41-1797450000/x",
			/the harness keeps/,
		],
		[
			"lies where an arriving log is unzipped",
			"tmp/arriving-Ab12Cd/01a2.jsonl",
			/the harness keeps/,
		],
		[
			"lies in a fenced browser's profile",
			"tmp/pi-web-chrome/41-ab12/Cookies",
			/the harness keeps/,
		],
		["is build output", "labs/node_modules/x/index.js", /build output/],
		["is the harness's own", "handover/skiff/x.done.json", /the harness keeps/],
		["is the harness's own outbox", "outbox.from-skiff/x", /the harness keeps/],
		[
			"is the harness's own in another case",
			"Handover/skiff/x.done.json",
			/the harness keeps/,
		],
		["is that cache in another case", "TMP/Jiti/x", /the harness keeps/],
		["is named for a secret", "labs/server.pem", /named for a secret/],
	])("ends at a path that %s", (_, path, why) => {
		const outside = folder(made, "outside");
		const { scratch, said } = laidOf([{ path, holds: "x\n" }]);

		expect(said).toMatchObject({ files: 0, ...notLaid(why) });
		expect(readdirSync(scratch)).toEqual(["handover"]);
		expect(readdirSync(join(scratch, "handover", "skiff"))).toEqual([NAME]);
		expect(readdirSync(outside)).toEqual([]);
		expect(existsSync(join(scratch, "..", "outside.txt")), "laid").toBe(false);
	});

	it("counts its entries and each file's bytes as it reads them", () => {
		const bounds = { archiveBytes: 1 << 20, fileBytes: 8, entries: 2 };

		expect(
			laidOf([{ path: "big.txt", holds: "123456789" }], undefined, bounds).said,
		).toMatchObject({ files: 0, ...notLaid(/larger than 8 bytes/) });
		expect(
			laidOf([{ path: "a" }, { path: "b" }, { path: "c" }], undefined, bounds)
				.said,
		).toMatchObject({
			files: 2,
			...notLaid(/^entry 3 .*past 2 entries in all/),
		});
		expect(
			laidOf([{ path: "a", holds: "x".repeat(600) }], undefined, {
				...bounds,
				archiveBytes: 1024,
			}).said,
		).toMatchObject({
			files: 0,
			...notLaid(/^the archive is past 1024 bytes/),
		});
	});

	it("ends at a header that lies of its size, or doesn't sum", () => {
		expect(
			laidOf([{ path: "short.txt", holds: "x", says: 4096 }]).said,
		).toMatchObject({ files: 0, ...notLaid(/it ends inside a file/) });
		expect(
			laidOf([{ path: "labs", type: "5", holds: "x" }]).said,
		).toMatchObject({ files: 0, ...notLaid(/a folder says it holds bytes/) });

		const at = landing();
		const [header, ...rest] = blocksOf({ path: "a.txt", holds: "x\n" });
		if (header === undefined) throw new Error("no header was written");
		header[0] = "b".charCodeAt(0);
		writeFileSync(at.archive, Buffer.concat([header, ...rest]));

		expect(layScratch({ ...at, now: NOW * 1000 })).toMatchObject({
			files: 0,
			...notLaid(/a header doesn't sum to what it says/),
		});
	});

	it("writes through no link standing in the scratch, on the way or at the last name", () => {
		const outside = folder(made, "outside");
		wrote(outside, "target.txt", "theirs\n");
		const { scratch, said } = laidOf(
			[
				{ path: "labs", type: "5" },
				{ path: "labs/run.txt", holds: "mine\n" },
				{ path: "labs/deep/more.txt", holds: "mine\n" },
				{ path: "notes.md", holds: "mine\n" },
				{ path: "plain.txt", holds: "mine\n" },
			],
			(stood) => {
				linked(stood, "labs", outside);
				linked(stood, "notes.md", join(outside, "target.txt"));
			},
		);

		expect(said).toEqual({
			laid: true,
			files: 1,
			bytes: 5,
			stayed: [
				{ path: "labs/", why: "a link stands in its way here", needed: true },
				{
					path: "notes.md",
					why: "a link stands at its name here",
					needed: true,
				},
			],
			stayedNeeded: 2,
		});
		expect(readdirSync(outside)).toEqual(["target.txt"]);
		expect(readFileSync(join(outside, "target.txt"), "utf8")).toBe("theirs\n");
		expect(readFileSync(join(scratch, "plain.txt"), "utf8")).toBe("mine\n");
	});

	it("says a pipe standing at a file's name is neither a plain file nor a folder", () => {
		const { said } = laidOf([{ path: "run.log", holds: "x\n" }], (stood) => {
			execFileSync("mkfifo", [join(stood, "run.log")]);
		});

		expect(said).toEqual({
			laid: true,
			files: 0,
			bytes: 0,
			stayed: [
				{
					path: "run.log",
					why: "what stands at its name here is neither a plain file nor a folder",
					needed: true,
				},
			],
			stayedNeeded: 1,
		});
	});

	it("keeps a plain file standing there that was written later, as newer here", () => {
		const { scratch, said } = laidOf(
			[
				{ path: "stale.txt", holds: "came\n", modified: LATER },
				{ path: "fresh.txt", holds: "came\n", modified: EARLIER },
				{ path: "same.txt", holds: "same\n", modified: EARLIER },
			],
			(stood) => {
				writtenAt(wrote(stood, "stale.txt", "stood\n"), EARLIER);
				writtenAt(wrote(stood, "fresh.txt", "stood\n"), LATER);
				writtenAt(wrote(stood, "same.txt", "same\n"), LATER);
			},
		);

		expect(said).toEqual({
			laid: true,
			files: 2,
			bytes: 10,
			stayed: [{ path: "fresh.txt", why: "newer here", needed: true }],
			stayedNeeded: 1,
		});
		expect(readFileSync(join(scratch, "stale.txt"), "utf8")).toBe("came\n");
		expect(readFileSync(join(scratch, "fresh.txt"), "utf8")).toBe("stood\n");
		expect(lstatSync(join(scratch, "same.txt")).mtimeMs).toBe(LATER * 1000);
	});

	// A file is weighed against what stands a mebibyte at a time.
	it("weighs a file past one piece against what stands to its last byte", () => {
		const long = "0123456789abcde".repeat(140_000);
		const ends = `${long.slice(0, -1)}X`;
		const { scratch, said } = laidOf(
			[
				{ path: "same.bin", holds: long, modified: EARLIER },
				{ path: "ends.bin", holds: long, modified: EARLIER },
			],
			(stood) => {
				writtenAt(wrote(stood, "same.bin", long), LATER);
				writtenAt(wrote(stood, "ends.bin", ends), LATER);
			},
		);

		expect(said).toEqual({
			laid: true,
			files: 1,
			bytes: long.length,
			stayed: [{ path: "ends.bin", why: "newer here", needed: true }],
			stayedNeeded: 1,
		});
		expect(lstatSync(join(scratch, "same.bin")).mtimeMs).toBe(LATER * 1000);
		expect(readFileSync(join(scratch, "ends.bin"), "utf8").at(-1)).toBe("X");
	});

	it("lays a file with the time it was written where it left, and no later than now", () => {
		const { scratch } = laidOf([
			{ path: "then.txt", holds: "x\n", modified: EARLIER },
			{ path: "ahead.txt", holds: "x\n", modified: NOW + 86_400 },
		]);

		expect(lstatSync(join(scratch, "then.txt")).mtimeMs).toBe(EARLIER * 1000);
		expect(lstatSync(join(scratch, "ahead.txt")).mtimeMs).toBe(NOW * 1000);
	});

	it("keeps what stands where the file that comes is dated ahead of this clock", () => {
		const { scratch, said } = laidOf(
			[{ path: "Makefile", holds: "came\n", modified: NOW + 86_400 }],
			(stood) => writtenAt(wrote(stood, "Makefile", "stood\n"), EARLIER),
		);

		expect(said).toEqual({
			laid: true,
			files: 0,
			bytes: 0,
			stayed: [
				{ path: "Makefile", why: "dated ahead of this clock", needed: true },
			],
			stayedNeeded: 1,
		});
		expect(readFileSync(join(scratch, "Makefile"), "utf8")).toBe("stood\n");
	});

	it("gives each file this account's mode, whatever the archive says", () => {
		const { scratch } = laidOf([
			{ path: "run-me", holds: "#!/bin/sh\n", mode: 0o6755 },
			{ path: "plain.txt", holds: "x\n", mode: 0o600 },
		]);
		const plain = lstatSync(join(scratch, "plain.txt")).mode & 0o7777;

		expect(lstatSync(join(scratch, "run-me")).mode & 0o7777).toBe(plain);
		expect(plain & 0o7111).toBe(0);
	});

	it("leaves no half of a file under its name, and none beside it", () => {
		const { scratch } = laidOf([{ path: "labs/out.txt", holds: "whole\n" }]);

		expect(readdirSync(join(scratch, "labs"))).toEqual(["out.txt"]);
	});
});
