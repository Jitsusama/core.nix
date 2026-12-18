/**
 * The MCP servers this pi has been given, which are the only ones that
 * can register a tool here: those an extension registered, and those
 * a file of servers names, pi's own (`mcp.json` in its folder) or the
 * project's (`.pi/mcp.json`). The first run's wait for the servers a
 * session had ({@link ./servers.ts}) is kept to these, so a session
 * carried from a machine that ran another server isn't held for one
 * that can't come.
 *
 * The project's file is read whether or not pi trusts the project:
 * this can't tell, and a server pi then leaves unconnected costs the
 * wait it always did, where leaving one out would drop its tools from
 * the prompt the wait is there to keep.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
	CONFIG_DIR_NAME,
	type ExtensionAPI,
	getAgentDir,
} from "@earendil-works/pi-coding-agent";
import { serversNamedIn, serverTools } from "./servers.ts";

/** The file of MCP servers, in pi's folder and in a project's. */
const SERVERS_FILE = "mcp.json";

/** The servers the file at `path` names; none where it can't be read. */
function namedAt(path: string): string[] {
	try {
		return serversNamedIn(readFileSync(path, "utf8"));
	} catch {
		return [];
	}
}

/**
 * The servers this pi has been given, by their tools' names, for a
 * session working in `cwd`; `undefined` where pi can't say what its
 * extensions registered, as one that hasn't bound them can't.
 */
export function serversKnownHere(
	pi: Pick<ExtensionAPI, "getMcpServers">,
	cwd: string | undefined,
): Set<string> | undefined {
	let registered: string[];
	try {
		registered = pi.getMcpServers().map(({ name }) => serverTools(name));
	} catch {
		return undefined;
	}
	return new Set([
		...registered,
		...namedAt(join(getAgentDir(), SERVERS_FILE)),
		...(cwd ? namedAt(join(cwd, CONFIG_DIR_NAME, SERVERS_FILE)) : []),
	]);
}
