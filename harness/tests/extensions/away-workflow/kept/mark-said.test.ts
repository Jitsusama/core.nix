/**
 * The log says where an ask was marked as written to and the want
 * its session said bore no such mark.
 *
 * Only what a session's wants say reaches its person's machine. An
 * ask marked in the session's file whose want goes on saying none
 * reads there as waiting on them, though they answered it: wants made
 * by a harness from before the mark, kept through a reload in place,
 * would say it so. No such case has been seen; the entry is what
 * would show one.
 */

import { describe, expect, it } from "vitest";
import { keptRaisings } from "../../../../extensions/away-workflow/kept-raised.ts";
import {
	askLog,
	type WrittenStamp,
} from "../../../../extensions/away-workflow/written-to.ts";
import { SESSION_WANTS } from "../../../../lib/internal/session/wants.ts";
import { fakePi } from "../../../support/fake-pi.ts";

const SINCE = "2026-12-18T17:30:50.822Z";
const AT = "2026-12-18T17:30:57.018Z";
const ASK = "merge it now, or hold it for the release?";
const STAMP: WrittenStamp = {
	kind: "question",
	asked: ASK,
	since: SINCE,
	at: AT,
};

/** A session's log hooks over the wants its bus hears. */
function logged() {
	const pi = fakePi();
	const raisings = keptRaisings(
		pi.events,
		() => "sess-1",
		() => [],
	);
	const log = askLog(pi, () => undefined, raisings.unsaid);
	const want = { id: `question@${SINCE}`, kind: "question", since: SINCE };
	return {
		log,
		/**
		 * The want is said, with the mark of a line written at
		 * `writtenTo`, or with none, as a harness from before the mark
		 * would say it.
		 */
		says: (writtenTo?: string) =>
			pi.events.emit(SESSION_WANTS, {
				...want,
				said: ASK,
				...(writtenTo ? { writtenTo } : {}),
			}),
		/** The want is said ended. */
		ends: () => pi.events.emit(SESSION_WANTS, { ...want, said: null }),
		entries: (named: string) =>
			pi.recorded.entries
				.filter((one) => one.customType === named)
				.map((one) => one.data),
	};
}

describe("an ask marked as written to", () => {
	it("is said in the log with its mark, and nothing more, where the want said bears it", () => {
		const { log, says, entries } = logged();
		says();
		says(AT);

		log.stamped?.(STAMP);

		expect(entries("away-ask-written-to")).toEqual([STAMP]);
		expect(entries("away-ask-written-unsaid")).toEqual([]);
	});

	it("is said as unsaid, once for the load, where the want said bears no mark", () => {
		const { log, says, entries } = logged();
		says();

		log.stamped?.(STAMP);
		log.stamped?.({ ...STAMP, at: "2026-12-18T17:40:00.000Z" });

		expect(entries("away-ask-written-to")).toHaveLength(2);
		expect(entries("away-ask-written-unsaid")).toEqual([STAMP]);
	});

	it("is said as unsaid where the want bears the mark of another line", () => {
		const { log, says, entries } = logged();
		says("2026-12-18T17:00:00.000Z");

		log.stamped?.(STAMP);

		expect(entries("away-ask-written-unsaid")).toEqual([STAMP]);
	});

	it("says nothing of a want nobody heard, as in a session with no person", () => {
		const { log, entries } = logged();

		log.stamped?.(STAMP);

		expect(entries("away-ask-written-unsaid")).toEqual([]);
	});

	it("says nothing of a want that ended before the mark was logged", () => {
		const { log, says, ends, entries } = logged();
		says();
		ends();

		log.stamped?.(STAMP);

		expect(entries("away-ask-written-unsaid")).toEqual([]);
	});

	it("writes a run that ended with no reply, and an ask asked again, to the log", () => {
		const { log, entries } = logged();
		const ended = { ...STAMP, ended: AT, cause: "stopped" as const };
		const taken = { said: ASK, since: SINCE, at: AT, by: "word" as const };

		log.unreplied?.(ended);
		log.askedAgain?.({ asked: ASK, taken });

		expect(entries("away-ask-no-reply")).toEqual([ended]);
		expect(entries("away-ask-asked-again")).toEqual([{ asked: ASK, taken }]);
	});
});
