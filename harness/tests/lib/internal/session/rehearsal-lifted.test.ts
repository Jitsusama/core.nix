/**
 * A rehearsal whose person typed a line in its window is one no
 * longer: nothing reads it as a rehearsal from then, whatever its
 * node said of its start.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	reachesNoPerson,
	rehearsalHere,
	rehearsalLifted,
	rehearsalLiftedAs,
	rehearsed,
	unreachedRefusal,
} from "../../../../lib/internal/session/rehearsal.ts";
import {
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" };

/** Have the node say this session was started as a rehearsal. */
const started = () => learnRehearsal(ROOM, async () => true);

beforeEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

afterEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

describe("a rehearsal whose word is lifted", () => {
	it("is a rehearsal until then, and none from then", async () => {
		await started();
		expect(rehearsalHere(), "as its node said").toBe(true);
		expect(rehearsalLifted(), "nothing lifted yet").toBe(false);

		rehearsalLiftedAs(true);

		expect(rehearsalHere(), "from the lift on").toBe(false);
		expect(rehearsalLifted(), "started as one, and lifted").toBe(true);
	});

	// The lift wins over the node, whichever comes first: a line typed
	// before the node answered lifts the word it then says.
	it("is none where its node says so only after the lift", async () => {
		rehearsalLiftedAs(true);

		await started();

		expect(rehearsalHere(), "the lift wins").toBe(false);
		expect(rehearsalLifted(), "started as one, and lifted").toBe(true);
	});

	it("is a rehearsal again on a log that says no lift", async () => {
		await started();
		rehearsalLiftedAs(true);

		rehearsalLiftedAs(false);

		expect(rehearsalHere(), "another log, the node's word").toBe(true);
	});

	it("says no lift of a session that was never a rehearsal", () => {
		rehearsalLiftedAs(true);

		expect(rehearsalLifted(), "its node said nothing of one").toBe(false);
	});

	it("says no lift of a start with no person, which is that and nothing more", async () => {
		await started();
		await learnNoPerson(ROOM, async () => true);

		rehearsalLiftedAs(true);

		expect(rehearsalLifted(), "never a rehearsal").toBe(false);
		expect(reachesNoPerson(), "a start with no person still").toBe(true);
	});

	it("is forgotten with the node's word, for a test", async () => {
		await started();
		rehearsalLiftedAs(true);

		forgetRehearsal();
		await started();

		expect(rehearsalHere(), "a rehearsal again").toBe(true);
	});
});

describe("what a rehearsal is refused, once its word is lifted", () => {
	it("refuses no road to the person that it refused before", async () => {
		await started();
		expect(unreachedRefusal("showing a look"), "refused before").toBeDefined();
		expect(reachesNoPerson(), "and reaches nobody").toBe(true);

		rehearsalLiftedAs(true);

		expect(unreachedRefusal("showing a look")).toBeUndefined();
		expect(reachesNoPerson(), "reaches the person now").toBe(false);
	});

	it("marks no log entry written after it", async () => {
		await started();
		expect(rehearsed({ asked: "which" })).toEqual({
			asked: "which",
			rehearsal: true,
		});

		rehearsalLiftedAs(true);

		expect(rehearsed({ asked: "which" })).toEqual({ asked: "which" });
	});

	it("says each want unmarked, and those a rehearsal said to nobody", async () => {
		await started();
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		const wants = createWants();
		wants.bind(bus);
		rehearsalLiftedAs(true);

		wants.raise("question", "Which scope?");
		wants.raise("approval", "Run the deploy?");

		expect(heard.map((want) => want.kind)).toEqual(["question", "approval"]);
		for (const want of heard) expect(want).not.toHaveProperty("rehearsal");
	});
});
