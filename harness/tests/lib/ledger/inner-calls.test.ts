/**
 * The calls a tool made to other tools: a codemode script's, which pi
 * keeps on its result, and a relay's call's, which names its tool in its
 * arguments. Kept apart from the log's own calls, so a script still
 * counts as one call where calls are counted.
 */
import { describe, expect, it } from "vitest";
import { openTurnStore } from "../../../lib/core/observability/ledger/index.ts";
import { readTurns } from "../../../lib/ledger/index.ts";

function assistant(
	id: string,
	calls: Array<{ id: string; name: string; args: unknown }>,
): string {
	return JSON.stringify({
		id,
		type: "message",
		timestamp: "2026-11-12T08:00:00.000Z",
		message: {
			role: "assistant",
			model: "claude-opus-5",
			usage: { input: 1, output: 1, cost: { total: 0.1 } },
			content: calls.map((c) => ({
				type: "toolCall",
				id: c.id,
				name: c.name,
				arguments: c.args,
			})),
		},
	});
}

function result(
	callId: string,
	toolName: string,
	extra: Record<string, unknown> = {},
): string {
	return JSON.stringify({
		id: `r-${callId}`,
		type: "message",
		timestamp: "2026-11-12T08:00:02.000Z",
		message: {
			role: "toolResult",
			toolCallId: callId,
			toolName,
			isError: false,
			content: [{ type: "text", text: "done" }],
			...extra,
		},
	});
}

const SCRIPT = { id: "t1", name: "codemode", args: { code: "..." } };

/** A tool that runs another by name, as a machine's config tells one. */
const RELAYS = [{ tool: "relay_run", by: ["tool_name", "name"] }];

/** A log read on a machine that tells that relay. */
const read = (lines: string[]) => readTurns("s1", lines, RELAYS);

describe("the calls a tool made to other tools", () => {
	it("reads a script's calls from pi's own record, a relay's call by its tool", () => {
		const scan = read([
			assistant("a1", [SCRIPT]),
			result("t1", "codemode", {
				nestedCalls: {
					complete: true,
					calls: [
						{ id: "t1/1", name: "quest", status: "ok", durationMs: 162 },
						{
							id: "t1/2",
							name: "relay_run",
							arguments: { name: "slack_search", arguments: { q: "x" } },
							status: "error",
						},
					],
				},
				details: { calls: [{ id: "t1/1", name: "read", status: "ok" }] },
			}),
		]);

		expect(
			scan.inner.map((c) => [
				c.outerCallId,
				c.name,
				c.via,
				c.status,
				c.durationMs,
			]),
			"pi's record wins over the tool's own details",
		).toEqual([
			["t1", "quest", "codemode", "ok", 162],
			["t1", "slack_search", "relay_run", "error", null],
		]);
		expect(
			scan.calls.map((c) => c.name),
			"the log's own calls",
		).toEqual(["codemode"]);
	});

	it("reads a script's calls from its details when pi kept none", () => {
		const scan = read([
			assistant("a1", [SCRIPT]),
			result("t1", "codemode", {
				details: {
					calls: [
						{
							id: "t1/1",
							name: "read",
							args: '{"path":"/x"}',
							status: "ok",
							durationMs: 12.5,
						},
						{
							id: "t1/2",
							name: "relay_run",
							args: '{"name":"vault_search"}',
							status: "ok",
						},
					],
				},
			}),
		]);

		expect(
			scan.inner.map((c) => [c.name, c.via, c.durationMs]),
			"each call, a relay's call by its tool",
		).toEqual([
			["read", "codemode", 13],
			["vault_search", "relay_run", null],
		]);
	});

	it("names the tool a relay's call ran, as one call beside the log's own", () => {
		const scan = read([
			assistant("a1", [
				{
					id: "t1",
					name: "relay_run",
					args: { name: "incident_list", arguments: {} },
				},
			]),
			result("t1", "relay_run"),
		]);

		expect(
			[
				scan.calls.map((c) => c.name),
				scan.inner.map((c) => [c.outerCallId, c.name, c.via, c.status]),
			],
			"the relay's call, and the tool it ran",
		).toEqual([["relay_run"], [["t1", "incident_list", "relay_run", "ok"]]]);
	});

	it("takes the first argument the relay is told by that a call gives", () => {
		const scan = read([
			assistant("a1", [
				{
					id: "t1",
					name: "relay_run",
					args: { name: "second", tool_name: "incident_list" },
				},
				{ id: "t2", name: "relay_run", args: { name: "page_read" } },
				{ id: "t3", name: "relay_run", args: { tool: "unnamed" } },
			]),
			result("t1", "relay_run"),
			result("t2", "relay_run"),
			result("t3", "relay_run"),
		]);

		expect(
			scan.inner.map((c) => [c.outerCallId, c.name]),
			"by its first argument, then its second, and none by neither",
		).toEqual([
			["t1", "incident_list"],
			["t2", "page_read"],
		]);
	});

	it("counts a relay as one call of itself where the machine tells none", () => {
		const scan = readTurns("s1", [
			assistant("a1", [
				SCRIPT,
				{ id: "t2", name: "relay_run", args: { tool_name: "incident_list" } },
			]),
			result("t1", "codemode", {
				nestedCalls: {
					complete: true,
					calls: [
						{
							id: "t1/1",
							name: "relay_run",
							arguments: { tool_name: "page_read" },
							status: "ok",
						},
					],
				},
			}),
			result("t2", "relay_run"),
		]);

		expect(
			[scan.calls.map((c) => c.name), scan.inner.map((c) => [c.name, c.via])],
			"the log's two calls, and the script's one under the relay's own name",
		).toEqual([["codemode", "relay_run"], [["relay_run", "codemode"]]]);
	});

	it("keeps no arguments", () => {
		const scan = read([
			assistant("a1", [SCRIPT]),
			result("t1", "codemode", {
				nestedCalls: {
					complete: true,
					calls: [
						{
							id: "t1/1",
							name: "bash",
							arguments: { command: "cat secret-token" },
							status: "ok",
						},
					],
				},
			}),
		]);

		expect(
			[scan.inner.length, JSON.stringify(scan.inner).includes("secret")],
			"one call, no argument text",
		).toEqual([1, false]);
	});

	it("is kept once however many forked logs repeat it", async () => {
		const scan = read([
			assistant("a1", [SCRIPT]),
			result("t1", "codemode", {
				nestedCalls: {
					complete: true,
					calls: [{ id: "t1/1", name: "quest", status: "ok" }],
				},
			}),
		]);
		const store = await openTurnStore(":memory:");
		const first = await store.recordInnerCalls(scan.inner);
		const again = await store.recordInnerCalls(scan.inner);
		const held = await store.queryInnerCalls();
		await store.close();

		expect(
			[first.inserted, again.inserted, held.map((c) => [c.name, c.via])],
			"written once, read back",
		).toEqual([1, 0, [["quest", "codemode"]]]);
	});

	it("refuses to read a carrier that isn't a tool's name", async () => {
		const store = await openTurnStore(":memory:");
		await store.recordInnerCalls([
			{
				digest: "d1",
				sessionId: "s1",
				entryId: "a1",
				outerCallId: "t1",
				timestamp: "2026-11-12T08:00:00.000Z",
				name: "read",
				via: "A third runner; --",
				status: "ok",
				durationMs: null,
			},
		]);
		const asked = store.queryInnerCalls();
		await expect(
			asked,
			"refused, saying the shape a name has and not the text it read",
		).rejects.toThrow(
			"An inner call says it went through something that isn't a tool's name: lower-case letters, digits and underscores, a letter first, 64 at most.",
		);
		await store.close();
	});
});
