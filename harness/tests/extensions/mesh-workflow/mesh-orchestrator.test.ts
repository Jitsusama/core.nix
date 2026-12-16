/**
 * A peer whose hypha still carries an old orchestrator mark, or sits
 * below one: no session answers to another, so the mark changes
 * nothing of what it is told, what keeps it from parking or what wakes
 * it.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { QUEST_CONCLUDED } from "../../../lib/internal/quest/fields/concluded.ts";
import { SESSION_ON_NO_MODEL } from "../../../lib/internal/session/no-model.ts";
import { PARK_ASK } from "../../../lib/internal/session/park.ts";
import { WAKERS_ASK } from "../../../lib/internal/session/wakers.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { SAID_BY_THE_MESH } from "../../../lib/mesh/unanswered.ts";
import {
	caughtUp,
	fixture,
	fromElsewhere,
	onQuest,
	peer,
	send,
	session,
	startSession,
	stewarded,
} from "./support/mesh.ts";

/**
 * This peer on its hypha, 7M6JKG, which still carries a mark, with
 * 85PKB2 a session whose presence, written by an older harness, names
 * it as its orchestrator, in the state given.
 */
function leading(state: "listening" | "parked" = "listening") {
	orchestratingQuest();
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: "session-l",
		addresses: ["85PKB2"],
		groups: ["#orchestration/7m6jkg"],
		orchestratedBy: "7M6JKG",
		state,
		worksOn: "",
		owns: [],
		busy: false,
		at: new Date().toISOString(),
	} as Presence);
}

/** The fixture's hypha, 7M6JKG, given the mark that once made it orchestrate. */
function orchestratingQuest() {
	onQuest();
	writeFileSync(
		join(fixture.paths.quests, "QEST-20261021-7M6JKG", "README.md"),
		"---\nid: QEST-20261021-7M6JKG\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\norchestrator: true\n---\n# QEST-20261021-7M6JKG\n",
	);
}

describe("a session on a hypha that still carries an orchestrator mark", () => {
	// Until 16 December the mesh itself told the session a mark above
	// named, or with no mark the cell above this one talked with most,
	// each time a quest or document ended: a report up, sent with no
	// model's say. An ending is on its quest's own record, which any cell
	// reads, so the mesh sends it to no cell above, marked or not.
	it.each([
		["a mark on the quest above", "orchestrator: true\n"],
		["the person's steward above", "steward: true\n"],
		["nothing marked above", ""],
	])("tells no cell above of an ending, with %s", async (_with, mark) => {
		onQuest();
		writeFileSync(
			join(fixture.paths.quests, "QEST-20261021-5GV2AH", "README.md"),
			`---\nid: QEST-20261021-5GV2AH\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n${mark}---\n# QEST-20261021-5GV2AH\n`,
		);
		peer("session-o", ["5GV2AH"], []);
		const { emit } = await startSession();
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));

		emit(QUEST_CONCLUDED, {
			how: "concluded",
			ids: ["PLAN-20261021-AAAAAA"],
			said: "Now concluded on plan PLAN-20261021-AAAAAA (The Plan).",
		});

		expect(transport.ids()).toEqual([]);
	});

	// Until 16 December a session on a marked hypha was the orchestrator
	// of every hypha below: idle, it took a turn for what their sessions
	// found and landed, and it glanced at news their presence already
	// carried. It is a peer like any other now, so a finding or news sent
	// to it waits for its next turn, whoever sent it.
	it("starts no turn, idle, for what a session an old presence says it leads finds or lands", async () => {
		leading();
		const { sent } = await startSession({}, { isIdle: () => true });

		fromElsewhere({ to: ["@7M6JKG"], from: "85PKB2", text: "#920 is merged." });
		fromElsewhere({
			to: ["@7M6JKG"],
			from: "85PKB2",
			intent: "finding",
			text: "the launcher drops a landing's url",
		});

		const handed = () => sent.map((one) => one.message.content).join("\n");
		await vi.waitFor(() => expect(handed()).toContain("landing's url"));
		expect(handed()).toContain("#920");
		expect(
			sent.map((one) => one.options),
			"each handed with no turn",
		).toEqual(sent.map(() => ({ triggerTurn: false })));
	});

	// Until then it was refused a park while a session it led was at
	// work, since their findings were its to pass on. Each cell tells the
	// person itself, so nothing of another's work keeps it from parking.
	it("parks, whatever an old presence says it leads, while that session is at work", async () => {
		leading();
		const { emit } = await startSession();
		await caughtUp(emit);

		for (const more of [{}, { restart: true }, { goesOn: true }]) {
			const ask = { session, refusals: [] as string[], ...more };
			emit(PARK_ASK, ask);
			expect(ask.refusals, JSON.stringify(more)).toEqual([]);
		}
	});

	it("names no session it leads as what will wake it", async () => {
		leading();
		const { emit } = await startSession();
		const ask = { session, wakers: [] as string[] };

		emit(WAKERS_ASK, ask);
		expect(ask.wakers).toEqual([]);
	});

	it("says nothing of itself as heading anything, and names no session above it", async () => {
		leading();
		await startSession();

		const own = Object.keys(
			createPresences(join(fixture.paths.mesh, "presence")).of(session) ?? {},
		);
		expect(own).toContain("addresses");
		expect(own).not.toContain("orchestrates");
		expect(own).not.toContain("orchestratedBy");
	});

	// A session on no model answers nothing, and only the person can
	// choose it one, so it is told to the cell that carries what needs
	// the person, his steward, and to no cell a mark names.
	it("tells the person's steward once, as a finding, when its session is on no model", async () => {
		stewarded();
		const lost = {
			when: "start",
			model: "proxied/faux-1",
			why: "its provider has no auth configured",
		};
		const { emit } = await startSession(
			{},
			{},
			[],
			undefined,
			undefined,
			(early) => early(SESSION_ON_NO_MODEL, lost),
		);
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));

		emit(SESSION_ON_NO_MODEL, { ...lost, when: "before a turn" });

		expect(transport.ids()).toHaveLength(1);
		const told = transport.read(transport.ids()[0] ?? "");
		expect(told).toMatchObject({ to: ["@5GV2AH"], intent: "finding" });
		expect(told?.text).toContain("on no model");
		expect(told?.text).toContain(
			"proxied/faux-1, which can't be set back: its provider has no auth configured.",
		);
		// By this the unanswered view knows the line for none of the peer's.
		expect(told?.text).toContain(`${told?.from}${SAID_BY_THE_MESH}`);
	});

	it("tells nobody a session is on no model where no steward is live, marked above or not", async () => {
		onQuest();
		writeFileSync(
			join(fixture.paths.quests, "QEST-20261021-5GV2AH", "README.md"),
			"---\nid: QEST-20261021-5GV2AH\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\norchestrator: true\n---\n# QEST-20261021-5GV2AH\n",
		);
		peer("session-o", ["5GV2AH"], []);
		const { emit } = await startSession();
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));

		emit(SESSION_ON_NO_MODEL, { when: "before a turn" });

		expect(transport.ids()).toEqual([]);
	});
	// Until 16 December a question an orchestrator sent that limited a
	// verdict in the person's name without its source was said to its
	// sender, since its question was an order to the sessions it led.
	// No session orders another: a question is a peer's ask, weighed as
	// one, and a start's note is still read for such a limit
	// (lib/orchestration/unasked-limits.ts).
	it("sends a question that limits a verdict as any peer's ask, with no word on it", async () => {
		leading();
		const { tools } = await startSession();
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));

		const sent = await send(
			tools,
			"85PKB2",
			"question",
			"Post it in Joel's name. Post no approval or block that Joel didn't ask for: a comment review.",
		);

		expect(sent).toMatch(/^Sent as /);
		expect(sent).not.toContain("limits a verdict");
		expect(transport.ids()).toHaveLength(1);
	});
});
