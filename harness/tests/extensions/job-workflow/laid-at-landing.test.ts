/**
 * A cut-off notice that names a job or an approval is offered to its
 * session's landing before it is said, and is never both laid and
 * said.
 *
 * Said as a job's result it begins a run, which a session resting on
 * an ask to its person has no use for: so where the landing lays its
 * words the notice is not said, and where an arrival line comes while
 * the notice still waits for its node's word, the line takes them.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { restingText } from "../../../extensions/job-workflow/cut-off.ts";
import { sayUnlessLaid } from "../../../extensions/job-workflow/laid-at-landing.ts";
import { NODES_WORD_WAIT_MS } from "../../../extensions/job-workflow/nodes-word.ts";
import type { CutOff } from "../../../lib/internal/session/cut-off-record.ts";
import {
	answerLandingLays,
	takeEndedUnsaid,
} from "../../../lib/internal/session/ended-at-landing.ts";
import { offerRegrownWord } from "../../../lib/mesh/regrown-word.ts";

const SESSION = "s1";
const AT = Date.parse("2026-10-24T17:54:34.617Z");
const SINCE = Date.parse("2026-10-24T16:31:00.000Z");
/** Each time said by which it is. */
const time = (at: number) => (at === SINCE ? "16:31" : "17:54");

const JOBS: CutOff = {
	at: AT,
	running: false,
	jobs: [
		{ id: "j3", label: "build the image" },
		{ id: "j4", label: "pnpm test" },
	],
};
const GUARDED: CutOff = {
	at: AT,
	running: true,
	jobs: [],
	waited: [{ guard: "slack-send", title: "Send to #ops", since: SINCE }],
};
const UNGUARDED: CutOff = {
	...GUARDED,
	waited: [{ title: "Run a tool", since: SINCE }],
};
const BOTH: CutOff = {
	...GUARDED,
	waited: [...(GUARDED.waited ?? []), ...(UNGUARDED.waited ?? [])],
};
const RUN: CutOff = { at: AT, running: true, jobs: [] };

/** A desk, where a notice waits on no node's word. */
const DESK = {};
/** A worker machine, where it waits for the first read of its inboxes. */
const WORKER = { MYCELIUM_WORKER_SOCKET: "/run/node/worker.sock" };

const LATER =
	" With your next turn, read where your log stops and carry on from there, rerunning what still matters; a mesh hold still standing comes first. If another cell asked for this work, tell it then, once, by mesh, that you came back and what you carry on with.";
const MID_RUN =
	"This session ended at 17:54, when the machine stopped it rather than the person, mid-run, and nothing has resumed it since.";

afterEach(() => {
	vi.useRealTimers();
});

/** A notice of `cut` on a bus, with what was said and what a landing laid. */
function notice(cut: CutOff, env: NodeJS.ProcessEnv, lands = true) {
	const bus = createEventBus();
	const said: (string | undefined)[] = [];
	const laid: string[] = [];
	const off = answerLandingLays(bus, (session, ended) => {
		if (!lands || session !== SESSION) return false;
		laid.push(ended);
		return true;
	});
	const held = sayUnlessLaid(
		bus,
		SESSION,
		cut,
		time,
		(nodesWord) => said.push(nodesWord),
		env,
	);
	return { bus, said, laid, held, off };
}

describe("what a session resting on an ask is laid of its cut-off", () => {
	it("names each job that died, and what to do with its next turn", () => {
		expect(restingText(JOBS, time)).toBe(
			`This session ended at 17:54, when the machine stopped it rather than the person, while it waited on background work, and nothing has resumed it since. These jobs died with it and will never report: j3 (build the image), j4 (pnpm test). Anything they started outside this machine, such as cloud VMs, may still be running.${LATER}`,
		);
	});

	it("says an approval a guard asked stands no longer, and what the call does made again", () => {
		expect(restingText(GUARDED, time)).toBe(
			`${MID_RUN}${LATER} When it ended, its call stood waiting on the person's approval of slack-send ("Send to #ops"), unanswered since 16:31: the call did not fail, and its panel went down with the session, so that approval asks the person nothing now. In a later run, where the act is still wanted and your log shows no such call made since, make that call again, once: its gate asks the person again, or holds the call for their return while they are away.`,
		);
	});

	it("says a panel no guard asked is made again only while the person is here", () => {
		expect(restingText(UNGUARDED, time)).toBe(
			`${MID_RUN}${LATER} When it ended, its call stood waiting on the person's approval of "Run a tool", unanswered since 16:31: the call did not fail, and its panel went down with the session, so that approval asks the person nothing now. In a later run, where the act is still wanted and your log shows no such call made since, make that call again, once, and only while the person is here: its panel asks them again.`,
		);
	});

	it("tells the two kinds apart where both stood", () => {
		expect(restingText(BOTH, time)).toBe(
			`${MID_RUN}${LATER} When it ended, its calls stood waiting on the person's approval of slack-send ("Send to #ops"), unanswered since 16:31, and of "Run a tool", unanswered since 16:31: the calls did not fail, and their panels went down with the session, so none of those approvals asks the person anything now. In a later run, where an act is still wanted and your log shows no such call made since, make its call again, once: a call named above by its guard asks the person again, or is held for their return while they are away, and one named by its title alone is made only while the person is here.`,
		);
	});
});

describe("a notice that names a job or an approval", () => {
	it("is laid by the session's landing and never said", () => {
		const { said, laid } = notice(JOBS, DESK);

		expect(laid).toEqual([restingText(JOBS, time)]);
		expect(said).toEqual([]);
	});

	it("is said as it always was where no landing lays it", () => {
		const { said, laid } = notice(JOBS, DESK, false);

		expect(said).toEqual([undefined]);
		expect(laid).toEqual([]);
	});

	it("is said as it always was where nobody answers for a landing", () => {
		const { said, off, held } = notice(JOBS, WORKER);
		off();

		held.sayNow();

		expect(said).toEqual([undefined]);
	});

	it("gives its words to an arrival line that comes while it waits for its node's word", () => {
		vi.useFakeTimers();
		const { bus, said, laid } = notice(GUARDED, WORKER);

		const taken = takeEndedUnsaid(bus, SESSION);
		vi.advanceTimersByTime(NODES_WORD_WAIT_MS);

		expect(taken).toBe(restingText(GUARDED, time));
		expect([said, laid]).toEqual([[], []]);
	});

	it("is laid with its node's word first, where its node regrew the session", () => {
		const { bus, said, laid } = notice(JOBS, WORKER);

		const taken = offerRegrownWord(bus, SESSION, "Your node regrew you.");

		expect(taken, "the notice took its node's word").toBe(true);
		expect(laid).toEqual([
			`Your node regrew you.\n\n${restingText(JOBS, time)}`,
		]);
		expect(said).toEqual([]);
	});

	it("gives its words once, and none once it is laid", () => {
		const waiting = notice(JOBS, WORKER);
		const laid = notice(JOBS, DESK);

		expect(takeEndedUnsaid(waiting.bus, SESSION)).toBeTypeOf("string");
		expect(takeEndedUnsaid(waiting.bus, SESSION)).toBeUndefined();
		expect(takeEndedUnsaid(laid.bus, SESSION)).toBeUndefined();
	});

	it("gives another session's arrival line nothing", () => {
		const { bus, held, laid } = notice(JOBS, WORKER);

		expect(takeEndedUnsaid(bus, "s2")).toBeUndefined();
		held.sayNow();

		expect(laid).toHaveLength(1);
	});

	it("gives nothing once it is let go", () => {
		const { bus, held, said, laid } = notice(JOBS, WORKER);

		held.stop();

		expect(takeEndedUnsaid(bus, SESSION)).toBeUndefined();
		expect([said, laid]).toEqual([[], []]);
	});
});

describe("a notice of a run cut off alone", () => {
	it("is offered to no landing, and said as it always was", () => {
		const { said, laid } = notice(RUN, DESK);

		expect(said).toEqual([undefined]);
		expect(laid).toEqual([]);
	});
});
