/**
 * What this machine says of itself that the fence's default reads: the
 * declaration laid under the account's config folder
 * (`mycelium/declared.json`), the same text its node is started with.
 * Read from the file and not from the platform, so a machine says how
 * its sessions are fenced and no session guesses it.
 */

import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

/** Where this machine's declaration is laid. */
function declaredPath(env: NodeJS.ProcessEnv, home: string): string {
	const named = env.XDG_CONFIG_HOME;
	const config = named && named.length > 0 ? named : join(home, ".config");
	return join(config, "mycelium", "declared.json");
}

/**
 * Whether this machine says pi fences itself (`pi_fences_itself`, said
 * only where it is so): pi there lays its own fence round each command
 * it runs, and its node refuses a pi started in the fence by name. A
 * declaration that is missing, can't be read or says anything but true
 * says it doesn't.
 */
export function piFencesItself(
	env: NodeJS.ProcessEnv = process.env,
	home: string = homedir(),
): boolean {
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(declaredPath(env, home), "utf8"));
	} catch {
		// No declaration, or none that reads: the machine says nothing.
		return false;
	}
	if (typeof read !== "object" || read === null) return false;
	const said: Record<string, unknown> = { ...read };
	return said.pi_fences_itself === true;
}
