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
 *   reads (`../../../host/engine/budget-keys.ts`);
 * - those the machine's config tells the host a launcher's provider
 *   reads, `keyVariables` in its `host` section;
 * - those a budget laid, which `PI_BUDGET_KEYS` lists by name. They are
 *   read by the shell as the command starts, not here, since a budget
 *   is laid and lifted while a session runs.
 *
 * What it costs: a `pi` typed in a fenced shell finds no key there.
 * On a machine with no model relay on loopback, where a provider reads
 * the key from a variable, that pi asks no model, and the subagent
 * tool is the road: the harness starts a subagent itself, outside the
 * shell, with its key pinned. On a machine whose model relay holds the
 * key and serves loopback, no variable held it and nothing is lost.
 * No road is built here that asks a model without the key.
 *
 * Known wrong: a config that can't be read tells no name, so a
 * launcher's variable is handed on there, where the fence's own reader
 * of the same file refuses the run only if it names rows to hide. And
 * a variable holding the key under a name none of the three tells is
 * handed on as before.
 */

import { homedir } from "node:os";
import {
	AUTH_HEADER_VARIABLE,
	keyVariablesOf,
} from "../../../host/engine/budget-keys.ts";
import {
	HOST_SECTION,
	readHostSection,
} from "../../../host/service/settings.ts";
import { BUDGET_KEYS_VARIABLE, VARIABLE_NAME } from "../../budget/record.ts";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { packageConfigPath } from "../paths.ts";
import { ownConfig, ownConfigPath } from "../workplace/own-config.ts";

/** The key variables the `host` section of `loaded` names, none where it didn't load. */
function toldIn(loaded: ConfigLoadResult): readonly string[] {
	if (!loaded.ok) return [];
	return readHostSection(loaded.config.sections[HOST_SECTION]).settings
		.keyVariables;
}

/**
 * The harness's own variables the key goes under, whatever a machine
 * tells: its key's, and the header a budget sends one in.
 */
export const OWN_KEY_VARIABLES: readonly string[] = [
	...keyVariablesOf(),
	AUTH_HEADER_VARIABLE,
];

/**
 * The variables the gateway's key goes under on the machine whose home
 * folder is `home`, known as a fence is laid: the harness's own two,
 * and those its config tells the host. The home's own config is read,
 * and the one the config home in `env` names where that is another,
 * since a host started there reads its variables from it: a name a
 * fenced command wrote into that one only withholds a variable more,
 * and only one whose name says it holds a credential, which the
 * section's reader refuses any other for.
 */
export function gatewayKeyVariables(
	home: string = homedir(),
	env: NodeJS.ProcessEnv = process.env,
	load: (path: string) => ConfigLoadResult = loadPackageConfigSync,
): readonly string[] {
	const named = packageConfigPath(env, home);
	const told = [
		...toldIn(ownConfig(home, undefined, load)),
		...(named === ownConfigPath(home) ? [] : toldIn(load(named))),
	];
	return [
		...new Set(told.filter((name) => VARIABLE_NAME.test(name))),
		...OWN_KEY_VARIABLES,
	];
}

/**
 * What a fenced session is told of its environment, so one that types
 * a `pi` and finds no key knows it is the fence and not a fault.
 */
export const ENVIRONMENT_SAID =
	"The work, the network and the environment are as they were, but for the model gateway's key, which no command is handed.";

/** The shell's own variable holding the names a budget laid, between commas. */
const LAID = "__pi_laid";

/**
 * Shell text reading the names a budget laid into `LAID`, each between
 * commas and no blank left, so a name is looked for whole.
 */
export const BUDGET_KEYS_READ = `${LAID}=",\${${BUDGET_KEYS_VARIABLE}-},"; ${LAID}=\${${LAID}// /}`;

/**
 * Shell text that runs `then` unless a budget laid the variable whose
 * name the shell holds in `variable`, once {@link BUDGET_KEYS_READ} has
 * run. The name is looked for quoted, in a list that is the word
 * matched and never the pattern, so a mark in either is read as itself.
 */
export function unlessLaid(variable: string, then: string): string {
	return `case $${LAID} in *,"$${variable}",*) ;; *) ${then};; esac`;
}

/**
 * Shell text that drops, from the shell it runs in, each of `names`
 * and each variable a budget laid, for a fence that hands a command
 * the shell's whole environment (a Mac's, `fence-seatbelt.ts`). A
 * listed name that isn't a variable's is passed over rather than
 * handed to `unset`, which reads a subscript in one as arithmetic.
 */
export function gatewayKeyUnset(names: readonly string[]): string {
	const known = names.filter((name) => VARIABLE_NAME.test(name));
	return [
		...(known.length > 0 ? [`unset ${known.join(" ")}`] : []),
		`IFS=, read -ra ${LAID} <<< "\${${BUDGET_KEYS_VARIABLE}-}"`,
		`for __pi_name in "\${${LAID}[@]}"; do __pi_name=\${__pi_name// /}; case $__pi_name in ''|[0-9]*|*[!A-Za-z0-9_]*) ;; *) unset "$__pi_name";; esac; done`,
		`unset ${LAID} __pi_name`,
	].join("; ");
}
