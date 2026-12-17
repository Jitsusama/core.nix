/**
 * What a call of the standing tool says back: the lines it took from
 * its arguments, the strip as it now reads, the note for a merge wait
 * newly said, and the row the transcript draws for the call. Each is
 * worked out from what it is given and keeps nothing.
 */

import { roadOf } from "../../lib/mesh/waits-on-one.ts";
import type { Counted } from "./count.ts";
import {
	oneLine,
	type Standing,
	type StandingSaid,
	saysAnything,
} from "./standing.ts";
import { BESIDE } from "./strip.ts";

/** What a call says of each line, from its arguments. */
export function saidIn(params: StandingSaid): StandingSaid {
	return {
		...(params.landed === undefined ? {} : { landed: params.landed }),
		...(params.now === undefined ? {} : { now: params.now }),
		...(params.waitingOn === undefined ? {} : { waitingOn: params.waitingOn }),
	};
}

/**
 * The tool's answer: the strip as it now reads, that it is down, or that
 * it is kept but `shown` nowhere, as in a session with no terminal.
 * `count` is what the Landed row says by itself of the quest's changes,
 * which a session that said nothing still shows.
 */
export function answerFor(
	standing: Standing,
	shown: boolean,
	count?: Counted,
): string {
	if (!saysAnything(standing)) {
		return count && shown
			? `The standing says nothing now, so the strip shows only its hypha's count:\nLanded: ${count.words}`
			: "The standing says nothing now, so no strip shows.";
	}
	const landed = [count?.words, standing.landed?.text]
		.filter((one) => one !== undefined)
		.join(BESIDE);
	const said = [
		landed !== "" && `Landed: ${landed}`,
		standing.now && `Now: ${standing.now.text}`,
		standing.waitingOn && `Waiting on: ${standing.waitingOn.text}`,
	].filter((line): line is string => typeof line === "string");
	return shown
		? `The strip above the input now reads:\n${said.join("\n")}`
		: `The standing is kept, but this session has no terminal to show a strip on. It reads:\n${said.join("\n")}`;
}

/**
 * When a merge a call newly waits on is the session's own to make
 * (`roadOf`), read from the Waiting on line as `kept`. Joel, 14
 * December: «why is there a merge machine? why can't every cell
 * merge?» The moment a session says such a wait is the moment it can
 * take the road, and the line stays its own to say. None for a call
 * that `said` no wait, and none for one that left the line as it read
 * `before`, which was answered when those words were first said.
 */
export function roadFor(
	said: string | undefined,
	before: string | undefined,
	kept: string | undefined,
): string | undefined {
	if (said === undefined || kept === undefined || kept === before) {
		return undefined;
	}
	return roadOf(kept);
}

/**
 * The call's row: the newest line it says, as the person reads it, held
 * to one row as the strip's lines are, since the transcript draws it to
 * the same terminal (council 000059, A).
 */
export function subjectOf(args: unknown): string | undefined {
	if (typeof args !== "object" || args === null) return undefined;
	for (const part of ["now", "landed", "waitingOn"]) {
		const words: unknown = Reflect.get(args, part);
		if (typeof words !== "string") continue;
		const row = oneLine(words);
		if (row !== "") return row;
	}
	return undefined;
}
