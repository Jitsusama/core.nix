/**
 * The variables the model gateway's key goes under, as the harness
 * names its own and a machine's config tells a launcher's.
 *
 * Two read them: the host, which writes its key under each for every
 * conversation (`host/service/settings.ts`), and the agent fence, which
 * hands no command any of them (`fence/fence-gateway-key.ts`). They
 * live here, under `lib`, because the store's copy of `pi-fence` holds
 * no `host` folder, so nothing the fence loads may import from there.
 * Nothing here holds a launcher's name.
 */

import { VARIABLE_NAME } from "../budget/record.ts";
import { namesACredential } from "./secrets/secrets.ts";

/**
 * The variable the gateway key goes under whatever the host is told:
 * the harness's own name for it, which a provider written against the
 * harness reads. The package registers no such provider itself; one
 * comes from an extension outside it.
 */
export const OWN_KEY_VARIABLE = "PI_PROXY_API_KEY";

/** The header the work provider sends its key in, when a budget laid one. */
export const AUTH_HEADER_VARIABLE = "PI_PROXY_AUTH_HEADER";

/** The config file's section the host reads, which tells a launcher's variables. */
export const HOST_SECTION = "host";

/** What the harness's own variables start with, which no launcher's may. */
export const OWN_PREFIX = "PI_";

/**
 * Why `name` can't be a variable the gateway key goes under, or nothing
 * where it can. The key is written under each such name in every
 * conversation, request and subagent, so one the harness gives another
 * meaning is refused, and so is one whose name doesn't say it holds a
 * credential, since the scrubber judges a credential by its name.
 */
function keyRefusal(name: string): string | undefined {
	if (!VARIABLE_NAME.test(name)) return "isn't a variable's name";
	if (name.startsWith(OWN_PREFIX))
		return "is one of the harness's own variables";
	if (!namesACredential(name))
		return "doesn't say by its name that it holds a credential (as one ending _KEY or TOKEN does), so its value would go unscrubbed from what a command prints";
	return undefined;
}

/**
 * The key variables `value`, a `host` section's `keyVariables`, names
 * that the host can take, in their order, each once; none where it
 * names none. Each one refused is said into `refused`, as the words
 * that follow "The host section of FILE".
 */
export function keyVariablesIn(
	value: unknown,
	refused: string[],
): readonly string[] {
	if (value === undefined) return [];
	if (!Array.isArray(value)) {
		refused.push("has a keyVariables that isn't a list of variables' names");
		return [];
	}
	const taken: string[] = [];
	for (const [at, name] of value.entries()) {
		// The harness's own is a key variable whatever is named.
		if (name === OWN_KEY_VARIABLE) continue;
		const why =
			typeof name === "string" ? keyRefusal(name) : "isn't a variable's name";
		// Said by its place and never quoted: a key pasted where a name
		// goes would be written whole into the host's journal.
		if (why !== undefined)
			refused.push(
				`names, as entry ${at + 1} of keyVariables, one that ${why}`,
			);
		else if (typeof name === "string" && !taken.includes(name))
			taken.push(name);
	}
	return taken;
}
