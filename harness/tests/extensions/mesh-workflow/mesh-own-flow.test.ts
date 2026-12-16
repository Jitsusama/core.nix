/**
 * What the mesh answers of a session's flow: the address it signs
 * with, the cells live on its mission, the questions open either way,
 * its waits, and whether it is paused.
 */

import { describe, expect, it } from "vitest";
import {
	askOwnFlow,
	OWN_FLOW_ASK,
} from "../../../lib/internal/session/own-flow-ask.ts";
import {
	cellIn,
	fromElsewhere,
	onQuest,
	peer,
	session,
	startSession,
} from "./support/mesh.ts";

describe("what the mesh holds of a session's flow", () => {
	it("names the address it signs with, and nobody where it is alone", async () => {
		const { emit } = await startSession();

		expect(askOwnFlow({ emit }, session)).toEqual({
			cell: "7M6JKG",
			web: [],
			questions: 0,
			asked: 0,
			waits: 0,
			paused: false,
		});
	});

	it("names the cells live on its quest, above it and under it, and no other", async () => {
		onQuest();
		cellIn("session-u", "UNDER1", ["#quest/5gv2ah/7m6jkg/under1"]);
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"]);
		cellIn("session-o", "OTHER1", ["#quest/other1", "#repo/tern"]);
		const { emit } = await startSession();

		expect(askOwnFlow({ emit }, session)?.web).toEqual(["5GV2AH", "UNDER1"]);
	});

	it("names no cell that only joined its quest's group to hear, nor one parked or paused", async () => {
		onQuest();
		cellIn("session-l", "LISTEN", ["#quest/5gv2ah/7m6jkg", "#quest/other1"], {
			joined: ["#quest/5gv2ah/7m6jkg"],
		});
		cellIn("session-p", "PARKED", ["#quest/5gv2ah"], { state: "parked" });
		cellIn("session-z", "PAUSED", ["#quest/5gv2ah"], { state: "paused" });
		const { emit } = await startSession();

		expect(askOwnFlow({ emit }, session)?.web).toEqual([]);
	});

	it("names the asker its record gives, where that cell is live", async () => {
		peer("session-k", ["KESTRL"], ["#quest/kestrl"]);
		const { emit } = await startSession();

		expect(askOwnFlow({ emit }, session, "KESTRL")?.web).toEqual(["KESTRL"]);
		expect(askOwnFlow({ emit }, session, "NOBODY")?.web).toEqual([]);
	});

	it("names no cell that has ended", async () => {
		onQuest();
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"], { gone: true });
		const { emit } = await startSession();

		expect(askOwnFlow({ emit }, session)?.web).toEqual([]);
	});

	it("counts the questions open either way", async () => {
		peer("session-w", ["WCJQSG"], []);
		const { emit } = await startSession();
		fromElsewhere({
			from: "WCJQSG",
			to: ["@7M6JKG"],
			intent: "question",
			text: "is it yours?",
		});
		fromElsewhere({
			from: "7M6JKG",
			to: ["@WCJQSG"],
			intent: "question",
			text: "one it asked itself",
		});
		fromElsewhere({
			from: "7M6JKG",
			to: ["@WCJQSG"],
			intent: "question",
			text: "and another",
		});

		const flow = askOwnFlow({ emit }, session);
		expect([flow?.questions, flow?.asked]).toEqual([1, 2]);
	});

	it("answers nothing of another session", async () => {
		const { emit } = await startSession();
		const ask = { session: "another-session" };

		emit(OWN_FLOW_ASK, ask);

		expect(ask).toEqual({ session: "another-session" });
	});
});
