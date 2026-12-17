/**
 * What a session says of its wants, heard by a test: a bus of its own
 * bound to the session's wants, each want said on it kept in order. For
 * the tests of a session whose pi draws nothing, where the want said is
 * all its person's window has to draw, and of a row that holds an act
 * for the person's word, where the row said is what they answer.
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
 * binds them: the row that stands, and a pick of the answer it offers
 * as `label`, which answers nothing where no row offers it.
 */
export function wantsMadeAt(at: number) {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(at);
	wants.bind(bus);
	const standing = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const pick = (label: string) => {
		const row = standing();
		const choice = row?.ask?.choices.find((one) => one.label === label);
		if (row === undefined || choice === undefined) return false;
		return wants.answer?.(wantId("approval", row.since), {
			value: choice.value,
		});
	};
	return { wants, standing, pick };
}

/**
 * The close of a hypha held for the person's word since `since`, as
 * its session's wants say the row while it stands, raised `raised`
 * times.
 */
export function heldCloseSaid(since: string, raised: number) {
	return {
		kind: "approval" as const,
		since,
		said: "Held for your word: concluding Calm Water",
		ask: {
			choices: [
				{ value: "yes:1", label: "Conclude It" },
				{ value: "leave:1", label: "Keep It Open" },
			],
			raised,
		},
	};
}
