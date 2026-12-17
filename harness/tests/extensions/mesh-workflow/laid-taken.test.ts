/**
 * The machine's word `laid` as a session takes it: the item it names
 * is marked laid at the person's side for the saying the word names,
 * and for no other; this machine is marked as one that was sent the
 * word; and the session is started on no turn and told nothing.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import { waitOnPerson } from "../../../extensions/mesh-workflow/wait.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import { isLaid, laidWordHeard } from "../../../lib/mesh/waiting-laid.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-laid";
const QUEST = "QEST-20261021-7M6JKG";
const SAID = 1_797_192_000_000;
const ID = "eero-login";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** An item as the hypha's file keeps it, `over` what it says. */
const item = (over: Partial<WaitingItem> = {}): WaitingItem => ({
	id: ID,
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

/**
 * A session on the hypha holding `held`, with everything it could be
 * told or could say gathered: a turn, a line, a notice, its presence.
 */
function sessionHolding(held: readonly WaitingItem[], quest = QUEST) {
	const waiting = mkdtempSync(join(tmpdir(), "laid-taken-"));
	roots.push(waiting);
	for (const one of held) addWaiting(waiting, one);
	const reached: string[] = [];
	const note = (what: string) => () => {
		reached.push(what);
	};
	const state = {
		peer: {
			addresses: [ADDRESS],
			session: SESSION,
			setToDos: note("its presence"),
		},
		paths: {},
		waiting: {
			folder: waiting,
			quest: () => quest,
			window: () => undefined,
			owner: () => ({ session: SESSION, address: ADDRESS }),
			heard: note("its settle watch"),
		},
		ctx: {
			isIdle: () => true,
			hasUI: true,
			ui: { notify: note("its window") },
			sessionManager: { getSessionId: () => SESSION },
		},
		pi: {
			on: () => undefined,
			sendMessage: note("a line"),
			sendUserMessage: note("a turn"),
			events: { emit: note("its bus"), on: () => () => undefined },
		},
	};
	// The steerer is wired against the whole peer state; these are the
	// parts the word reaches.
	const m = state as unknown as MeshState;
	const kept = () => waitingOf(waiting, QUEST);
	const said = (over: Partial<Steer> = {}) =>
		createSteerer(m).laidFromAway({
			text: "",
			act: "laid",
			from: "machine",
			by: "to-do",
			want: `to-do:${QUEST}:${ID}`,
			raised: SAID,
			file: "f",
			...over,
		});
	return { waiting, state, reached, kept, said };
}

describe("the machine's word that a to-do is laid at the person's side, taken", () => {
	it("marks the item laid for the saying it names, starting no turn and telling the session nothing", () => {
		const one = sessionHolding([item(), item({ id: "beside", said: 7 })]);
		expect(one.kept().map(isLaid), "unmarked as written").toEqual([
			false,
			false,
		]);

		one.said();

		expect(one.kept().map((held) => [held.id, held.laid])).toEqual([
			[ID, SAID],
			["beside", undefined],
		]);
		expect(one.kept().map(isLaid)).toEqual([true, false]);
		expect(one.reached, "no turn, line, notice or presence").toEqual([]);
	});

	it("confirms nothing by the word for an earlier saying", () => {
		const one = sessionHolding([item()]);

		one.said({ raised: SAID - 1 });

		expect(one.kept().map(isLaid)).toEqual([false]);
	});

	it("leaves an item said again unconfirmed until the word for that saying", () => {
		const one = sessionHolding([item()]);
		one.said();
		const again = waitOnPerson(one.state.waiting, {
			id: ID,
			title: "Log in to eero",
			why: "The session there has gone",
			minutes: 2,
			doneWhen: { by: "person" },
			steps: ["Open the app"],
		});
		const anew = again.kept?.item.said ?? 0;
		expect(anew, "a later saying").toBeGreaterThan(SAID);

		expect(one.kept().map(isLaid), "said again").toEqual([false]);
		one.said();
		expect(one.kept().map(isLaid), "the earlier saying's word").toEqual([
			false,
		]);
		one.said({ raised: anew });
		expect(one.kept().map(isLaid), "this saying's word").toEqual([true]);
	});

	it("lets a settled item take its mark with it", () => {
		const one = sessionHolding([item()]);
		one.said();

		waitOnPerson(one.state.waiting, { id: ID, done: true });
		addWaiting(one.waiting, item({ said: SAID + 1 }));

		expect(one.kept().map(isLaid)).toEqual([false]);
	});

	it.each([
		[
			"another session's item",
			item({ owner: { session: "s-other", address: "D4E5F6" } }),
			{},
			QUEST,
		],
		[
			"another hypha's key",
			item(),
			{ want: `to-do:QEST-20261021-5GV2AH:${ID}` },
			QUEST,
		],
		["an item that no longer waits", item({ id: "beside" }), {}, QUEST],
		["a hypha this session has not loaded", item(), {}, ""],
	])("changes nothing for %s, and says so nowhere", (_, held, over, quest) => {
		const one = sessionHolding([held], quest);

		one.said(over);

		expect(one.kept()).toEqual([held]);
		expect(one.reached).toEqual([]);
	});

	it("keeps that this machine was sent the word, whether or not its key still matches", () => {
		const one = sessionHolding([item()]);
		expect(laidWordHeard(one.waiting), "never sent it").toBe(false);

		one.said({ want: `to-do:${QUEST}:gone`, raised: 3 });

		expect(laidWordHeard(one.waiting), "sent it now").toBe(true);
		expect(one.kept().map(isLaid), "and marks no item by it").toEqual([false]);
	});
});
