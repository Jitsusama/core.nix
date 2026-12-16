/**
 * What the mesh answers of a session's flow: the address it signs
 * with, the cells live on its mission, the questions open either way,
 * its waits, and whether it is paused.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	askOwnFlow,
	OWN_FLOW_ASK,
} from "../../../lib/internal/session/own-flow-ask.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import {
	cellIn,
	fixture,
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
			twins: [],
			askerEnded: false,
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

	it("names as twins the cells live on its own quest, and none above or under it", async () => {
		onQuest();
		cellIn("session-t", "TWIN01", ["#quest/5gv2ah/7m6jkg"]);
		cellIn("session-a", "5GV2AH", ["#quest/5gv2ah"]);
		cellIn("session-u", "UNDER1", ["#quest/5gv2ah/7m6jkg/under1"]);
		const { emit } = await startSession();

		expect(askOwnFlow({ emit }, session)?.twins).toEqual(["TWIN01"]);
	});

	it("says the asker its record gives has ended where its presence names an end", async () => {
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "session-k",
			addresses: ["KESTRL"],
			groups: ["#quest/kestrl"],
			joined: [],
			worksOn: "",
			owns: [],
			busy: false,
			ended: new Date().toISOString(),
			at: new Date().toISOString(),
		});
		peer("session-o", ["OSPREY"], ["#quest/osprey"]);
		const { emit } = await startSession();

		expect(
			askOwnFlow({ emit }, session, "KESTRL")?.askerEnded,
			"its presence names an end",
		).toBe(true);
		expect(
			askOwnFlow({ emit }, session, "OSPREY")?.askerEnded,
			"a live asker has not ended",
		).toBe(false);
	});

	it("names the cell among those its remains were put to that answered them", async () => {
		peer("session-k", ["KESTRL"], ["#quest/kestrl"]);
		const { emit } = await startSession();
		fromElsewhere({
			from: "KESTRL",
			to: ["@7M6JKG"],
			intent: "fyi",
			re: "1797400000000-abcd1234",
			text: "taken: I hold what it left.",
		});
		const put = { id: "1797400000000-abcd1234", to: ["KESTRL", "HARBOR"] };

		expect(askOwnFlow({ emit }, session, undefined, put)?.taken).toBe("KESTRL");
		expect(
			askOwnFlow({ emit }, session, undefined, { ...put, id: "another" })
				?.taken,
		).toBeUndefined();
	});

	it("answers nothing of another session", async () => {
		const { emit } = await startSession();
		const ask = { session: "another-session" };

		emit(OWN_FLOW_ASK, ask);

		expect(ask).toEqual({ session: "another-session" });
	});
});
