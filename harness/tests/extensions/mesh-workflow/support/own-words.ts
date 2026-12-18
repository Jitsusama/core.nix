/**
 * What the tests of an answer from away handed to a session share: a
 * session with just enough of a peer's state for words answered to an
 * ask to reach it, the ask its reply closes on, the memory its bus
 * keeps of what its wants say, and an answer handed in as its inbox
 * does, with what the talk kept of it since.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, expect, vi } from "vitest";
import { heardWant } from "../../../../extensions/mesh-workflow/peer/bus.ts";
import type { MeshState } from "../../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../../extensions/mesh-workflow/peer/steerer.ts";
import { ANSWER_GONE } from "../../../../extensions/mesh-workflow/steer.ts";
import { ANSWER_NOT_TAKEN } from "../../../../extensions/mesh-workflow/talks.ts";
import { withSession } from "../../../../lib/core/session/index.ts";
import { PERSON_TALKED } from "../../../../lib/internal/priority/typed.ts";
import { LINE_ASK } from "../../../../lib/internal/session/line-ask.ts";
import {
	type AskedWant,
	createOwnWants,
	forgetWants,
	type GivenAnswer,
	onWants,
	sessionWants,
	type WantEvent,
	type WantKind,
	wantId,
} from "../../../../lib/internal/session/wants.ts";
import { inboxOf, type Steer } from "../../../../lib/mesh/steer.ts";
import { talkFile } from "../../../../lib/mesh/talk.ts";

const ADDRESS = "A1B2C3";
export const SESSION = "s-own-words";
/** When the ask began to stand, by which its want is known. */
export const SINCE = new Date("2026-12-14T12:00:00.000Z");
/** When the person answered, as the node that relayed it says. */
export const ANSWERED = "2026-12-14T12:04:10.000Z";
export const WORDS =
	"Yes, go with your choice: merge the first, hold the second.";
/** The id the launcher keeps his answer under, and waits to hear of. */
const TALK = "said-7-own";

let roots: string[] = [];

/** Hand the clock back, forget the session's wants and clear what a case kept, after each. */
export function useOwnWords(): void {
	afterEach(() => {
		vi.useRealTimers();
		withSession(SESSION, () => forgetWants());
		for (const root of roots) rmSync(root, { recursive: true, force: true });
		roots = [];
	});
}

/** What the session's wants say from here on, on a bus of its own. */
export function hearing(): WantEvent[] {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	withSession(SESSION, () => sessionWants().bind(bus));
	return heard;
}

export const ASK = "Needs you: which of the two goes first?";

/** The session asks by its reply's closing line, as its own wants say it. */
export function closingAsk(kind: WantKind = "question", line = ASK): string {
	withSession(SESSION, () =>
		createOwnWants(sessionWants()).say(
			kind,
			line,
			SINCE,
			undefined,
			false,
			false,
			{ ask: LINE_ASK },
		),
	);
	return wantId(kind, SINCE.toISOString());
}

/** The session asks through a panel of its own, by what the panel offers and takes. */
export function panelAsk(kind: WantKind, said: string, ask?: AskedWant): void {
	withSession(SESSION, () => sessionWants().raise(kind, said, SINCE, ask));
}

/** The session, idle or in a run, and what reached it; `log` writes its log, where that fails. */
export function session(idle = true, paused = false, log = () => {}) {
	const sent: { text: string; how: unknown }[] = [];
	const held: { said: unknown; how: unknown }[] = [];
	const emitted: [string, unknown][] = [];
	const told: string[] = [];
	const talked: unknown[][] = [];
	const logged: [string, unknown][] = [];
	const state = {
		peer: {
			addresses: [ADDRESS],
			session: SESSION,
			want: () => undefined,
			settle: () => undefined,
		},
		paths: {},
		wanting: new Map(),
		pausing: { talked: (...said: unknown[]) => talked.push(said), paused },
		ctx: {
			isIdle: () => idle,
			sessionManager: { getSessionId: () => SESSION },
			hasUI: true,
			ui: { notify: (text: string) => told.push(text) },
		},
		pi: {
			on: () => undefined,
			events: {
				on: () => () => undefined,
				emit: (name: string, heard: unknown) => emitted.push([name, heard]),
			},
			sendUserMessage: (text: string, how: unknown) => sent.push({ text, how }),
			sendMessage: (said: unknown, how: unknown) => held.push({ said, how }),
			appendEntry: (type: string, data: unknown) => {
				log();
				logged.push([type, data]);
			},
		},
	};
	// Only what words answered to an ask reach of a peer's whole state.
	const m = state as unknown as MeshState;
	return { m, sent, held, emitted, told, talked, logged };
}

/**
 * Have `one` remember what the session's wants say from here on, as
 * its bus has it do, answering the count each asking was said under.
 */
export function remembering(one: ReturnType<typeof session>): () => number {
	const bus = createEventBus();
	let count = 0;
	onWants(bus, (want) => {
		heardWant(one.m, want);
		if ("ask" in want) count = want.ask?.raised ?? count;
	});
	withSession(SESSION, () => sessionWants().bind(bus));
	return () => count;
}

/**
 * Hand the session an answer to the want `want` names, as its inbox
 * does, answering what the talk kept under its id says of it since.
 */
export function answered(
	one: ReturnType<typeof session>,
	want: string,
	given: GivenAnswer,
	over: {
		from?: string;
		raised?: number;
		page?: true;
		asked?: Steer["asked"];
	} = {},
): { stage: string; text?: string; why?: string }[] {
	const root = mkdtempSync(join(tmpdir(), "steerer-own-words-"));
	roots.push(root);
	const inbox = inboxOf(root, ADDRESS);
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: over.from ?? "joel",
			want,
			given,
			...(over.raised === undefined ? {} : { raised: over.raised }),
			...(over.page === undefined ? {} : { page: over.page }),
			...(over.asked === undefined ? {} : { asked: over.asked }),
			at: ANSWERED,
			file: "f",
			id: TALK,
		},
		inbox,
	);
	return readFileSync(talkFile(inbox, TALK), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line));
}

/** What the bus heard said under `name`. */
export function said(one: ReturnType<typeof session>, name: string): unknown[] {
	return one.emitted.filter(([heard]) => heard === name).map(([, it]) => it);
}

/** That nothing reached the session, and the answer is said lost. */
export function nothingTook(
	one: ReturnType<typeof session>,
	receipt: ReturnType<typeof answered>,
	why: string,
): void {
	expect(one.sent, `${why}: nothing handed over`).toEqual([]);
	expect(said(one, PERSON_TALKED), `${why}: no talk of theirs`).toEqual([]);
	expect(one.told, why).toEqual([ANSWER_GONE]);
	expect(receipt, `${why}: said failed, with why`).toMatchObject([
		{ stage: "failed", why: ANSWER_NOT_TAKEN },
	]);
}
