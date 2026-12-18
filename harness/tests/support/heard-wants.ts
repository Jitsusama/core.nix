/**
 * What a session says of its wants, heard by a test: a bus of its own
 * bound to the session's wants, each want said on it kept in order. For
 * the tests of a session whose pi draws nothing, where the want said is
 * all its person's window has to draw, and answered as that window
 * would answer it. And a process's wants of a test's own making, for
 * the tests of the rows a session holds for its person's word, with
 * such a row as its session says it. And a case's session bound with
 * no screen of pi's, as its host binds one, until the case ends, with
 * the context a gate is handed there.
 */

import {
	createEventBus,
	type ExtensionContext,
	initTheme,
	type Theme,
} from "@earendil-works/pi-coding-agent";
import { onTestFinished } from "vitest";
import type { FromAway } from "../../lib/internal/session/given.ts";
import { type Giver, givenBy } from "../../lib/internal/session/given-by.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../lib/internal/session/no-screen.ts";
import type { Took } from "../../lib/internal/session/took.ts";
import {
	answerWant,
	createWants,
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../lib/internal/session/wants.ts";
import { closeEveryPanel } from "../../lib/ui/panel/panel-registry.ts";

/** A want that stands: said, and not yet taken back. */
export type StandingWant = Extract<WantEvent, { since: string }>;

/**
 * Bind the running case's session with no screen of pi's, forgotten
 * once the case ends, so the case after it runs in a session pi draws
 * whether or not this one passed.
 */
export function bindNoScreen(): void {
	boundWithNoScreen();
	onTestFinished(() => forgetNoScreen());
}

/** A theme that colours nothing, so a line reads as its writer wrote it. */
const PLAIN = {
	fg: (_role: string, text: string) => text,
	bold: (text: string) => text,
} as unknown as Theme;

/**
 * The context a gate is handed in a session with no interface, as a
 * host binds one with no screen, with `more` beside: prose a gate
 * lays is laid with pi's own theme for markdown.
 */
export function screenlessCtx(more: object = {}): ExtensionContext {
	initTheme();
	return {
		hasUI: false,
		ui: { theme: PLAIN },
		...more,
	} as unknown as ExtensionContext;
}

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
 * binds them: the row that stands for the person's word, a pick of
 * the answer it, or `row`, offers as `label`, which answers nothing
 * where the row offers none such, and every want said, in order.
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
	return { wants, standing, pick, heard };
}

/** The want standing among `heard`, as last said; thrown where none does. */
export function standingWant(heard: readonly WantEvent[]): StandingWant {
	const last = heard.at(-1);
	if (!last || last.said === null) throw new Error("no want stands");
	return last;
}

/** Who gives an answer the node vouched the person gave at a window of their own. */
export const AT_HIS_WINDOW: Giver = { asked: { surface: "launcher" } };

/**
 * Answer the want standing among `heard` as its reader would, naming
 * the raising it read: what became of the answer, as the want's ask
 * says it. Given `by` the person at a window of their own, where no
 * other giver is named.
 */
export function answerStanding(
	heard: readonly WantEvent[],
	given: FromAway,
	by: Giver = AT_HIS_WINDOW,
): Took {
	const want = standingWant(heard);
	return givenBy(by, () =>
		answerWant(
			wantId(want.kind, want.since),
			given,
			undefined,
			want.ask?.raised,
		),
	);
}

/** Leave nothing of a case behind: no panel open, no want, no binding. */
export function forgetHeard(): void {
	closeEveryPanel();
	forgetWants();
	forgetNoScreen();
}

/**
 * The running case's session bound with no screen of pi's and heard,
 * nothing of it left once the case ends: the wants it says, and the
 * context a gate is handed there, with `more` beside.
 */
export function hearNoScreen(more: object = {}) {
	const heard = hearWants();
	bindNoScreen();
	onTestFinished(() => forgetHeard());
	return { heard, ctx: screenlessCtx(more) };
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
