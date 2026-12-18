/**
 * A hypha's scratch going with a carried session as a gzipped
 * archive, through real git: its carry gzips the archive only for a
 * machine that says its arrival unzips one, and where it lands it is
 * laid, awaited, held against its scratch and taken away as one
 * that crossed plain is, under the archive's own name in every word
 * said of it but where the file lies.
 *
 * On 17 December 2026 a session left a paced machine with a scratch
 * archive of 449 MB, JSONL in 1,937 files, which was most of the
 * forty minutes its move took; gzipped it is 82 MB.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	statSync,
	truncateSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { dirname, join } from "node:path";
import { gunzipSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import {
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import { lackingIn } from "../../../../lib/internal/carry/crossing.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import {
	awaitsArchive,
	laysLate,
} from "../../../../lib/internal/carry/scratch-late.ts";
import {
	laysFor,
	packedWhole,
} from "../../../../lib/internal/carry/scratch-parts-packed.ts";
import {
	keptSaid,
	takenBefore,
} from "../../../../lib/internal/carry/scratch-taken.ts";
import { arrivals, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { AFTER, iso, laidFrom, recorded } from "./support/laid-from.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	heldIn,
	pathsHeldIn,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";

const ARCHIVE = `${SESSION}.scratch.tar`;
/** The name the archive crosses under gzipped. */
const CROSSED = `${ARCHIVE}.gz`;

/** When an arrival ended, and five minutes on, as its archive lands. */
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const LANDED = CAME + 5 * 60_000;

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** The scratch a session leaves: a lab's output, and a hidden file. */
function left(): string {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, "labs/out.txt", "ran\n");
	wrote(scratch, ".env", "TOKEN=1\n");
	return scratch;
}

/** What a done file says stayed where {@link left}'s scratch was packed. */
const HIDDEN = {
	stayed: [{ path: ".env", why: "a hidden name", needed: true }],
};

/** What an arrival is told of {@link left}'s scratch, laid whole. */
const LAID = {
	laid: true,
	files: 1,
	bytes: 4,
	stayed: [],
	stayedNeeded: 1,
	packed: HIDDEN,
};

/** What an arrival is told of {@link left}'s scratch, not laid for `why`. */
const notLaid = (why: string) => ({
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [{ path: ARCHIVE, why, needed: true }],
	stayedNeeded: 2,
	packed: HIDDEN,
});

/** What the done file in `from` says, as it was written. */
const doneIn = (from: string) =>
	JSON.parse(readFileSync(doneFileOf(from, SESSION), "utf8"));

/** Each form of the archive that lies in the handover folder `from`. */
const formsIn = (from: string) =>
	readdirSync(from).filter((name) => name.startsWith(ARCHIVE));

/** The staging folder beside `scratch`, where a landing unzips. */
const stagingOf = (scratch: string) =>
	join(dirname(scratch), ".carrying", QUEST);

/** Each unzipped copy's folder that stands beside `scratch`. */
const copiesBeside = (scratch: string) =>
	readdirSync(stagingOf(scratch)).filter((name) =>
		name.startsWith("unzipped-"),
	);

/** Arrives from `from`, keeping what it was told of the scratch. */
async function arriving(from: string) {
	const told: ScratchLaid[] = [];
	const { whole } = await arriveAt(
		folder(made, "arriving"),
		from,
		undefined,
		[],
		{ scratchLaid: (laid) => told.push(laid) },
	);
	return { whole, told };
}

describe("a scratch's archive, leaving for a machine that says its arrival unzips one", () => {
	it("crosses gzipped: its done file names and sizes the gzipped file, and the plain one is gone", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});

		const done = doneIn(from);
		expect(done.scratch).toEqual({
			file: CROSSED,
			files: 1,
			bytes: 4,
			stayed: HIDDEN.stayed,
			stayedNeeded: 1,
		});
		expect(done.sizes[CROSSED], "its own bytes are said").toBe(
			statSync(join(from, CROSSED)).size,
		);
		expect(done.sizes, "no size of a plain one").not.toHaveProperty(ARCHIVE);
		expect(formsIn(from)).toEqual([CROSSED]);
		const plain = join(folder(made, "read"), ARCHIVE);
		writeFileSync(plain, gunzipSync(readFileSync(join(from, CROSSED))));
		expect(heldIn(plain)).toEqual({ labs: "/", "labs/out.txt": "ran\n" });
	});

	it("is gzipped only on that machine's own word, which no other word stands in for", () => {
		const says = (takes: string) => laysFor({ to: "tern", takes }, "skiff");

		expect(says('{"takes":1,"scratchGzipped":true}')).toEqual({
			gzipped: true,
		});
		expect(says('{"takes":1,"scratchHiddenNames":true}')).toEqual({
			hiddenGoes: true,
		});
		expect(laysFor({ to: "tern" }, "skiff")).toEqual({});
	});

	it("goes plain, as every machine lays one, where it can't be gzipped", async () => {
		const at = placesIn(folder(made, "goes"), QUEST);
		wrote(at.scratch, "notes.md", "kept\n");
		// Something stands where the gzipped file would be written.
		mkdirSync(join(at.into, "goer.scratch.tar.gz"));

		const went = await packedWhole(
			{ scratch: at.scratch, session: { id: "goer" }, gzipped: true },
			at.into,
			[[], []],
		);

		expect(went?.placed).toEqual(["goer.scratch.tar"]);
		expect(went?.said).toMatchObject({ file: "goer.scratch.tar", files: 1 });
		expect(pathsHeldIn(join(at.into, "goer.scratch.tar"))).toEqual([
			"notes.md",
		]);
	});

	it("takes away the other form an earlier carry of its session left beside its done file", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const plain = formsIn(from);

		await carried(undefined, { scratch: left(), gzipped: true, into: from });
		const gzipped = formsIn(from);
		await carried(undefined, { scratch: left(), into: from });

		expect([plain, gzipped, formsIn(from)]).toEqual([
			[ARCHIVE],
			[CROSSED],
			[ARCHIVE],
		]);
	});
});

describe("a scratch's archive that crossed gzipped, where its session arrives", () => {
	it("is laid as one that crossed plain is, the file that crossed left as it landed and no copy of it kept", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});

		const { whole, told } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([LAID]);
		expect(readFileSync(join(scratchOf(from), "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(formsIn(from)).toEqual([CROSSED]);
		expect(copiesBeside(scratchOf(from))).toEqual([]);
	});

	it("is told as not here under the archive's own name where it hasn't landed, and is laid by `pi-carry lays` once it has", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});
		const held = join(from, "..", CROSSED);
		renameSync(join(from, CROSSED), held);
		const scratch = scratchOf(from);
		const workspaces = dirname(scratch);
		const lays = () =>
			laysLate({ workspaces, session: SESSION, now: LANDED, room: false });

		const { whole, told } = await arriving(from);
		const [lacking] = told;
		recordArrival(scratch, SESSION, {
			at: iso(CAME),
			from: "kestrel",
			whole,
			said: [],
			...(lacking === undefined ? {} : { scratch: lacking }),
		});
		const awaited = awaitsArchive(workspaces, SESSION, CAME);
		const before = lays();
		renameSync(held, join(from, CROSSED));
		const late = lays();

		const bytes = statSync(join(from, CROSSED)).size;
		expect(told).toEqual([
			notLaid(
				`the archive isn't here, ${bytes} bytes by its done file, and where it lands later \`pi-carry lays\` lays it`,
			),
		]);
		expect(awaited?.archive, "what it awaits").toBe(join(from, CROSSED));
		expect(before, "before it lands").toBeUndefined();
		expect(late).toMatchObject({ did: "read", late: { laid: LAID } });
		expect(recordRead(scratch, SESSION)).toMatchObject({
			scratch: LAID,
			scratchLate: iso(LANDED),
		});
		expect(readFileSync(join(scratch, "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(copiesBeside(scratch)).toEqual([]);
	});

	it("is told as not laid, under the archive's own name with why, where it is here and doesn't unzip", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});
		truncateSync(join(from, CROSSED), 30);

		const { whole, told } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([
			notLaid(
				"the archive wasn't unzipped: it holds 30 bytes and ends inside a member",
			),
		]);
		expect(existsSync(join(scratchOf(from), "labs")), "laid").toBe(false);
		expect(copiesBeside(scratchOf(from))).toEqual([]);
	});

	it("takes away the copy a process that is gone left beside its scratch, and no copy of one that runs", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});
		const staging = stagingOf(scratchOf(from));
		const ended = spawnSync(process.execPath, ["-e", ""]).pid;
		// The first process of a machine runs as long as the machine does.
		const [gone, runs] = [ended, 1].map(
			(pid) => `unzipped-${hostname()}_${pid}_left`,
		);
		for (const name of [gone, runs]) {
			wrote(staging, `${name}/${ARCHIVE}`, "a copy left\n");
		}

		await arriving(from);

		expect(copiesBeside(scratchOf(from))).toEqual([runs]);
	});
});

describe("a scratch's archive that crossed gzipped, once its scratch is laid from it", () => {
	/** A session whose scratch was laid late from a gzipped archive. */
	const laidGzipped = (files: Readonly<Record<string, string>> = {}) =>
		laidFrom(made, files, () => {}, true);

	it("is taken away once each file it holds stands in the scratch, its record naming the file that crossed by its own sum", async () => {
		const one = await laidGzipped({ "notes/plan.md": "first\n" });
		const archive = { file: CROSSED, bytes: one.bytes, sha256: one.sha256 };

		const took = one.take();

		expect(took).toEqual({ taken: true, archive, unsaid: [] });
		expect(existsSync(one.archive), "the file that crossed").toBe(false);
		expect(recorded(one.scratch)).toMatchObject({
			scratch: { laid: true, files: 2 },
			scratchArchive: { ...archive, at: iso(AFTER), newer: [] },
			scratchTaken: { ...archive, at: iso(AFTER) },
		});
		expect(copiesBeside(one.scratch)).toEqual([]);
	});

	it("is waited for no more by an arrival of the same carry asked again, which reads from its record that it was laid and taken", async () => {
		const one = await laidGzipped();
		const from = dirname(one.archive);
		const handover = readHandover(doneFileOf(from, SESSION));
		if (handover === undefined) throw new Error("no done file reads");
		const standing = lackingIn(handover, from);
		one.take();

		const before = takenBefore(handover, from);

		expect(standing, "while it stands").toEqual([]);
		expect(lackingIn(handover, from), "once it is taken").toEqual([]);
		expect(before?.laid).toMatchObject({ laid: true, files: 1 });
		expect(before?.taken.scratchTaken).toMatchObject({
			file: CROSSED,
			sha256: one.sha256,
		});
	});

	it("is kept where a file it holds is gone from the scratch, and its session is told where the file that crossed lies", async () => {
		const one = await laidGzipped();
		unlinkSync(join(one.scratch, "labs/out.txt"));

		const took = one.take();

		expect(took?.taken, "taken").toBe(false);
		expect(existsSync(one.archive), "the file that crossed").toBe(true);
		const record = recorded(one.scratch);
		expect(keptSaid(SESSION, record, one.scratch)?.said).toContain(
			`stays where it landed, handover/kestrel/${CROSSED} in that scratch,`,
		);
		expect(keptSaid(SESSION, record)?.said, "no scratch named").toContain(
			`stays where it landed, handover/kestrel/${ARCHIVE} in that scratch,`,
		);
		expect(copiesBeside(one.scratch)).toEqual([]);
	});

	it("is kept, said why, where it no longer unzips", async () => {
		const one = await laidGzipped();
		const damaged = readFileSync(one.archive);
		damaged.writeUInt8((damaged.readUInt8(24) + 1) % 256, 24);
		writeFileSync(one.archive, damaged);

		const took = one.take();

		expect(took).toMatchObject({
			taken: false,
			why: expect.stringMatching(
				/^it wasn't unzipped: its member at byte 0 doesn't unzip \(/,
			),
		});
		expect(existsSync(one.archive), "the file that crossed").toBe(true);
		expect(copiesBeside(one.scratch)).toEqual([]);
	});
});
