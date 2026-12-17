import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { readQueue } from "../../../../lib/internal/priority/folder.ts";
import {
	NOTHING_BESIDE,
	outcomesIn,
} from "../../../../lib/internal/priority/outcome.ts";
import {
	WALK,
	WALK_TO_BE,
	withKindRead,
} from "../../../../lib/internal/priority/walk-kind.ts";
import { dir, freshFolderEachTest } from "./queue-folder.ts";

freshFolderEachTest();

describe("the word a walk is queued under", () => {
	it("is two words, so a record can change from one to the other", () => {
		expect(WALK_TO_BE).not.toBe(WALK);
	});

	it("reads the word to be as the kind every reader here holds", () => {
		expect(withKindRead({ kind: WALK_TO_BE, id: "a" })).toEqual({
			kind: WALK,
			id: "a",
		});
	});

	it("leaves another kind, and a record that says none, as they are", () => {
		const build = { kind: "build", id: "b" };
		const bare: { kind?: string; id: string } = { id: "c" };

		expect(withKindRead(build)).toBe(build);
		expect(withKindRead(bare)).toBe(bare);
	});

	it("reads a queue a later harness kept with its walks as walks", () => {
		mkdirSync(dir, { recursive: true });
		writeFileSync(
			join(dir, "queue.json"),
			JSON.stringify({
				v: 1,
				jobs: [
					{ id: "push", kind: WALK_TO_BE },
					{ id: "made", kind: "build" },
				],
			}),
		);

		const kinds = readQueue(dir, Date.now())?.jobs.map(({ kind }) => kind);

		expect(kinds).toEqual([WALK, "build"]);
	});

	it("reads how a walk ended, written under the word to be, as a walk's", () => {
		mkdirSync(dir, { recursive: true });
		const file = join(dir, "outcomes.jsonl");
		const ended = { v: 1, id: "push", beside: NOTHING_BESIDE };
		writeFileSync(
			file,
			[
				JSON.stringify({ ...ended, kind: WALK_TO_BE }),
				JSON.stringify({ ...ended, id: "made", kind: "build" }),
				"",
			].join("\n"),
		);

		expect(outcomesIn(file).map(({ kind }) => kind)).toEqual([WALK, "build"]);
	});
});
