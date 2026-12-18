/**
 * A session that asks its person, for the tests of what a line of
 * theirs does to its asks: its kept wants over a folder of the
 * test's, what its wants said, each ask it was told a line came for,
 * and what its log was given: each ask asked again, each mark a line
 * of theirs laid, and each run that ended with no reply to one.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import {
	hereWants,
	type Ran,
} from "../../../../extensions/away-workflow/here.ts";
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

/** A want as it is said while it stands. */
type Standing = Extract<WantEvent, { readonly said: string }>;

/** A session that asks, keeping its asks in `dir` as `session`. */
export function askingIn(dir: string, session = "sess-asking") {
	const all = createWants(0);
	const said: WantEvent[] = [];
	const told: string[] = [];
	const logged: AskedAgain[] = [];
	const stamps: WrittenStamp[] = [];
	const unreplied: NoReply[] = [];
	const bus = createEventBus();
	onWants(bus, (want) => said.push(want));
	all.bind(bus);
	const wants = keptWants(createOwnWants(all), {
		written: (ask) => told.push(ask),
		askedAgain: (again) => logged.push(again),
		stamped: (stamp) => stamps.push(stamp),
		unreplied: (ended) => unreplied.push(ended),
		save: (name, kept, taken) => writeKept(name, kept, dir, taken),
		taken: (name) => readTaken(name, dir),
		load: (name) => readKept(name, dir) ?? [],
		session: () => session,
	});
	const here = hereWants(wants, (kind) => all.stands?.(kind) ?? false);
	/** Whether a want of `kind` was ever said ended. */
	const ended = (kind: string) =>
		said.some((want) => want.kind === kind && want.said === null);
	/** The question as its wants last said it standing. */
	const standing = (want: WantEvent): want is Standing =>
		want.kind === "question" && want.said !== null;
	const question = () => said.filter(standing).at(-1);
	/** Whether the question, as last said, says a line of theirs came. */
	const marked = () => {
		const last = said.filter((want) => want.kind === "question").at(-1);
		return last !== undefined && "writtenTo" in last;
	};
	const ctx = { sessionManager: { getSessionId: () => session } };
	/** The run that replies ends on `ran`, its words alone or all it did. */
	const ends = (ran: Ran | string) => here.settled(ctx as never, ran);
	return {
		wants,
		here,
		said,
		told,
		logged,
		stamps,
		unreplied,
		ended,
		question,
		marked,
		ends,
	};
}
