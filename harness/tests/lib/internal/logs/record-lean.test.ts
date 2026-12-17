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
			leanWhole: true,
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
			leanWhole: true,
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
						arguments: { command: "z".repeat(1024), timeout: 30 },
					},
				],
				stopReason: "toolUse",
			},
		});
	});

	// A number, a yes or no and a nothing are a few bytes each, and
	// most calls are given one: left out, most calls read as short.
	it("keeps of a call each thing given that is a number, a yes or no or nothing, and none that is a list", () => {
		const plain = { path: "a.rs", offset: 0, limit: null, far: true, by: 1.5 };
		const call = { type: "toolCall", id: "call-1", name: "read" };
		const given = { ...plain, paths: ["a.rs"], within: { from: 1 } };
		const lean = leanEntry({
			type: "message",
			id: "e3",
			message: {
				role: "assistant",
				content: [{ ...call, arguments: given }],
			},
		});

		expect(lean.message).toEqual({
			role: "assistant",
			content: [{ ...call, arguments: plain }],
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
			display: false,
			details: { more: 1 },
			content: `${"x".repeat(1023)}é and more`,
		});

		expect(said).toEqual({
			type: "custom_message",
			id: "e5",
			parentId: "e4",
			display: false,
			content: "x".repeat(1023),
		});
	});

	// Peers' messages can come as one note, and a page rows each.
	it("keeps a note that is shown whole, past a start, to its own bound", () => {
		const second = "Mesh message [2b] (fyi) from TERN42:\n\nIt waits.";
		const content = `${"a".repeat(1500)}\n\n${second}`;
		const note = (display: boolean, content: string) =>
			leanEntry({ type: "custom_message", id: "e5", display, content });
		const said = (entry: Record<string, unknown>) =>
			[entry.content, entry.leanWhole] as const;

		expect(said(note(true, content))).toEqual([content, true]);
		expect(said(note(false, content))).toEqual(["a".repeat(1024), undefined]);
		expect(said(note(true, `${"x".repeat(65_535)}é and more`))).toEqual([
			"x".repeat(65_535),
			undefined,
		]);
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
			leanWhole: true,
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

// Whoever opens an entry in place asks for it whole only where that
// gains something, so an entry says where it was left whole.
describe("an entry said lean says whether a page's reader holds all of it", () => {
	const message = (said: Record<string, unknown>): unknown =>
		leanEntry({ type: "message", id: "e2", parentId: "e1", message: said })
			.leanWhole;
	const answer = (isError: boolean, content: unknown): unknown =>
		message({ role: "toolResult", toolCallId: "c1", isError, content });
	const called = (given: unknown): unknown =>
		message({
			role: "assistant",
			content: [{ type: "toolCall", id: "c1", name: "bash", arguments: given }],
		});
	const note = (content: unknown): unknown =>
		leanEntry({ type: "custom_message", id: "e2", display: true, content })
			.leanWhole;
	const picture = (mimeType: string) => ({
		type: "image",
		data: "AAAA",
		mimeType,
	});
	const most = "x".repeat(1024);

	it("says so of one it left nothing out of and cut nothing of", () => {
		const whole: Record<string, unknown> = {
			"what a person typed": message({
				role: "user",
				content: "x".repeat(3000),
			}),
			"a picture given with a kind": message({
				role: "user",
				content: [picture("image/png")],
			}),
			"a turn's thought and words, and what no page holds of it": message({
				role: "assistant",
				usage: { input: 9 },
				content: [
					{ type: "thinking", thinking: "hm", thinkingSignature: "s" },
					{ type: "thinking", thinking: "kept back", redacted: true },
					{ type: "text", text: "y".repeat(3000) },
				],
			}),
			"a call given words that each fit": called({ command: most }),
			"a call given a number, a yes or no and nothing beside its words": called(
				{ command: "ls", timeout: 30, background: false, cwd: null },
			),
			"a call given nothing": called(undefined),
			"a call given null": called(null),
			"a picture given with no kind": message({
				role: "user",
				content: [{ type: "image", data: "AAAA" }],
			}),
			"a call that passed and printed nothing": answer(false, []),
			"a call that passed and gave a picture alone": answer(false, [
				picture("image/png"),
			]),
			"a call that failed with words that fit": answer(true, [
				{ type: "text", text: most },
			]),
			"a turn that failed with words that fit": message({
				role: "assistant",
				content: [],
				stopReason: "error",
				errorMessage: most,
			}),
			"a command a person ran, whatever it printed": message({
				role: "bashExecution",
				command: most,
				output: "o".repeat(3000),
			}),
			"a note that fits": note(most),
			"a compaction that kept no summary": leanEntry({
				type: "compaction",
				id: "e2",
				tokensBefore: 9,
			}).leanWhole,
		};

		for (const [which, said] of Object.entries(whole))
			expect(said, which).toBe(true);
	});

	it("says nothing of one it left short, or of a kind or a role it does not know", () => {
		const short: Record<string, unknown> = {
			"a picture whose kind is shaped as none": message({
				role: "user",
				content: [picture("IMAGE/PNG")],
			}),
			"a call given a word a byte too long": called({ command: `${most}x` }),
			"a call given a character the bound falls within": called({
				command: `${"x".repeat(1023)}é`,
			}),
			"a call given a list": called({ command: "ls", paths: ["a.rs"] }),
			"a call given names within a name": called({
				command: "ls",
				env: { A: "b" },
			}),
			"a call given no list of names": called("ls"),
			"a call that passed and printed": answer(false, [
				{ type: "text", text: "ok" },
			]),
			"a call that failed with a word too long": answer(true, [
				{ type: "text", text: `${most}x` },
			]),
			"a call that failed and gave a picture of no kind": answer(true, [
				picture("!"),
			]),
			"a turn that failed with a word too long": message({
				role: "assistant",
				content: [],
				stopReason: "error",
				errorMessage: `${most}x`,
			}),
			"a command too long": message({
				role: "bashExecution",
				command: `${most}x`,
			}),
			"a note too long": note("x".repeat(65_537)),
			"a note given with a picture": note([
				{ type: "text", text: "Look" },
				picture("image/png"),
			]),
			"a compaction's summary": leanEntry({
				type: "compaction",
				id: "e2",
				summary: "## Goal",
			}).leanWhole,
			"a message of a role not known": message({ role: "a-new-role" }),
			"a part of a kind not known": message({
				role: "assistant",
				content: [{ type: "text", text: "Hi" }, { type: "a-new-part" }],
			}),
			"a message that is none": leanEntry({ type: "message", id: "e2" })
				.leanWhole,
			"a kind not known": leanEntry({ type: "a-new-kind", id: "e2" }).leanWhole,
			"a record of the harness's own": leanEntry({
				type: "custom",
				id: "e2",
				customType: "session-rollover",
				data: { parentSession: "/logs/before.jsonl" },
			}).leanWhole,
		};

		for (const [which, said] of Object.entries(short))
			expect(said, which).toBeUndefined();
	});
});
