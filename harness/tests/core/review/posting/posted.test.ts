/**
 * Where the records of what was posted lie: what this machine wrote
 * for another machine is kept in a folder of its own, so that an act
 * can be let write that folder and nothing else of review's state.
 */

import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	postedFile,
	postedForMachinesFile,
	recordedIn,
	writtenForMachinesFile,
} from "../../../../lib/core/review/posting/posted.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";

const FOR_MACHINES = join(stateDir("review"), "for-machines");

beforeEach(() => rmSync(FOR_MACHINES, { recursive: true, force: true }));

describe("what this machine wrote for another", () => {
	it("keeps the reviews it posted in a folder of their own", () => {
		expect(postedForMachinesFile()).toBe(join(FOR_MACHINES, "posted.jsonl"));
	});

	it("keeps what else it wrote beside them", () => {
		expect(writtenForMachinesFile()).toBe(join(FOR_MACHINES, "written.jsonl"));
	});

	it("leaves the record a session's own post is held by outside it", () => {
		expect(dirname(postedFile())).toBe(stateDir("review"));
	});

	it("makes the folder where a line is written and it is absent", () => {
		recordedIn(writtenForMachinesFile())({ ended: 0, page: "a page" });

		expect(existsSync(FOR_MACHINES), "the folder is made").toBe(true);
		expect(readdirSync(FOR_MACHINES), "and holds the record alone").toEqual([
			"written.jsonl",
		]);
		expect(
			readFileSync(writtenForMachinesFile(), "utf8"),
			"with the line in it",
		).toBe('{"ended":0,"page":"a page"}\n');
	});
});
