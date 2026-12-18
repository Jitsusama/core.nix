/**
 * Whether a file under a scratch archive's name is the one its done
 * file's packing wrote, where it is of the very size that done file
 * gives (lib/internal/carry/archive-stands.ts), through real git. An
 * archive's size moves by whole blocks, so the archive a machine
 * kept from an earlier carry of a session and the one its next
 * carry packs often agree in it, and the kept one was laid as the
 * new one while the new one was still on its way: the session woke
 * on the files it had before, and nothing laid the ones it left
 * with. Each packing stamps the first header it writes, and its done
 * file now says the stamp.
 */

import { randomBytes } from "node:crypto";
import {
	chmodSync,
	closeSync,
	copyFileSync,
	openSync,
	readFileSync,
	renameSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { deflateRawSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	firstUnzipped,
	gzipFile,
	gzippedNameOf,
} from "../../../../lib/internal/carry/scratch-gzipped.ts";
import {
	BLOCK,
	endOfArchive,
	headerOf,
	stampIn,
} from "../../../../lib/internal/carry/scratch-tar.ts";
import { fakeClock, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, wrote } from "./support/scratch-archive.ts";
import * as scratchLeft from "./support/scratch-left.ts";

const { ARCHIVE, HIDDEN, LAID, doneIn } = scratchLeft;
const ZIPPED = gzippedNameOf(ARCHIVE);

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, left, arriving, arrivingAsItComes } =
	scratchLeft.leaving(made);

/** Where the stamp of a packing lies in a header: its owner's name. */
const STAMPED_AT = { at: 265, bytes: 32 } as const;

/** What the header at `at` of the archive `file` carries as its owner's name. */
function ownerNamed(file: string, at = 0): string {
	const field = readFileSync(file).subarray(
		at + STAMPED_AT.at,
		at + STAMPED_AT.at + STAMPED_AT.bytes,
	);
	return field.toString("latin1", 0, field.indexOf(0));
}

/**
 * An earlier carry's archive of the same scratch, its one file
 * holding other words of the same length, put under the name this
 * carry's has in `from`; answers where this carry's was put aside.
 */
async function earlierAt(from: string, name = ARCHIVE): Promise<string> {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, "labs/out.txt", "old\n");
	wrote(scratch, ".env", "TOKEN=1\n");
	const earlier = await carried(undefined, {
		scratch,
		gzipped: name === ZIPPED,
	});
	const away = join(from, "..", name);
	renameSync(join(from, name), away);
	copyFileSync(join(earlier.from, name), join(from, name));
	return away;
}

/** What the one file the scratch of `from` was left with holds where it landed. */
const laidOut = (from: string) =>
	readFileSync(join(scratchOf(from), "labs", "out.txt"), "utf8");

/** Whether anything was laid in the scratch of `from`. */
const anyLaid = (from: string) => {
	try {
		return laidOut(from);
	} catch {
		// No such file: nothing was laid.
		return undefined;
	}
};

/** The done file in `from` written anew as `change` makes it. */
function doneAnew(
	from: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
): void {
	writeFileSync(
		doneFileOf(from, SESSION),
		JSON.stringify(change(doneIn(from))),
	);
}

/**
 * What an arrival is told where another packing's file holds the
 * name of its archive, which its done file gives `bytes`: named as
 * the archive is plain, however it crossed.
 */
const anothersStands = (bytes = 2560) => ({
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [
		{
			path: ARCHIVE,
			why: `the archive isn't here, ${bytes} bytes by its done file: the file under its name doesn't carry its packing's stamp in its first entry, and was left as it lies, and where the archive lands later \`pi-carry lays\` lays it`,
			needed: true,
		},
	],
	stayedNeeded: 2,
	packed: HIDDEN,
});

describe("the stamp a packing writes into its archive's first header", () => {
	it("is said by its done file as the archive carries it, and by no later header", async () => {
		const { from } = await carried(undefined, { scratch: left() });

		const { stamp } = doneIn(from).scratch;

		expect(stamp).toMatch(/^[0-9a-z]+-[0-9a-f]{16}$/);
		expect(ownerNamed(join(from, ARCHIVE)), "its first header").toBe(stamp);
		expect(ownerNamed(join(from, ARCHIVE), BLOCK), "its second").toBe("");
	});

	it("is another each time one scratch is packed", async () => {
		const scratch = left();
		const first = await carried(undefined, { scratch });
		const second = await carried(undefined, { scratch });

		expect(doneIn(second.from).scratch.stamp).not.toBe(
			doneIn(first.from).scratch.stamp,
		);
	});

	// The stamp goes in the first header written: said of one that
	// was never written, the archive would be waited past for good.
	it.skipIf(process.getuid?.() === 0)(
		"is said as the first header written carries it, where the first file that would go can't be read",
		async () => {
			const scratch = join(folder(made, "left"), QUEST);
			wrote(scratch, "a-first.txt", "shut\n");
			wrote(scratch, "notes.txt", "ran\n");
			chmodSync(join(scratch, "a-first.txt"), 0);

			const { from } = await carried(undefined, { scratch });
			chmodSync(join(scratch, "a-first.txt"), 0o600);

			const said = doneIn(from).scratch;
			expect(said.files, "the one file that went").toBe(1);
			expect(said.stamp).toMatch(/^[0-9a-z]+-[0-9a-f]{16}$/);
			expect(ownerNamed(join(from, ARCHIVE)), "its first header").toBe(
				said.stamp,
			);
		},
	);

	// An archive of no entry has no header to carry one.
	it("is not said of an archive that holds no entry", async () => {
		const scratch = join(folder(made, "left"), QUEST);
		wrote(scratch, ".env", "TOKEN=1\n");

		const { from } = await carried(undefined, { scratch });

		expect(statSync(join(from, ARCHIVE)).size, "two blocks of nothing").toBe(
			1024,
		);
		expect(doneIn(from).scratch).not.toHaveProperty("stamp");
	});

	it("is said of an archive that crossed gzipped, which is laid by it without a wait", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(doneIn(from).scratch).toMatchObject({
			file: ZIPPED,
			stamp: expect.stringMatching(/^[0-9a-z]+-[0-9a-f]{16}$/),
		});
		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told).toEqual([LAID]);
	});
});

describe("a file under the archive's name, of the size its done file gives, that another packing wrote", () => {
	it("is waited past as an archive still to come, and the one that comes is laid", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = await earlierAt(from);
		expect(statSync(join(from, ARCHIVE)).size, "the earlier one's size").toBe(
			doneIn(from).sizes[ARCHIVE],
		);

		const { told } = await arrivingAsItComes(from, away);

		expect(told).toEqual([LAID]);
		expect(laidOut(from), "what the session left with").toBe("ran\n");
	});

	it("is not laid once the archive's minute ends, and its arrival is told whose it is", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		await earlierAt(from);
		const stood = readFileSync(join(from, ARCHIVE));
		const clock = fakeClock();

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(told).toEqual([anothersStands()]);
		expect(anyLaid(from), "what the earlier carry's held").toBeUndefined();
		expect(
			readFileSync(join(from, ARCHIVE)).equals(stood),
			"the file was left as it lay",
		).toBe(true);
	});

	it("is not laid where it crossed gzipped either, read as far as its first header", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});
		await earlierAt(from, ZIPPED);
		// Two packings gzip to sizes a byte or two apart, by their stamps.
		const bytes = statSync(join(from, ZIPPED)).size;
		doneAnew(from, (done) => ({
			...done,
			sizes: { ...(done.sizes as object), [ZIPPED]: bytes },
		}));
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(told).toEqual([anothersStands(bytes)]);
		expect(anyLaid(from), "what the earlier carry's held").toBeUndefined();
	});

	// A harness from before stamps wrote none, and where a done file
	// says one its own archive carries it.
	it("is not laid where its first header carries no stamp at all", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		archiveOf(join(from, ARCHIVE), [
			{ path: "labs/", type: "5" },
			{ path: "labs/out.txt", holds: "old\n" },
		]);
		expect(statSync(join(from, ARCHIVE)).size, "of the same size").toBe(2560);
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(told).toEqual([anothersStands()]);
		expect(anyLaid(from), "what the unstamped one held").toBeUndefined();
	});

	// A laying reads a first block of nothing as an archive's end,
	// and told it as laid, holding no file: the archive that came
	// after was then awaited by nothing.
	it("is not laid where it opens with a block of nothing, which no packing that says a stamp wrote", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		writeFileSync(join(from, ARCHIVE), Buffer.alloc(2560));
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(told).toEqual([anothersStands()]);
	});

	// A stamp holds a file without a size to hold it to.
	it("is not laid where its done file says the stamp and gives the archive no size", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		await earlierAt(from);
		doneAnew(from, ({ sizes: _sizes, ...done }) => done);
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(told).toMatchObject([
			{
				laid: false,
				stayed: [
					{
						why: "the archive isn't here, of a size its done file doesn't say: the file under its name doesn't carry its packing's stamp in its first entry, and was left as it lies, and where the archive lands later `pi-carry lays` lays it",
					},
				],
			},
		]);
		expect(anyLaid(from), "what the earlier carry's held").toBeUndefined();
	});

	// What lays an archive that lands later took any file of the size
	// its done file gives for the archive landed.
	it("is not laid by `pi-carry lays` either, which says whose it is, and the archive is once it lands", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = await earlierAt(from);
		const { whole, told } = await arriving(from, fakeClock());
		const { awaits, lays } = scratchLeft.askedLater(from, whole, told);

		expect(
			awaits(),
			"the session's own pi awaits it by the arrival's why",
		).toMatchObject({ archive: join(from, ARCHIVE), bytes: 2560 });
		expect(lays(), "while the other file stands").toEqual({
			did: "awaits",
			stands:
				"the file under its archive's name doesn't carry its packing's stamp in its first entry, so nothing was laid; the archive is laid once it lands",
		});
		expect(anyLaid(from), "what the earlier carry's held").toBeUndefined();

		renameSync(away, join(from, ARCHIVE));
		const did = lays();

		expect(did?.did === "read" && did.late.laid).toEqual(LAID);
		expect(laidOut(from), "what the session left with").toBe("ran\n");
	});
});

describe("a file under the archive's name that can't be told by a stamp", () => {
	// A done file from before stamps were said gives nothing to hold a
	// standing file's first header to, so one is taken by its size, as
	// it was.
	it("is laid as the archive where its done file says no stamp", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		await earlierAt(from);
		doneAnew(from, (done) => {
			const { stamp: _stamp, ...scratch } = done.scratch as Record<
				string,
				unknown
			>;
			return { ...done, scratch };
		});
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told).toEqual([LAID]);
		expect(laidOut(from), "the earlier carry's file").toBe("old\n");
	});

	it.each([
		["a number", 7],
		["another shape than a packing writes", "../../etc/passwd"],
	])(
		"is laid as the archive where its done file says for a stamp %s",
		async (_, stamp) => {
			const { from } = await carried(undefined, { scratch: left() });
			await earlierAt(from);
			doneAnew(from, (done) => ({
				...done,
				scratch: { ...(done.scratch as object), stamp },
			}));
			const clock = fakeClock();

			const { told } = await arriving(from, clock);

			expect(clock.now(), "it waited for nothing").toBe(0);
			expect(told).toEqual([LAID]);
		},
	);

	// Its laying says why it isn't laid: no wait would bring another.
	it("is handed to its laying where its first block is no header, and no minute is waited", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		writeFileSync(join(from, ARCHIVE), Buffer.alloc(2560, 0x41));
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told).toMatchObject([{ laid: false, files: 0 }]);
		expect(told[0]?.stayed[0]?.why).not.toContain("isn't here");
	});
});

describe("the stamp a header block carries", () => {
	const header = (stamp?: string) => {
		const entry = { path: "a.txt", folder: false, size: 0, modified: 1 };
		const block = headerOf(entry, stamp);
		if (block === undefined) throw new Error("the header wasn't written");
		return block;
	};

	it("is read back as it was written, and as none where none was", () => {
		expect(stampIn(header("m4k2z1a0-00112233aabbccdd"))).toBe(
			"m4k2z1a0-00112233aabbccdd",
		);
		expect(stampIn(header())).toBe("");
	});

	it("is not known of a block cut short or one that is no header", () => {
		expect(stampIn(header("m4k2z1a0-00112233aabbccdd").subarray(0, 300))).toBe(
			undefined,
		);
		expect(stampIn(Buffer.alloc(BLOCK))).toBe(undefined);
		expect(stampIn(Buffer.alloc(BLOCK, 0x41))).toBe(undefined);
	});

	// A damaged header's stamp would read as another packing's, and
	// its archive be awaited for good where its laying says the damage.
	it.each([
		["in its stamp", STAMPED_AT.at + 3],
		["in its name", 2],
	])("is not known of a header a byte of which changed %s", (_, at) => {
		const block = header("m4k2z1a0-00112233aabbccdd");
		block[at] = (block[at] ?? 0) ^ 1;

		expect(stampIn(block)).toBe(undefined);
	});
});

describe("what a gzipped archive opens with", () => {
	/** An archive of one file holding `held`, gzipped; answers the plain bytes and the gzipped file. */
	async function gzippedHolding(held: Buffer) {
		const at = folder(made, "zipped");
		const entry = { path: "a.bin", folder: false, modified: 1 };
		const block = headerOf({ ...entry, size: held.length }, "m4k2z1a0-0011");
		if (block === undefined) throw new Error("the header wasn't written");
		const plain = Buffer.concat([block, held, endOfArchive()]);
		writeFileSync(join(at, "plain.tar"), plain);
		await gzipFile(join(at, "plain.tar"), join(at, "plain.tar.gz"));
		return { plain, zipped: join(at, "plain.tar.gz") };
	}

	/** What `firstUnzipped` reads of `file`, opened and closed here. */
	function opening(file: string, bytes: number) {
		const fd = openSync(file, "r");
		try {
			return firstUnzipped(fd, bytes);
		} finally {
			closeSync(fd);
		}
	}

	// Bytes of chance gzip no smaller, so a first member of them is as
	// long as a member gets, and is read only as far as its opening.
	it.each([
		["that gzips to little", Buffer.alloc(3 * 1024 * 1024, 0x61)],
		["of chance, which gzips no smaller", randomBytes(3 * 1024 * 1024)],
	])("is its first header, over a file %s", async (_, held) => {
		const { plain, zipped } = await gzippedHolding(held);

		const read = opening(zipped, BLOCK);

		expect(read?.equals(plain.subarray(0, BLOCK)), "the first block").toBe(
			true,
		);
		expect(stampIn(read ?? Buffer.alloc(0))).toBe("m4k2z1a0-0011");
	});

	it("is not known of a file that is no gzipped archive or is cut short of its opening", async () => {
		const { zipped } = await gzippedHolding(Buffer.from("x\n"));
		const at = dirname(zipped);
		writeFileSync(join(at, "plain"), Buffer.alloc(4096, 0x41));
		writeFileSync(join(at, "cut"), readFileSync(zipped).subarray(0, 24));
		writeFileSync(join(at, "empty"), "");

		expect(opening(join(at, "plain"), BLOCK), "no member").toBe(undefined);
		expect(opening(join(at, "cut"), BLOCK), "cut short").toBe(undefined);
		expect(opening(join(at, "empty"), BLOCK), "empty").toBe(undefined);
		expect(opening(zipped, 1024 * 1024), "more than it holds").toBe(undefined);
	});

	/** A member that opens as a carry's own over `body`, said to hold `holds` bytes. */
	function memberOver(zipped: string, body: Buffer, holds: number): string {
		const head = Buffer.from(readFileSync(zipped).subarray(0, 20));
		const tail = Buffer.alloc(8);
		tail.writeUInt32LE(holds, 4);
		head.writeUInt32LE(head.length + body.length + tail.length, 16);
		const file = join(dirname(zipped), "hostile.tar.gz");
		writeFileSync(file, Buffer.concat([head, body, tail]));
		return file;
	}

	// What lands is another machine's word, and it is read at each
	// look of an arrival's wait: a few kilobytes may unzip to far
	// more than a member holds.
	it("is not known of a first member that unzips past what a member holds, or is no deflate", async () => {
		const { zipped } = await gzippedHolding(Buffer.from("x\n"));
		const swollen = deflateRawSync(Buffer.alloc(8 * 1024 * 1024));
		expect(swollen.length, "it fits what is read of a body").toBeLessThan(
			16 * 1024,
		);

		expect(
			opening(memberOver(zipped, swollen, 8 * 1024 * 1024), BLOCK),
			"one that unzips to eight times a member",
		).toBe(undefined);
		expect(
			opening(memberOver(zipped, Buffer.alloc(4096, 0x41), 4096), BLOCK),
			"one whose body is no deflate",
		).toBe(undefined);
	});
});
