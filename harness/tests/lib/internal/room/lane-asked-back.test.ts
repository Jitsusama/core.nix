/**
 * The file of who asked for which folder back: a row added for a
 * session that asks, and a row dropped only once its folder, one of
 * a session's shape right in the room's trees, lies neither there
 * nor where a pass moves one; a file that doesn't read left as it
 * is.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	askedBackAt,
	askedBackKept,
	rowsSaid,
	staleRowsDropped,
} from "../../../../lib/internal/room/lane-asked-back.ts";
import { folder, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const ASKER = "01a25d87-c885-7bb6-b577-9c3e92a86aed";

/** A room's trees, the two places a pass moves a folder to, and the file beside its list. */
function room() {
	const root = folder(made, "room");
	const trees = join(root, "trees");
	const places = [
		join(trees, ".pi-work", ".lanes-aside"),
		join(trees, ".pi-work", ".lanes-ended"),
	];
	for (const place of [trees, ...places]) mkdirSync(place, { recursive: true });
	const backAt = join(root, "sweep-lanes-back.json");
	const stood = (name: string) => join(trees, name);
	return { trees, places, backAt, stood };
}

/** The folders the file at `path` keeps a row for, in order; it throws where the file doesn't read. */
function rowsAt(path: string): string[] {
	const asked = askedBackAt(path);
	if (typeof asked === "string") throw new Error(asked);
	return [...asked.keys()];
}

const GONE = "abc123-1205082752-3b885b54";
const STANDS = "abc123-1210011829-92a86aed";
const ASIDE = "abc123-1211152639-ed0e2a44";
const ENDED = "abc123-1204223130-b3f878c9";

describe("the rows of who asked a folder back", () => {
	it("keep each session that asked, in the order they asked, beside the rows of other folders", () => {
		const at = room();

		askedBackKept(at.backAt, at.stood(GONE), ASKER);
		askedBackKept(at.backAt, at.stood(STANDS), ASKER);
		askedBackKept(at.backAt, at.stood(GONE), "another");
		askedBackKept(at.backAt, at.stood(GONE), ASKER);

		expect(askedBackAt(at.backAt)).toEqual(
			new Map([
				[at.stood(GONE), [ASKER, "another"]],
				[at.stood(STANDS), [ASKER]],
			]),
		);
	});

	it("are dropped once their folder lies nowhere, and kept while it stands in the trees, set aside or moved before its capture", () => {
		const at = room();
		mkdirSync(at.stood(STANDS));
		mkdirSync(join(at.places[0] ?? "", ASIDE));
		mkdirSync(join(at.places[1] ?? "", ENDED));
		for (const name of [GONE, STANDS, ASIDE, ENDED]) {
			askedBackKept(at.backAt, at.stood(name), ASKER);
		}

		const rows = staleRowsDropped(at.backAt, at.trees, at.places);

		expect(rows).toEqual({ dropped: [at.stood(GONE)] });
		expect(rowsAt(at.backAt)).toEqual([
			at.stood(STANDS),
			at.stood(ASIDE),
			at.stood(ENDED),
		]);
		expect(rowsSaid(rows)).toBe(
			`1 rows dropped of who asked back a folder that lies nowhere now: ${at.stood(GONE)}`,
		);
	});

	it("are kept where they name no folder a giving back would: one of no session's shape, or outside the room's trees", () => {
		const at = room();
		const rows = {
			[at.stood("a-persons-own")]: [ASKER],
			[join(at.trees, "deeper", GONE)]: [ASKER],
			[`/elsewhere/${GONE}`]: [ASKER],
		};
		const text = `${JSON.stringify(rows)}\n`;
		writeFileSync(at.backAt, text);

		expect(staleRowsDropped(at.backAt, at.trees, at.places)).toEqual({
			dropped: [],
		});
		expect(readFileSync(at.backAt, "utf8")).toBe(text);
	});

	it("leave a file that doesn't read as it is, said with why", () => {
		const at = room();
		writeFileSync(at.backAt, "{not whole");

		const rows = staleRowsDropped(at.backAt, at.trees, at.places);

		expect(rows.dropped).toEqual([]);
		expect(rows.why).toContain("doesn't read");
		expect(readFileSync(at.backAt, "utf8")).toBe("{not whole");
		expect(rowsSaid(rows)).toContain(
			"0 rows dropped of who asked back a folder that lies nowhere now, none dropped since the file of who asked",
		);
	});

	it("write nothing where no file is there, or no row is dropped", () => {
		const at = room();

		expect(staleRowsDropped(at.backAt, at.trees, at.places)).toEqual({
			dropped: [],
		});
		expect(askedBackAt(at.backAt)).toEqual(new Map());
		expect(() => readFileSync(at.backAt)).toThrow("ENOENT");
	});
});
