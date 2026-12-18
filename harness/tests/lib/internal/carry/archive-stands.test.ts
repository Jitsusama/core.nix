/**
 * Whether the archive of a carried scratch stands beside its done
 * file, as the arrival that waits for it and the laying that reads
 * it take it (lib/internal/carry/archive-stands.ts), through real
 * git. Two things were taken wrongly. An archive that holds no file
 * is the same bytes each time its session comes back to a machine,
 * so a share brings it once and the next arrival there waited its
 * minute on a file that would never come. And a file kept under the
 * archive's name from an earlier carry was laid as this one's while
 * the new archive was still on its way, which nothing laid after.
 */

import {
	existsSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordArrival } from "../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { laysLate } from "../../../../lib/internal/carry/scratch-late.ts";
import { fakeClock, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, wrote } from "./support/scratch-archive.ts";
import * as scratchLeft from "./support/scratch-left.ts";

const { ARCHIVE, HIDDEN, LAID, doneIn } = scratchLeft;

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, left, arriving } = scratchLeft.leaving(made);

/** A carry of a scratch that holds a hidden file alone, which stays. */
async function carriedHoldingNone() {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, ".env", "TOKEN=1\n");
	return carried(undefined, { scratch });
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
			why: `the archive isn't here, 2560 bytes by its done file: the file under its name holds ${stands} bytes, as one an earlier carry left does, and where the archive lands later \`pi-carry lays\` lays it`,
			needed: true,
		},
	],
	stayedNeeded: 2,
	packed: HIDDEN,
});

describe("an archive its done file says holds no file", () => {
	it("is written by a carry of a scratch none of which goes", async () => {
		const { from } = await carriedHoldingNone();

		expect(doneIn(from).scratch).toMatchObject({ file: ARCHIVE, files: 0 });
		expect(existsSync(join(from, ARCHIVE)), "it is beside it").toBe(true);
	});

	// A share holds a file by its name and what it holds, and one it
	// brought a machine before is not brought again.
	it("is not waited for where it isn't beside its done file, and its arrival is told there was none to lay", async () => {
		const { from } = await carriedHoldingNone();
		rmSync(join(from, ARCHIVE));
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

	it("is told the same where it stands, and is laid as any", async () => {
		const { from } = await carriedHoldingNone();

		const { told } = await arriving(from, fakeClock());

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

	it("is not laid once the archive's minute ends, and its arrival is told the bytes that stand there", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		rmSync(join(from, ARCHIVE));
		earlierAt(from);
		const clock = fakeClock();

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(told).toEqual([anotherStands(3072)]);
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);
		expect(existsSync(join(from, ARCHIVE)), "it is left where it lay").toBe(
			true,
		);
	});

	// What lays an archive that lands later took one of more bytes
	// than its done file gives for the archive landed.
	it("is not laid by `pi-carry lays` either, and the archive is once it lands", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), away);
		earlierAt(from);
		const { whole, told } = await arriving(from, fakeClock());
		const scratch = scratchOf(from);
		const came = Date.parse("2026-12-18T12:00:00.000Z");
		recordArrival(scratch, SESSION, {
			at: new Date(came).toISOString(),
			from: "kestrel",
			whole,
			said: [],
			scratch: told[0],
		});
		const lays = () =>
			laysLate({
				workspaces: dirname(scratch),
				session: SESSION,
				now: came + 5 * 60_000,
				room: false,
			});

		expect(lays(), "while the other file stands").toEqual({ did: "awaits" });
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);

		renameSync(away, join(from, ARCHIVE));
		const did = lays();

		expect(did?.did === "read" && did.late.laid).toEqual(LAID);
		expect(earlierLaid(from), "the earlier carry's file was laid").toBe(false);
	});

	// A done file from before sizes were said gives nothing to hold a
	// standing file to, so one is taken by its name alone, as it was.
	it("is laid as the archive where its done file gives the archive no size", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const { sizes: _sizes, ...unsized } = doneIn(from);
		writeFileSync(doneFileOf(from, SESSION), JSON.stringify(unsized));
		earlierAt(from);
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited for nothing").toBe(0);
		expect(told).toMatchObject([{ laid: true, files: 2 }]);
	});
});
