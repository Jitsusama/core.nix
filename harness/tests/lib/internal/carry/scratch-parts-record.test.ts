/**
 * What a machine writes down of the parts of a scratch it laid: in
 * the scratch, beside its arrivals' records, where a laying run in
 * the agent fence can write. A fenced command of the hypha writes
 * the scratch too, so a folder or a name it made a link is refused
 * and what its record says of why a part stays is folded.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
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
	rememberedFor,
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
		["a session's name of two steps", "kestrel", "a/b"],
		["a session's name that holds an @", "kestrel", "a@osprey"],
		["no session's name", "kestrel", ""],
	])("is nowhere for %s", (_what, machine, session) => {
		expect(laidRecordOf("/s/QEST-1", machine, session)).toBeUndefined();
	});

	it("is nowhere, and nothing said, for parts whose done file names no carry", () => {
		const landing = { scratch: "/s/QEST-1", machine: "kestrel" };

		expect(rememberedFor({ ...landing, session: SESSION })).toBeUndefined();
	});

	it("is said to be nowhere, as a line a session reads, for a carry's parts under a name no file takes", () => {
		const landing = { scratch: "/s/QEST-1", session: SESSION, carry: CARRY };

		expect(rememberedFor({ ...landing, machine: "a/b" })).toBe(
			"this machine keeps how far a laying of parts came under the session's id and the name of the machine it left, and one of them is none a file's name may be made of, so the parts stay where they landed",
		);
		expect(rememberedFor({ ...landing, machine: "kestrel" })).toEqual({
			...laidRecordOf("/s/QEST-1", "kestrel", SESSION),
			carry: CARRY,
		});
	});
});

describe("what is remembered of a laying of parts", () => {
	it("is read back as it was written, beside the scratch's arrivals' records", () => {
		const { scratch, record } = landing();

		remember(record, PARTS, STOOD);

		expect(readdirSync(join(scratch, "arrivals"))).toContain(record.name);
		expect(stoodIn(record, PARTS)).toEqual(STOOD);
	});

	it("is not written, the one before it left to be read, where it would hold more than is read back", () => {
		const { record } = landing();
		remember(record, PARTS, STOOD);
		const long = { path: "bulk/kestrel/x", why: "y".repeat(9 * 1024 * 1024) };

		expect(() =>
			remember(record, PARTS, { ...STOOD, next: 2, kept: [long] }),
		).toThrow(
			/^its record would hold \d+ bytes, and no more than 8388608 are read back$/,
		);
		expect(stoodIn(record, PARTS)).toEqual(STOOD);
	});

	it("says on what it holds of why a part stays on one line, cut, its codes shown", () => {
		const { record } = landing();
		const why = `it stays\n\u001b[31mhere ${"z".repeat(600)}`;
		const kept = [{ path: "bulk/kestrel/one.tar", why, needed: false }];
		const stands = { ...STOOD.stands, stayed: [{ path: "labs/x", why }] };
		remember(record, PARTS, { next: 1, stands, kept });

		const stood = stoodIn(record, PARTS);

		const said = [...stood.kept, ...(stood.stands?.stayed ?? [])];
		expect(said.map((one) => one.path)).toEqual([
			"bulk/kestrel/one.tar",
			"labs/x",
		]);
		for (const one of said) {
			expect(one.why).toBe(`it stays [31mhere ${"z".repeat(462)}...`);
		}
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

	it("is written in place of its name made a link, the file that led to left as it was", () => {
		const { scratch, record } = landing();
		const elsewhere = join(folder(made, "elsewhere"), "laid.json");
		writeFileSync(elsewhere, "another's\n");
		mkdirSync(join(scratch, "arrivals"));
		symlinkSync(elsewhere, join(scratch, "arrivals", record.name));

		remember(record, PARTS, STOOD);

		expect(readFileSync(elsewhere, "utf8")).toBe("another's\n");
		expect(stoodIn(record, PARTS)).toEqual(STOOD);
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
	});

	it.each([
		["none", () => undefined],
		["no record of these parts", (scratch: string) => arrivalsIn(scratch)],
		[
			"another carry's",
			(scratch: string, record: Kept) => {
				arrivalsIn(scratch);
				remember({ ...record, carry: "another" }, PARTS, STOOD);
			},
		],
	])(
		"is taken up from this machine's state, where a harness that kept it there wrote it and the scratch holds %s",
		(_what, holds) => {
			const { scratch, record } = landing();
			const before = record.before ?? "";
			mkdirSync(dirname(before), { recursive: true });
			const said = { carry: CARRY, parts: PARTS, ...STOOD, next: 2 };
			writeFileSync(before, JSON.stringify(said));
			holds(scratch, record);

			try {
				expect(stoodIn(record, PARTS)).toEqual({ ...STOOD, next: 2 });

				// Written down again, it is the scratch's that is read from then on.
				remember(record, PARTS, STOOD);
				expect(stoodIn(record, PARTS)).toEqual(STOOD);
			} finally {
				rmSync(dirname(before), { recursive: true });
			}
		},
	);
});

type Kept = ReturnType<typeof landing>["record"];

/** Makes the folder an arrival wrote its record in before any part came. */
function arrivalsIn(scratch: string): void {
	mkdirSync(join(scratch, "arrivals"));
	writeFileSync(join(scratch, "arrivals", `${SESSION}.json`), "{}\n");
}
