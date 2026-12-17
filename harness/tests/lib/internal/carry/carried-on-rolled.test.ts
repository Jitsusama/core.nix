/**
 * A session that arrived on a rolled log, carried on by a carry that
 * rolls nothing, as one no pi runs is: it leaves with the whole log
 * that came with it, and lands on a third machine with its record
 * naming where that log is laid there.
 */

import { appendFileSync, readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import {
	PARENT,
	parentNamedIn,
} from "../../../../lib/internal/carry/log-rolled.ts";
import {
	layParent,
	parentPlaceOf,
} from "../../../../lib/internal/carry/parent-laid.ts";
import { placeSession } from "../../../../lib/internal/carry/place-session.ts";
import { sessionFolderOf } from "../../../../lib/internal/quest/reopening/carried.ts";
import { arrivals, QUEST, SESSION } from "./support/arriving.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { line, linesIn, RECORD_ID, rolledOf } from "./support/rolling.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

const LOG = `2026-11-07_${SESSION}.jsonl`;

/** The lines of the log at `file`. */
const linesOf = (file: string) =>
	readFileSync(file, "utf8").trimEnd().split("\n");

describe("a session that arrived on a rolled log, carried on with no roll", () => {
	it("leaves with the whole log that came, and lands with its record naming where that is laid", async () => {
		const { from } = await carried(undefined, {
			rolls: { past: 0, roll: (parent) => rolledOf(parent, ["b"]) },
		});
		const home = folder(made, "second");
		const { store } = await arriveAt(home, from, undefined, []);
		const cwd = realpathSync(join(home, "src", "app"));
		const placed = join(sessionFolderOf(store, cwd), LOG);
		// A turn taken where it landed, after the record of its roll.
		appendFileSync(placed, `${line("c", RECORD_ID)}\n`);
		const onward = join(folder(made, "onward"), QUEST, "handover", "osprey");

		await carryAway({
			exec,
			into: onward,
			home,
			quest: QUEST,
			session: { id: SESSION, cwd, file: placed },
			trees: [],
		});

		const handover = readHandover(doneFileOf(onward, SESSION));
		expect(handover?.sessionFile, "the log, as it is").toBe(LOG);
		const parent = handover && parentNamedIn(handover);
		expect(parent?.file).toBe(`${LOG}${PARENT}.gz`);
		expect(
			linesIn(join(onward, `${LOG}${PARENT}.gz`)),
			"the whole log, as it was laid where the session stood",
		).toEqual(linesOf(parentPlaceOf(placed)));

		const third = folder(made, "third-store");
		const landed = await placeSession(
			SESSION,
			join(onward, LOG),
			cwd,
			{ sessions: third, scratch: folder(made, "third-scratch") },
			undefined,
			true,
		);

		const [, kept, record, since] = linesOf(landed ?? "");
		expect(JSON.parse(record ?? "").data.parentSession).toBe(
			parentPlaceOf(landed ?? ""),
		);
		expect([kept, since], "every other line as it left").toEqual([
			linesOf(placed)[1],
			line("c", RECORD_ID),
		]);
		expect(
			await layParent(onward, SESSION, {
				...(parent ?? { file: "", bytes: 0, sha256: "" }),
				place: parentPlaceOf(landed ?? ""),
			}),
		).toEqual({ laid: true });
		expect(linesOf(parentPlaceOf(landed ?? ""))).toEqual(
			linesOf(parentPlaceOf(placed)),
		);
	});
});
