/**
 * The servers the wait takes this pi to have been given are held
 * against pi's own reading of the same files, by pi's own name for a
 * server's tools: one pi would connect that the wait left out would
 * lose its tools from the first prompt after a reload, with nothing
 * said.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { serversKnownHere } from "../../../extensions/loadout-workflow/known.ts";
import { mcpNamespace } from "../../../node_modules/@earendil-works/pi-coding-agent/dist/core/mcp-servers.js";
import { loadMcpConfig } from "../../../node_modules/@earendil-works/pi-coding-agent/dist/extensions/mcp/config.js";

const DOCS = { command: "docs-server" };
const BOM = "\uFEFF";

/** Files of servers as a person might leave them, pi's own and a project's. */
const FILES: Array<{ said: string; own?: string; project?: string }> = [
	{
		said: "one of each kind, a mark in its name",
		own: JSON.stringify({
			mcpServers: {
				"tool-gateway": { url: "https://gateway.example/mcp" },
				docs: DOCS,
			},
		}),
	},
	{
		said: "one turned off beside one left on",
		own: JSON.stringify({
			mcpServers: { docs: DOCS, wiki: { ...DOCS, enabled: false } },
		}),
	},
	{
		said: "a file an editor marked at its head",
		own: BOM + JSON.stringify({ mcpServers: { docs: DOCS } }),
	},
	{
		said: "a project's own server beside pi's",
		own: JSON.stringify({ mcpServers: { docs: DOCS } }),
		project: JSON.stringify({ mcpServers: { "team-wiki": DOCS } }),
	},
	{
		said: "a project turning pi's server back on",
		own: JSON.stringify({ mcpServers: { docs: { ...DOCS, enabled: false } } }),
		project: JSON.stringify({ mcpServers: { docs: { enabled: true } } }),
	},
	{
		said: "a file that is no file of servers",
		own: "{ not json",
		project: JSON.stringify({ mcpServers: { docs: DOCS } }),
	},
	{ said: "no file at all" },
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
	const laid = ({ own, project }: (typeof FILES)[number]) => {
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
			said: "a project's own server",
			project: JSON.stringify({ mcpServers: { docs: DOCS } }),
		});

		const known = serversKnownHere(none, { cwd: places.cwd, trusted: false });

		expect([...(known ?? ["unknown"])]).toEqual([]);
	});

	it("hold a project's where whether pi trusts it can't be told", () => {
		const places = laid({
			said: "a project's own server",
			project: JSON.stringify({ mcpServers: { docs: DOCS } }),
		});

		const known = serversKnownHere(none, {
			cwd: places.cwd,
			trusted: undefined,
		});

		expect([...(known ?? [])]).toEqual(["mcp__docs"]);
	});

	it("name a registered server as pi names its tools", () => {
		laid({ said: "no file at all" });
		const registered = { getMcpServers: () => [{ name: "tool-gateway" }] };

		const known = serversKnownHere(registered, {
			cwd: undefined,
			trusted: undefined,
		});

		expect([...(known ?? [])]).toEqual([mcpNamespace("tool-gateway")]);
	});
});
