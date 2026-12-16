/**
 * The asks a session holds and says no more, as they are said on the
 * bus: each by the id its want went by and the count of its raising,
 * the two a reader of presences knows an ask by, and nothing else.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	type HeldAsksSaid,
	heldAsksFrom,
	heldWant,
	MOST_HELD_ASKS,
	onHeldAsks,
	onHeldAsksDue,
	raiseHeldAsks,
	sayHeldAsks,
} from "../../../../lib/internal/session/held-asks.ts";
import { wantId } from "../../../../lib/internal/session/wants.ts";

const since = "2026-12-16T10:41:05.000Z";
const want = wantId("approval", since);

describe("the asks a session holds and says no more", () => {
	it("are heard as they were said, each session's under its own name", () => {
		const bus = createEventBus();
		const heard: HeldAsksSaid[] = [];
		onHeldAsks(bus, (said) => heard.push(said));

		sayHeldAsks(bus, "s-1", [{ want, raised: 7 }]);
		sayHeldAsks(bus, "s-2", []);

		expect(heard).toEqual([
			{ session: "s-1", held: [{ want, raised: 7 }] },
			{ session: "s-2", held: [] },
		]);
	});

	it("are heard from nothing that names no session or no list", () => {
		const bus = createEventBus();
		const heard: HeldAsksSaid[] = [];
		onHeldAsks(bus, (said) => heard.push(said));

		bus.emit("session:held-asks:v1", { held: [] });
		bus.emit("session:held-asks:v1", { session: "s-1" });
		bus.emit("session:held-asks:v1", "s-1");

		expect(heard).toEqual([]);
	});

	it("name an approval by the id its want says, however its start was written", () => {
		expect(heldWant("2026-12-16T05:41:05-05:00")).toBe(want);
		expect(heldWant(since)).toBe(want);
		expect(heldWant("yesterday")).toBeUndefined();
	});

	it("are read as no more than a presence may name, each once", () => {
		const many = Array.from({ length: MOST_HELD_ASKS + 5 }, (_, at) => ({
			want,
			raised: at + 1,
		}));

		expect(heldAsksFrom([...many, ...many])).toEqual(
			many.slice(0, MOST_HELD_ASKS),
		);
		expect(heldAsksFrom("approval")).toEqual([]);
	});

	it("are asked for by the session an answer is about to reach", () => {
		const bus = createEventBus();
		const due: string[] = [];
		onHeldAsksDue(bus, (session) => due.push(session));

		raiseHeldAsks(bus, "s-1");
		bus.emit("session:held-asks-due:v1", {});

		expect(due).toEqual(["s-1"]);
	});
});
