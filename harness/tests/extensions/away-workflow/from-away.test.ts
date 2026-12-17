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
import { hereWants } from "../../../extensions/away-workflow/here.ts";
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
	const awaited: boolean[] = [];
	const earlier: unknown[] = [];
	const withdrawn: string[][] = [];
	const ctx = { sessionManager: { getSessionId: () => "sess-from-away" } };
	const stop = hearFromAway(bus, {
		session: () => (started ? (ctx as never) : undefined),
		typed: (at) => typed.push(at.toISOString()),
		here: {
			wrote: (at, waits, _toLook, to) => {
				wrote.push(new Date(at).toISOString());
				awaited.push(waits !== false);
				earlier.push(to);
				return to === undefined || to.asking === "again" ? ["question"] : [];
			},
		},
		withdraw: (kinds) => withdrawn.push([...kinds]),
	});
	return { bus, typed, wrote, awaited, earlier, withdrawn, stop };
}

describe("the person's words from the launcher", () => {
	it("are a line typed to the session, which answers what it asked", () => {
		const { bus, typed, wrote, awaited, withdrawn } = hearing();

		bus.emit(PERSON_TALKED, { at: AT });

		expect(typed).toEqual([AT]);
		expect(wrote).toEqual([AT]);
		expect(awaited, "they wait on its reply").toEqual([true]);
		expect(withdrawn).toEqual([["asked"]]);
	});
});

describe("the person's words from the launcher, written to an asking that gave way", () => {
	it("are a line typed to the session where the same ask was only said again, and say so", () => {
		const { bus, typed, earlier, withdrawn } = hearing();
		const to = { asking: "again", kind: "question" };

		bus.emit(PERSON_TALKED, { at: AT, earlier: to });

		expect(typed).toEqual([AT]);
		expect(earlier).toEqual([to]);
		expect(withdrawn).toEqual([["asked"]]);
	});

	// A line that is leave for nothing says nothing of where they
	// are: the session takes it as written to what it asked before.
	it.each(["other", "none", "unshown", "what this session can't read"])(
		"are no line typed to the session where it asks %s now, and take back no notice",
		(asking) => {
			const { bus, typed, wrote, awaited, earlier, withdrawn } = hearing();
			const to = { asking, kind: "question", was: "Needs you: merge it?" };

			bus.emit(PERSON_TALKED, { at: AT, earlier: to });

			expect(typed, "no typed line").toEqual([]);
			expect(wrote, "the session hears them").toEqual([AT]);
			expect(awaited, "and they wait on its reply").toEqual([true]);
			expect(earlier).toMatchObject([{ kind: "question" }]);
			expect(earlier, "never as written to what stands").not.toMatchObject([
				{ asking: "again" },
			]);
			expect(withdrawn).toEqual([[]]);
		},
	);
});

describe("an answer of the person's own from away", () => {
	it("answers what the session asked, from when it was given, and is no typed line", () => {
		const { bus, typed, wrote, withdrawn } = hearing();

		bus.emit(PERSON_ANSWERED, { at: AT });

		expect(wrote, "what it asked is answered").toEqual([AT]);
		expect(withdrawn, "and its notice goes").toEqual([["asked"]]);
		expect(typed, "a pick types nothing").toEqual([]);
	});

	// The row said what follows each choice, so the reply to a pick
	// tells them nothing they asked for; their own words are a line.
	it("leaves the reply to a pick unawaited, and awaits the reply to their own words", () => {
		const { bus, awaited } = hearing();

		bus.emit(PERSON_ANSWERED, { at: AT });
		bus.emit(PERSON_ANSWERED, { at: AT, words: true });

		expect(awaited).toEqual([false, true]);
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

describe("the reply after the person wrote", () => {
	/** What a session asked of them, with nothing standing. */
	const here = () =>
		hereWants(
			{
				raised: () => undefined,
				endedByWord: () => undefined,
				written: () => false,
				standing: () => undefined,
			} as never,
			() => false,
		);
	const at = Date.parse(AT);

	it("answers their line where they wait on it", () => {
		const waited = here();

		waited.wrote(at);

		expect(waited.passed(at + 1_000), "a typed line's reply").toBe(true);
	});

	it("answers no line of theirs after a pick", () => {
		const picked = here();

		picked.wrote(at, false);

		expect(picked.passed(at + 1_000), "a pick's reply").toBe(false);
	});
});
