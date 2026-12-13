/**
 * An answer from away that names a to-do a session's presence said:
 * the person's Mark It Done on another machine, or that machine's own
 * finding, settles the item or marks it ready in the quest's file, and
 * the presence says what waits at once. It is held to the saying it
 * names, to this session's own items and to the quest it has loaded.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { TO_DO_GONE } from "../../../extensions/mesh-workflow/wait.ts";
import type { GivenAnswer } from "../../../lib/internal/session/wants.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-to-do";
const QUEST = "QEST-20261021-7M6JKG";
const SAID = 1_797_192_000_000;

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** A folder of this case's own, gone when it ends. */
function folder(): string {
	const made = mkdtempSync(join(tmpdir(), "to-do-answered-"));
	roots.push(made);
	return made;
}

/** An item as the quest's file keeps it, `over` what it says. */
const item = (over: Partial<WaitingItem> = {}): WaitingItem => ({
	id: "eero-login",
	title: "Log in to eero",
	why: "Only the person has the account",
	minutes: 2,
	window: null,
	quest: QUEST,
	ready: true,
	doneWhen: { by: "person" },
	steps: ["Open the app", "Sign in"],
	owner: { session: SESSION, address: ADDRESS },
	said: SAID,
	...over,
});

/** A session on the quest holding `held`, and what its presence said. */
function sessionHolding(held: readonly WaitingItem[], quest = QUEST) {
	const waiting = folder();
	for (const one of held) addWaiting(waiting, one);
	const said: string[][] = [];
	const told: string[] = [];
	const state = {
		peer: {
			addresses: [ADDRESS],
			session: SESSION,
			setToDos: (items: readonly WaitingItem[]) => {
				said.push(items.map((one) => `${one.id}: ${one.ready}`));
			},
		},
		paths: {},
		waiting: {
			folder: waiting,
			quest: () => quest,
			window: () => undefined,
			owner: () => ({ session: SESSION, address: ADDRESS }),
		},
		ctx: {
			isIdle: () => true,
			hasUI: true,
			ui: { notify: (text: string) => told.push(text) },
			sessionManager: { getSessionId: () => SESSION },
		},
		pi: {
			on: () => undefined,
			events: { emit: () => undefined, on: () => () => undefined },
		},
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer to a to-do reaches.
	const m = state as unknown as MeshState;
	return { m, said, told, kept: () => waitingOf(waiting, QUEST) };
}

/** Hand the session an answer to a to-do from away, as its inbox does. */
function answered(
	one: ReturnType<typeof sessionHolding>,
	given: GivenAnswer,
	over: { want?: string; raised?: number; from?: string; by?: string } = {},
): void {
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: "joel",
			want: `to-do:${QUEST}:eero-login`,
			given,
			raised: SAID,
			file: "f",
			id: "a1",
			...over,
		},
		inboxOf(folder(), ADDRESS),
	);
}

describe("an answer from away that names a to-do", () => {
	it("settles the item on his done and says at once that none waits", () => {
		const one = sessionHolding([item(), item({ id: "beside", said: 7 })]);

		answered(one, { value: "done" });

		expect(one.kept().map((held) => held.id)).toEqual(["beside"]);
		expect(one.said).toEqual([["beside: true"]]);
		expect(one.told, "nothing is said in its window").toEqual([]);
	});

	it("marks ready what the machine found ready, and says it so", () => {
		const one = sessionHolding([item({ ready: false })]);

		answered(one, { value: "ready" }, { from: "machine", by: "to-do" });

		expect(one.kept().map((held) => held.ready)).toEqual([true]);
		expect(one.said).toEqual([["eero-login: true"]]);
	});

	it.each([
		["another saying of it", { raised: SAID - 1 }, {}, QUEST],
		["no saying", { raised: undefined }, {}, QUEST],
		[
			"another quest",
			{ want: "to-do:QEST-20261021-5GV2AH:eero-login" },
			{},
			QUEST,
		],
		["an item of another name", { want: `to-do:${QUEST}:eero` }, {}, QUEST],
		[
			"another session's item",
			{},
			{ owner: { session: "s-other", address: "D4E5F6" } },
			QUEST,
		],
		["a quest it has put down", {}, {}, "QEST-20261021-5GV2AH"],
	] as const)("takes no answer that names %s", (_, over, kept, loaded) => {
		const one = sessionHolding([item(kept)], loaded);

		answered(one, { value: "done" }, over);

		expect(one.kept().map((held) => held.id)).toEqual(["eero-login"]);
		expect(one.said, "nothing new to say").toEqual([]);
		expect(one.told, "and its window says why").toEqual([TO_DO_GONE]);
	});

	it("takes neither words nor a value that is no state", () => {
		const one = sessionHolding([item({ ready: false })]);

		answered(one, { other: "done" });
		answered(one, { value: "gone" });

		expect(one.kept().map((held) => held.ready)).toEqual([false]);
		expect(one.said).toEqual([]);
	});

	it("holds an item never numbered to an answer naming no saying", () => {
		const { said: _, ...unnumbered } = item();
		const one = sessionHolding([unnumbered]);

		answered(one, { value: "done" }, { raised: undefined });

		expect(one.kept()).toEqual([]);
	});
});
