/**
 * A command's environment with the machine's node's `mycelium` first
 * on its search path.
 *
 * A command a session types finds `mycelium` by the search path its
 * pi started with, which may name a build days older than the one the
 * machine's node runs (lib/mesh/nodes-program.ts). The package's own
 * commands run the node's by its whole path; this gives a typed one
 * the same program, by putting the folder that holds it first. That
 * folder is a build's `bin` in the store, which holds `mycelium` and
 * which root alone can change.
 *
 * Where the node names no program, or the read of it fails, the
 * environment is as it was: a command runs with the search path's
 * rather than not at all.
 */

import { delimiter } from "node:path";
import { nodesFolder } from "../../mesh/nodes-program.ts";

/**
 * `env` with the folder `folder` reads for it first on its `PATH`,
 * the node's own unless said, or `env` itself where it reads none.
 */
export function nodesFirst(
	env: NodeJS.ProcessEnv,
	folder: (env: NodeJS.ProcessEnv) => string | undefined = nodesFolder,
): NodeJS.ProcessEnv {
	let first: string | undefined;
	try {
		first = folder(env);
	} catch {
		// A read that throws names no folder: the command runs as it would.
		return env;
	}
	if (first === undefined) return env;
	const rest = (env.PATH ?? "")
		.split(delimiter)
		.filter((part) => part && part !== first);
	return { ...env, PATH: [first, ...rest].join(delimiter) };
}
