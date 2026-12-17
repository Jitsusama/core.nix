/**
 * What a session says of its wants, heard by a test: a bus of its own
 * bound to the session's wants, each want said on it kept in order. For
 * the tests of a session whose pi draws nothing, where the want said is
 * all its person's window has to draw. And a process's wants of a
 * test's own making, for the tests of the rows a session holds for
 * its person's word.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { forgetNoScreen } from "../../lib/internal/session/no-screen.ts";
import {
	createWants,
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../lib/internal/session/wants.ts";

/**
 * Hear the session's wants from here on, having forgotten those said
 * before and how the session was bound: the list each want said joins.
 */
export function hearWants(): WantEvent[] {
	forgetWants();
	forgetNoScreen();
	const heard: WantEvent[] = [];
	const bus = createEventBus();
	onWants(bus, (want) => heard.push(want));
	sessionWants().bind(bus);
	return heard;
}

/**
 * A process's wants, made at `at` and bound to a bus as the mesh
 * binds them: the row that stands for the person's word, and a pick
 * of the answer it, or `row`, offers as `label`, which answers
 * nothing where the row offers none such.
 */
export function rowsAt(at: number) {
	const heard: WantEvent[] = [];
	const wants = createWants(at);
	const bus = createEventBus();
	onWants(bus, (want) => heard.push(want));
	wants.bind(bus);
	const standing = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const pick = (label: string, row = standing()) => {
		const choice = row?.ask?.choices.find((one) => one.label === label);
		if (row === undefined || choice === undefined) return false;
		return wants.answer?.(
			wantId("approval", row.since),
			{ value: choice.value },
			row.ask?.raised,
		);
	};
	return { wants, standing, pick };
}
