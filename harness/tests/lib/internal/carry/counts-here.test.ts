/**
 * `pi-carry counts` on the machine a session landed on
 * (lib/internal/carry/counts-here.ts): what stands in the scratch of
 * each part its carry brought, counted with no file opened, as the
 * machine it left counts the same from its own part's headers
 * (lib/internal/carry/scratch-part-counted.ts). A part goes there
 * only where the two are equal.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	mkdirSync,
	openSync,
	readFileSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type CountsLine,
	countsAnswered,
	countsOf,
} from "../../../../lib/internal/carry/counts-here.ts";
import { writeHandover } from "../../../../lib/internal/carry/handover.ts";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import {
	countedOf,
	entriesIn,
} from "../../../../lib/internal/carry/scratch-part-counted.ts";
import type { Part } from "../../../../lib/internal/carry/scratch-parts.ts";
import { layParts } from "../../../../lib/internal/carry/scratch-parts-laid.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry } from "./support/scratch-archive.ts";

const SESSION = "01a19111-counts";
const HYPHA = "QEST-20261218-COUNT1";
const CARRY = "2026-12-18T19:00:00.000Z";
const NOW = 1_797_620_000_000;

const made: string[] = [];
afterEach(() => removeAll(made));

const TWO: readonly (readonly RawEntry[])[] = [
	[
		{ path: "needed", type: "5" },
		{ path: "needed/a.bin", holds: "first\n" },
	],
	[
		{ path: "needed/b.bin", holds: "second\n" },
		{ path: "runs/one/log.txt", holds: "ran\n" },
	],
];

/** A part's count as a reader that shares no code with it makes it. */
function byHand(file: string, lines: readonly string[], bytes: number) {
	const sum = createHash("sha256");
	for (const line of [...lines].sort()) sum.update(line);
	return { file, entries: lines.length, bytes, sha256: sum.digest("hex") };
}

/**
 * A machine a session landed on: its parts from skiff written where
 * the node brings them, its done file saying them, each as `parts`
 * holds it. What the machine it left would count of each from the
 * part itself, read before the laying takes it.
 */
function landed(parts: readonly (readonly RawEntry[])[] = TWO) {
	const workspaces = folder(made, "landing");
	const scratch = join(workspaces, HYPHA);
	const from = join(scratch, "bulk", "skiff");
	mkdirSync(from, { recursive: true });
	const own: ReturnType<typeof countedOf>[] = [];
	const named = parts.map((entries, at): Part => {
		const file = `${SESSION}.scratch.${at + 1}.tar`;
		const held = readFileSync(archiveOf(join(from, file), entries));
		const fd = openSync(join(from, file), "r");
		own.push(countedOf(file, entriesIn(fd, held.length, 100) ?? []));
		closeSync(fd);
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
	const handover = join(scratch, "handover", "skiff");
	mkdirSync(handover, { recursive: true });
	writeHandover(handover, {
		session: SESSION,
		quest: HYPHA,
		cwd: "~",
		trees: [],
		scratch: { stayed: [], parts: named },
		at: CARRY,
	});
	return { workspaces, scratch, from, parts: named, own };
}

/** Lays the parts of `at` as a carry's laying does, remembered in its scratch. */
function laid(at: ReturnType<typeof landed>, record = true) {
	return layParts({
		scratch: at.scratch,
		from: at.from,
		parts: at.parts,
		now: NOW,
		synced: () => true,
		...(record && {
			record: {
				scratch: at.scratch,
				name: `${SESSION}@skiff.parts.json`,
				carry: CARRY,
			},
		}),
	});
}

const asked = (at: ReturnType<typeof landed>) =>
	countsOf({
		workspaces: at.workspaces,
		hypha: HYPHA,
		session: SESSION,
		from: "skiff",
	});

/** The counts `said` holds, each without its kind. */
function countsIn(said: ReturnType<typeof asked>) {
	if ("why" in said) throw new Error(said.why);
	return said.flatMap((line) => {
		if (line.kind !== "counts") return [];
		const { kind: _kind, ...counted } = line;
		return [counted];
	});
}

describe("what stands of each part a session's scratch came in", () => {
	it("is counted as the machine it left counts its own parts: each entry's path and kind, a file's bytes, summed over their sorted lines", () => {
		const at = landed();
		expect(laid(at).laid, "the scratch is laid").toBe(true);

		const said = asked(at);

		const [one, two] = at.parts;
		expect(said).toEqual([
			{
				kind: "counts",
				...byHand(
					one?.file ?? "",
					["needed\u0000folder\n", "needed/a.bin\u0000file\u00006\n"],
					6,
				),
			},
			{
				kind: "counts",
				...byHand(
					two?.file ?? "",
					[
						"needed/b.bin\u0000file\u00007\n",
						"runs/one/log.txt\u0000file\u00004\n",
					],
					11,
				),
			},
			{
				kind: "counted",
				session: SESSION,
				from: "skiff",
				carry: CARRY,
				parts: 2,
			},
		]);
		expect(countsIn(said), "as each part's own headers count").toEqual(at.own);
	});

	it.each([
		[
			"a file it held is gone",
			(scratch: string) => rmSync(join(scratch, "needed", "b.bin")),
		],
		[
			"a file it held stands with other bytes than it had",
			(scratch: string) =>
				writeFileSync(join(scratch, "needed", "b.bin"), "another\n"),
		],
		[
			"a folder stands where it held a file",
			(scratch: string) => {
				rmSync(join(scratch, "needed", "b.bin"));
				mkdirSync(join(scratch, "needed", "b.bin"));
			},
		],
		[
			"a link stands where it held a file",
			(scratch: string) => {
				rmSync(join(scratch, "needed", "b.bin"));
				symlinkSync("a.bin", join(scratch, "needed", "b.bin"));
			},
		],
		[
			"the folder a file lay in is a link to one that holds its like",
			(scratch: string) => {
				renameSync(join(scratch, "runs"), join(scratch, "ran"));
				symlinkSync("ran", join(scratch, "runs"));
			},
		],
	])("counts another sum than the part's own where %s", (_, change) => {
		const at = landed();
		laid(at);
		change(at.scratch);

		const [one, two] = countsIn(asked(at));

		expect(one, "the part nothing changed of").toEqual(at.own[0]);
		expect(two?.sha256, "the part it changed").not.toBe(at.own[1]?.sha256);
	});

	it("counts a file the session wrote since beside what a part held as that part's own still", () => {
		const at = landed();
		laid(at);
		writeFileSync(join(at.scratch, "needed", "new.bin"), "since\n");

		expect(countsIn(asked(at))).toEqual(at.own);
	});

	it("counts no entry of a part whose laying kept no list of it", () => {
		const at = landed();
		laid(at, false);

		const counted = countsIn(asked(at));

		expect(counted.map(({ entries }) => entries)).toEqual([0, 0]);
		expect(counted[0]?.sha256).not.toBe(at.own[0]?.sha256);
	});

	it("counts no entry by a list another carry's laying kept", () => {
		const at = landed();
		laid(at);
		const list = join(
			at.scratch,
			"arrivals",
			`${SESSION}@skiff.parts.${at.parts[0]?.file}.json`,
		);
		const kept = JSON.parse(readFileSync(list, "utf8"));
		writeFileSync(
			list,
			JSON.stringify({ ...kept, carry: "2026-12-17T19:00:00.000Z" }),
		);

		const [one, two] = countsIn(asked(at));

		expect(one?.entries, "the part whose list is another's").toBe(0);
		expect(two, "the other part").toEqual(at.own[1]);
	});

	it("looks at no path a list names outside the scratch", () => {
		const at = landed();
		laid(at);
		writeFileSync(join(at.workspaces, "outside.bin"), "other\n");
		const list = join(
			at.scratch,
			"arrivals",
			`${SESSION}@skiff.parts.${at.parts[0]?.file}.json`,
		);
		const kept = JSON.parse(readFileSync(list, "utf8"));
		writeFileSync(
			list,
			JSON.stringify({ ...kept, paths: ["../outside.bin", "/etc/hostname"] }),
		);

		const [one] = countsIn(asked(at));

		expect(one).toMatchObject({ entries: 0, bytes: 0 });
	});

	it("says why none is counted where no carry of the session from that machine landed here", () => {
		const at = landed();

		const said = countsOf({
			workspaces: at.workspaces,
			hypha: HYPHA,
			session: SESSION,
			from: "tern",
		});

		expect(said).toEqual({
			why: `This machine holds no done file of session ${SESSION} that tern wrote in hypha ${HYPHA}'s handover, so no carry of it from there landed here to count.`,
		});
	});
});

describe("pi-carry counts, as it is asked", () => {
	/** What it says and exits with, asked `words` with `values`. */
	function answered(
		workspaces: string,
		words: readonly string[],
		values: Record<string, string | undefined>,
	) {
		const lines: CountsLine[] = [];
		const code = countsAnswered(
			words,
			values,
			(line) => lines.push(line),
			workspaces,
		);
		return { code, lines };
	}

	it("says a line for each part and one last, and exits 0", () => {
		const at = landed();
		laid(at);

		const { code, lines } = answered(at.workspaces, ["counts", HYPHA], {
			session: SESSION,
			from: "skiff",
		});

		expect(code).toBe(0);
		expect(lines.map(({ kind }) => kind)).toEqual([
			"counts",
			"counts",
			"counted",
		]);
	});

	it("says one failed line and exits 1 where no such carry landed here", () => {
		const at = landed();

		const { code, lines } = answered(at.workspaces, ["counts", HYPHA], {
			session: SESSION,
			from: "tern",
		});

		expect(code).toBe(1);
		expect(lines.map(({ kind }) => kind)).toEqual(["failed"]);
	});

	it.each([
		["no machine is named", ["counts", HYPHA], { session: SESSION }],
		["no session is named", ["counts", HYPHA], { from: "skiff" }],
		[
			"the machine's name is none a machine has",
			["counts", HYPHA],
			{ session: SESSION, from: "../skiff" },
		],
		[
			"a word follows the hypha",
			["counts", HYPHA, "more"],
			{ session: SESSION, from: "skiff" },
		],
		[
			"another flag is said beside them",
			["counts", HYPHA],
			{ session: SESSION, from: "skiff", to: "tern" },
		],
		["no hypha is named", ["counts"], { session: SESSION, from: "skiff" }],
	])("is refused as asked wrongly where %s", (_, words, values) => {
		const { code, lines } = answered(folder(made, "none"), words, values);

		expect(code).toBe(ASKED_WRONGLY);
		expect(lines).toEqual([
			{
				kind: "failed",
				why: "Say whose parts to count here and which machine they left, alone: pi-carry counts <hypha> --session <id> --from <machine>.",
			},
		]);
	});
});
