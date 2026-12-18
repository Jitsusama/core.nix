/**
 * The sign that a living session's folder was set aside as one no
 * record spoke for: kept at the giving back, said by every pass
 * while the folder stands again, and never written over where the
 * file that keeps it doesn't read.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Missed,
	missedKept,
	missedLines,
} from "../../../../lib/internal/room/lane-missed.ts";

describe("a folder set aside as one no record spoke for, asked back", () => {
	let root: string;
	let file: string;
	const row = (folder: string, asker: string): Missed => ({
		folder,
		asker,
		movedAt: "2026-12-18T12:00:00.000Z",
		backAt: "2026-12-19T09:00:00.000Z",
	});
	const line = (one: Missed): string =>
		`session folders: ${one.folder} was set aside on ${one.movedAt} as a folder no record spoke for, and session ${one.asker} asked for it back on ${one.backAt}: a living session's folder was set aside, which whoever keeps the rule that set it aside is owed word of`;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "lane-missed-"));
		file = join(root, "state", "missed.json");
	});

	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	it("is said in a line of its own while the folder stands, and in none once it has gone", () => {
		const one = row(join(root, "stands"), "asker-one");
		mkdirSync(one.folder);

		expect(missedKept(file, one)).toBeUndefined();

		expect(missedLines(file)).toEqual([line(one)]);
		rmSync(one.folder, { recursive: true });
		expect(missedLines(file)).toEqual([]);
	});

	it("is kept after the rows already there", () => {
		const first = row(join(root, "first"), "asker-one");
		const second = row(join(root, "second"), "asker-two");
		mkdirSync(first.folder);
		mkdirSync(second.folder);

		missedKept(file, first);
		missedKept(file, second);

		expect(missedLines(file)).toEqual([line(first), line(second)]);
	});

	it("says no line where no file is there", () => {
		expect(missedLines(file)).toEqual([]);
	});

	it.each([
		["is no JSON", "{ not json", /^.*JSON.*$/],
		[
			"holds no list",
			JSON.stringify({ folder: "/room/trees/a" }),
			/^it holds no list of rows$/,
		],
		[
			"holds a row that isn't whole",
			JSON.stringify([{ folder: "/room/trees/a", asker: 7 }]),
			/^a row of it names no folder, asker or time$/,
		],
	])(
		"says one line of the file, and leaves it as it is at a giving back, where it %s: written anew it would forget every sign it held",
		(_, held, why) => {
			mkdirSync(join(root, "state"));
			writeFileSync(file, held);
			const one = row(join(root, "stands"), "asker-one");
			mkdirSync(one.folder);

			const unkept = missedKept(file, one);
			const lines = missedLines(file);

			const said =
				/^\S+missed\.json, which keeps such folders, doesn't read \((.+)\) and is left as it is$/.exec(
					unkept ?? "",
				);
			expect(said?.[1]).toMatch(why);
			expect(readFileSync(file, "utf8")).toBe(held);
			expect(lines).toHaveLength(1);
			expect(lines[0]).toMatch(
				/^session folders: \S+missed\.json, which keeps each folder set aside as one no record spoke for that a living session asked back, doesn't read \(.+\), so none of them is said: mending or removing it lifts this$/,
			);
		},
	);

	it("answers why where the row can't be written", () => {
		writeFileSync(join(root, "state"), "a file where its folder would be");

		expect(missedKept(file, row(root, "asker-one"))).toEqual(
			expect.any(String),
		);
	});
});
