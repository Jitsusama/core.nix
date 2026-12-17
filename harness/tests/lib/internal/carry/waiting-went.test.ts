/**
 * What the machine a session left reads of the items its carry named:
 * the done file of its newest carry from here, where it hasn't come
 * back and no word says that carry failed.
 */

import { mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { waitingWent } from "../../../../lib/internal/carry/waiting-went.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "01a19111-went";
const QUEST = "QEST-20261107-CARRY4";
const OTHER = "QEST-20261201-OTHER1";
const HERE = "kestrel";
const LEFT = Date.parse("2026-12-07T07:00:00.000Z");
const NOW = LEFT + 10 * 60_000;

/** A to-do as a done file names one. */
const toDo = (id: string, quest = QUEST) => ({
	quest,
	id,
	title: `Approve ${id}`,
	minutes: 2,
	ready: true,
	said: 7,
	done: "person",
});

/** A file at `path` last written at `at`, saying `said`. */
function writtenAt(path: string, at: number, said: unknown): string {
	mkdirSync(join(path, ".."), { recursive: true });
	writeFileSync(path, JSON.stringify(said));
	utimesSync(path, at / 1000, at / 1000);
	return path;
}

/** The done file a carry of the session from here wrote at `at`, naming `waiting`. */
function done(workspaces: string, at: number, waiting: unknown): string {
	return writtenAt(
		join(workspaces, QUEST, "handover", HERE, `${SESSION}.done.json`),
		at,
		{ session: SESSION, quest: QUEST, cwd: "~", trees: [], waiting },
	);
}

const went = (workspaces: string) =>
	waitingWent({ workspaces, session: SESSION, here: HERE, now: NOW });

describe("what a carry from this machine named of what its session had waiting", () => {
	it("is each item its done file names, under whichever hypha, and when it left", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT, [toDo("first"), toDo("elsewhere", OTHER)]);

		const read = went(workspaces);

		expect(read?.at).toBe(LEFT);
		expect(read?.toDos.map((one) => [one.quest, one.id, one.said])).toEqual([
			[QUEST, "first", 7],
			[OTHER, "elsewhere", 7],
		]);
	});

	it("is none where its done file names none, or what it names reads as no to-do", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT, undefined);
		expect(went(workspaces)?.toDos).toEqual([]);

		done(workspaces, LEFT, ["no item at all", { ...toDo("x"), title: "" }]);
		expect(went(workspaces)?.toDos).toEqual([]);
	});

	it("is nothing for a session never carried from here", () => {
		expect(went(folder(made, "workspaces"))).toBeUndefined();
	});

	// Come back, what it raised is its own here again, and the done
	// file of the carry that took it away says nothing of it now.
	it("is nothing once an arrival here since brought it back", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT, [toDo("first")]);
		writtenAt(
			join(workspaces, QUEST, "arrivals", `${SESSION}.json`),
			LEFT + 60_000,
			{ whole: true },
		);

		expect(went(workspaces)).toBeUndefined();
	});
});
