/**
 * What a session says of its wants, heard by a test: a bus of its own
 * bound to the session's wants, each want said on it kept in order. For
 * the tests of a session whose pi draws nothing, where the want said is
 * all its person's window has to draw.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { forgetNoScreen } from "../../lib/internal/session/no-screen.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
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
