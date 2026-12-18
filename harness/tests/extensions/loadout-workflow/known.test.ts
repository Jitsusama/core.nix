/**
 * The servers the wait takes this pi to have been given are held
 * against pi's own reading of the same files, by pi's own name for a
 * server's tools: one pi would connect that the wait left out would
 * lose its tools from the first prompt after a reload, with nothing
 * said. What pi makes of each file is written beside it, so a reader
 * of pi's that came to answer nothing would fail here rather than
 * let every row pass.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { serversKnownHere } from "../../../extensions/loadout-workflow/known.ts";
import { serverTools } from "../../../extensions/loadout-workflow/servers.ts";
import { mcpNamespace } from "../../../node_modules/@earendil-works/pi-coding-agent/dist/core/mcp-servers.js";
import { loadMcpConfig } from "../../../node_modules/@earendil-works/pi-coding-agent/dist/extensions/mcp/config.js";

const DOCS = { command: "docs-server" };
const BOM = "\uFEFF";

/** pi's own MCP extension, as the package this one is held to ships it. */
const PI_MCP = join(
	import.meta.dirname,
	"../../../node_modules/@earendil-works/pi-coding-agent/dist/extensions/mcp/index.js",
);

/**
 * Files of servers as a person might leave them, pi's own and a
 * project's, with what pi connects from them in a project it trusts.
 */
const FILES: Array<{
	said: string;
	own?: string;
	project?: string;
	pi: string[];
}> = [
	{
		said: "one of each kind, a mark in its name",
		own: JSON.stringify({
			mcpServers: {
				"tool-gateway": { url: "https://gateway.example/mcp" },
				docs: DOCS,
			},
		}),
		pi: ["mcp__docs", "mcp__tool_gateway"],
	},
	{
		said: "one turned off beside one left on",
		own: JSON.stringify({
			mcpServers: { docs: DOCS, wiki: { ...DOCS, enabled: false } },
		}),
		pi: ["mcp__docs"],
	},
	{
		said: "a file an editor marked at its head",
		own: BOM + JSON.stringify({ mcpServers: { docs: DOCS } }),
		pi: ["mcp__docs"],
	},
	{
		said: "a project's own server beside pi's",
		own: JSON.stringify({ mcpServers: { docs: DOCS } }),
		project: JSON.stringify({ mcpServers: { "team-wiki": DOCS } }),
		pi: ["mcp__docs", "mcp__team_wiki"],
	},
	{
		said: "a project turning pi's server back on",
		own: JSON.stringify({ mcpServers: { docs: { ...DOCS, enabled: false } } }),
		project: JSON.stringify({ mcpServers: { docs: { enabled: true } } }),
		pi: ["mcp__docs"],
	},
	{
		said: "a file that is no file of servers",
		own: "{ not json",
		project: JSON.stringify({ mcpServers: { docs: DOCS } }),
		pi: ["mcp__docs"],
	},
	{
		// pi takes a name of letters, digits, `_` and `-` alone, so the
		// two ways a server's tools are named (servers.ts) never part.
		said: "names pi takes beside names it refuses",
		own: JSON.stringify({
			mcpServers: {
				wiki_2: DOCS,
				"A-b_3": DOCS,
				"a.b": DOCS,
				"has space": DOCS,
			},
		}),
		pi: ["mcp__A_b_3", "mcp__wiki_2"],
	},
	{ said: "no file at all", pi: [] },
];

describe("the servers this pi has been given, beside pi's own reading", () => {
	const folders: string[] = [];
	afterEach(() => {
		vi.unstubAllEnvs();
		for (const folder of folders.splice(0)) {
			rmSync(folder, { recursive: true, force: true });
		}
	});

	/** A project's folder and pi's own, holding the files given. */
	const laid = ({
		own,
		project,
	}: Pick<(typeof FILES)[number], "own" | "project">) => {
		const cwd = mkdtempSync(join(tmpdir(), "loadout-known-"));
		folders.push(cwd);
		const agentDir = join(cwd, "agent");
		mkdirSync(agentDir);
		mkdirSync(join(cwd, ".pi"));
		if (own !== undefined) writeFileSync(join(agentDir, "mcp.json"), own);
		if (project !== undefined) {
			writeFileSync(join(cwd, ".pi", "mcp.json"), project);
		}
		vi.stubEnv("PI_CODING_AGENT_DIR", agentDir);
		return { cwd, agentDir };
	};
	const none = { getMcpServers: () => [] };

	/** The servers pi would connect from those files, by their tools' names. */
	const piConnects = (
		places: { cwd: string; agentDir: string },
		projectTrusted: boolean,
	) =>
		loadMcpConfig({ ...places, projectTrusted })
			.servers.filter(({ config }) => config.enabled !== false)
			.map(({ name }) => mcpNamespace(name));

	it.each(FILES)("are held beside what pi does connect from $said", (files) => {
		const places = laid(files);

		expect(piConnects(places, true).sort()).toEqual(files.pi);
	});

	it("are named as pi names them, for every name pi takes", () => {
		const places = laid(
			FILES.find(({ said }) => said.startsWith("names")) ?? {},
		);
		const taken = loadMcpConfig({ ...places, projectTrusted: true }).servers;

		expect(taken.map(({ name }) => serverTools(name))).toEqual(
			taken.map(({ name }) => mcpNamespace(name)),
		);
		expect(taken.map(({ name }) => name).sort()).toEqual(["A-b_3", "wiki_2"]);
	});

	it("are read by pi from the folder and by the trust its context gives, in the one place it reads them", () => {
		const reads = readFileSync(PI_MCP, "utf8").match(
			/loadMcpConfig\(\{[^}]*\}\)/g,
		);

		// The folder and the trust the wait is given (index.ts) are these
		// two words of a run's context, asked the same way.
		expect(reads).toEqual([
			"loadMcpConfig({ agentDir: getAgentDir(), cwd: ctx.cwd, projectTrusted: ctx.isProjectTrusted() })",
		]);
	});

	for (const trusted of [true, false]) {
		const project = trusted ? "a project pi trusts" : "one it doesn't";
		it.each(FILES)(
			`hold every server pi connects from $said, in ${project}`,
			(files) => {
				const places = laid(files);

				const known = serversKnownHere(none, { cwd: places.cwd, trusted });

				expect([...(known ?? [])]).toEqual(
					expect.arrayContaining(piConnects(places, trusted)),
				);
			},
		);
	}

	it("hold none a project's file names where pi doesn't trust the project", () => {
		const places = laid({
			project: JSON.stringify({ mcpServers: { docs: DOCS } }),
		});

		const known = serversKnownHere(none, { cwd: places.cwd, trusted: false });

		expect([...(known ?? ["unknown"])]).toEqual([]);
	});

	it("hold a project's where whether pi trusts it can't be told", () => {
		const places = laid({
			project: JSON.stringify({ mcpServers: { docs: DOCS } }),
		});

		const known = serversKnownHere(none, {
			cwd: places.cwd,
			trusted: undefined,
		});

		expect([...(known ?? [])]).toEqual(["mcp__docs"]);
	});

	it("name a registered server as pi names its tools", () => {
		laid({});
		const registered = { getMcpServers: () => [{ name: "tool-gateway" }] };

		const known = serversKnownHere(registered, {
			cwd: undefined,
			trusted: undefined,
		});

		expect([...(known ?? [])]).toEqual([mcpNamespace("tool-gateway")]);
	});
});
