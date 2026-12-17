/**
 * The model gateway's key, which no command in the agent fence is
 * handed.
 *
 * The agent fence hands a command every variable the shell exports but
 * those it names, and pi's environment holds the gateway's key under
 * some of them: a terminal pi's launcher exports it, a budget lays its
 * own over a conversation (`../../budget/environment.ts`), and a host
 * pins it for each subagent (`../../subagent/child-env.ts`). A fenced
 * command runs what a stranger's text may have asked for, and the key
 * spends on the person's account from any machine until it expires, so
 * a command that printed or posted it would hand that away. Strict
 * never had it: it keeps no variable whose name says a credential
 * (`NEVER` in `../sandbox/sandbox.ts`).
 *
 * Three kinds of name hold it, and the package holds no launcher's:
 *
 * - the harness's own two, which every provider written against it
 *   reads (`../gateway-key-variables.ts`);
 * - those the machine's config tells the host a launcher's provider
 *   reads, `keyVariables` in its `host` section, read as the host
 *   reads them;
 * - those a budget laid whose names say they hold a credential, which
 *   `PI_BUDGET_KEYS` lists by name. They are read by the shell as the
 *   command starts, not here, since a budget is laid and lifted while
 *   a session runs. A budget's other variables, an address or a
 *   project's name, are handed on as a provider's contract says
 *   (`../../budget/provider.ts`).
 *
 * What it costs: a `pi` typed in a fenced shell finds no key there.
 * On a machine with no model relay on loopback, where a provider reads
 * the key from a variable, that pi asks no model, and the subagent
 * tool is the road: the harness starts a subagent itself, outside the
 * shell, with its key pinned. On a machine whose model relay holds the
 * key and serves loopback, no variable held it and nothing is lost.
 * No road is built here that asks a model without the key.
 *
 * Only the agent fence is touched. Strict keeps its allow list, and a
 * Mac's `pi-fence --kind strict` hands on what it did before.
 *
 * Known wrong:
 *
 * - A config home named elsewhere whose config can't be read tells no
 *   name, and nothing says so. The home's own, unreadable, runs
 *   nothing fenced at all (`machineHidden`).
 * - The host reads its names once as it starts and the fence at each
 *   command, so a name changed in the config while a host runs is
 *   withheld under the new one, and under the old only by a process
 *   that read the config before the change.
 * - A variable holding the key under a name none of the three tells,
 *   or one a budget laid under a name that says no credential, is
 *   handed on as before.
 * - pi's own process holds the key still. Linux's fence gives a
 *   command a process namespace of its own, which pi isn't in; on a
 *   Mac the profile's refusal to tell of other processes is what
 *   keeps a command from reading pi's environment.
 * - The two answers that send a fenced session to type a `pi` on code
 *   it wrote (the subagent tool's and reload's) still say so, though
 *   that pi asks a model only where a relay on loopback holds the key.
 */

import { BUDGET_KEYS_VARIABLE, VARIABLE_NAME } from "../../budget/record.ts";
import type { ConfigLoadResult } from "../config/loader.ts";
import {
	AUTH_HEADER_VARIABLE,
	HOST_SECTION,
	keyVariablesIn,
	OWN_KEY_VARIABLE,
} from "../gateway-key-variables.ts";
import { isRecord } from "../record.ts";

/**
 * The key variables the `host` section of `loaded` names, as the host
 * takes them; none where the file didn't load or the section is no
 * object. The fence's one reading of a machine's config asks it
 * (`machineHidden` in `fence-hidden.ts`), so no config is read twice
 * for a fence.
 */
export function keyVariablesTold(loaded: ConfigLoadResult): readonly string[] {
	if (!loaded.ok) return [];
	const section = loaded.config.sections[HOST_SECTION];
	return isRecord(section) ? keyVariablesIn(section.keyVariables, []) : [];
}

/**
 * The harness's own variables the key goes under, whatever a machine
 * tells: its key's, and the header a budget sends one in.
 */
export const OWN_KEY_VARIABLES: readonly string[] = [
	OWN_KEY_VARIABLE,
	AUTH_HEADER_VARIABLE,
];

/**
 * Each name a home's configs have told this process, by the home. A
 * name once told stays told while the process runs: what put the key
 * under it read the config once, as it started, so a config a fenced
 * command emptied since must not hand that variable back.
 */
const everTold = new Map<string, Set<string>>();

/**
 * The variables the gateway's key goes under on the machine whose home
 * folder is `home`, known as a fence is laid: the harness's own two,
 * and those its configs tell the host, `told` by the fence's reading
 * of them now (`MachineHidden`'s `keyVariables`) or at any earlier
 * asking of this process. That reading takes the home's own config,
 * and the one of the config home this pi was started with where that
 * is another, since a host started there reads its variables from it.
 * A fenced command may be able to write that second file: a name it
 * adds only withholds a variable more, and only one whose name says it
 * holds a credential, which the section's reader refuses any other
 * for; a name it takes out stays.
 */
export function gatewayKeyVariables(
	home: string,
	told: readonly string[] = [],
): readonly string[] {
	const ever = everTold.get(home) ?? new Set<string>();
	everTold.set(home, ever);
	for (const name of told) ever.add(name);
	return [...ever, ...OWN_KEY_VARIABLES];
}

/**
 * What a fenced session is told of its environment, so one that types
 * a `pi` and finds no key knows it is the fence and not a fault.
 */
export const ENVIRONMENT_SAID =
	"The work, the network and the environment are as they were, but for the model gateway's key, which no command is handed.";

/** The shell's own variable holding the names a budget laid, between commas. */
const LAID = "__pi_laid";

/** The shell's own variable set where the name last asked of is a key a budget laid. */
const HELD = "__pi_held";

/**
 * Shell text reading the names a budget laid into `LAID`, each between
 * commas and no blank of any kind left, as the harness's own reader
 * trims them (`budgetKeysOf`), so a name is looked for whole.
 */
export const BUDGET_KEYS_READ = `${LAID}=",\${${BUDGET_KEYS_VARIABLE}-},"; ${LAID}=\${${LAID}//[[:space:]]/}`;

/**
 * The shell's patterns for a name that says it holds a credential, as
 * `namesACredential` judges one (`../secrets/secrets.ts`): what
 * Cloudsmith names, and a name ending in one of these words, a public
 * key's apart.
 */
const SAYS_A_CREDENTIAL = "*TOKEN|*SECRET|*PASSWORD|*PASSWD|*AUTH_HEADER|*_KEY";

/**
 * Shell text setting `HELD` where the variable whose name the shell
 * holds in `variable` is a key a budget laid, and emptying it where it
 * isn't, once {@link BUDGET_KEYS_READ} has run. The name is looked for
 * quoted, in a list that is the word matched and never the pattern, so
 * a mark in either is read as itself.
 */
function laidKeyAsked(variable: string): string {
	const laid = `case $${LAID} in *,"$${variable}",*) ${HELD}=1;; esac`;
	return `${HELD}=; case $${variable} in CLOUDSMITH_?*) ${laid};; *PUBLIC_KEY) ;; ${SAYS_A_CREDENTIAL}) ${laid};; esac`;
}

/**
 * Shell text that runs `then` unless the variable whose name the shell
 * holds in `variable` is a key a budget laid.
 */
export function unlessLaidKey(variable: string, then: string): string {
	return `${laidKeyAsked(variable)}; [ -n "$${HELD}" ] || ${then}`;
}

/**
 * Shell text that drops, from the shell it runs in, each of `names`
 * and each key a budget laid, for a fence that hands a command the
 * shell's whole environment (a Mac's, `fence-seatbelt.ts`). A budget's
 * are found among the names the shell itself exports, as Linux's fence
 * finds them, so no word of the list is ever handed to `unset`, which
 * reads a subscript in one as arithmetic. One of `names` that isn't a
 * variable's is passed over for the same reason.
 */
export function gatewayKeyUnset(names: readonly string[]): string {
	const known = names.filter((name) => VARIABLE_NAME.test(name));
	return [
		...(known.length > 0 ? [`unset ${known.join(" ")}`] : []),
		BUDGET_KEYS_READ,
		`for __pi_name in $(compgen -e); do ${laidKeyAsked("__pi_name")}; [ -z "$${HELD}" ] || unset "$__pi_name"; done`,
		`unset ${LAID} ${HELD} __pi_name`,
	].join("; ");
}
