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
import { randomBytes } from "node:crypto";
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
	takeLaid,
	takenBefore,
} from "../../../../lib/internal/carry/scratch-taken.ts";
import { QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { cameWithout } from "./support/came-without.ts";
import {
	AFTER,
	doneAnew,
	iso,
	laidFrom,
	recorded,
} from "./support/laid-from.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	heldIn,
	pathsHeldIn,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";
import {
	ARCHIVE,
	doneIn,
	HIDDEN,
	LAID,
	leaving,
} from "./support/scratch-left.ts";

/** The name the archive crosses under gzipped. */
const CROSSED = `${ARCHIVE}.gz`;

/** When an arrival ended, and five minutes on, as its archive lands. */
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const LANDED = CAME + 5 * 60_000;

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, left, arriving } = leaving(made);

/** What an arrival is told of {@link left}'s scratch, not laid for `why`. */
const notLaid = (why: string) => ({
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [{ path: ARCHIVE, why, needed: true }],
	stayedNeeded: 2,
	packed: HIDDEN,
});

/** Each form of the archive that lies in the handover folder `from`. */
const formsIn = (from: string) =>
	readdirSync(from).filter((name) => name.startsWith(ARCHIVE));

/** The staging folder beside `scratch`, where a landing unzips. */
const stagingOf = (scratch: string) =>
	join(dirname(scratch), ".carrying", QUEST);

/**
 * Puts a plain file where the staging folder beside `scratch` stands,
 * so no copy's folder can be made there, as inside a session's fence;
 * answers what puts the folder back.
 */
const unmade = (scratch: string) => {
	const staging = stagingOf(scratch);
	const stood = existsSync(staging);
	if (stood) renameSync(staging, `${staging}-aside`);
	else mkdirSync(dirname(staging), { recursive: true });
	writeFileSync(staging, "");
	return () => {
		unlinkSync(staging);
		if (stood) renameSync(`${staging}-aside`, staging);
	};
};

/** Each unzipped copy's folder that stands beside `scratch`. */
const copiesBeside = (scratch: string) =>
	readdirSync(stagingOf(scratch)).filter((name) =>
		name.startsWith("unzipped-"),
	);

describe("a scratch's archive, leaving for a machine that says its arrival unzips one", () => {
	it("crosses gzipped: its done file names and sizes the gzipped file, and the plain one is gone", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});

		const done = doneIn(from);
		expect(done.scratch).toEqual({
			file: CROSSED,
			stamp: expect.any(String),
			files: 1,
			bytes: 4,
			...HIDDEN,
			stayedNeeded: 1,
		});
		expect(done.sizes[CROSSED], "its own bytes are said").toBe(
			statSync(join(from, CROSSED)).size,
		);
		expect(done.sizes, "no size of a plain one").not.toHaveProperty(ARCHIVE);
		expect(formsIn(from)).toEqual([CROSSED]);
		// As a plain one is made, so a node of another account reads it.
		expect(statSync(join(from, CROSSED)).mode & 0o777, "its mode").toBe(
			0o666 & ~process.umask(),
		);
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
		expect(went?.said).toMatchObject({
			file: "goer.scratch.tar",
			files: 1,
			gzippedNot: expect.stringMatching(/^its gzipping failed: EEXIST/),
		});
		expect(pathsHeldIn(join(at.into, "goer.scratch.tar"))).toEqual([
			"notes.md",
		]);
	});

	it("goes plain, said why, where it gzips no smaller", async () => {
		const at = placesIn(folder(made, "goes"), QUEST);
		// Bytes nothing makes smaller, as a file already compressed holds.
		writeFileSync(join(at.scratch, "model.bin"), randomBytes(8 * 1024 * 1024));

		const went = await packedWhole(
			{ scratch: at.scratch, session: { id: "goer" }, gzipped: true },
			at.into,
			[[], []],
		);

		expect(went?.placed).toEqual(["goer.scratch.tar"]);
		expect(went?.said).toMatchObject({
			file: "goer.scratch.tar",
			gzippedNot: "it gzips no smaller",
		});
		expect(readdirSync(at.into).filter((name) => name.endsWith(".gz"))).toEqual(
			[],
		);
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
		expect(before, "before it lands").toEqual({ did: "awaits" });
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
		// A file of another size than its done file gives is no archive
		// of this carry's (archive-stands.test.ts), so the size is said too.
		const done = doneIn(from);
		writeFileSync(
			doneFileOf(from, SESSION),
			JSON.stringify({ ...done, sizes: { ...done.sizes, [CROSSED]: 30 } }),
		);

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

	it("is told as not laid, and the arrival ends whole, where no folder can be made for its copy", async () => {
		const { from } = await carried(undefined, {
			scratch: left(),
			gzipped: true,
		});
		unmade(scratchOf(from));

		const { whole, told } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([
			notLaid(
				expect.stringMatching(
					/^the archive wasn't unzipped: no folder could be made for it \(/,
				),
			),
		]);
		expect(formsIn(from), "the file that crossed").toEqual([CROSSED]);
	});

	it("is left as it was found by a `pi-carry lays` that can make no folder for its copy, as one inside a session's fence, and laid by the next that can", async () => {
		const one = await cameWithout({
			workspaces: folder(made, "workspaces"),
			left: left(),
			held: folder(made, "held"),
			session: SESSION,
			quest: QUEST,
			came: CAME,
			gzipped: true,
		});
		one.lands();
		const { workspaces, scratch } = one;
		const lays = () =>
			laysLate({ workspaces, session: SESSION, now: LANDED, room: false });
		const before = recorded(scratch);
		const back = unmade(scratch);

		const fenced = lays();
		const after = recorded(scratch);
		back();
		const late = lays();

		// As one not landed yet: nothing read, and asked again later.
		expect(fenced, "where no folder can be made").toEqual({ did: "awaits" });
		expect(after, "its record").toEqual(before);
		expect(late).toMatchObject({ did: "read", late: { laid: { laid: true } } });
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
		// Another machine's, whose name opens as this one's does.
		const others = `unzipped-${hostname()}_${ended}_1_left`;
		for (const name of [gone, runs, others]) {
			wrote(staging, `${name}/${ARCHIVE}`, "a copy left\n");
		}

		await arriving(from);

		expect(copiesBeside(scratchOf(from)).sort()).toEqual([runs, others].sort());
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
		// By its record's word, whatever stands beside its done file now.
		unlinkSync(one.archive);
		expect(record.scratchKept).toMatchObject({ file: CROSSED });
		expect(keptSaid(SESSION, record)?.said).toContain(
			`stays where it landed, handover/kestrel/${CROSSED} in that scratch,`,
		);
		const { file: _, ...unnamed } = record.scratchKept as { file: string };
		expect(
			keptSaid(SESSION, { ...record, scratchKept: unnamed })?.said,
			"a record that names no file",
		).toContain(
			`stays where it landed, handover/kestrel/${ARCHIVE} in that scratch,`,
		);
		expect(copiesBeside(one.scratch)).toEqual([]);
	});

	it("is neither taken nor kept by an asking that can make no folder for its copy, as one inside a session's fence", async () => {
		const one = await laidGzipped();
		const before = recorded(one.scratch);
		unmade(one.scratch);

		const took = one.take();

		expect(took, "what it took").toBeUndefined();
		expect(existsSync(one.archive), "the file that crossed").toBe(true);
		expect(recorded(one.scratch), "its record").toEqual(before);
	});

	it("is left where its done file names the other form since it was found, which is a later carry's", async () => {
		const one = await laidGzipped();
		const stands = one.standing(true);
		if (stands === undefined) throw new Error("no archive stands");
		const before = recorded(one.scratch);
		doneAnew(one.archive, (done) => ({
			...done,
			scratch: { ...(done.scratch as object), file: ARCHIVE },
			sizes: { [ARCHIVE]: one.bytes },
		}));
		// What that carry placed, under the name its done file gives.
		writeFileSync(
			join(dirname(one.archive), ARCHIVE),
			readFileSync(one.archive),
		);

		const took = takeLaid(stands, SESSION, { now: AFTER });

		expect(took, "what it took").toBeUndefined();
		expect(formsIn(dirname(one.archive)).sort()).toEqual([ARCHIVE, CROSSED]);
		expect(recorded(one.scratch), "its record").toEqual(before);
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
