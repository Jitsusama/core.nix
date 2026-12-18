/**
 * The parts of a carried scratch laid where its session lands
 * (lib/internal/carry/scratch-parts-laid.ts), from parts the cases
 * write themselves: what a carry packs, and what it never would.
 */

import { createHash } from "node:crypto";
import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Part } from "../../../../lib/internal/carry/scratch-parts.ts";
import {
	layParts,
	partsLaid,
} from "../../../../lib/internal/carry/scratch-parts-laid.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, type RawEntry, wrote } from "./support/scratch-archive.ts";

const SESSION = "01a19111-parts";
const QUEST = "QEST-20261216-PARTS1";

/** The landing machine's clock, in milliseconds. */
const NOW = 1_797_350_000_000;

/** What a cache's tag opens with. */
const TAG = "Signature: 8a477f597d28d172789f06886806bc55\n";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch and the folder its parts lie in. */
interface Landing {
	readonly scratch: string;
	readonly from: string;
}

/** A scratch where a session lands, and where its parts lie. */
function landing(): Landing {
	const scratch = join(folder(made, "landing"), QUEST);
	const from = join(scratch, "bulk", "skiff");
	mkdirSync(from, { recursive: true });
	return { scratch, from };
}

/** The name of part `n` of the session's scratch. */
const named = (n: number) => `${SESSION}.scratch.${n}.tar`;

/** Part `n` as a laying names it: a path of the scratch. */
const part = (n: number) => `bulk/skiff/${named(n)}`;

/** What ends the word of a part the laying ended in. */
const STAYS = "and it stays here, as does each part after it";

/** The carry a laying of parts is remembered as, made for a case. */
const remembered = (carry = "2026-12-16T19:00:00.000Z") => ({ carry });

/** The name a case's laying is remembered under, in its scratch. */
const REMEMBERED = `${SESSION}@tern.parts.json`;

/** Writes each of `parts` in `from`; what a done file says of them. */
function partsIn(from: string, parts: readonly (readonly RawEntry[])[]) {
	return parts.map((entries, at): Part => {
		const file = named(at + 1);
		const held = readFileSync(archiveOf(join(from, file), entries));
		const sha256 = createHash("sha256").update(held).digest("hex");
		return { file, bytes: held.length, sha256 };
	});
}

/** Lays `parts` from where `at` says they lie, on a disk that syncs. */
const laid = (
	at: Landing,
	parts: readonly Part[],
	bounds?: { readonly entries: number },
	record?: ReturnType<typeof remembered>,
) =>
	layParts({
		...at,
		parts,
		now: NOW,
		synced: () => true,
		...(bounds && { bounds }),
		...(record && {
			record: { scratch: at.scratch, name: REMEMBERED, ...record },
		}),
	});

/** The first of what `said` says stayed, and whether anything was laid. */
const firstStayed = (said: ReturnType<typeof layParts>) => ({
	laid: said.laid,
	files: said.files,
	path: said.stayed[0]?.path,
	why: said.stayed[0]?.why,
});

describe("the parts of a carried scratch, laid where its session lands", () => {
	it("are laid as one scratch, and taken away once they are", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[
				{ path: "labs/", type: "5" },
				{ path: "labs/out.txt", holds: "ran\n" },
			],
			[
				{ path: "labs/more.txt", holds: "ran again\n" },
				{ path: "notes.md", holds: "read\n" },
			],
		]);

		expect(laid(at, parts)).toEqual({
			laid: true,
			files: 3,
			bytes: 4 + 10 + 5,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(readFileSync(join(at.scratch, "labs", "more.txt"), "utf8")).toBe(
			"ran again\n",
		);
		expect(readdirSync(at.scratch).sort()).toEqual([
			"bulk",
			"labs",
			"notes.md",
		]);
		expect(readdirSync(at.from), "the parts, in their folder").toEqual([]);
	});

	// One archive takes no file past 64 MiB, and a file is read a
	// mebibyte at a time: the bytes here repeat every 251, which
	// divides neither, so a piece read from the wrong place differs.
	it("lay a file past what one archive takes and what is read at once, whole", () => {
		const at = landing();
		const one = Array.from({ length: 251 }, (_, n) =>
			String.fromCharCode(33 + ((n * 7) % 90)),
		).join("");
		const large = one.repeat(Math.ceil((64 * 1024 * 1024 + 4097) / 251));
		const parts = partsIn(at.from, [[{ path: "run/large.bin", holds: large }]]);
		const sumOf = (held: string | Buffer) =>
			createHash("sha256").update(held).digest("hex");

		expect(laid(at, parts)).toMatchObject({
			laid: true,
			files: 1,
			bytes: large.length,
		});
		expect(sumOf(readFileSync(join(at.scratch, "run", "large.bin")))).toBe(
			sumOf(large),
		);
	});

	it("take the session's list from the first part for every part", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "KEEP", holds: "target/release/app\n" }],
			[
				{ path: "target/release/app", holds: "built\n" },
				{ path: "notes.md", holds: "read\n" },
			],
		]);

		expect(laid(at, parts)).toMatchObject({ laid: true, files: 3 });
		expect(
			readFileSync(join(at.scratch, "target", "release", "app"), "utf8"),
		).toBe("built\n");
	});

	it("take no list from a later part, whatever its first entry is named", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[
				{ path: "KEEP", holds: "target/release/app\n" },
				{ path: "target/release/app", holds: "built\n" },
			],
			[
				{ path: "KEEP", holds: "node_modules/x\n" },
				{ path: "node_modules/x/index.js", holds: "made again\n" },
			],
		]);

		const said = laid(at, parts);

		expect(firstStayed(said)).toMatchObject({ laid: false, path: part(2) });
		expect(said.stayed[0]?.why).toContain(
			`entry 2 of the archive "node_modules/x/index.js" can't be laid (`,
		);
		expect(
			existsSync(join(at.scratch, "target", "release", "app")),
			"what the first part's list keeps",
		).toBe(true);
	});

	it("pass over a folder a tag marked in an earlier part", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "out/CACHEDIR.TAG", holds: TAG }],
			[
				{ path: "out/built.o", holds: "made again\n" },
				{ path: "notes.md", holds: "read\n" },
			],
		]);

		const said = laid(at, parts);

		expect(said).toMatchObject({ laid: true, files: 1, stayedNeeded: 0 });
		expect(said.stayed, "with what every part brought of it").toEqual([
			{
				path: "out/",
				why: "a cache its tag marks",
				needed: false,
				bytes: TAG.length + 11,
			},
		]);
		expect(readdirSync(at.scratch).sort()).toEqual(["bulk", "notes.md"]);
	});

	it("lay nothing where one part's sum or bytes differ, and stay", () => {
		const at = landing();
		const [first, second] = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[{ path: "b.md", holds: "second\n" }],
		]) as [Part, Part];
		const other = { ...second, sha256: "cd".repeat(32) };
		const longer = { ...second, bytes: 4096 };

		const said = [laid(at, [first, other]), laid(at, [first, longer])];

		expect(said.map(firstStayed)).toEqual([
			{
				laid: false,
				files: 0,
				path: part(2),
				why: "its sum isn't the one its done file says, so no part was laid",
			},
			{
				laid: false,
				files: 0,
				path: part(2),
				why: "it holds 2048 bytes where its done file says 4096, so no part was laid",
			},
		]);
		expect(readdirSync(at.scratch)).toEqual(["bulk"]);
		expect(readdirSync(at.from).sort()).toEqual([named(1), named(2)]);
	});

	it("lay nothing where a part isn't there, naming it", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[{ path: "b.md", holds: "second\n" }],
		]);
		renameSync(join(at.from, named(2)), join(at.from, `${named(2)}.partial`));

		const said = laid(at, parts);

		expect(firstStayed(said)).toEqual({
			laid: false,
			files: 0,
			path: part(2),
			why: "it isn't here, so no part was laid",
		});
		expect(said.stayedNeeded).toBe(1);
	});

	it("are read through no link: not a part, nor a folder on the way to one", () => {
		const elsewhere = folder(made, "elsewhere");
		const real = partsIn(elsewhere, [[{ path: "a.md", holds: "first\n" }]]);
		const linkedPart = landing();
		symlinkSync(join(elsewhere, named(1)), join(linkedPart.from, named(1)));
		const linkedFolder = join(folder(made, "landing"), QUEST);
		mkdirSync(join(linkedFolder, "bulk"), { recursive: true });
		symlinkSync(elsewhere, join(linkedFolder, "bulk", "skiff"));
		const linkedBulk = join(folder(made, "landing"), QUEST);
		mkdirSync(linkedBulk, { recursive: true });
		mkdirSync(join(elsewhere, "skiff"));
		renameSync(join(elsewhere, named(1)), join(elsewhere, "skiff", named(1)));
		symlinkSync(elsewhere, join(linkedBulk, "bulk"));
		const under = (scratch: string) => ({
			scratch,
			from: join(scratch, "bulk", "skiff"),
		});

		const said = [
			laid(linkedPart, real),
			laid(under(linkedFolder), real),
			laid(under(linkedBulk), real),
		];

		const no =
			"the folder its parts lie in here is no folder of the scratch's own";
		expect(said.map(firstStayed)).toEqual([
			{
				laid: false,
				files: 0,
				path: part(1),
				why: "it is a link, so no part was laid",
			},
			{ laid: false, files: 0, path: "bulk/skiff/", why: no },
			{ laid: false, files: 0, path: "bulk/skiff/", why: no },
		]);
	});

	it("judge every name again, ending at one no carry packs, and stay", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[
				{ path: ".env", holds: "NAME=1\n" },
				{ path: "z.md", holds: "last\n" },
			],
			[{ path: "c.md", holds: "third\n" }],
		]);

		const said = laid(at, parts);

		expect(said).toMatchObject({
			laid: false,
			files: 1,
			stayedNeeded: 1,
			partsHere: true,
		});
		expect(said.stayed[0]?.path).toBe(part(2));
		expect(said.stayed[0]?.why).toContain(
			`entry 1 of the archive ".env" can't be laid (`,
		);
		expect(said.stayed[0]?.why).toContain(
			`so nothing after it was read, ${STAYS}`,
		);
		expect(readdirSync(at.from).sort()).toEqual([named(2), named(3)]);
		expect(existsSync(join(at.scratch, "c.md")), "a later part's file").toBe(
			false,
		);
	});

	it("hold each part to a part's entries, counted anew in each", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[
				{ path: "a.md", holds: "first\n" },
				{ path: "b.md", holds: "second\n" },
			],
			[
				{ path: "c.md", holds: "third\n" },
				{ path: "d.md", holds: "fourth\n" },
			],
			[
				{ path: "e.md", holds: "fifth\n" },
				{ path: "f.md", holds: "sixth\n" },
				{ path: "g.md", holds: "seventh\n" },
			],
		]);

		const said = laid(at, parts, { entries: 2 });

		expect(said).toMatchObject({ laid: false, files: 6 });
		expect(said.stayed[0]).toMatchObject({
			path: part(3),
			why: `entry 3 of the archive "g.md" can't be laid (past 2 entries in all), so nothing after it was read, ${STAYS}`,
		});
	});

	it("leave what a session wrote beside them under the folder", () => {
		const at = landing();
		const parts = partsIn(at.from, [[{ path: "a.md", holds: "first\n" }]]);
		wrote(at.from, "mine.txt", "a session's own\n");
		wrote(at.from, `${named(2)}.partial`, "half");

		expect(laid(at, parts)).toMatchObject({ laid: true, files: 1 });
		expect(readdirSync(at.from).sort()).toEqual([
			`${named(2)}.partial`,
			"mine.txt",
		]);
	});
});

describe("the parts of a carried scratch, where an arrival is asked again", () => {
	/** Two parts of a file each. */
	const two = (from: string) =>
		partsIn(from, [
			[{ path: "a.md", holds: "first\n" }],
			[{ path: "b.md", holds: "second\n" }],
		]);

	it("keep the paths each held beside the laying's record, for a count of what stands of them", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[
				{ path: "labs/", type: "5" },
				{ path: "labs/out.txt", holds: "ran\n" },
			],
			[{ path: "notes.md", holds: "read\n" }],
		]);
		const record = remembered();

		laid(at, parts, undefined, record);

		const kept = (n: number) =>
			JSON.parse(
				readFileSync(
					join(
						at.scratch,
						"arrivals",
						`${SESSION}@tern.parts.${named(n)}.json`,
					),
					"utf8",
				),
			);
		expect([kept(1), kept(2)]).toEqual([
			{ ...record, file: named(1), paths: ["labs", "labs/out.txt"] },
			{ ...record, file: named(2), paths: ["notes.md"] },
		]);
	});

	it("are said again as they were laid, and none is laid twice", () => {
		const at = landing();
		const parts = two(at.from);
		const record = remembered();
		const whole = {
			laid: true,
			files: 2,
			bytes: 13,
			stayed: [],
			stayedNeeded: 0,
		};

		const first = laid(at, parts, undefined, record);
		writeFileSync(join(at.scratch, "a.md"), "written since\n");
		const again = laid(at, parts, undefined, record);

		expect([first, again]).toEqual([whole, whole]);
		expect(readFileSync(join(at.scratch, "a.md"), "utf8")).toBe(
			"written since\n",
		);
	});

	it("keep the first part, and each after it, where it was laid and that can't be written down", () => {
		const at = landing();
		const parts = two(at.from);
		const elsewhere = folder(made, "elsewhere");
		symlinkSync(elsewhere, join(at.scratch, "arrivals"));

		const said = laid(at, parts, undefined, remembered());

		expect(firstStayed(said)).toMatchObject({
			laid: false,
			path: part(1),
			why: `it was laid, and that couldn't be written down here (${join(at.scratch, "arrivals")} is a link or no folder, so this laying isn't recorded through it.), ${STAYS}`,
		});
		expect(readdirSync(at.from), "both parts stay").toEqual([
			named(1),
			named(2),
		]);
		expect(readdirSync(elsewhere), "where the link led").toEqual([]);
	});

	it.each([
		["the machine it left has a name of two steps", "a/b", SESSION],
		["its session's id holds an @", "skiff", "a@osprey"],
	])(
		"aren't begun, and stay, where a carry is named and %s",
		(_what, machine, session) => {
			const at = landing();
			const parts = two(at.from);
			const landed = { machine, session, scratch: at.scratch, now: NOW };

			const said = partsLaid(parts, { ...landed, ...remembered() });

			expect(said).toMatchObject({
				laid: false,
				files: 0,
				stayed: [
					{
						path: "./",
						why: "this machine keeps how far a laying of parts came under the session's id and the name of the machine it left, and one of them is none a file's name may be made of, so the parts stay where they landed",
					},
				],
			});
			expect(readdirSync(at.from), "both parts stay").toEqual([
				named(1),
				named(2),
			]);
			expect(existsSync(join(at.scratch, "a.md")), "nothing is laid").toBe(
				false,
			);
		},
	);

	it("are another carry's where its done file names another, and not remembered as laid", () => {
		const at = landing();
		const parts = two(at.from);
		const record = remembered();
		laid(at, parts, undefined, record);

		const other = laid(at, parts, undefined, {
			...record,
			carry: "2026-12-17T08:00:00.000Z",
		});

		expect(firstStayed(other)).toEqual({
			laid: false,
			files: 0,
			path: part(1),
			why: "it isn't here, so no part was laid",
		});
	});

	it("are taken up from the part an earlier laying ended in", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[
				{ path: "b.md", holds: "second\n" },
				{ path: "c.md", holds: "third\n" },
			],
			[{ path: "d.md", holds: "fourth\n" }],
		]);
		const record = remembered();

		const cut = laid(at, parts, { entries: 1 }, record);
		const taken = laid(at, parts, undefined, record);

		expect(cut).toMatchObject({ laid: false, files: 2, partsHere: true });
		expect(cut.stayed[0]?.path).toBe(part(2));
		expect(taken).toEqual({
			laid: true,
			files: 4,
			bytes: 6 + 7 + 6 + 7,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(readdirSync(at.from), "the parts").toEqual([]);
	});

	it("say how many were laid before, where one still to lay doesn't hold up", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "a.md", holds: "first\n" }],
			[{ path: ".env", holds: "NAME=1\n" }],
		]);
		const record = remembered();
		laid(at, parts, undefined, record);
		writeFileSync(join(at.from, named(2)), "x".repeat(parts[1]?.bytes ?? 0));

		expect(firstStayed(laid(at, parts, undefined, record))).toEqual({
			laid: false,
			files: 1,
			path: part(2),
			why: "its sum isn't the one its done file says, so no part past the 1 part laid before was",
		});
	});

	it("take away a part an earlier laying wrote down and was stopped before taking", () => {
		const at = landing();
		const parts = two(at.from);
		const second = readFileSync(join(at.from, named(2)));
		const record = remembered();
		const first = laid(at, parts, undefined, record);
		writeFileSync(join(at.from, named(2)), second);

		expect(laid(at, parts, undefined, record)).toEqual(first);
		expect(readdirSync(at.from), "the parts").toEqual([]);
	});

	it("keep a part of which something stayed, named, and lay on past it", () => {
		const at = landing();
		const parts = partsIn(at.from, [
			[{ path: "labs/out.txt", holds: "ran\n" }],
			[{ path: "notes.md", holds: "read\n" }],
		]);
		symlinkSync(folder(made, "elsewhere"), join(at.scratch, "labs"));
		const record = remembered();
		const kept = {
			laid: true,
			files: 1,
			bytes: 5,
			stayed: [
				{
					path: "labs/",
					why: "a link stands in its way here",
					needed: true,
				},
				{
					path: part(1),
					why: "it was laid but for what stayed of it, which it alone holds, so it stays here",
					needed: false,
					bytes: parts[0]?.bytes,
				},
			],
			stayedNeeded: 1,
		};

		const said = [
			laid(at, parts, undefined, record),
			laid(at, parts, undefined, record),
		];

		expect(said).toEqual([kept, kept]);
		expect(readdirSync(at.from)).toEqual([named(1)]);
	});

	it.skipIf(process.getuid?.() === 0)(
		"say a part laid that couldn't be taken away, and lay each after it",
		() => {
			const at = landing();
			const parts = two(at.from);
			chmodSync(at.from, 0o555);

			try {
				const said = laid(at, parts, undefined, remembered());

				expect(said).toMatchObject({ laid: true, files: 2, stayedNeeded: 0 });
				expect(said.stayed.map(({ path, why }) => [path, why])).toEqual([
					[
						part(1),
						"it was laid and couldn't be taken away (EACCES), so it stays here",
					],
					[
						part(2),
						"it was laid and couldn't be taken away (EACCES), so it stays here",
					],
				]);
			} finally {
				chmodSync(at.from, 0o755);
			}
		},
	);
});
