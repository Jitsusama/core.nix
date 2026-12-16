/**
 * The little of a log's entry that a page of a session's history
 * shows: a list of what is kept, so nothing an entry gains later is
 * carried by chance.
 */

import { describe, expect, it } from "vitest";
import { leanEntry } from "../../../../lib/internal/logs/record-lean.ts";

const AT = { timestamp: "2026-12-11T20:04:00.000Z" };

describe("an entry said lean", () => {
	it("keeps what a person typed whole, as a string or as parts, and a picture's place", () => {
		expect(
			leanEntry({
				type: "message",
				id: "e1",
				parentId: null,
				...AT,
				message: { role: "user", content: "x".repeat(3000), timestamp: 1 },
			}),
		).toEqual({
			type: "message",
			id: "e1",
			parentId: null,
			...AT,
			message: { role: "user", content: "x".repeat(3000), timestamp: 1 },
		});
		expect(
			leanEntry({
				type: "message",
				id: "e2",
				parentId: "e1",
				message: {
					role: "user",
					content: [
						{ type: "text", text: "Look at this" },
						{ type: "image", data: "AAAA", mimeType: "image/png" },
					],
				},
			}),
		).toEqual({
			type: "message",
			id: "e2",
			parentId: "e1",
			message: {
				role: "user",
				content: [
					{ type: "text", text: "Look at this" },
					{ type: "image", mimeType: "image/png" },
				],
			},
		});
	});

	// A picture is megabytes of a log, and a page draws only that one
	// stood there.
	it("never keeps a picture itself, whatever else its part holds", () => {
		const lean = leanEntry({
			type: "message",
			id: "e2",
			parentId: "e1",
			message: {
				role: "user",
				content: [
					{ type: "image", data: "AAAA", mimeType: "image/png", url: "u" },
					{ type: "image", data: "BBBB", mimeType: 7 },
				],
			},
		});

		expect(lean.message).toEqual({
			role: "user",
			content: [{ type: "image", mimeType: "image/png" }, { type: "image" }],
		});
		expect(JSON.stringify(lean)).not.toMatch(/AAAA|BBBB/u);
	});

	// A kind is a word a log's writer chose, so only one shaped as a
	// kind is kept: any other is megabytes a record must not carry.
	it("keeps a picture's kind only where it is shaped as one", () => {
		const lean = leanEntry({
			type: "message",
			id: "e2",
			parentId: "e1",
			message: {
				role: "user",
				content: [
					{ type: "image", mimeType: `image/png;${"A".repeat(4000)}` },
					{ type: "image", mimeType: "image/png\nsaid" },
					{ type: "image", mimeType: "IMAGE/PNG" },
					{ type: "image", mimeType: "image/svg+xml" },
				],
			},
		});

		expect(lean.message).toEqual({
			role: "user",
			content: [
				{ type: "image" },
				{ type: "image" },
				{ type: "image" },
				{ type: "image", mimeType: "image/svg+xml" },
			],
		});
	});

	// The bound is what holds a megabyte out: each side at its longest
	// is kept, and one letter more on either, or anything ahead, is not.
	it("holds a kind to its two lengths and to the whole string", () => {
		const longest = `${"a".repeat(16)}/${"b".repeat(48)}`;
		const kinds = [
			longest,
			`${"a".repeat(17)}/png`,
			`image/${"b".repeat(49)}`,
			"!image/png",
			"image/png/more",
		];
		const lean = leanEntry({
			type: "message",
			id: "e2",
			parentId: "e1",
			message: {
				role: "user",
				content: kinds.map((mimeType) => ({ type: "image", mimeType })),
			},
		});

		expect(lean.message).toEqual({
			role: "user",
			content: [
				{ type: "image", mimeType: longest },
				{ type: "image" },
				{ type: "image" },
				{ type: "image" },
				{ type: "image" },
			],
		});
	});

	it("keeps a thought and a picture where each stood between other parts", () => {
		const turn = leanEntry({
			type: "message",
			id: "e3",
			parentId: "e2",
			message: {
				role: "assistant",
				content: [
					{ type: "text", text: "first" },
					{ type: "thinking", thinking: "a thought", thinkingSignature: "s" },
					{ type: "text", text: "last" },
				],
			},
		});
		const line = leanEntry({
			type: "message",
			id: "e4",
			parentId: "e3",
			message: {
				role: "user",
				content: [
					{ type: "text", text: "before" },
					{ type: "image", data: "AAAA", mimeType: "image/png" },
					{ type: "text", text: "after" },
				],
			},
		});

		expect(turn.message).toEqual({
			role: "assistant",
			content: [
				{ type: "text", text: "first" },
				{ type: "thinking", thinking: "a thought" },
				{ type: "text", text: "last" },
			],
		});
		expect(line.message).toEqual({
			role: "user",
			content: [
				{ type: "text", text: "before" },
				{ type: "image", mimeType: "image/png" },
				{ type: "text", text: "after" },
			],
		});
	});

	it("keeps what a model wrote and thought whole, a call's name and the start of each of its words", () => {
		expect(
			leanEntry({
				type: "message",
				id: "e3",
				parentId: "e2",
				...AT,
				message: {
					role: "assistant",
					model: "a-model",
					usage: { input: 9 },
					stopReason: "toolUse",
					responseId: "r",
					content: [
						{
							type: "thinking",
							thinking: "h".repeat(3000),
							thinkingSignature: "s",
						},
						{ type: "text", text: "y".repeat(2000), textSignature: "t" },
						{
							type: "toolCall",
							id: "call-1",
							name: "bash",
							arguments: {
								command: "z".repeat(1500),
								timeout: 30,
								env: { A: "b" },
							},
						},
					],
				},
			}),
		).toEqual({
			type: "message",
			id: "e3",
			parentId: "e2",
			...AT,
			message: {
				role: "assistant",
				content: [
					{ type: "thinking", thinking: "h".repeat(3000) },
					{ type: "text", text: "y".repeat(2000) },
					{
						type: "toolCall",
						id: "call-1",
						name: "bash",
						arguments: { command: "z".repeat(1024) },
					},
				],
				stopReason: "toolUse",
			},
		});
	});

	// A thought its provider withheld holds no words of the model's,
	// only what the provider reads back; one with no words holds nothing.
	it("keeps no thought that was withheld, that has no words or that is no text", () => {
		const lean = leanEntry({
			type: "message",
			id: "e3",
			parentId: "e2",
			message: {
				role: "assistant",
				content: [
					{
						type: "thinking",
						thinking: "withheld",
						thinkingSignature: "sealed",
						redacted: true,
					},
					{ type: "thinking", thinking: "", thinkingSignature: "s" },
					{ type: "thinking", thinking: 7 },
					{ type: "text", text: "said" },
				],
			},
		});

		expect(lean.message).toEqual({
			role: "assistant",
			content: [{ type: "text", text: "said" }],
		});
	});

	it("keeps no thought a person's line holds", () => {
		const lean = leanEntry({
			type: "message",
			id: "e2",
			parentId: "e1",
			message: {
				role: "user",
				content: [
					{ type: "thinking", thinking: "not a model's" },
					{ type: "text", text: "typed" },
				],
			},
		});

		expect(lean.message).toEqual({
			role: "user",
			content: [{ type: "text", text: "typed" }],
		});
	});

	it("keeps of a tool's answer its name, whether it failed and each picture's place, and its start only where it failed", () => {
		const answer = (isError: boolean) => ({
			type: "message",
			id: "e4",
			parentId: "e3",
			message: {
				role: "toolResult",
				toolCallId: "call-1",
				toolName: "bash",
				isError,
				details: { exitCode: 1 },
				content: [
					{ type: "text", text: "a".repeat(1000) },
					{ type: "image", data: "AAAA", mimeType: "image/png" },
					{ type: "text", text: "b".repeat(1000) },
				],
			},
		});

		expect(leanEntry(answer(false))).toEqual({
			type: "message",
			id: "e4",
			parentId: "e3",
			message: {
				role: "toolResult",
				toolCallId: "call-1",
				toolName: "bash",
				isError: false,
				content: [{ type: "image", mimeType: "image/png" }],
			},
		});
		expect(leanEntry(answer(true))).toEqual({
			type: "message",
			id: "e4",
			parentId: "e3",
			message: {
				role: "toolResult",
				toolCallId: "call-1",
				toolName: "bash",
				isError: true,
				content: [
					// Its two parts each from a line of its own, as a page of a
					// log on its own machine reads them.
					{ type: "text", text: `${"a".repeat(1000)}\n${"b".repeat(23)}` },
					{ type: "image", mimeType: "image/png" },
				],
			},
		});
	});

	it("says no content of a tool's answer that passed and held no picture", () => {
		const lean = leanEntry({
			type: "message",
			id: "e4",
			parentId: "e3",
			message: {
				role: "toolResult",
				toolCallId: "call-1",
				toolName: "read",
				isError: false,
				content: [{ type: "text", text: "a file" }],
			},
		});

		expect(lean.message).toEqual({
			role: "toolResult",
			toolCallId: "call-1",
			toolName: "read",
			isError: false,
		});
	});

	it("cuts on a whole character, never through one", () => {
		const said = leanEntry({
			type: "custom_message",
			id: "e5",
			parentId: "e4",
			customType: "a-note",
			display: true,
			details: { more: 1 },
			content: `${"x".repeat(1023)}é and more`,
		});

		expect(said).toEqual({
			type: "custom_message",
			id: "e5",
			parentId: "e4",
			display: true,
			content: "x".repeat(1023),
		});
	});

	it("keeps of a note its start and whether it is shown, from parts too", () => {
		expect(
			leanEntry({
				type: "custom_message",
				id: "e6",
				parentId: "e5",
				customType: "a-note",
				display: false,
				content: [
					{ type: "text", text: "One. " },
					{ type: "image", data: "AAAA", mimeType: "image/png" },
					{ type: "text", text: "Two." },
				],
			}),
		).toEqual({
			type: "custom_message",
			id: "e6",
			parentId: "e5",
			display: false,
			content: "One. \nTwo.",
		});
	});

	it("keeps of a compaction how much it summarised, and never the summary", () => {
		expect(
			leanEntry({
				type: "compaction",
				id: "e7",
				parentId: "e6",
				summary: "s".repeat(9000),
				firstKeptEntryId: "e3",
				tokensBefore: 181_000,
				details: {},
			}),
		).toEqual({
			type: "compaction",
			id: "e7",
			parentId: "e6",
			tokensBefore: 181_000,
		});
	});

	it("keeps of a rollover's record the log it rolled from and where its talk had come to, and of any other record its kind alone", () => {
		const before = { parentSession: "/logs/before.jsonl", parentLeaf: "e5" };
		expect(
			leanEntry({
				type: "custom",
				id: "e8",
				parentId: "e7",
				customType: "session-rollover",
				data: { ...before, at: 7, why: "long" },
			}),
		).toEqual({
			type: "custom",
			id: "e8",
			parentId: "e7",
			customType: "session-rollover",
			data: before,
		});
		expect(
			leanEntry({
				type: "custom",
				id: "e8",
				customType: "session-rollover",
				data: { parentSession: "/logs/before.jsonl" },
			}).data,
			"a record that names no entry",
		).toEqual({ parentSession: "/logs/before.jsonl" });
		expect(
			leanEntry({
				type: "custom",
				id: "e9",
				parentId: "e8",
				customType: "a-ledger",
				data: { secret: "kept out" },
			}),
		).toEqual({ type: "custom", id: "e9", parentId: "e8" });
	});

	it("keeps of a kind it does not know its id, its parent and its kind alone", () => {
		expect(
			leanEntry({
				type: "a-new-kind",
				id: "e10",
				parentId: "e9",
				payload: { large: "x".repeat(500) },
			}),
		).toEqual({ type: "a-new-kind", id: "e10", parentId: "e9" });
		expect(
			leanEntry({
				type: "message",
				id: "e11",
				message: { role: "a-new-role", command: "ls", output: "o" },
			}),
		).toEqual({
			type: "message",
			id: "e11",
			message: { role: "a-new-role" },
		});
	});

	it("keeps what pairs a call with its answer, and why a turn ended", () => {
		expect(
			leanEntry({
				type: "message",
				id: "e9",
				parentId: "e8",
				message: {
					role: "assistant",
					content: [
						{ type: "toolCall", id: "call-1", name: "bash", arguments: {} },
					],
					stopReason: "error",
					errorMessage: "y".repeat(3000),
					usage: { input: 1 },
				},
			}),
		).toEqual({
			type: "message",
			id: "e9",
			parentId: "e8",
			message: {
				role: "assistant",
				content: [
					{ type: "toolCall", id: "call-1", name: "bash", arguments: {} },
				],
				stopReason: "error",
				errorMessage: "y".repeat(1024),
			},
		});
		expect(
			leanEntry({
				type: "message",
				id: "e10",
				parentId: "e9",
				message: {
					role: "toolResult",
					toolCallId: "call-1",
					toolName: "bash",
					isError: false,
					content: [{ type: "text", text: "done" }],
				},
			}),
		).toEqual({
			type: "message",
			id: "e10",
			parentId: "e9",
			message: {
				role: "toolResult",
				toolCallId: "call-1",
				toolName: "bash",
				isError: false,
			},
		});
	});

	it("keeps of a command a person ran its start and how it ended, and never what it printed", () => {
		expect(
			leanEntry({
				type: "message",
				id: "e11",
				parentId: "e10",
				message: {
					role: "bashExecution",
					command: `ls ${"z".repeat(3000)}`,
					output: "a long listing",
					exitCode: 1,
				},
			}),
		).toEqual({
			type: "message",
			id: "e11",
			parentId: "e10",
			message: {
				role: "bashExecution",
				command: `ls ${"z".repeat(1021)}`,
				exitCode: 1,
			},
		});
	});

	it("keeps when each entry was written and each message sent, whatever its kind", () => {
		const written = (entry: Record<string, unknown>) =>
			leanEntry({ id: "e13", parentId: "e12", ...AT, ...entry });
		const sent = (message: Record<string, unknown>) =>
			written({ type: "message", message: { ...message, timestamp: 7 } });

		expect(written({ type: "compaction", tokensBefore: 9 })).toEqual({
			type: "compaction",
			id: "e13",
			parentId: "e12",
			...AT,
			tokensBefore: 9,
		});
		expect(written({ type: "a-new-kind" }), "a kind not known").toEqual({
			type: "a-new-kind",
			id: "e13",
			parentId: "e12",
			...AT,
		});
		for (const role of ["toolResult", "bashExecution", "a-new-role"]) {
			expect(sent({ role }).message, `a message of ${role}`).toEqual({
				role,
				timestamp: 7,
			});
		}
		expect(
			sent({ role: "assistant", content: "Done." }).message,
			"a model's",
		).toEqual({ role: "assistant", content: "Done.", timestamp: 7 });
	});

	it("cuts ahead of a character of four bytes, never through one", () => {
		const said = leanEntry({
			type: "custom_message",
			id: "e12",
			parentId: "e11",
			content: `${"x".repeat(1021)}\u{1F600} and more`,
		});

		expect(said.content).toBe("x".repeat(1021));
	});
});
