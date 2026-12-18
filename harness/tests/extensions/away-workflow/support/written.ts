/**
 * A session that asks, whose person writes it a line: its wants said
 * on a bus, each event listed, and kept in a folder of the test's, so
 * a case can stop its run, start it again or reload it and read what
 * its person's list was told.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { vi } from "vitest";
import {
	freshCarryOn,
	takeBackOnNothingLeft,
} from "../../../../extensions/away-workflow/carry-on.ts";
import { hereWants } from "../../../../extensions/away-workflow/here.ts";
import {
	type AskedAgain,
	keptWants,
} from "../../../../extensions/away-workflow/kept-wants.ts";
import type {
	NoReply,
	WrittenStamp,
} from "../../../../extensions/away-workflow/written-to.ts";
import {
	readKept,
	readTaken,
	writeKept,
} from "../../../../lib/internal/session/kept-wants.ts";
import {
	createOwnWants,
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

/** When the ask of these cases is first said. */
export const T0 = Date.parse("2026-12-16T14:03:47.000Z");
export const MINUTE = 60_000;

export const ASK = "Needs you: enforce the switch now, or not yet?";
/** The ask's line, as a want says it. */
export const LINE = "enforce the switch now, or not yet?";
/** The ask whole, with what makes it one. */
export const WHOLE = [
	ASK,
	"Led to it: the dry run passed on both machines.",
	"Holds up: the next update.",
].join("\n");

/** A want as it stands, among the events heard. */
export type Standing = Extract<WantEvent, { since: string }>;

/** A session whose wants are said on a bus, each event listed, and kept in `dir`. */
export function writtenSession(dir: string) {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	const logged: AskedAgain[] = [];
	const stamps: WrittenStamp[] = [];
	const unreplied: NoReply[] = [];
	const told: string[] = [];
	onWants(bus, (want) => heard.push(want));
	const all = createWants(0);
	all.bind(bus);
	// One owner's wants for as long as its process lives, reloads and all.
	let own = createOwnWants(all);
	const make = () => {
		const wants = keptWants(own, {
			session: () => "sess-1",
			load: (one) => readKept(one, dir) ?? [],
			taken: (one) => readTaken(one, dir),
			save: (one, kept, taken) => writeKept(one, kept, dir, taken),
			askedAgain: (one) => logged.push(one),
			written: (ask) => told.push(ask),
			stamped: (one) => stamps.push(one),
			unreplied: (one) => unreplied.push(one),
		});
		return {
			wants,
			here: hereWants(wants, (kind) => all.stands?.(kind) ?? false),
		};
	};
	const ctx = { sessionManager: { getSessionId: () => "sess-1" } };
	let { here, wants } = make();
	/** The question as last said, which must stand. */
	const question = (): Standing => {
		const last = heard.filter((one) => one.kind === "question").at(-1);
		if (!last || last.said === null) throw new Error("no question stands");
		return last;
	};
	return {
		heard,
		logged,
		/** Each ask a line of theirs was first written to, as its log says it. */
		stamps,
		/** Each run their line began that ended with no reply, as its log says it. */
		unreplied,
		/** Each ask the session was told a line of theirs came for. */
		told,
		question,
		/** Whether the question was ever said ended. */
		ended: () =>
			heard.some((one) => one.kind === "question" && one.said === null),
		/** `minutes` go by. */
		later: (minutes: number) => vi.advanceTimersByTime(minutes * MINUTE),
		/** A run ends on `text`. */
		ends: (text: string) => here.settled(ctx as never, text),
		/** Their line arrives, written now or `minutes` ago. */
		writes: (minutes = 0) => here.wrote(Date.now() - minutes * MINUTE),
		/** The line `text` asks on, where that is an ask said for the first time. */
		anew: (text: string) => here.asksAnew(text),
		/** A run ends that is not judged here: one stopped. */
		stops: () => here.passed(),
		/** A run their absence judges ends on `text`. */
		awayEnds: (text: string) =>
			here.passed(undefined, { aborted: false, lastText: text }),
		/** A run ends on `text` in a session nobody reads. */
		unreadEnds: (text: string) =>
			here.unjudged({ aborted: false, lastText: text }),
		/** A run ends on `text`, which says nothing is left for them. */
		endsDone: (text: string) => {
			takeBackOnNothingLeft(text, wants, freshCarryOn());
			here.settled(ctx as never, text);
		},
		/** A run their absence judges rests blocked on `text`. */
		rests: (text: string) => here.restedBlocked(text, true),
		/** What the session's file holds. */
		onDisk: () => readKept("sess-1", dir),
		wants: () => wants,
		/** The session starts again in a new process, its wants read from its file. */
		starts: () => {
			all.end("question");
			heard.length = 0;
			own = createOwnWants(all);
			({ here, wants } = make());
			here.restore();
		},
		/** The session's extensions load again in place: its wants stand. */
		reloads: () => {
			({ here, wants } = make());
			wants.restore((kind) => all.stands?.(kind) ?? false);
		},
	};
}
