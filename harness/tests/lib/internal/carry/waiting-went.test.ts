/**
 * What the machine a session left reads of the items its carry named:
 * the done file of its newest carry from here, where it hasn't come
 * back and no word says that carry failed, and of it only what the
 * session's presence can say where it lands.
 */

import { afterEach, describe, expect, it } from "vitest";
import { dropFailedCarries } from "../../../../lib/internal/carry/set-aside.ts";
import { waitingAlong } from "../../../../lib/internal/carry/waiting-along.ts";
import { waitingWent } from "../../../../lib/internal/carry/waiting-went.ts";
import { addWaiting, type WaitingItem } from "../../../../lib/mesh/waiting.ts";
import {
	arrived,
	asked,
	done,
	failed,
	LEFT,
	OTHER,
	QUEST,
	SESSION,
	saidHome,
	stampOf,
	writtenAt,
} from "./support/failed-carry.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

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

/** The done file a carry of the session from here wrote at `at`, naming `waiting`. */
function named(workspaces: string, at: number, waiting: unknown): string {
	return writtenAt(
		done(workspaces, at),
		at,
		JSON.stringify({
			session: SESSION,
			quest: QUEST,
			cwd: "~",
			trees: [],
			at: stampOf(at),
			waiting,
		}),
	);
}

const went = (workspaces: string) => waitingWent(asked(workspaces));

describe("what a carry from this machine named of what its session had waiting", () => {
	// Only the hypha the carry was for is loaded where the session
	// lands, so only its items are said by a presence there.
	it("is each item its done file names under the hypha it is of, and when it left", () => {
		const workspaces = folder(made, "workspaces");
		named(workspaces, LEFT, [toDo("first"), toDo("elsewhere", OTHER)]);

		const read = went(workspaces);

		expect(read?.at).toBe(LEFT);
		expect(read?.toDos.map((one) => [one.quest, one.id, one.said])).toEqual([
			[QUEST, "first", 7],
		]);
	});

	it("is the sixteen a presence says where it names more", () => {
		const workspaces = folder(made, "workspaces");
		const many = Array.from({ length: 20 }, (_, nth) => toDo(`item-${nth}`));
		named(workspaces, LEFT, many);

		expect(went(workspaces)?.toDos.map((one) => one.id)).toEqual(
			many.slice(0, 16).map((one) => one.id),
		);
	});

	// Written by a carry and not by hand, so the saying and the hypha
	// the sweep matches on are the ones a done file really holds.
	it("is what a carry wrote of the items its session owns", () => {
		const workspaces = folder(made, "workspaces");
		const waiting = folder(made, "waiting");
		const item = (quest: string): WaitingItem => ({
			id: "approve",
			title: "Approve the proofs",
			why: "Only the person can",
			minutes: 2,
			window: null,
			quest,
			ready: true,
			doneWhen: { by: "person" },
			owner: { session: SESSION, address: "A1" },
			said: 9,
		});
		addWaiting(waiting, item(QUEST));
		addWaiting(waiting, item(OTHER));
		named(workspaces, LEFT, waitingAlong(SESSION, QUEST, waiting));

		expect(
			went(workspaces)?.toDos.map((one) => [one.quest, one.id, one.said]),
		).toEqual([[QUEST, "approve", 9]]);
	});

	it("is none where its done file names none, or what it names reads as no to-do", () => {
		const workspaces = folder(made, "workspaces");
		named(workspaces, LEFT, undefined);
		expect(went(workspaces)?.toDos).toEqual([]);

		named(workspaces, LEFT, ["no item at all", { ...toDo("x"), title: "" }]);
		expect(went(workspaces)?.toDos).toEqual([]);
	});

	it("is nothing for a session never carried from here", () => {
		expect(went(folder(made, "workspaces"))).toBeUndefined();
	});

	// Come back, what it raised is its own here again, and the done
	// file of the carry that took it away says nothing of it now.
	it("is nothing once an arrival here since brought it back", () => {
		const workspaces = folder(made, "workspaces");
		named(workspaces, LEFT, [toDo("first")]);
		arrived(workspaces, LEFT + 60_000);

		expect(went(workspaces)).toBeUndefined();
	});

	// A carry that failed leaves its session here with what it raised.
	it("is nothing where the word beside its done file says its carry failed", () => {
		const workspaces = folder(made, "workspaces");
		named(workspaces, LEFT, [toDo("first")]);
		failed(workspaces, LEFT);

		expect(went(workspaces)).toBeUndefined();
	});

	// A start here set the done file aside on the word that its carry
	// failed, and a machine then said home that the carry arrived: the
	// session is away, and what a file set aside names is let go by
	// nothing.
	it("names none of a done file a start here set aside, though its carry then went", () => {
		const workspaces = folder(made, "workspaces");
		named(workspaces, LEFT, [toDo("first")]);
		failed(workspaces, LEFT);
		dropFailedCarries(asked(workspaces));
		saidHome(workspaces, LEFT + 90_000, { arriving: true });

		expect(went(workspaces)).toEqual({ at: LEFT, toDos: [] });
	});
});
