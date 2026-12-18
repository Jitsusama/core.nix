/**
 * A room's wake (peer/room-wake.ts) points at a mesh message the mesh
 * keeps and hands the session itself, so it never goes into pi's queue
 * as a user's words, where it held a session's own carry as «messages
 * wait for it»: passed by where the session read the message, handed
 * with no turn into a run under way where it didn't, and a turn for an
 * idle session as before.
 */
import { afterEach, describe, expect, it } from "vitest";
import { WORD } from "../../../extensions/mesh-workflow/peer/no-turn.ts";
import {
	WAKE_PASSED,
	wakeNames,
} from "../../../extensions/mesh-workflow/peer/room-wake.ts";
import {
	giveSteerRaw,
	handedIn,
	newLog,
	removeRoots,
	sessionOver,
} from "./support/no-turn-session.ts";

/** The message a wake names, as a peer's id is stamped. */
const ID = "1797613297409-2XE4FS-1-LRKHNItNL3LZ0tf1916353";

/** A wake as the room's watcher lays it. */
const WAKE = {
	text: `A mesh message waits for you: ${ID} from 2XE4FS (question). Run mesh_read and act on it as its intent asks.`,
	from: "machine",
	by: "room-wake",
};

/** What `log` says of wakes passed by, each by the message it named. */
const passedIn = (log: ReturnType<typeof newLog>) =>
	log
		.filter((one) => one.type === "custom" && one.customType === WAKE_PASSED)
		.map((one) => (one.data as { id: string }).id);

afterEach(removeRoots);

describe("a room's wake", () => {
	it("is passed by, queueing nothing, where the session took the message it names", async () => {
		for (const idle of [true, false]) {
			const log = newLog();
			const one = sessionOver(log, { idle, seen: [ID] });
			giveSteerRaw(one.root, WAKE);
			await one.look();
			one.turn();
			one.stop();

			expect(one.sent, `idle ${idle}: as a user's words`).toEqual([]);
			expect(handedIn(log), `idle ${idle}: handed at all`).toEqual([]);
			expect(passedIn(log), `idle ${idle}: noted`).toEqual([ID]);
			expect(one.reached, `idle ${idle}: as talk`).toEqual([]);
		}
	});

	it("is passed by where the message lies below the read marker a start caught up from", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: false, lastRead: `${ID}z` });
		giveSteerRaw(one.root, WAKE);
		await one.look();
		one.stop();

		expect(one.sent).toEqual([]);
		expect(passedIn(log)).toEqual([ID]);
	});

	it("goes into a run under way with no turn, outside pi's queue, for a message not yet taken", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: false, lastRead: "1797613297408" });
		giveSteerRaw(one.root, WAKE);
		await one.look();
		one.turn();
		one.stop();

		expect(one.sent, "as a user's words, which pi queues").toEqual([]);
		expect(handedIn(log).map(([kind]) => kind)).toEqual([WORD]);
		expect(passedIn(log)).toEqual([]);
	});

	it("wakes an idle session with a turn for a message not yet taken, as it was laid to", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, WAKE);
		await one.look();
		one.stop();

		// pi reads followUp only into a run, and begins a turn with words that meet none.
		expect(one.sent, "a turn of its own").toEqual([{ deliverAs: "followUp" }]);
		expect(passedIn(log)).toEqual([]);
	});

	it("is only the room's watcher's pointer, whatever else the machine says", () => {
		expect(wakeNames(WAKE)).toBe(ID);
		expect(wakeNames({ ...WAKE, by: "nix-offload" })).toBeUndefined();
		expect(wakeNames({ ...WAKE, from: "joel" })).toBeUndefined();
		expect(wakeNames({ ...WAKE, act: "resume" })).toBeUndefined();
		expect(
			wakeNames({ ...WAKE, text: "The room restarts its node." }),
		).toBeUndefined();
	});
});
