/**
 * What the person says to a session from away, heard on the bus: their
 * words from the launcher, and an answer of their own to a look or a
 * row of the session's. Both answer what the session asked of them;
 * only their words are a line typed to it.
 *
 * On 14 December a session's question stood in its presence for
 * fourteen minutes after its person picked on the look the question
 * pointed at: the pick started the session's turn and nothing took
 * the question back until that turn ended.
 */
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { hearFromAway } from "../../../extensions/away-workflow/from-away.ts";
import {
	PERSON_ANSWERED,
	PERSON_TALKED,
} from "../../../lib/internal/priority/typed.ts";

/** When the person spoke or picked, as the bus says it. */
const AT = "2026-12-14T16:01:47.000Z";

/** A session hearing the bus, and what it did with what it heard. */
function hearing(started = true) {
	const bus = createEventBus();
	const typed: string[] = [];
	const wrote: string[] = [];
	const withdrawn: string[][] = [];
	const ctx = { sessionManager: { getSessionId: () => "sess-from-away" } };
	const stop = hearFromAway(bus, {
		session: () => (started ? (ctx as never) : undefined),
		typed: (at) => typed.push(at.toISOString()),
		here: {
			wrote: (at) => {
				wrote.push(new Date(at).toISOString());
				return ["question"];
			},
		},
		withdraw: (kinds) => withdrawn.push([...kinds]),
	});
	return { bus, typed, wrote, withdrawn, stop };
}

describe("the person's words from the launcher", () => {
	it("are a line typed to the session, which answers what it asked", () => {
		const { bus, typed, wrote, withdrawn } = hearing();

		bus.emit(PERSON_TALKED, { at: AT });

		expect(typed).toEqual([AT]);
		expect(wrote).toEqual([AT]);
		expect(withdrawn).toEqual([["asked"]]);
	});
});

describe("an answer of the person's own from away", () => {
	it("answers what the session asked, from when it was given, and is no typed line", () => {
		const { bus, typed, wrote, withdrawn } = hearing();

		bus.emit(PERSON_ANSWERED, { at: AT });

		expect(wrote, "what it asked is answered").toEqual([AT]);
		expect(withdrawn, "and its notice goes").toEqual([["asked"]]);
		expect(typed, "a pick types nothing").toEqual([]);
	});

	it("answers nothing where it says no time that reads, or no session has started", () => {
		const timeless = hearing();
		const early = hearing(false);

		timeless.bus.emit(PERSON_ANSWERED, {});
		early.bus.emit(PERSON_ANSWERED, { at: AT });

		expect(timeless.wrote).toEqual([]);
		expect(early.wrote).toEqual([]);
	});

	it("is heard no more once the session stops hearing", () => {
		const { bus, wrote, stop } = hearing();

		stop();
		bus.emit(PERSON_ANSWERED, { at: AT });
		bus.emit(PERSON_TALKED, { at: AT });

		expect(wrote).toEqual([]);
	});
});
