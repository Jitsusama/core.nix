/**
 * What the mesh answers of a session itself when its own reading is
 * counted: the address it signs with, who asked each question put to
 * it that it has not answered, and how many waits it names.
 */

import { describe, expect, it } from "vitest";
import {
	askOwnOnMesh,
	OWN_ON_MESH_ASK,
} from "../../../lib/internal/session/own-on-mesh.ts";
import { fromElsewhere, peer, session, startSession } from "./support/mesh.ts";

describe("what the mesh holds of a session, for its own reading", () => {
	it("names the address it signs with, and counts nothing where nothing is put to it", async () => {
		const { emit } = await startSession();

		expect(askOwnOnMesh({ emit }, session)).toEqual({
			cell: "7M6JKG",
			unanswered: [],
			waits: 0,
			sought: { count: 0, by: 0 },
		});
	});

	it("counts the questions and findings put to it by address in the hour, and the cells that put them", async () => {
		peer("session-w", ["WCJQSG"], []);
		peer("session-x", ["XL4N3E"], []);
		const { emit } = await startSession();
		const put = (from: string, intent: "question" | "finding" | "fyi") =>
			fromElsewhere({ from, to: ["@7M6JKG"], intent, text: "a word" });
		put("XL4N3E", "question");
		put("XL4N3E", "finding");
		put("WCJQSG", "question");
		put("WCJQSG", "fyi");
		fromElsewhere({ from: "WCJQSG", intent: "question", text: "to everyone" });

		expect(askOwnOnMesh({ emit }, session)?.sought).toEqual({
			count: 3,
			by: 2,
		});
	});

	it("names who asked each question put to it that it has not answered, and none it asked", async () => {
		peer("session-w", ["WCJQSG"], []);
		peer("session-x", ["XL4N3E"], []);
		const { emit, tools } = await startSession();
		fromElsewhere({
			from: "XL4N3E",
			to: ["@7M6JKG"],
			intent: "question",
			text: "which head is next?",
		});
		const answered = fromElsewhere({
			from: "WCJQSG",
			to: ["@7M6JKG"],
			intent: "question",
			text: "is it yours?",
		});
		fromElsewhere({
			from: "WCJQSG",
			to: ["@XL4N3E"],
			intent: "question",
			text: "one put to another",
		});
		fromElsewhere({
			from: "7M6JKG",
			to: ["@WCJQSG"],
			intent: "question",
			text: "one it asked itself",
		});
		await tools.get("mesh_send")?.execute("call-1", {
			to: "WCJQSG",
			intent: "fyi",
			text: "mine",
			re: answered.id,
		});

		expect(askOwnOnMesh({ emit }, session)?.unanswered).toEqual(["XL4N3E"]);
	});

	it("counts the waits it names", async () => {
		peer("session-w", ["WCJQSG"], []);
		const { emit, tools } = await startSession();
		const hold = fromElsewhere({ intent: "hold", text: "hold qemu" });
		await tools.get("mesh_send")?.execute("call-1", {
			to: "WCJQSG",
			intent: "fyi",
			text: "my vm test waits on this",
			re: hold.id,
		});

		expect(askOwnOnMesh({ emit }, session)?.waits).toBe(1);
	});

	it("answers nothing of another session", async () => {
		const { emit } = await startSession();
		const ask = { session: "another-session" };

		emit(OWN_ON_MESH_ASK, ask);

		expect(ask).toEqual({ session: "another-session" });
	});
});
