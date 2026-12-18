/**
 * The MCP servers this pi has been given, which are the only ones that
 * can register a tool here: those an extension registered, and those
 * a file of servers names, pi's own (`mcp.json` in its folder) or the
 * project's (`.pi/mcp.json`). The first run's wait for the servers a
 * session had ({@link ./servers.ts}) is kept to these, so a session
 * carried from a machine that ran another server isn't held for one
 * that can't come.
 *
 * The files are read as pi reads them (its `extensions/mcp/config.js`,
 * which the package doesn't hand out): the project's only where pi
 * trusts the project, since pi connects none from it otherwise, and
 * each past the mark an editor may leave at its head. Where they
 * differ it is toward waiting: a server a project's file turns off in
 * pi's own, or one pi refuses for its settings, is still waited for,
 * as every server was, where leaving one out would drop its tools
 * from the prompt the wait is there to keep. And where whether pi
 * trusts the project can't be told, its file is read.
 *
 * They are asked once, as the wait begins. An extension registers a
 * server as it loads, or as the session starts where a reload lost it
 * (reload-workflow's mcp.ts), and both come before a run begins.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { CONFIG_DIR_NAME, getAgentDir } from "@earendil-works/pi-coding-agent";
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

/** What pi says of the servers its extensions registered. */
interface Registers {
	getMcpServers(): readonly { readonly name: string }[];
}

/** The project a session works in, as far as it is known. */
export interface Project {
	/** Its folder; `undefined` where none is said. */
	readonly cwd: string | undefined;
	/** Whether pi trusts it; `undefined` where that can't be told. */
	readonly trusted: boolean | undefined;
}

/**
 * The servers this pi has been given, by their tools' names, for a
 * session working in the project given; `undefined` where pi can't
 * say what its extensions registered, as one that hasn't bound them
 * can't.
 */
export function serversKnownHere(
	pi: Registers,
	{ cwd, trusted }: Project,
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
		...(cwd && trusted !== false
			? namedAt(join(cwd, CONFIG_DIR_NAME, SERVERS_FILE))
			: []),
	]);
}
