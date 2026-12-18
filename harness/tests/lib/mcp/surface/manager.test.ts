import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { Text } from "@earendil-works/pi-tui";
import { describe, expect, it, vi } from "vitest";
import type { McpConnection } from "../../../../lib/mcp/connection.ts";
import { defaultResolved } from "../../../../lib/mcp/frontend/defaults.ts";
import { createFrontEndRegistry } from "../../../../lib/mcp/frontend/registry.ts";
import { createResultStore } from "../../../../lib/mcp/store.ts";
import { createSurfaceManager } from "../../../../lib/mcp/surface/manager.ts";
import {
	defaultBackendOf,
	type SurfaceConfig,
} from "../../../../lib/mcp/surface/policy.ts";
import type {
	McpServerConfig,
	McpTool,
	McpToolResult,
} from "../../../../lib/mcp/types.ts";
import { at } from "../../../support/at.ts";

const server: McpServerConfig = { id: "gw", url: "u" };
const ctx = {} as never;

function tool(name: string): McpTool {
	return {
		serverId: "gw",
		name,
		description: `${name} desc`,
		inputSchema: { type: "object" },
		raw: {},
	};
}

function config(overrides: Partial<SurfaceConfig> = {}): SurfaceConfig {
	return {
		include: [],
		exclude: [],
		progressive: [],
		direct: [],
		progressiveHints: {},
		autoProgressiveThreshold: 10,
		autoProgressive: true,
		...overrides,
	};
}

function fakeConnection(
	tools: McpTool[],
	call?: (name: string) => McpToolResult,
): McpConnection & { setTools(t: McpTool[]): void } {
	let current = tools;
	return {
		setTools(t) {
			current = t;
		},
		connect: vi.fn(async () => {}),
		close: vi.fn(async () => {}),
		listTools: vi.fn(async () => current),
		callTool: vi.fn(
			async (name: string): Promise<McpToolResult> =>
				call
					? call(name)
					: { content: [{ type: "text", text: `called ${name}` }] },
		),
		onToolsListChanged: vi.fn(() => () => {}),
	};
}

function manager(
	conn: McpConnection,
	cfg: () => SurfaceConfig,
	registry = createFrontEndRegistry({
		backendOf: defaultBackendOf,
		defaults: defaultResolved({ writeSignal: () => false }),
	}),
) {
	return createSurfaceManager({
		server,
		connection: conn,
		config: cfg,
		registry,
	});
}

describe("createSurfaceManager", () => {
	it("partitions direct, progressive, and disabled tools", async () => {
		const tools = [
			tool("slack_post"),
			tool("observe_query"),
			tool("secret_key"),
		];
		const conn = fakeConnection(tools);
		const m = manager(conn, () =>
			config({ progressive: ["observe"], exclude: ["secret_*"] }),
		);
		const delta = await m.reconcile();
		expect(delta.added.map((d) => d.name)).toEqual(["slack_post"]);
		expect(delta.progressiveHelpers.map((h) => h.name)).toContain(
			"gw_search_tools",
		);
		expect(m.catalog().map((e) => e.name)).toEqual([
			"observe_query",
			"slack_post",
		]);
	});

	it("keeps emitted names stable when tool order flips", async () => {
		const conn = fakeConnection([tool("alpha"), tool("beta")]);
		const m = createSurfaceManager({
			server: { id: "gw", url: "u", toolNamePrefix: "p_" },
			connection: conn,
			config: () => config(),
			registry: createFrontEndRegistry({
				backendOf: defaultBackendOf,
				defaults: defaultResolved({ writeSignal: () => false }),
			}),
		});
		await m.reconcile();
		const first = new Set(m.descriptors().map((d) => d.name));
		conn.setTools([tool("beta"), tool("alpha")]);
		await m.reconcile();
		expect(new Set(m.descriptors().map((d) => d.name))).toEqual(first);
		expect(first).toEqual(new Set(["p_alpha", "p_beta"]));
	});

	it("diffs added and removed across reconciles", async () => {
		const conn = fakeConnection([tool("slack_post")]);
		const m = manager(conn, () => config());
		await m.reconcile();
		conn.setTools([tool("slack_read")]);
		const delta = await m.reconcile();
		expect(delta.added.map((d) => d.name)).toEqual(["slack_read"]);
		expect(delta.removed).toEqual(["slack_post"]);
	});

	it("coalesces overlapping reconciles into a single flight", async () => {
		const conn = fakeConnection([tool("slack_post")]);
		const m = manager(conn, () => config());
		await Promise.all([m.reconcile(), m.reconcile(), m.reconcile()]);
		expect(
			(conn.listTools as ReturnType<typeof vi.fn>).mock.calls.length,
		).toBeLessThanOrEqual(2);
	});

	it("dispatches a descriptor's execute through the connection and applies the shaper", async () => {
		const conn = fakeConnection([tool("slack_read")]);
		const registry = createFrontEndRegistry({
			backendOf: defaultBackendOf,
			defaults: defaultResolved({ writeSignal: () => false }),
		});
		registry.register({
			serverId: "gw",
			providerId: "p",
			match: { kind: "glob", pattern: "slack_*" },
			shape: () => [{ type: "text", text: "shaped" }],
		});
		const m = manager(conn, () => config(), registry);
		const descriptor = at((await m.reconcile()).added, 0);
		const result = await descriptor.execute(
			"id",
			{ a: 1 },
			undefined,
			undefined,
			ctx,
		);
		expect(result.content).toEqual([{ type: "text", text: "shaped" }]);
		expect(conn.callTool).toHaveBeenCalledWith(
			"slack_read",
			{ a: 1 },
			{ signal: undefined, onlyReads: false },
		);
	});

	// What a call is told decides whether it may be asked again after a fault
	// that may have sent it, so a tool is said to only read on two words, the
	// server's and the write gate's, and on neither alone.
	describe("says whether a call only reads", () => {
		/** What the connection was told of a call of a tool hinted as `hints`. */
		async function toldOf(
			hints: McpTool["annotations"],
			policy?: { writeSignal?(tool: McpTool): boolean },
			name = "notes_fetch",
		): Promise<unknown> {
			const conn = fakeConnection([{ ...tool(name), annotations: hints }]);
			const m = createSurfaceManager({
				server,
				connection: conn,
				config: () => config(),
				registry: createFrontEndRegistry({
					backendOf: defaultBackendOf,
					defaults: defaultResolved({ writeSignal: () => false }),
				}),
				policy,
			});
			const descriptor = at((await m.reconcile()).added, 0);
			await descriptor.execute("id", {}, undefined, undefined, ctx);
			return at(vi.mocked(conn.callTool).mock.calls, 0)[2];
		}

		it("where its server says it does", async () => {
			expect(await toldOf({ readOnlyHint: true })).toMatchObject({
				onlyReads: true,
			});
		});

		it("never where its server says it doesn't, or says nothing", async () => {
			expect(await toldOf({ readOnlyHint: false })).toMatchObject({
				onlyReads: false,
			});
			expect(await toldOf({})).toMatchObject({ onlyReads: false });
			expect(await toldOf(undefined)).toMatchObject({ onlyReads: false });
		});

		// With no policy the default write signal takes a read-only hint as
		// final, so asked alone it would be the server's word said twice.
		it("never on its server's word alone where its name says it writes", async () => {
			for (const policy of [undefined, {}]) {
				expect(
					await toldOf({ readOnlyHint: true }, policy, "notes_delete"),
				).toMatchObject({ onlyReads: false });
			}
		});

		it("never where the server's policy calls it a write", async () => {
			expect(
				await toldOf({ readOnlyHint: true }, { writeSignal: () => true }),
			).toMatchObject({ onlyReads: false });
			expect(
				await toldOf({ readOnlyHint: true }, { writeSignal: () => false }),
			).toMatchObject({ onlyReads: true });
		});
	});

	it("caps an oversized result through dispatch, regardless of shaper", async () => {
		const huge = "x".repeat(5000);
		const conn = fakeConnection([tool("observe_query")], () => ({
			content: [{ type: "text", text: huge }],
		}));
		const storageDir = fs.mkdtempSync(path.join(os.tmpdir(), "mgr-ceiling-"));
		const m = createSurfaceManager({
			server,
			connection: conn,
			config: () => config(),
			registry: createFrontEndRegistry({
				backendOf: defaultBackendOf,
				defaults: defaultResolved({ writeSignal: () => false }),
			}),
			resultCeiling: { limitBytes: 500, storageDir: () => storageDir },
		});
		const descriptor = at((await m.reconcile()).added, 0);
		const result = await descriptor.execute(
			"id",
			{},
			undefined,
			undefined,
			ctx,
		);
		const textBlocks = result.content.filter(
			(b): b is { type: "text"; text: string } => b.type === "text",
		);
		const totalBytes = textBlocks.reduce(
			(sum, b) => sum + Buffer.byteLength(b.text, "utf-8"),
			0,
		);
		expect(totalBytes).toBeLessThanOrEqual(500);
		expect(textBlocks.map((b) => b.text).join("\n")).toContain("Result capped");
		fs.rmSync(storageDir, { recursive: true, force: true });
	});

	it("spills an oversized result through the store and puts the handle in the notice", async () => {
		const huge = "x".repeat(5000);
		const conn = fakeConnection([tool("observe_query")], () => ({
			content: [{ type: "text", text: huge }],
		}));
		const storageDir = fs.mkdtempSync(path.join(os.tmpdir(), "mgr-store-"));
		const store = createResultStore({ dir: storageDir });
		const m = createSurfaceManager({
			server,
			connection: conn,
			config: () => config(),
			registry: createFrontEndRegistry({
				backendOf: defaultBackendOf,
				defaults: defaultResolved({ writeSignal: () => false }),
			}),
			resultCeiling: { limitBytes: 500, store },
		});
		const descriptor = at((await m.reconcile()).added, 0);
		const result = await descriptor.execute(
			"id",
			{},
			undefined,
			undefined,
			ctx,
		);
		const notice = result.content
			.filter((b): b is { type: "text"; text: string } => b.type === "text")
			.map((b) => b.text)
			.join("\n");
		const match = notice.match(/handle ([\w-]+)/);
		expect(match).not.toBeNull();
		const handle = at(match ?? [], 1);
		expect(store.read(handle)).toBe(huge);
		fs.rmSync(storageDir, { recursive: true, force: true });
	});

	it("summarizes an oversized JSON result the policy declares, with a handle", async () => {
		const payload = JSON.stringify({
			events: Array.from({ length: 400 }, (_, i) => ({
				id: i,
				blob: "z".repeat(50),
			})),
			status: "ok",
		});
		const conn = fakeConnection([tool("observe_query")], () => ({
			content: [{ type: "text", text: payload }],
		}));
		const storageDir = fs.mkdtempSync(path.join(os.tmpdir(), "mgr-json-"));
		const store = createResultStore({ dir: storageDir });
		const m = createSurfaceManager({
			server,
			connection: conn,
			config: () => config(),
			registry: createFrontEndRegistry({
				backendOf: defaultBackendOf,
				defaults: defaultResolved({ writeSignal: () => false }),
			}),
			policy: { contentType: () => "application/json" },
			resultCeiling: { limitBytes: 500, store, jsonParseGateBytes: 100_000 },
		});
		const descriptor = at((await m.reconcile()).added, 0);
		const result = await descriptor.execute(
			"id",
			{},
			undefined,
			undefined,
			ctx,
		);
		const text = result.content
			.filter((b): b is { type: "text"; text: string } => b.type === "text")
			.map((b) => b.text)
			.join("\n");
		expect(text).toContain("events: array(400");
		const handle = at(text.match(/handle ([\w-]+)/) ?? [], 1);
		expect(JSON.parse(store.read(handle))).toHaveProperty("status", "ok");
		fs.rmSync(storageDir, { recursive: true, force: true });
	});

	it("caps an oversized result through the run_tool passthrough too", async () => {
		const huge = "x".repeat(5000);
		const conn = fakeConnection([tool("observe_query")], () => ({
			content: [{ type: "text", text: huge }],
		}));
		const storageDir = fs.mkdtempSync(path.join(os.tmpdir(), "mgr-pass-"));
		const m = createSurfaceManager({
			server,
			connection: conn,
			config: () => config({ progressive: ["observe"] }),
			registry: createFrontEndRegistry({
				backendOf: defaultBackendOf,
				defaults: defaultResolved({ writeSignal: () => false }),
			}),
			resultCeiling: { limitBytes: 500, storageDir: () => storageDir },
		});
		const runTool = at((await m.reconcile()).progressiveHelpers, 2);
		const result = await runTool.execute(
			"id",
			{ name: "observe_query", arguments: {} },
			undefined,
			undefined,
			ctx,
		);
		const totalBytes = result.content
			.filter((b): b is { type: "text"; text: string } => b.type === "text")
			.reduce((sum, b) => sum + Buffer.byteLength(b.text, "utf-8"), 0);
		expect(totalBytes).toBeLessThanOrEqual(500);
		fs.rmSync(storageDir, { recursive: true, force: true });
	});

	it("hands a tool run by name its call's stop, as one called directly", async () => {
		const conn = fakeConnection([tool("observe_query")]);
		const m = manager(conn, () => config({ progressive: ["observe"] }));
		const runTool = at((await m.reconcile()).progressiveHelpers, 2);
		const stop = new AbortController();
		await runTool.execute(
			"id",
			{ name: "observe_query", arguments: {} },
			stop.signal,
			undefined,
			ctx,
		);
		expect(at(vi.mocked(conn.callTool).mock.calls, 0)[2]).toMatchObject({
			signal: stop.signal,
		});
	});

	it("throws from execute when the call errors", async () => {
		const conn = fakeConnection([tool("slack_read")], () => ({
			content: [{ type: "text", text: "boom" }],
			isError: true,
		}));
		const m = manager(conn, () => config());
		const descriptor = at((await m.reconcile()).added, 0);
		await expect(
			descriptor.execute("id", {}, undefined, undefined, ctx),
		).rejects.toThrow("boom");
	});

	const theme = {
		fg: (_c: string, t: string) => t,
		bold: (t: string) => t,
		italic: (t: string) => t,
		underline: (t: string) => t,
		inverse: (t: string) => t,
		strikethrough: (t: string) => t,
	} as never;

	it("renders a progressive tool's result through its provider via the run-tool helper", async () => {
		const registry = createFrontEndRegistry({
			backendOf: defaultBackendOf,
			defaults: defaultResolved({ writeSignal: () => false }),
		});
		registry.register({
			serverId: "gw",
			providerId: "slack",
			match: { kind: "glob", pattern: "slack_*" },
			renderResult: () => new Text("PROVIDER-RENDER", 0, 0),
		});
		const conn = fakeConnection([tool("slack_read")]);
		const m = manager(
			conn,
			() => config({ progressive: ["slack_read"] }),
			registry,
		);
		const delta = await m.reconcile();
		const runTool = delta.progressiveHelpers.find(
			(d) => d.name === "gw_run_tool",
		);
		if (!runTool) throw new Error("run-tool helper missing");

		const proxied = runTool.renderResult(
			{ content: [{ type: "text", text: "body" }], details: undefined },
			{ expanded: false } as never,
			theme,
			{
				expanded: false,
				isPartial: false,
				isError: false,
				args: { name: "slack_read" },
				toolCallId: "t1",
			} as never,
		);
		expect(proxied.render(80).join("\n")).toContain("PROVIDER-RENDER");

		const plain = runTool.renderResult(
			{ content: [{ type: "text", text: "body" }], details: undefined },
			{ expanded: false } as never,
			theme,
			{
				expanded: false,
				isPartial: false,
				isError: false,
				args: { name: "unknown_tool" },
				toolCallId: "t2",
			} as never,
		);
		expect(plain.render(80).join("\n")).not.toContain("PROVIDER-RENDER");
	});
});
