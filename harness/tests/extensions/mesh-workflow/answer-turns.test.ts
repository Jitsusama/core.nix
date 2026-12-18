/** The first answer to a question in a long conversation. */
import { copyFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import {
	fixture,
	fromElsewhere,
	pausedByItsPerson,
	peer,
	sentOut,
	startSession,
} from "./support/mesh.ts";

const home = "@7M6JKG";
const beside = [home, "@P9R1KI", "@5GV2AH"];

/** Relay the question and its answer unchanged between two mesh folders. */
function relayed(reply: {
	to: string[];
	re: string;
	text: string;
	intent: "fyi" | "finding";
}) {
	const here = join(fixture.paths.mesh, "messages");
	const there = join(fixture.root, "osprey");
	mkdirSync(there, { recursive: true });
	const question = `${reply.re}.json`;
	copyFileSync(join(here, question), join(there, question));
	const answer = folderTransport(there).send({
		from: "WCJQSG",
		pid: 1,
		...reply,
	});
	const file = `${answer.id}.json`;
	copyFileSync(join(there, file), join(here, file));
	return answer;
}

async function asking(remote = false, branch: unknown[] = []) {
	if (remote) {
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "session-w",
			addresses: ["WCJQSG"],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			machine: "osprey",
			relayedFrom: "kestrel",
			state: "listening",
			at: new Date().toISOString(),
		});
	} else peer("session-w", ["WCJQSG"], []);
	const session = await startSession({}, { isIdle: () => true }, branch);
	const ask = async (text: string, re?: string) => {
		await session.tools.get("mesh_send")?.execute("ask", {
			to: "WCJQSG",
			intent: "question",
			text,
			re,
		});
		const sent = sentOut().find((one) => one.text === text);
		if (!sent) throw new Error("question not sent");
		return sent.id;
	};
	const chain = async () => {
		let re = await ask("May I start?");
		for (const step of ["build", "merge"]) {
			const yes = fromElsewhere({
				to: beside,
				re,
				text: `Yes, before the ${step}`,
			});
			await vi.waitFor(() =>
				expect(session.sent.at(-1)?.message.content).toContain(yes.text),
			);
			re = await ask(`May I ${step}?`, yes.id);
		}
		return re;
	};
	return { ...session, ask, chain };
}

describe("an answer to this session's question", () => {
	it.each([
		{ remote: true, to: beside, after: "reload", intent: "fyi" },
		{ remote: false, to: [home], after: "compact", intent: "finding" },
		{ remote: true, to: [home], after: "compact", intent: "fyi" },
		{ remote: false, to: beside, after: "neither", intent: "fyi" },
	] as const)(
		"starts a turn five replies down: %o",
		async ({ remote, to, after, intent }) => {
			const { sent, entries, chain, fire, reload } = await asking(remote);
			const re = await chain();
			if (after === "reload") await reload();
			if (after === "compact") await fire("session_compact");
			const answer = (remote ? relayed : fromElsewhere)({
				to: [...to],
				re,
				intent,
				text: "Yes, go ahead",
			});
			await vi.waitFor(() =>
				expect(sent.at(-1)?.message.content).toContain(answer.text),
			);
			expect(sent.at(-1)?.options).toEqual({ triggerTurn: true });
			expect(
				entries.filter((one) => one.type === "mesh-answer-turn").at(-1)?.data,
			).toEqual({
				id: answer.id,
				re,
				turn: true,
				why: "answering this peer's question",
			});
			fromElsewhere({ to: [...to], re, text: "One more thing" });
			await vi.waitFor(() =>
				expect(sent.at(-1)?.message.content).toContain("One more thing"),
			);
			expect(sent.at(-1)?.options).toEqual({ triggerTurn: false });
			expect(
				entries.filter((one) => one.type === "mesh-answer-turn"),
			).toHaveLength(4);
		},
	);

	it("takes the same words for a new question but not twice for one", async () => {
		const { sent, ask, entries } = await asking();
		for (const step of ["build", "merge"]) {
			const re = await ask(`May I ${step}?`);
			fromElsewhere({ to: [home], re, text: "Yes" });
			await vi.waitFor(() =>
				expect(sent).toHaveLength(step === "build" ? 1 : 2),
			);
			expect(sent.at(-1)?.options).toEqual({ triggerTurn: true });
			if (step === "merge") {
				fromElsewhere({ to: [home], re, text: "Yes" });
				await vi.waitFor(() =>
					expect(
						entries.filter((one) => one.type === "mesh-answer-turn"),
					).toHaveLength(3),
				);
				expect(sent).toHaveLength(2);
				expect(
					entries.filter((one) => one.type === "mesh-answer-turn").at(-1)?.data,
				).toMatchObject({
					re,
					turn: false,
					why: expect.stringContaining("said already"),
				});
			}
		}
	});

	it("leaves a question answering a question under the existing question rule", async () => {
		const { sent, chain } = await asking();
		const re = await chain();
		fromElsewhere({ to: [home], re, intent: "question", text: "Which build?" });
		await vi.waitFor(() => expect(sent).toHaveLength(3));
		expect(sent.at(-1)?.options).toEqual({ triggerTurn: true });
		fromElsewhere({ to: [home], re, text: "A late reply" });
		await vi.waitFor(() => expect(sent).toHaveLength(4));
		expect(sent.at(-1)?.options).toEqual({ triggerTurn: false });
	});

	it("keeps asking past four replies when each reply is another question", async () => {
		const { sent, ask } = await asking();
		let re = await ask("Ready?");
		for (const step of ["build", "test", "merge"]) {
			const question = fromElsewhere({
				to: [home],
				re,
				intent: "question",
				text: "Which one?",
			});
			await vi.waitFor(() =>
				expect(sent.at(-1)?.message.content).toContain(question.id.slice(-8)),
			);
			expect(sent.at(-1)?.options).toEqual({ triggerTurn: true });
			re = await ask(`The ${step}. Ready?`, question.id);
		}
		expect(sent).toHaveLength(3);
	});

	it("does not lift a pause", async () => {
		pausedByItsPerson();
		const { sent, ask, entries } = await asking();
		const re = await ask("Ready?");
		const answer = fromElsewhere({ to: [home], re, text: "Ready" });
		await vi.waitFor(() => expect(sent).toHaveLength(1));
		expect(sent[0]?.options).toEqual({ triggerTurn: false });
		expect(
			entries
				.filter((one) => one.type === "mesh-answer-turn")
				.map((one) => one.data),
		).toEqual([{ id: answer.id, re, turn: false, why: "paused" }]);
	});

	it("does not turn for a reply to news", async () => {
		const { tools, sent } = await asking();
		await tools
			.get("mesh_send")
			?.execute("news", { to: "WCJQSG", intent: "fyi", text: "Built" });
		const re = sentOut()[0]?.id;
		expect(re).toBeDefined();
		fromElsewhere({ to: [home], re, text: "Good" });
		await vi.waitFor(() => expect(sent).toHaveLength(1));
		expect(sent[0]?.options).toEqual({ triggerTurn: false });
	});

	it("remembers the first turn across a reload", async () => {
		const branch: unknown[] = [];
		const { sent, chain, entries, reload } = await asking(false, branch);
		const re = await chain();
		fromElsewhere({ to: [home], re, text: "Ready" });
		await vi.waitFor(() => expect(sent).toHaveLength(3));
		expect(sent.at(-1)?.options).toEqual({ triggerTurn: true });
		for (const { type, data } of entries)
			branch.push({ type: "custom", customType: type, data });
		await reload();
		fromElsewhere({ to: [home], re, text: "A second reply" });
		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain("A second reply"),
		);
		expect(sent.at(-1)?.options).toEqual({ triggerTurn: false });
	});

	it("warns even when the message exists but asked no question", async () => {
		const { tools } = await asking();
		const news = fromElsewhere({ to: [home], text: "Built" });
		const answer = await tools.get("mesh_send")?.execute("answer", {
			to: "WCJQSG",
			intent: "finding",
			text: "It works",
			re: news.id,
		});
		expect(answer?.content[0]?.text).toContain(
			"This reply starts no turn for the asker",
		);
	});

	it("tells the sender when no question can be matched", async () => {
		const { tools, entries } = await asking();
		const answer = await tools.get("mesh_send")?.execute("answer", {
			to: "WCJQSG",
			intent: "fyi",
			text: "Go ahead",
			re: "ffffffff",
		});
		expect(answer?.content[0]?.text).toContain(
			"This reply starts no turn for the asker",
		);
		expect(
			entries
				.filter((one) => one.type === "mesh-answer-turn")
				.map((one) => one.data),
		).toEqual([{ id: sentOut()[0]?.id, turn: false, why: "unknown question" }]);
	});
});
