/**
 * A carry's done file says how long each step before its writing took,
 * a session's and a quest's own alike, and a done file that says none
 * reads as it did before.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	carryAway,
	carryQuestTrees,
} from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import {
	type Reading,
	stopwatch,
} from "../../../../lib/internal/carry/timings.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261217-TIMED1";

/** A home with a clone of a fresh origin at `~/src/app`. */
async function homeWithTree() {
	const home = folder(made, "home");
	const tree = await cloneAt(await bareOrigin(made), join(home, "src", "app"));
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { home, tree, into };
}

/** A clock that reads ten milliseconds on each time it is read. */
function ticking(): Reading {
	let now = 0;
	return {
		now: () => {
			now += 10;
			return now;
		},
	};
}

/** The done file at `file`, as its bytes say it. */
const written = (file: string): Record<string, unknown> =>
	JSON.parse(readFileSync(file, "utf8"));

describe("the time a carry's done file says its steps took", () => {
	it("is each step's before the file's writing, in a quest's own too", async () => {
		const { home, tree, into } = await homeWithTree();
		await git(tree, "checkout", "-q", "-b", "topic");
		await commit(tree, "work.txt", "unpushed\n");
		const sessionFile = join(folder(made, "sessions"), "2026-12-17_s-t.jsonl");
		writeFileSync(sessionFile, '{"type":"session","id":"s-t"}\n');

		const carried = await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-t", cwd: tree, file: sessionFile },
			trees: [tree],
			watch: stopwatch(ticking()),
		});
		const own = await carryQuestTrees(
			exec,
			[tree],
			join(folder(made, "scratch"), QUEST, "handover", "kestrel"),
			home,
			QUEST,
			undefined,
			stopwatch(ticking()),
		);

		expect(written(carried.file).timed).toEqual({
			handover: {
				ms: 30,
				steps: [
					{ step: "session", ms: 10 },
					{ step: "tree", ms: 10 },
				],
			},
		});
		expect(written(own.file ?? "-").timed).toEqual({
			handover: { ms: 20, steps: [{ step: "tree", ms: 10 }] },
		});
	});

	it("is not what a done file is read by: one that says none, or what is none, reads as before", async () => {
		const { home, tree, into } = await homeWithTree();
		const carried = await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-untimed", cwd: tree },
			trees: [],
		});

		const { timed: _timed, ...older } = written(carried.file);
		writeFileSync(carried.file, JSON.stringify(older));
		expect(readHandover(carried.file)).toMatchObject({ session: "s-untimed" });
		writeFileSync(carried.file, JSON.stringify({ ...older, timed: 12 }));
		expect(readHandover(carried.file)).toMatchObject({ session: "s-untimed" });
	});
});
