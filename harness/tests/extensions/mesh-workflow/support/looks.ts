/**
 * What the tests of a look said as a want share: a look at a page,
 * and a session's wants with everything they said and were told.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import {
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";
import type { Look } from "../../../../lib/mesh/looks/looks.ts";

/** A look at a page, with what it says set by `over`. */
export function lookAt(target: string, over: Partial<Look> = {}): Look {
	return {
		v: 1,
		id: `look-${target}`,
		at: "2026-12-02T16:30:00.000Z",
		session: "s1",
		kind: "page",
		target,
		title: "The room's page",
		why: "",
		state: "waiting",
		happened: "The room drew its page.",
		matters: "You can see what it found.",
		...over,
	};
}

/** Wants bound to a bus, everything said on it, and what was told. */
export function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants();
	wants.bind(bus);
	const told: string[] = [];
	return { heard, wants, told, tell: (text: string) => told.push(text) };
}
