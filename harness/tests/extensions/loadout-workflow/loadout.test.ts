/**
 * Tools a session seldom needs are loaded when it needs them: pi's
 * `tool_search` is turned on, an index says what can be loaded, and
 * reading a skill that names some of them loads them.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import loadoutWorkflow, {
	INDEX_SECTION,
} from "../../../extensions/loadout-workflow/index.ts";
import {
	type LoadableTool,
	loadableIndex,
	namedIn,
} from "../../../extensions/loadout-workflow/loadable.ts";

const BROWSER = { name: "browser", description: "Drive a real browser." };

const TOOLS: LoadableTool[] = [
	{ name: "bash", description: "Run a command.", exposure: "direct" },
	{
		name: "browser_go",
		description: "Go somewhere.",
		exposure: "deferred",
		namespace: BROWSER,
	},
	{
		name: "browser_see",
		description: "Read a page.",
		exposure: "deferred",
		namespace: BROWSER,
	},
	{
		name: "render_mermaid",
		description:
			"Render Mermaid diagram source to a crisp SVG plus a PNG, and answer with both paths. More.",
		exposure: "deferred",
	},
	{ name: "tool_search", description: "Search tools.", exposure: "model-only" },
];

type Handler = (event: unknown, ctx: unknown) => unknown;

function activate(
	active: string[],
	options: Parameters<typeof loadoutWorkflow>[1] = {},
	its: { servers?: () => { name: string }[] } = {},
) {
	const handlers = new Map<string, Handler>();
	let declared = [...active];
	const told: Array<{ message: unknown; options: unknown }> = [];
	const pi = {
		sendMessage: (message: unknown, options: unknown) => {
			told.push({ message, options });
		},
		on: (name: string, handler: Handler) => handlers.set(name, handler),
		getAllTools: () => TOOLS,
		...(its.servers ? { getMcpServers: its.servers } : {}),
		getActiveTools: () => [...declared],
		setActiveTools: (names: string[]) => {
			declared = [...new Set(names)];
		},
	};
	loadoutWorkflow(pi as unknown as ExtensionAPI, options);
	const fire = (name: string, event: unknown, ctx: unknown = {}) =>
		handlers.get(name)?.(event, ctx);
	// What pi's own tool_search does: declares what it found.
	const search = async (names: string[]) => {
		declared = [...new Set([...declared, ...names])];
		await fire("tool_result", called("tool_search"));
	};
	// The same, with the words it searched for and what it says it loaded.
	const searchFor = (query: string, names: string[]) => {
		declared = [...new Set([...declared, ...names])];
		return fire("tool_result", {
			...called("tool_search"),
			input: { query },
			content: [{ type: "text", text: `Loaded ${names.length} tools.` }],
			details: { loaded: names },
		});
	};
	return { fire, search, searchFor, declared: () => declared, told };
}

/**
 * How a message is sent that pi appends to the conversation without
 * starting a turn: at once where no run is under way, and once the turn
 * under way has its results where one is.
 */
const NO_TURN = { triggerTurn: false };

/** A call's result, as pi hands it to `tool_result`. */
function called(toolName: string) {
	return { toolName, input: {}, content: [], isError: false };
}

describe("the index of tools that load on demand", () => {
	it("names a namespace once with its tools, and any other tool by its purpose", () => {
		const index = loadableIndex(TOOLS.filter((t) => t.exposure === "deferred"));

		expect(index).toContain(
			"- browser (Drive a real browser): browser_go, browser_see",
		);
		expect(index).toContain(
			"- render_mermaid: Render Mermaid diagram source to a crisp SVG plus a PNG, and answer wit…",
		);
		expect(index).toContain("tool_search");
	});

	it("says a large namespace as its areas, not every name", () => {
		const gateway = { name: "mcp__gw" };
		const many: LoadableTool[] = Array.from({ length: 30 }, (_, i) => ({
			name: `mcp__gw__${i % 2 ? "github" : "vault"}_tool_${i}`,
			description: "A tool.",
			exposure: "deferred",
			namespace: gateway,
		}));

		const index = loadableIndex(many);

		expect(index).toContain(
			"- mcp__gw: tools covering github, vault. Find one with `tool_search`.",
		);
		expect(index).not.toContain("mcp__gw__vault_tool_0");
	});

	it("reads the same when a large namespace gains tools in an area it had", () => {
		// The index is in the system prompt, so any change to it rewrites
		// the session's whole cache.
		const gateway = { name: "mcp__gw" };
		const tools = (count: number, first: string): LoadableTool[] =>
			Array.from({ length: count }, (_, i) => ({
				name: `mcp__gw__${i % 2 ? first : "vault"}_tool_${i}`,
				description: "A tool.",
				exposure: "deferred",
				namespace: gateway,
			}));

		const before = loadableIndex(tools(30, "github"));
		const after = loadableIndex(tools(42, "github").reverse());

		expect(after).toBe(before);
	});

	it("keeps a hidden tool's when-to-use line and trigger rules in view", () => {
		const lesson: LoadableTool = {
			name: "capture_lesson",
			description: "Capture lessons. Long text.",
			exposure: "deferred",
		};

		const index = loadableIndex([lesson], {
			snippets: { capture_lesson: "Capture lessons into durable rules." },
			guidelines: {
				capture_lesson: [
					"When the user asks you to remember a lesson, call capture_lesson.",
					"Never file a rule the user has not seen.",
				],
			},
		});

		expect(index).toContain(
			"- capture_lesson: Capture lessons into durable rules. When the user asks you to remember a lesson, call capture_lesson.",
		);
		expect(index).not.toContain("Never file");
	});

	it("says nothing when nothing is deferred", () => {
		expect(loadableIndex([])).toBeUndefined();
	});

	it("is a prompt section of its own, the same on every run", async () => {
		const { fire } = activate(["bash"]);
		const run = async (messageType = "user") => {
			const sections: Record<string, string> = {};
			const returned = await fire("before_agent_start", {
				messageType,
				systemPromptOptions: { sections },
			});
			return { section: sections[INDEX_SECTION], returned };
		};

		const first = await run();
		const second = await run();
		// A run a host carries on after a restart has no prompt of its own.
		const carried = await run("continue");

		expect(first.section).toContain("browser_go");
		expect(second.section).toBe(first.section);
		expect(carried.section).toBe(first.section);
		expect(first.returned).toBeUndefined();
		expect(carried.returned).toBeUndefined();
	});
});

describe("the first run's wait for the servers a session had", () => {
	const folders: string[] = [];
	afterEach(() => {
		vi.unstubAllEnvs();
		for (const folder of folders.splice(0)) {
			rmSync(folder, { recursive: true, force: true });
		}
	});

	/** A session whose record lists `server`, in a folder with no server of its own. */
	const had = (server: string) => {
		const home = mkdtempSync(join(tmpdir(), "loadout-servers-"));
		folders.push(home);
		vi.stubEnv("PI_CODING_AGENT_DIR", join(home, "agent"));
		const branch = [
			{
				type: "message",
				message: {
					role: "system",
					content: "",
					sections: { mcp_servers: `- ${server} (codemode)` },
				},
			},
		];
		return { cwd: home, sessionManager: { getBranch: () => branch } };
	};
	const run = { messageType: "user", systemPromptOptions: { sections: {} } };

	/**
	 * When a run begins whose server never registers a tool: at once,
	 * or only once the ten seconds the wait gives it are spent.
	 */
	const begins = async (start: () => unknown) => {
		vi.useFakeTimers();
		try {
			let began = false;
			const waits = Promise.resolve(start()).then(() => {
				began = true;
			});
			await vi.advanceTimersByTimeAsync(5_000);
			const midway = began;
			await vi.advanceTimersByTimeAsync(6_000);
			await waits;
			return midway ? "at once" : "after the wait";
		} finally {
			vi.useRealTimers();
		}
	};

	it("holds no run for a server this pi knows nothing of, as a session carried from a machine that ran it has", async () => {
		const { fire } = activate(["bash"], {}, { servers: () => [] });
		const ctx = had("mcp__tool_gateway");

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("at once");
	});

	it("still waits for one an extension registered here", async () => {
		const { fire } = activate(
			["bash"],
			{},
			{ servers: () => [{ name: "tool-gateway" }] },
		);
		const ctx = had("mcp__tool_gateway");

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("after the wait");
	});

	it("still waits for one a file of servers in pi's own folder names", async () => {
		const ctx = had("mcp__docs");
		mkdirSync(join(ctx.cwd, "agent"), { recursive: true });
		writeFileSync(
			join(ctx.cwd, "agent", "mcp.json"),
			JSON.stringify({ mcpServers: { docs: { command: "docs-server" } } }),
		);
		const { fire } = activate(["bash"], {}, { servers: () => [] });

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("after the wait");
	});

	it("still waits for one the file of servers of a project pi trusts names", async () => {
		const ctx = { ...had("mcp__docs"), isProjectTrusted: () => true };
		mkdirSync(join(ctx.cwd, ".pi"), { recursive: true });
		writeFileSync(
			join(ctx.cwd, ".pi", "mcp.json"),
			JSON.stringify({ mcpServers: { docs: { command: "docs-server" } } }),
		);
		const { fire } = activate(["bash"], {}, { servers: () => [] });

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("after the wait");
	});

	it("holds no run for one only the file of a project pi doesn't trust names", async () => {
		const ctx = { ...had("mcp__docs"), isProjectTrusted: () => false };
		mkdirSync(join(ctx.cwd, ".pi"), { recursive: true });
		writeFileSync(
			join(ctx.cwd, ".pi", "mcp.json"),
			JSON.stringify({ mcpServers: { docs: { command: "docs-server" } } }),
		);
		const { fire } = activate(["bash"], {}, { servers: () => [] });

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("at once");
	});

	it("still waits for a project's where pi can't say whether it trusts it", async () => {
		const ctx = had("mcp__docs");
		mkdirSync(join(ctx.cwd, ".pi"), { recursive: true });
		writeFileSync(
			join(ctx.cwd, ".pi", "mcp.json"),
			JSON.stringify({ mcpServers: { docs: { command: "docs-server" } } }),
		);
		const { fire } = activate(["bash"], {}, { servers: () => [] });

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("after the wait");
	});

	it("still waits for a project's where asking pi whether it trusts it fails, as a stale context's ask does", async () => {
		const ctx = {
			...had("mcp__docs"),
			isProjectTrusted: () => {
				throw new Error("this context is stale");
			},
		};
		mkdirSync(join(ctx.cwd, ".pi"), { recursive: true });
		writeFileSync(
			join(ctx.cwd, ".pi", "mcp.json"),
			JSON.stringify({ mcpServers: { docs: { command: "docs-server" } } }),
		);
		const { fire } = activate(["bash"], {}, { servers: () => [] });

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("after the wait");
	});

	it("reads a project's file in the folder the run names, where its context names none", async () => {
		const { cwd, ...nowhere } = had("mcp__docs");
		mkdirSync(join(cwd, ".pi"), { recursive: true });
		writeFileSync(
			join(cwd, ".pi", "mcp.json"),
			JSON.stringify({ mcpServers: { docs: { command: "docs-server" } } }),
		);
		const there = { ...run, systemPromptOptions: { sections: {}, cwd } };
		const { fire } = activate(["bash"], {}, { servers: () => [] });

		const began = await begins(() =>
			fire("before_agent_start", there, nowhere),
		);

		expect(began).toBe("after the wait");
	});

	it("waits as it did where pi can't say what it has registered", async () => {
		const { fire } = activate(
			["bash"],
			{},
			{
				servers: () => {
					throw new Error("not bound");
				},
			},
		);
		const ctx = had("mcp__tool_gateway");

		const began = await begins(() => fire("before_agent_start", run, ctx));

		expect(began).toBe("after the wait");
	});
});

describe("the index where the person says a tool applies", () => {
	const made: string[] = [];
	afterEach(() => {
		vi.unstubAllEnvs();
		for (const folder of made.splice(0)) {
			rmSync(folder, { recursive: true, force: true });
		}
	});

	/** A package config placing the browser's tools under one folder. */
	function browserOnlyUnder(folder: string) {
		const config = mkdtempSync(join(tmpdir(), "loadout-tools-"));
		made.push(config);
		const dir = join(config, "pi", "agentic-harness.pi");
		mkdirSync(dir, { recursive: true });
		writeFileSync(
			join(dir, "config.json"),
			JSON.stringify({
				version: 1,
				sections: { loadout: { tools: { "browser_*": [folder] } } },
			}),
		);
		vi.stubEnv("XDG_CONFIG_HOME", config);
	}

	async function indexIn(cwd: string) {
		const { fire } = activate(["bash"]);
		await fire("session_start", {});
		const sections: Record<string, string> = {};
		await fire("before_agent_start", {
			systemPromptOptions: { sections, cwd },
		});
		return sections[INDEX_SECTION] ?? "";
	}

	it("leaves out a tool placed elsewhere, keeping the rest", async () => {
		browserOnlyUnder("/work/browsing");

		const index = await indexIn("/work/other");

		expect(index).not.toContain("browser_go");
		expect(index).toContain("render_mermaid");
	});

	it("keeps it in the folder it applies to", async () => {
		browserOnlyUnder("/work/browsing");

		const index = await indexIn("/work/browsing/site");

		expect(index).toContain("browser_go");
	});
});

describe("the skills a run's prompt lists", () => {
	it("are named as the machine names its laid harness's", async () => {
		const { fire } = activate(["bash"], {
			names: (skills) =>
				skills.map((skill) => ({
					...skill,
					filePath: skill.filePath.replace("/store/build-1", "/laid"),
				})),
		});
		const systemPromptOptions = {
			sections: {},
			cwd: "/work",
			skills: [
				{
					name: "planning-guide",
					filePath: "/store/build-1/skills/planning-guide/SKILL.md",
				},
			],
		};

		await fire("before_agent_start", { systemPromptOptions });

		expect(systemPromptOptions.skills).toEqual([
			{
				name: "planning-guide",
				filePath: "/laid/skills/planning-guide/SKILL.md",
			},
		]);
	});
});

describe("loading what a skill names", () => {
	it("loads a named tool with the rest of its namespace", () => {
		expect(namedIn("Call `browser_go` first.", TOOLS)).toEqual([
			"browser_go",
			"browser_see",
		]);
	});

	it("matches whole names only", () => {
		expect(namedIn("my_browser_gone and render_mermaids", TOOLS)).toEqual([]);
	});

	it("takes a one-word name only where it is written as code", () => {
		// github-pr-format says "spend days on it", so every session that
		// read it to write a PR loaded the spend tool.
		const spend: LoadableTool[] = [
			{ name: "spend", description: "Report spend.", exposure: "deferred" },
		];
		expect(
			namedIn("Readers spend eight seconds; spend them well.", spend),
		).toEqual([]);
		expect(namedIn("Read it with the `spend` tool.", spend)).toEqual(["spend"]);
		expect(namedIn("Ask `spend audit` first.", spend)).toEqual(["spend"]);
	});

	it("declares them when the skill is read, and says so", async () => {
		const { fire, declared } = activate(["bash", "read"]);

		const result = (await fire("tool_result", {
			toolName: "read",
			input: { path: "/skills/browser-guide/SKILL.md" },
			content: [{ type: "text", text: "Use browser_see to read a page." }],
			isError: false,
		})) as { content: { text: string }[] };

		expect(declared()).toEqual(["bash", "read", "browser_go", "browser_see"]);
		expect(result.content.at(-1)?.text).toContain(
			"Loaded for this session, since this skill uses them: browser_go, browser_see.",
		);
	});

	it("leaves any other read alone", async () => {
		const { fire, declared } = activate(["bash", "read"]);

		const result = await fire("tool_result", {
			toolName: "read",
			input: { path: "/src/browser.ts" },
			content: [{ type: "text", text: "browser_go" }],
			isError: false,
		});

		expect(result).toBeUndefined();
		expect(declared()).toEqual(["bash", "read"]);
	});
});

// 10 November: once loaded, the browser's four tools, about 29,000
// characters, stayed declared for the rest of the session in 17 of 72
// sessions, read on every turn after the work that needed them (QCXZEB).
describe("putting down what a session stopped using", () => {
	it("drops a loaded tool nothing called since the last compaction, and keeps the rest", async () => {
		const { fire, declared } = activate(["bash", "browser_go", "browser_see"]);
		await fire("session_start", {});

		await fire("tool_result", called("browser_see"));
		await fire("session_compact", {});

		expect(declared()).toEqual(["bash", "browser_see", "tool_search"]);
	});

	// 25 November: pi says a put-down tool is "no longer available", and a
	// session read that as unable to reload, and stalled (IKQ63G).
	it("tells the session which it put down and how to load them again, and says nothing when none went", async () => {
		const { fire, told } = activate(["bash", "browser_go", "browser_see"]);
		await fire("session_start", {});

		await fire("tool_result", called("browser_see"));
		await fire("session_compact", {});
		await fire("tool_result", called("browser_see"));
		await fire("session_compact", {});

		expect(told, "one note, for the one compaction that put any down").toEqual([
			{
				message: expect.objectContaining({
					customType: "loadout-put-down",
					display: false,
					content: expect.stringMatching(
						/unused since the one before: browser_go\. They are not gone, whatever is said of their being no longer available: tool_search loads any of them again/,
					),
				}),
				options: NO_TURN,
			},
		]);
	});

	// 4 December: a compaction in the middle of a run put review_ask down,
	// pi said at once that it was no longer available and not to be
	// called, and the note waited for the next run. The session read the
	// ban, obeyed it for the rest of the run, and reported that it could
	// start no review round (36FE9CE7).
	it("never holds the note for the next run, and asks for no turn of its own", async () => {
		const { fire, told } = activate(["bash", "browser_go"]);
		await fire("session_start", {});

		await fire("session_compact", {});

		const options = told[0]?.options as Record<string, unknown>;
		expect(options.deliverAs, "held for no later run").toBeUndefined();
		expect(options.triggerTurn, "starts no turn for itself").toBe(false);
	});

	it("keeps a tool loaded since the last compaction until one more passes without a call", async () => {
		const { fire, search, declared } = activate(["bash"]);
		await fire("session_start", {});

		await search(["render_mermaid"]);
		await fire("session_compact", {});
		expect(declared()).toContain("render_mermaid");

		await fire("tool_result", called("bash"));
		await fire("session_compact", {});
		expect(declared()).toEqual(["bash", "tool_search"]);
	});

	// 12 November: of 560 tools put down in a day, 216 were loaded again
	// later in the same session (jobs 105 times), and each coming and going
	// re-sent the whole rules and tools sections.
	it("keeps a tool for good once it came back after being put down", async () => {
		const { fire, search, declared } = activate(["bash", "render_mermaid"]);
		await fire("session_start", {});

		await fire("session_compact", {});
		expect(declared(), "put down at first").not.toContain("render_mermaid");

		await search(["render_mermaid"]);
		await fire("tool_result", called("bash"));
		await fire("session_compact", {});
		await fire("session_compact", {});

		expect(declared(), "kept after it came back").toContain("render_mermaid");
	});

	it("counts a skill's loading as a use", async () => {
		const { fire, declared } = activate(["bash", "read"]);
		await fire("session_start", {});

		await fire("tool_result", {
			toolName: "read",
			input: { path: "/skills/browser-guide/SKILL.md" },
			content: [{ type: "text", text: "Use browser_see to read a page." }],
			isError: false,
		});
		await fire("session_compact", {});

		expect(declared()).toEqual([
			"bash",
			"read",
			"tool_search",
			"browser_go",
			"browser_see",
		]);
	});
});

// 16 December: of 326 tools a search that named a tool loaded on one
// cloud room, 220 were not the one named, and 199 of those were never
// called: 5,819 characters on every turn.
describe("loading the tool a search names, alone", () => {
	it("declares the named tool and not what came with it, and says so", async () => {
		const { fire, searchFor, declared } = activate(["bash"]);
		await fire("session_start", {});

		const result = await searchFor("render_mermaid draw a diagram", [
			"render_mermaid",
			"browser_see",
		]);

		expect(declared()).toEqual(["bash", "tool_search", "render_mermaid"]);
		expect(result).toEqual({
			content: [
				{
					type: "text",
					text: expect.stringMatching(
						/^Loaded 1 tool, the one the search named\..*\n- render_mermaid: .*\nMatched too and not loaded: browser_see\./,
					),
				},
			],
			details: { loaded: ["render_mermaid"] },
		});
	});

	it("leaves a search that names no tool, and one that loaded only what it named", async () => {
		const { fire, searchFor, declared } = activate(["bash"]);
		await fire("session_start", {});

		const found = await searchFor("read a page", ["browser_see"]);
		const named = await searchFor("render_mermaid", ["render_mermaid"]);

		expect(found).toBeUndefined();
		expect(named).toBeUndefined();
		expect(declared()).toEqual([
			"bash",
			"tool_search",
			"browser_see",
			"render_mermaid",
		]);
	});

	it("declares a tool the search named and its limit left out", async () => {
		const { fire, searchFor, declared } = activate(["bash"]);
		await fire("session_start", {});

		const result = await searchFor("browser_see render_mermaid", [
			"browser_see",
		]);

		expect(declared()).toEqual([
			"bash",
			"tool_search",
			"browser_see",
			"render_mermaid",
		]);
		expect(result).toMatchObject({
			details: { loaded: ["browser_see", "render_mermaid"] },
		});
	});

	it("declares a tool one search named though another of the turn, read first, left it", async () => {
		const { fire, search, searchFor, declared } = activate(["bash"]);
		await fire("session_start", {});
		await fire("turn_start", {});
		const both = ["render_mermaid", "browser_see"];

		await search(both);
		await searchFor("render_mermaid draw a diagram", both);
		await searchFor("browser_see read a page", ["browser_go"]);

		expect(declared()).toEqual([
			"bash",
			"tool_search",
			"render_mermaid",
			"browser_see",
		]);
	});

	// A skill read in the same turn uses browser_see, which a search for
	// another tool loaded beside the one it named.
	it("keeps a tool a skill read in the same turn uses", async () => {
		const { fire, search, searchFor, declared } = activate(["bash", "read"]);
		await fire("session_start", {});
		await fire("turn_start", {});
		const both = ["render_mermaid", "browser_see"];

		await search(both);
		await fire("tool_result", {
			toolName: "read",
			input: { path: "/skills/browser-guide/SKILL.md" },
			content: [{ type: "text", text: "Use browser_see to read a page." }],
			isError: false,
		});
		await searchFor("render_mermaid draw a diagram", both);

		expect(declared()).toContain("browser_see");
	});

	// Two searches of one turn run at once, and their results are read in
	// either order: the one that named browser_see found it loaded by the
	// other and said so, before the other's result was read.
	it("keeps a tool another search of the same turn named, and no longer than the turn", async () => {
		const { fire, search, searchFor, declared } = activate(["bash"]);
		await fire("session_start", {});
		await fire("turn_start", {});
		const both = ["render_mermaid", "browser_see"];

		await search(both);
		await searchFor("browser_see read a page", ["browser_go"]);
		await searchFor("render_mermaid draw a diagram", both);
		expect(declared()).toEqual([
			"bash",
			"tool_search",
			"render_mermaid",
			"browser_see",
		]);

		await fire("turn_start", {});
		await searchFor("render_mermaid draw a diagram", both);
		expect(declared(), "a turn later it is what came with it").toEqual([
			"bash",
			"tool_search",
			"render_mermaid",
		]);
	});

	// What a search left was never declared, so its own search later is
	// its loading, and it is kept until a compaction passes without a call.
	it("counts what it left as never loaded", async () => {
		const { fire, searchFor, declared } = activate(["bash"]);
		await fire("session_start", {});

		await searchFor("render_mermaid", ["render_mermaid", "browser_see"]);
		await fire("session_compact", {});
		await searchFor("browser_see", ["browser_see"]);
		await fire("session_compact", {});

		expect(declared(), "loaded since the last compaction").toContain(
			"browser_see",
		);
	});
});

describe("turning tool_search on", () => {
	it("declares tool_search at the start of a session", async () => {
		const { fire, declared } = activate(["bash"]);

		await fire("session_start", {});

		expect(declared()).toEqual(["bash", "tool_search"]);
	});
});
