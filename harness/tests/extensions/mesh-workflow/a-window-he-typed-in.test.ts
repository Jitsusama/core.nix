/**
 * A window the person typed in answers its peers as every cell does.
 * From 9 December 2026 such a window took no turn for what another
 * cell put to it; on 1 January 2027 one that five cells depended on
 * sat on nine questions for nine and a half hours, until he typed.
 * The person steers a cell by typing in it, and never stands between
 * it and its peers.
 */

import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { NOTED } from "../../../extensions/mesh-workflow/delivery.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { until } from "../../support/until.ts";
import {
	fixture,
	fromElsewhere,
	ownBoard,
	ownPresence,
	type Sent,
	send,
	startSession,
} from "./support/mesh.ts";

/** A log entry holding words a user said. */
const user = (content: string, id = "e1") => ({
	type: "message",
	id,
	message: { role: "user", content },
});

/** A screen that answers every call it takes with nothing. */
const ui = new Proxy({}, { get: () => () => undefined });

/** A pi of its own with a window, idle. */
const window = { hasUI: true, ui, isIdle: () => true };

/** A window the person opened and has typed in. */
const hisOwn = () => startSession({}, window, [user("fix the lock")]);

/** What the session was handed in full holding `text`. */
const handed = (sent: readonly Sent[], text: string) =>
	sent.filter(
		(one) =>
			one.message.customType === NOTED && one.message.content.includes(text),
	);

describe("a window the person typed in", () => {
	it.each([
		["question", "are you still on the lock?"],
		["hold", "hold heavy builds until I say"],
	] as const)("takes its turn for a peer's %s, idle", async (intent, text) => {
		const { sent } = await hisOwn();

		fromElsewhere({ intent, to: ["@7M6JKG"], text });

		await until("it is handed over", () => handed(sent, text).length === 1);
		expect(handed(sent, text)[0]?.options).toEqual({ triggerTurn: true });
	});

	it("takes its turn from the first line he types in it", async () => {
		const { fire, sent } = await startSession({}, window);
		const text = "are you still on the lock?";

		await fire("input", { text: "fix the lock", source: "interactive" });
		fromElsewhere({ intent: "question", to: ["@7M6JKG"], text });

		await until("it is handed over", () => handed(sent, text).length === 1);
		expect(handed(sent, text)[0]?.options).toEqual({ triggerTurn: true });
	});

	it("says it is answering a peer's question", async () => {
		const { sent } = await hisOwn();
		const text = "are you still on the lock?";

		fromElsewhere({ intent: "question", to: ["@7M6JKG"], text });

		await until("it is handed over", () => handed(sent, text).length === 1);
		await until("it says it is answering", () =>
			ownBoard().some((lease) => lease.kind === "answer"),
		);
		expect(handed(sent, text)[0]?.options, "handed with a turn").toEqual({
			triggerTurn: true,
		});
	});

	it("is asked again, with a turn, for a question left unanswered overnight", async () => {
		const { sent } = await startSession(
			{},
			window,
			[user("fix the lock")],
			undefined,
			undefined,
			undefined,
			20,
		);
		const text = "please carry the lint fix onto main";
		fromElsewhere({ intent: "question", to: ["@7M6JKG"], text });
		await until("it took its turn", () => handed(sent, text).length === 1);

		vi.useFakeTimers({ toFake: ["Date"] });
		try {
			vi.setSystemTime(Date.now() + 5 * 60 * 1000 + 1000);
			await vi.waitFor(() =>
				expect(handed(sent, "Asked again")).toHaveLength(1),
			);
		} finally {
			vi.useRealTimers();
		}
		expect(handed(sent, "Asked again")[0]?.options).toEqual({
			triggerTurn: true,
		});
	});

	it("says in its presence only that he drove it", async () => {
		await hisOwn();

		await until(
			"its presence says he drove it",
			() => ownPresence()?.driven === true,
		);
		expect(ownPresence(), "its presence").not.toHaveProperty("ownWindow");
	});
});

describe("a sender to a window its person typed in", () => {
	it("is told only what any sender is, and never sent to the person", async () => {
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "session-p",
			addresses: ["85PKB2"],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			driven: true,
			stewardedBy: "WCJQSG",
			at: new Date().toISOString(),
		});
		const { tools } = await startSession();

		const answer = await send(tools, "85PKB2", "question", "which lock?");

		expect(answer).not.toContain("own window");
		expect(answer).not.toContain("to: person");
	});
});
