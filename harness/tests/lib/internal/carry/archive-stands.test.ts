/**
 * Whether the archive of a carried scratch stands beside its done
 * file, as the arrival that waits for it and the laying that reads
 * it take it (lib/internal/carry/archive-stands.ts), through real
 * git. Two things were taken wrongly. An archive that holds nothing
 * is the same bytes each time its session comes back to a machine,
 * so a share brings it once and the next arrival there waited its
 * minute on a file that would never come. And a file kept under the
 * archive's name from an earlier carry was laid as this one's while
 * the new archive was still on its way, which nothing laid after.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	statSync,
	symlinkSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { holdsNoFile } from "../../../../lib/internal/carry/archive-stands.ts";
import { recordArrival } from "../../../../lib/internal/carry/arrival-record.ts";
import { lackingIn } from "../../../../lib/internal/carry/crossing.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { gzippedNameOf } from "../../../../lib/internal/carry/scratch-gzipped.ts";
import {
	awaitsArchive,
	laysLate,
} from "../../../../lib/internal/carry/scratch-late.ts";
import { fakeClock, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, wrote } from "./support/scratch-archive.ts";
import * as scratchLeft from "./support/scratch-left.ts";

const { ARCHIVE, HIDDEN, LAID, doneIn } = scratchLeft;

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, left, arriving } = scratchLeft.leaving(made);

/**
 * A carry of a scratch that holds a hidden file, which stays, and
 * the empty folders `folders` beside it, which go.
 */
async function carriedHoldingNone(folders: readonly string[] = []) {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, ".env", "TOKEN=1\n");
	for (const one of folders) mkdirSync(join(scratch, one));
	return carried(undefined, { scratch });
}

/** The done file in `from`, written anew as `change` makes it, and read. */
function doneAnew(
	from: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
) {
	const file = doneFileOf(from, SESSION);
	writeFileSync(file, JSON.stringify(change(doneIn(from))));
	const handover = readHandover(file);
	if (handover === undefined) throw new Error(`${file} doesn't read`);
	return handover;
}

/** What an arrival is told of a scratch none of which went. */
const NONE_TO_LAY = {
	laid: true,
	files: 0,
	bytes: 0,
	stayed: [],
	stayedNeeded: 1,
	packed: HIDDEN,
};

/**
 * An earlier carry's archive, kept under the name this one's has: of
 * 3,072 bytes where the one {@link left}'s scratch packs to is 2,560.
 */
const earlierAt = (from: string) =>
	archiveOf(join(from, ARCHIVE), [
		{ path: "labs/out.txt", holds: "old\n" },
		{ path: "labs/gone.txt", holds: "taken away since\n" },
	]);

/** Whether anything of the earlier archive stands in the scratch of `from`. */
const earlierLaid = (from: string) =>
	existsSync(join(scratchOf(from), "labs", "gone.txt"));

/** What an arrival is told where a file of `stands` bytes holds the archive's name. */
const anotherStands = (stands: number) => ({
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [
		{
			path: ARCHIVE,
			why: `the archive isn't here, 2560 bytes by its done file: the file under its name holds ${stands} bytes and was left as it lies, and where the archive lands later \`pi-carry lays\` lays it`,
			needed: true,
		},
	],
	stayedNeeded: 2,
	packed: HIDDEN,
});

describe("an archive that holds nothing, by its done file", () => {
	it("is written by a carry of a scratch none of which goes, at the two blocks an archive ends with", async () => {
		const { from } = await carriedHoldingNone();

		expect(doneIn(from).scratch).toMatchObject({ file: ARCHIVE, files: 0 });
		expect(doneIn(from).sizes[ARCHIVE], "as its done file sizes it").toBe(1024);
		expect(statSync(join(from, ARCHIVE)).size, "as it stands").toBe(1024);
	});

	// A share holds a file by its name and what it holds, and one it
	// brought a machine before is not brought again.
	it("is not waited for where it isn't beside its done file, and its arrival is told there was none to lay", async () => {
		const { from } = await carriedHoldingNone();
		unlinkSync(join(from, ARCHIVE));
		const clock = fakeClock();

		const { whole, told, said } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(
			said.filter((line) => line.kind === "waiting"),
			"and said no wait",
		).toEqual([]);
		expect(told).toEqual([NONE_TO_LAY]);
	});

	it("is taken for none to lay where a file of another size holds its name, none of which is laid", async () => {
		const { from } = await carriedHoldingNone();
		earlierAt(from);
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told).toEqual([NONE_TO_LAY]);
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);
	});

	// The count is the done file's word, which a fenced command can
	// write: what stands at the size it gives is laid whatever it says.
	it("is laid all the same where it stands at the size its done file gives and holds files, whatever count that says", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		doneAnew(from, (done) => ({
			...done,
			scratch: { ...(done.scratch as object), files: 0 },
		}));

		const { told } = await arriving(from, fakeClock());

		expect(told).toEqual([LAID]);
		expect(readFileSync(join(scratchOf(from), "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
	});

	// An archive's count is of its files, and a folder that holds
	// nothing goes in it too: such an archive is no two carries' alike.
	it("is waited for as any where it holds folders alone, and they are laid once it comes", async () => {
		const { from } = await carriedHoldingNone(["labs"]);
		const away = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), away);
		const clock = fakeClock((now) => {
			if (now === 30_000) renameSync(away, join(from, ARCHIVE));
		});

		const { told } = await arriving(from, clock);

		expect(doneIn(from).scratch.files, "by its done file").toBe(0);
		expect(clock.now(), "it waited until the archive came").toBe(30_000);
		expect(told).toMatchObject([{ laid: true, files: 0 }]);
		expect(existsSync(join(scratchOf(from), "labs")), "its folder").toBe(true);
	});

	// A done file names an archive that couldn't be written and sizes
	// none: its session is told its scratch wasn't laid, as it was.
	it("is waited for and told as not laid, as it was, where its done file gives the archive no size", async () => {
		const { from } = await carriedHoldingNone();
		unlinkSync(join(from, ARCHIVE));
		doneAnew(from, ({ sizes: _sizes, ...done }) => done);
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(told).toMatchObject([{ laid: false }]);
	});

	it("is none that crossed gzipped, follows a pass sent ahead or went in parts", async () => {
		const { from } = await carriedHoldingNone();
		const zipped = gzippedNameOf(ARCHIVE);
		const saying = (scratch: object, sizes: object = {}) =>
			doneAnew(from, (done) => ({
				...done,
				scratch: { ...(done.scratch as object), ...scratch },
				sizes: { ...(done.sizes as object), ...sizes },
			}));

		expect(holdsNoFile(saying({})), "as it was carried").toBe(true);
		expect(holdsNoFile(saying({ ahead: { after: 1 } })), "after a pass").toBe(
			false,
		);
		expect(holdsNoFile(saying({ ahead: undefined, parts: [] })), "parts").toBe(
			false,
		);
		expect(
			holdsNoFile(
				saying({ parts: undefined, file: zipped }, { [zipped]: 1024 }),
			),
			"gzipped",
		).toBe(false);
	});

	// A fenced command can write a done file, and one may name its
	// log as its archive is named: a session never starts without that.
	it("is waited for where its done file gives its log the same name", async () => {
		const { from } = await carriedHoldingNone();
		unlinkSync(join(from, ARCHIVE));

		const spared = lackingIn(
			doneAnew(from, (done) => done),
			from,
		);
		const asLog = lackingIn(
			doneAnew(from, (done) => ({ ...done, sessionFile: ARCHIVE })),
			from,
		);

		expect(spared, "as it was carried").not.toContain(ARCHIVE);
		expect(asLog, "named as its log too").toContain(ARCHIVE);
	});
});

describe("a file under the archive's name of another size than its done file gives", () => {
	it("is waited past as an archive still to come, and the one that comes is laid", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), away);
		earlierAt(from);
		const clock = fakeClock((now) => {
			if (now === 30_000) renameSync(away, join(from, ARCHIVE));
		});

		const { told, said } = await arriving(from, clock);

		expect(clock.now(), "it waited until the archive came").toBe(30_000);
		expect(said[0]).toMatchObject({
			kind: "waiting",
			lacking: [join(from, ARCHIVE)],
			owed: 2560,
		});
		expect(told).toEqual([LAID]);
		expect(readFileSync(join(scratchOf(from), "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);
	});

	it.each([
		["more", 3072],
		["fewer", 512],
	])(
		"is not laid once the archive's minute ends, and its arrival is told the bytes that stand there: %s",
		async (_, stands) => {
			const { from } = await carried(undefined, { scratch: left() });
			unlinkSync(join(from, ARCHIVE));
			if (stands === 3072) earlierAt(from);
			else writeFileSync(join(from, ARCHIVE), Buffer.alloc(stands));
			const clock = fakeClock();

			const { whole, told } = await arriving(from, clock);

			expect(whole, "the arrival ended whole").toBe(true);
			expect(clock.now(), "it waited a minute for the archive alone").toBe(
				60_000,
			);
			expect(told).toEqual([anotherStands(stands)]);
			expect(earlierLaid(from), "the earlier carry's file was laid").toBe(
				false,
			);
			expect(statSync(join(from, ARCHIVE)).size, "left as it lay").toBe(stands);
		},
	);

	// What lays an archive that lands later took one of more bytes
	// than its done file gives for the archive landed.
	it("is not laid by `pi-carry lays` either, which says the bytes that stand, and the archive is once it lands", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), away);
		earlierAt(from);
		const { whole, told } = await arriving(from, fakeClock());
		const scratch = scratchOf(from);
		const workspaces = dirname(scratch);
		const came = Date.parse("2026-12-18T12:00:00.000Z");
		recordArrival(scratch, SESSION, {
			at: new Date(came).toISOString(),
			from: "kestrel",
			whole,
			said: [],
			scratch: told[0],
		});
		const now = came + 5 * 60_000;
		const lays = () =>
			laysLate({ workspaces, session: SESSION, now, room: false });

		expect(
			awaitsArchive(workspaces, SESSION, now),
			"the session's own pi awaits it by the arrival's why",
		).toMatchObject({ archive: join(from, ARCHIVE), bytes: 2560 });
		expect(lays(), "while the other file stands").toEqual({
			did: "awaits",
			stands:
				"the file under its archive's name holds 3072 bytes where its done file gives 2560, so nothing was laid; the archive is laid once it lands at that size",
		});
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);

		renameSync(away, join(from, ARCHIVE));
		const did = lays();

		expect(did?.did === "read" && did.late.laid).toEqual(LAID);
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);
	});

	// A done file from before sizes were said says no stamp either
	// (archive-stamped.test.ts), and so gives nothing to hold a
	// standing file to: one is taken by its name alone, as it was.
	it("is laid as the archive where its done file gives the archive no size and no stamp", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		doneAnew(from, ({ sizes: _sizes, scratch, ...done }) => {
			const { stamp: _stamp, ...said } = scratch as Record<string, unknown>;
			return { ...done, scratch: said };
		});
		earlierAt(from);
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told).toMatchObject([{ laid: true, files: 2 }]);
	});

	// The handover folder lies where a fenced command of the hypha can
	// write, and an arrival runs inside no fence: what a link there
	// points at is never sized for it.
	it("is not read through a link under the name: the laying says it couldn't be opened, and no size", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		unlinkSync(join(from, ARCHIVE));
		symlinkSync(doneFileOf(from, SESSION), join(from, ARCHIVE));
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told[0]?.stayed).toEqual([
			{
				path: ARCHIVE,
				why: "the archive couldn't be opened (ELOOP)",
				needed: true,
			},
		]);
	});
});
