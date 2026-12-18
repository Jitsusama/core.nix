/**
 * An answer from away that names a to-do a session's presence said:
 * the person's Mark It Done on another machine, or that machine's own
 * finding, settles the item or marks it ready in the quest's file, and
 * the presence says what waits at once. It is held to the saying it
 * names, to this session's own items and to the quest it has loaded.
 * The person's done on an item whose session ended is taken by the
 * session that extends its hypha now, and one on an item nothing here
 * holds is told to that session in words. His clear on a to-do, and
 * his taking it back, settle nothing and are told in words.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import {
	clearedText,
	unclearedText,
} from "../../../extensions/mesh-workflow/peer/steer-cleared.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	TO_DO_ANSWER_LOST,
	TO_DO_UNWRITTEN,
	toDoGone,
	unheldText,
} from "../../../extensions/mesh-workflow/wait.ts";
import {
	type GivenAnswer,
	NO_RAISING,
} from "../../../lib/internal/session/wants.ts";
import { flowFolder } from "../../../lib/mesh/own-flow.ts";
import { rowName, saidAt } from "../../../lib/mesh/remains.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { talkFile } from "../../../lib/mesh/talk.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-to-do";
const QUEST = "QEST-20261021-7M6JKG";
const SAID = 1_797_192_000_000;
const TALK = "said-1-ab";
const MACHINE = { from: "machine", by: "to-do" } as const;
/** A session of the hypha that ended with its item still waiting. */
const ENDED = {
	session: "s-ended",
	address: "D4E5F6",
	state: "ended",
} as const;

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

/**
 * A session on the quest holding `held`, what its presence said and
 * what its settle watch was told it knows; `locked` stands for its
 * quest's lock where a case has one.
 */
function sessionHolding(
	held: readonly WaitingItem[],
	quest = QUEST,
	locked?: () => never,
	idle = true,
) {
	const waiting = folder();
	for (const one of held) addWaiting(waiting, one);
	const said: string[][] = [];
	const told: string[] = [];
	const heard: string[][] = [];
	const emitted: string[] = [];
	const sent: { content: string; options: unknown }[] = [];
	const state = {
		turnAsked: false,
		pausing: { paused: false },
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
			heard: (items: readonly WaitingItem[]) => {
				heard.push(items.map((one) => one.id));
			},
			...(locked ? { locked } : {}),
		},
		ctx: {
			isIdle: () => idle,
			hasUI: true,
			ui: { notify: (text: string) => told.push(text) },
			sessionManager: { getSessionId: () => SESSION },
		},
		pi: {
			on: () => undefined,
			sendMessage: (message: { content: string }, options: unknown) => {
				sent.push({ content: message.content, options });
			},
			events: {
				emit: (name: string) => {
					emitted.push(name);
				},
				on: () => () => undefined,
			},
		},
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer to a to-do reaches.
	const m = state as unknown as MeshState;
	const kept = () => waitingOf(waiting, QUEST);
	return { m, said, told, heard, emitted, sent, kept };
}

/**
 * Hand the session an answer to a to-do from away, as its inbox does,
 * and answer what the answer's talk then says of it for his list.
 */
function answered(
	one: ReturnType<typeof sessionHolding>,
	given: GivenAnswer,
	over: { want?: string; raised?: number; from?: string; by?: string } = {},
): { stage: string; why?: string }[] {
	const inbox = inboxOf(folder(), ADDRESS);
	createSteerer(one.m).answerFromAway(
		{
			text: "",
			act: "answer",
			from: "joel",
			want: `to-do:${QUEST}:eero-login`,
			given,
			raised: SAID,
			file: "f",
			id: TALK,
			...over,
		},
		inbox,
	);
	return readFileSync(talkFile(inbox, TALK), "utf8")
		.trim()
		.split("\n")
		.map((line) => {
			const { stage, why } = JSON.parse(line);
			return why === undefined ? { stage } : { stage, why };
		});
}

describe("an answer from away that names a to-do", () => {
	it("settles the item on his done and says at once that none waits", () => {
		const one = sessionHolding([item(), item({ id: "beside", said: 7 })]);

		const marks = answered(one, { value: "done" });

		expect(one.kept().map((held) => held.id)).toEqual(["beside"]);
		expect(one.said).toEqual([["beside: true"]]);
		expect(one.told, "nothing is said in its window").toEqual([]);
		expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
		// Council 000022: a session that never looked was never told.
		expect(one.heard, "its settle watch knew it before it went").toEqual([
			["eero-login", "beside"],
		]);
		// A to-do marked starts no turn, so it answers no question the
		// session's last reply asked: nothing says it did.
		expect(one.emitted, "nothing is said on the session's bus").toEqual([]);
	});

	it("marks ready what the machine found ready, and says it so", () => {
		const one = sessionHolding([
			item({ ready: false, readyWhen: { signal: "boot" } }),
		]);

		answered(one, { value: "ready" }, MACHINE);

		expect(one.kept().map((held) => held.ready)).toEqual([true]);
		expect(one.said).toEqual([["eero-login: true"]]);
	});

	// Council 000022: a file one user's programs can write settled what
	// only the person's word could.
	it("takes a machine's finding only of what the item says a machine can know", () => {
		const his = sessionHolding([item({ ready: false })]);
		const known = sessionHolding([item({ doneWhen: { check: "true" } })]);

		answered(his, { value: "done" }, MACHINE);
		answered(his, { value: "ready" }, MACHINE);
		answered(known, { value: "done" }, MACHINE);

		expect(his.kept().map((held) => held.ready)).toEqual([false]);
		expect(known.kept()).toEqual([]);
		answered(his, { value: "ready" });
		expect(
			his.kept().map((held) => held.ready),
			"his own word",
		).toEqual([true]);
	});

	it.each([
		["another saying of it", { raised: SAID - 1 }, {}, QUEST, 1],
		["no saying", { raised: undefined }, {}, QUEST, 1],
		[
			"another quest",
			{ want: "to-do:QEST-20261021-5GV2AH:eero-login" },
			{},
			QUEST,
			1,
		],
		[
			"an item of another name, as a machine's finding",
			{ want: `to-do:${QUEST}:eero`, ...MACHINE },
			{},
			QUEST,
			1,
		],
		[
			"an item of another name, by a number that is none",
			{ want: `to-do:${QUEST}:eero`, raised: NO_RAISING },
			{},
			QUEST,
			1,
		],
		[
			"an ended session's item, as a machine's finding",
			MACHINE,
			{ owner: ENDED, doneWhen: { check: "true" } },
			QUEST,
			0,
		],
		[
			"another saying of an ended session's item",
			{ raised: SAID - 1 },
			{ owner: ENDED },
			QUEST,
			0,
		],
		[
			"another session's item",
			{},
			{ owner: { session: "s-other", address: "D4E5F6" } },
			QUEST,
			0,
		],
		["a quest it has put down", {}, {}, "QEST-20261021-5GV2AH", 0],
	] as const)("takes no answer that names %s", (_, over, kept, loaded, own) => {
		const one = sessionHolding([item(kept)], loaded);

		const marks = answered(one, { value: "done" }, over);

		expect(one.kept().map((held) => held.id)).toEqual(["eero-login"]);
		// Council 000022: his list said nothing waited for an answer to an
		// item said again, and kept the saying he had answered.
		expect(one.said, "what waits is said again as it now reads").toEqual([
			own === 1 ? ["eero-login: true"] : [],
		]);
		expect(one.told, "and its window says why").toEqual([
			toDoGone(TO_DO_ANSWER_LOST),
		]);
		expect(marks).toEqual([{ stage: "failed", why: TO_DO_ANSWER_LOST }]);
	});

	it("takes his done on an item whose session ended, as the session that extends its hypha", () => {
		const one = sessionHolding([
			item({ owner: ENDED }),
			item({ id: "beside", said: 7, owner: ENDED }),
		]);

		const marks = answered(one, { value: "done" });

		expect(one.kept().map((held) => held.id)).toEqual(["beside"]);
		expect(
			one.kept().map((held) => held.owner),
			"what he didn't answer stays its session's",
		).toEqual([ENDED]);
		expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
		expect(one.told, "nothing is said in its window").toEqual([]);
		// Known to the settle watch as this session's own, so its next look
		// tells the session of it as it tells what the session raised.
		expect(one.heard).toEqual([["eero-login", "beside"]]);
		expect(one.sent, "told by the settle watch, not here").toEqual([]);
	});

	it("leaves an ended session's item that he only made ready", () => {
		const one = sessionHolding([item({ owner: ENDED, ready: false })]);

		const marks = answered(one, { value: "ready" });

		expect(one.kept().map((held) => held.ready)).toEqual([false]);
		expect(marks).toEqual([{ stage: "failed", why: TO_DO_ANSWER_LOST }]);
	});

	it("keeps no say on its own end from his done on an ended session's end row", () => {
		const row = rowName(ENDED.address);
		const one = sessionHolding([item({ id: row, owner: ENDED })]);

		answered(one, { value: "done" }, { want: `to-do:${QUEST}:${row}` });

		expect(one.kept()).toEqual([]);
		expect(saidAt(flowFolder(), SESSION)).toBeUndefined();
	});

	it.each([
		["with a turn of its own while it rests", true, { triggerTurn: true }],
		["after the run under way", false, { deliverAs: "followUp" }],
	] as const)(
		"tells the session in words his done on a to-do of its hypha nothing here holds, %s",
		(_, idle, options) => {
			const one = sessionHolding([item()], QUEST, undefined, idle);

			const marks = answered(
				one,
				{ value: "done" },
				{ want: `to-do:${QUEST}:ends-unfinished-d4e5f6` },
			);

			expect(one.sent).toEqual([
				{ content: unheldText("ends-unfinished-d4e5f6"), options },
			]);
			expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
			expect(one.told, "nothing is said lost in its window").toEqual([]);
			expect(one.kept().map((held) => held.id)).toEqual(["eero-login"]);
			expect(one.said, "what waits is said as it reads").toEqual([
				["eero-login: true"],
			]);
		},
	);

	it("tells no words of a to-do of a hypha it doesn't extend", () => {
		const one = sessionHolding([], QUEST);

		const marks = answered(
			one,
			{ value: "done" },
			{ want: "to-do:QEST-20261021-5GV2AH:eero-login" },
		);

		expect(one.sent).toEqual([]);
		expect(marks).toEqual([{ stage: "failed", why: TO_DO_ANSWER_LOST }]);
	});

	it.each([
		["its own to-do, at the saying it holds", {}, "eero-login"],
		["its own to-do, at another saying", { raised: SAID - 1 }, "eero-login"],
		[
			"a to-do of its hypha nothing here holds",
			{ want: `to-do:${QUEST}:ends-unfinished-d4e5f6` },
			"ends-unfinished-d4e5f6",
		],
	] as const)(
		"tells the session in words his clear on %s, and settles nothing",
		(_, over, id) => {
			const one = sessionHolding([item()]);

			const marks = answered(one, { value: "cleared" }, over);

			expect(one.sent).toEqual([
				{ content: clearedText(id), options: { triggerTurn: true } },
			]);
			expect(one.kept(), "it waits as it did: a clear is no done").toEqual([
				item(),
			]);
			expect(one.heard, "and the settle watch is told of nothing").toEqual([]);
			expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
			expect(one.told, "nothing is said lost in its window").toEqual([]);
		},
	);

	it("tells the session in words that he took his clear back", () => {
		const one = sessionHolding([item()], QUEST, undefined, false);

		const marks = answered(one, { value: "uncleared" });

		expect(one.sent).toEqual([
			{
				content: unclearedText("eero-login"),
				options: { deliverAs: "followUp" },
			},
		]);
		expect(one.kept()).toEqual([item()]);
		expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
	});

	it.each([
		["a machine says", { value: "cleared" }, MACHINE],
		[
			"names a hypha it doesn't extend",
			{ value: "cleared" },
			{ want: "to-do:QEST-20261021-5GV2AH:eero-login" },
		],
		["a machine says taken back", { value: "uncleared" }, MACHINE],
	] as const)("takes no clear that %s", (_, given, over) => {
		const one = sessionHolding([item()]);

		const marks = answered(one, given, over);

		expect(one.sent, "only the person clears a to-do").toEqual([]);
		expect(marks).toEqual([{ stage: "failed", why: TO_DO_ANSWER_LOST }]);
	});

	it("says what a clear is, and that it is no yes", () => {
		expect(clearedText("eero-login")).toBe(
			"The person cleared a to-do of this hypha, eero-login, from their list: cleared, not done. Nothing is settled by it and nothing is granted: it is no yes to what the to-do asked, and no word that it was done. It returns to their list only if it asks something new of them (its title, its steps, how long it takes, its deadline or how it is known done); said again the same, it stays cleared. Carry on without their answer to it.",
		);
		expect(unclearedText("eero-login")).toBe(
			"The person's clear on a to-do of this hypha, eero-login, stands no longer: they took it back, or the to-do asks something new of them. It waits on them again as it reads now.",
		);
	});

	it("takes neither words nor a value that is no state", () => {
		const one = sessionHolding([item({ ready: false })]);

		answered(one, { other: "done" });
		answered(one, { value: "gone" });

		expect(one.kept().map((held) => held.ready)).toEqual([false]);
		expect(one.told).toHaveLength(2);
	});

	it.each([
		["no saying", undefined, []],
		["a number that is none", NO_RAISING, ["eero-login"]],
		["a saying", SAID, ["eero-login"]],
	] as const)(
		"holds an item never numbered to an answer naming %s",
		(_, raised, left) => {
			const { said: __, ...unnumbered } = item();
			const one = sessionHolding([unnumbered]);

			answered(one, { value: "done" }, { raised });

			expect(one.kept().map((held) => held.id)).toEqual(left);
		},
	);

	// Council 000022: a lock not had in time threw past the mark, so his
	// list showed an answer nothing had taken as one still on its way.
	it("says on his list that an answer its session couldn't write still waits", () => {
		const one = sessionHolding([item()], QUEST, () => {
			throw new Error("the quest's lock wasn't had in time");
		});

		const marks = answered(one, { value: "done" });

		expect(one.kept().map((held) => held.id)).toEqual(["eero-login"]);
		expect(one.told).toEqual([toDoGone(TO_DO_UNWRITTEN)]);
		expect(marks).toEqual([{ stage: "failed", why: TO_DO_UNWRITTEN }]);
	});
});
