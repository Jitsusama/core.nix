/**
 * What a machine writes down of the parts of a scratch it laid: in
 * the scratch, beside its arrivals' records, where a laying run in
 * the agent fence can write. A fenced command of the hypha writes
 * the scratch too, so it is written and read through no link.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	laidRecordOf,
	recordOf,
	remember,
	stoodIn,
} from "../../../../lib/internal/carry/scratch-parts-record.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-record";
const CARRY = "2026-12-18T13:05:00.000Z";

const made: string[] = [];
afterEach(() => removeAll(made));

/** Two parts, as a done file names them. */
const PARTS = [1, 2].map((n) => ({
	file: `${SESSION}.scratch.${n}.tar`,
	bytes: 1024 * n,
	sha256: String(n).repeat(64),
}));

/** Where a laying stood after the first part: a file laid, none stayed. */
const STOOD = {
	next: 1,
	stands: {
		archives: 1,
		files: 1,
		bytes: 4,
		stayed: [],
		stays: [],
		caches: [],
	},
	kept: [],
};

/** A scratch of its own, and where the laying of its parts is remembered. */
function landing() {
	const scratch = join(folder(made, "recorded"), "QEST-20261218-RECORD");
	mkdirSync(scratch, { recursive: true });
	const kept = laidRecordOf(scratch, "kestrel", SESSION);
	if (kept === undefined) throw new Error("no record is kept");
	return { scratch, record: { ...kept, carry: CARRY } };
}

describe("where a laying of parts is remembered", () => {
	it("is in the scratch, under the session's name and the machine its parts left", () => {
		expect(laidRecordOf("/s/QEST-1", "kestrel", SESSION)).toEqual({
			scratch: "/s/QEST-1",
			name: `${SESSION}@kestrel.parts.json`,
			before: recordOf("/s/QEST-1", "kestrel", SESSION, "carry-laid"),
		});
	});

	it.each([
		["a machine's name that leads elsewhere", "../osprey", SESSION],
		["a machine's name of two steps", "a/b", SESSION],
		["no machine's name", "", SESSION],
		["a session's name that leads elsewhere", "kestrel", "../x"],
		["a session's name that is a flag", "kestrel", "-x"],
		["no session's name", "kestrel", ""],
	])("is nowhere for %s", (_what, machine, session) => {
		expect(laidRecordOf("/s/QEST-1", machine, session)).toBeUndefined();
	});
});

describe("what is remembered of a laying of parts", () => {
	it("is read back as it was written, beside the scratch's arrivals' records", () => {
		const { scratch, record } = landing();

		remember(record, PARTS, STOOD);

		expect(readdirSync(join(scratch, "arrivals"))).toContain(record.name);
		expect(stoodIn(record, PARTS)).toEqual(STOOD);
	});

	it("is nothing for another carry's parts, or for other parts", () => {
		const { record } = landing();
		remember(record, PARTS, STOOD);

		const another = stoodIn({ ...record, carry: "another" }, PARTS);
		const others = stoodIn(record, PARTS.slice(0, 1));

		expect(another).toEqual({ next: 0, kept: [] });
		expect(others).toEqual({ next: 0, kept: [] });
	});

	it("is not written through a folder made a link, and says so", () => {
		const { scratch, record } = landing();
		const elsewhere = folder(made, "elsewhere");
		symlinkSync(elsewhere, join(scratch, "arrivals"));

		expect(() => remember(record, PARTS, STOOD)).toThrow(
			`${join(scratch, "arrivals")} is a link or no folder, so this laying isn't recorded through it.`,
		);
		expect(readdirSync(elsewhere), "where the link led").toEqual([]);
	});

	it("is not read through a folder made a link", () => {
		const { scratch, record } = landing();
		const elsewhere = folder(made, "elsewhere");
		const said = { carry: CARRY, parts: PARTS, ...STOOD };
		writeFileSync(join(elsewhere, record.name), JSON.stringify(said));
		symlinkSync(elsewhere, join(scratch, "arrivals"));

		expect(stoodIn(record, PARTS)).toEqual({ next: 0, kept: [] });
	});

	it("is not read where its name is a link to a file", () => {
		const { scratch, record } = landing();
		const elsewhere = join(folder(made, "elsewhere"), "laid.json");
		const said = { carry: CARRY, parts: PARTS, ...STOOD };
		writeFileSync(elsewhere, JSON.stringify(said));
		mkdirSync(join(scratch, "arrivals"));
		symlinkSync(elsewhere, join(scratch, "arrivals", record.name));

		expect(stoodIn(record, PARTS)).toEqual({ next: 0, kept: [] });
		expect(existsSync(elsewhere), "the file it led to").toBe(true);
	});

	it("is taken up from this machine's state, where a harness that kept it there wrote it and the scratch holds none", () => {
		const { scratch, record } = landing();
		const before = record.before ?? "";
		mkdirSync(dirname(before), { recursive: true });
		const said = { carry: CARRY, parts: PARTS, ...STOOD };
		writeFileSync(before, JSON.stringify(said));

		expect(stoodIn(record, PARTS)).toEqual(STOOD);

		// Written down again, it is the scratch's that is read from then on.
		const both = { ...STOOD, next: 2 };
		remember(record, PARTS, both);
		expect(stoodIn(record, PARTS)).toEqual(both);
		expect(readdirSync(join(scratch, "arrivals"))).toContain(record.name);
		rmSync(dirname(before), { recursive: true });
	});

	it("is nothing written or read where no record is kept", () => {
		const { scratch } = landing();

		remember(undefined, PARTS, STOOD);

		expect(existsSync(join(scratch, "arrivals")), "no folder").toBe(false);
		expect(stoodIn(undefined, PARTS)).toEqual({ next: 0, kept: [] });
	});
});
