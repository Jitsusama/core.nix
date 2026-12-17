/**
 * The to-dos sessions have waiting on the person, read from the node's
 * list of its sessions: each once, with whose it is and since when,
 * and none a session says no longer.
 */
import { describe, expect, it } from "vitest";
import { toDosListed } from "../../../lib/mesh/person-to-dos.ts";
import {
	SKIFF_QUEST as QUEST,
	saidToDo as toDo,
} from "./support/said-to-do.ts";

/** A session's record as the node lists it, saying `toDos`. */
function session(
	toDos: readonly unknown[] = [toDo()],
	over: Record<string, unknown> = {},
	presence: Record<string, unknown> = {},
): Record<string, unknown> {
	return {
		id: "s-skiff",
		address: "SKIFF1",
		machine: "skiff",
		state: "idle",
		presence: { quest: QUEST, toDos, ...presence },
		...over,
	};
}

/** The node's answer listing `sessions`. */
function listing(...sessions: unknown[]): string {
	return JSON.stringify({ Ok: { Sessions: sessions } });
}

describe("the to-dos the node's sessions say", () => {
	it("lists one said on another machine with what, whose and its own since", () => {
		const listed = toDosListed(listing(session()));

		expect(listed).toEqual([
			{
				key: `${QUEST}:sign-in`,
				saidBy: "SKIFF1",
				saidOn: "skiff",
				since: "2026-12-10T09:00:00.000Z",
				toDo: toDo(),
			},
		]);
	});

	it("lists none a session says no longer, or names as held no longer", () => {
		const settled = session([]);
		const taken = session([toDo()], {}, { toDosHeld: [] });
		const held = session([toDo()], {}, { toDosHeld: [`${QUEST}:sign-in`] });

		expect(toDosListed(listing(settled))).toEqual([]);
		expect(toDosListed(listing(taken))).toEqual([]);
		expect(toDosListed(listing(held))).toHaveLength(1);
	});

	it("lists none of a session that ended, or of a quest it has not loaded", () => {
		const ended = session([toDo()], { state: "ended" });
		const other = session([toDo({ quest: "QEST-20261210-OTHER1" })]);

		expect(toDosListed(listing(ended, other))).toEqual([]);
	});

	it("lists a key two sessions say once, as the first says it", () => {
		const again = session([toDo({ title: "Another's words" })], {
			address: "TERN22",
			machine: "tern",
		});

		const listed = toDosListed(listing(session(), again));

		expect(listed?.map((one) => [one.saidBy, one.toDo.title])).toEqual([
			["SKIFF1", "Sign in to the registry"],
		]);
	});

	it("lists those ready first, then the longest raised first", () => {
		const listed = toDosListed(
			listing(
				session([
					toDo({ id: "later", ready: false, readyBy: "signal:boot" }),
					toDo({ id: "newer", raisedAt: "2026-12-12T09:00:00.000Z" }),
					toDo({ id: "older", raisedAt: "2026-12-11T09:00:00.000Z" }),
					{ ...toDo({ id: "undated" }), raisedAt: undefined },
				]),
			),
		);

		expect(listed?.map((one) => one.toDo.id)).toEqual([
			"older",
			"newer",
			"undated",
			"later",
		]);
	});

	it("passes over a session that names no address, and a to-do out of shape", () => {
		const nameless = session([toDo()], { address: "no address at all" });
		const shapeless = session([{ quest: QUEST, id: "untitled" }]);

		expect(toDosListed(listing(nameless, shapeless))).toEqual([]);
	});

	it("answers nothing for what is no list of the node's sessions", () => {
		for (const unread of ["not json", '{"Err":"no node"}', "[]"]) {
			expect(toDosListed(unread), unread).toBeUndefined();
		}
	});

	it("lists none where the node printed nothing, as a listing with no line", () => {
		expect(toDosListed("")).toEqual([]);
		expect(toDosListed("\n")).toEqual([]);
	});
});
