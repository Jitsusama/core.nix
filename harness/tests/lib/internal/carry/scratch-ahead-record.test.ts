/**
 * Where a machine keeps what it knows of a session's passes ahead:
 * in the scratch, beside its arrivals' records, where the run in
 * the agent fence a node packs and lays a pass by can write. A
 * fenced command of the hypha writes the scratch too, so a folder
 * or a name it made a link is refused.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	aheadForgotten,
	aheadHeld,
	aheadKeep,
	aheadKnown,
	aheadRead,
	aheadRecordOf,
	NO_RECORD,
} from "../../../../lib/internal/carry/scratch-ahead-record.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-ahead";
const QUEST = "QEST-20261218-KEPT";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch of its own, and the record of which pass stands in it. */
function landing() {
	const scratch = join(folder(made, "kept"), QUEST);
	mkdirSync(scratch);
	const record = aheadRecordOf(scratch, "skiff", SESSION, "ahead-stands");
	if (record === undefined) throw new Error("no record is kept");
	const records = join(scratch, "arrivals");
	return { scratch, record, records, file: join(records, record.name) };
}

/** A folder of its own, and `scratch`'s records' folder made a link to it. */
function linkedAway(scratch: string): string {
	const elsewhere = folder(made, "elsewhere");
	rmSync(join(scratch, "arrivals"), { recursive: true, force: true });
	symlinkSync(elsewhere, join(scratch, "arrivals"));
	return elsewhere;
}

describe("where a session's passes are remembered", () => {
	it("is in the scratch, under the session's name, the other machine's and what it says", () => {
		expect(aheadRecordOf("/s/QEST-1", "skiff", SESSION, "ahead-sent")).toEqual({
			scratch: "/s/QEST-1",
			name: `${SESSION}@skiff.ahead-sent.json`,
		});
	});

	it.each([
		["a machine's name that leads elsewhere", "../osprey", SESSION],
		["a machine's name of two steps", "a/b", SESSION],
		["a session's name that leads elsewhere", "skiff", "../x"],
		["a session's name that holds an @", "skiff", "a@osprey"],
		["no session's name", "skiff", ""],
	])(
		"is nowhere for %s, and nothing is kept or held there",
		(_what, machine, session) => {
			const record = aheadRecordOf("/s/QEST-1", machine, session, "ahead-sent");

			expect(record).toBeUndefined();
			expect(aheadRead(record, 64)).toBeUndefined();
			expect(aheadKnown(record), "none is known").toBe(false);
			expect(aheadForgotten(record), "none is taken away").toBe(false);
			expect(() => aheadKeep(record, "{}\n", "this pass")).toThrow(NO_RECORD);
			expect(() => aheadHeld(record)).toThrow(NO_RECORD);
		},
	);
});

describe("what is remembered of a session's passes", () => {
	it("is read back as it was kept, from beside the scratch's arrivals' records", () => {
		const { record, file } = landing();
		const before = aheadKnown(record);

		aheadKeep(record, '{"pass":2}\n', "this pass");

		expect(before, "none before it is kept").toBe(false);
		expect(readFileSync(file, "utf8")).toBe('{"pass":2}\n');
		expect(aheadRead(record, 64)).toBe('{"pass":2}\n');
		expect(aheadKnown(record), "known once it is kept").toBe(true);
	});

	it("is none where no scratch stands yet, and makes none to say so", () => {
		const scratch = join(folder(made, "kept"), QUEST);
		const record = aheadRecordOf(scratch, "skiff", SESSION, "ahead-stands");

		expect(aheadRead(record, 64)).toBeUndefined();
		expect(aheadForgotten(record), "none is taken away").toBe(false);
		expect(readdirSync(join(scratch, ".."))).toEqual([]);
	});

	it("is taken away once, and none after", () => {
		const { record, records } = landing();
		aheadKeep(record, "{}\n", "this pass");

		const first = aheadForgotten(record);
		const again = aheadForgotten(record);

		expect([first, again]).toEqual([true, false]);
		expect(readdirSync(records)).not.toContain(record.name);
	});

	it("is none where its name was made a link, and what the link leads to stays", () => {
		const { record, records, file } = landing();
		mkdirSync(records);
		const other = join(folder(made, "elsewhere"), "other.json");
		writeFileSync(other, '{"pass":9}\n');
		symlinkSync(other, file);

		expect(aheadRead(record, 64)).toBeUndefined();
		expect(aheadKnown(record), "a link is no record").toBe(false);
		expect(aheadForgotten(record), "a link isn't taken away").toBe(false);
		expect(readFileSync(other, "utf8")).toBe('{"pass":9}\n');
	});

	it("is neither read, kept, taken away nor held through a folder made a link", () => {
		const { scratch, record } = landing();
		aheadKeep(record, "{}\n", "this pass");
		const elsewhere = linkedAway(scratch);
		writeFileSync(join(elsewhere, record.name), '{"pass":9}\n');

		expect(aheadRead(record, 64)).toBeUndefined();
		expect(aheadForgotten(record), "none is taken away there").toBe(false);
		expect(() => aheadKeep(record, "{}\n", "this pass")).toThrow(
			/is a link or no folder, so this pass isn't recorded through it/,
		);
		expect(() => aheadHeld(record)).toThrow(
			/is a link or no folder, so nothing of a session's passes is kept through it/,
		);
		expect(readdirSync(elsewhere), "nothing made or taken there").toEqual([
			record.name,
		]);
		expect(readFileSync(join(elsewhere, record.name), "utf8")).toBe(
			'{"pass":9}\n',
		);
	});
});

describe("the hold on a session's passes", () => {
	it("lies beside the record it guards, in the scratch, and keeps a second out until it is let go", () => {
		const { record, records } = landing();

		const letGo = aheadHeld(record);
		const second = aheadHeld(record);
		const held = readdirSync(records);
		letGo?.();
		const third = aheadHeld(record);
		third?.();

		expect(letGo, "the first holds it").toBeTypeOf("function");
		expect(second, "a second is kept out").toBeUndefined();
		expect(held).toEqual([`${record.name}.held`]);
		expect(third, "held again once let go").toBeTypeOf("function");
		expect(readdirSync(records)).toEqual([]);
	});
});
