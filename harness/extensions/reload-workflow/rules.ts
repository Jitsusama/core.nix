/**
 * What the reload tool tells every session of itself, by whether this
 * machine's pi can swap a tree in at all.
 *
 * A reload onto a tree points the settings' entry for this package at
 * the tree, so a pi whose settings name no package, handed the harness
 * as a folder as a cloud machine's is, has nothing to swap and refuses
 * the tree. The tool's first rule still told every session that changes
 * an extension to call it: on 16 December five sessions on one such
 * machine each paid a call to be refused. So where the settings name
 * none, the rule says what does try a tree there, which is a pi of its
 * own run as a command, and the refusal says the same.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { getAgentDir } from "@earendil-works/pi-coding-agent";
import { isGone } from "../../lib/internal/files/errno.ts";
import { isRecord } from "../../lib/internal/record.ts";

/** A path as a shell reads one word: quoted where it holds more than a path's plain letters. */
function asOneWord(path: string): string {
	return /^[\w@%+=:,./<>-]+$/.test(path)
		? path
		: `'${path.replaceAll("'", "'\\''")}'`;
}

/**
 * The command that runs `tree`, a harness folder, in a pi of its own:
 * printing its answer, keeping no session, and loading the tree alone,
 * as the load check does (lib/internal/reload/load-check.ts). Without
 * `--no-extensions` a pi whose settings name an install would load the
 * tree beside it, and register every tool twice.
 */
export function treeInItsOwnPi(tree: string): string {
	return `pi -p --no-session --no-extensions -e ${asOneWord(tree)} "<what to try>"`;
}

/**
 * Whether the personal settings under `agentDir` list any package, read
 * from the file alone, with no lock taken and no package looked up, so
 * it can be asked as the extension loads. Settings that are there and
 * can't be read as settings count as listing one: the usual rule then
 * stands, and a reload says for itself what it finds.
 *
 * It asks less than the refusal it forestalls, which is of settings
 * with no entry for this package: whether an entry is this package's
 * takes pi's package manager to say. Settings that list other packages
 * and not this one so keep the usual rule, and the refusal's own words.
 */
export function settingsNameAPackage(agentDir = getAgentDir()): boolean {
	let parsed: unknown;
	try {
		parsed = JSON.parse(readFileSync(join(agentDir, "settings.json"), "utf8"));
	} catch (error) {
		// No settings name no package; ones that can't be read may.
		return !isGone(error);
	}
	if (!isRecord(parsed)) return true;
	const { packages } = parsed;
	return packages === undefined
		? false
		: !Array.isArray(packages) || packages.length > 0;
}

/**
 * The rules the tool is registered with, `installed` the word its
 * `onto` takes for the install. Each first rule opens with "When",
 * which the list of tools loaded on demand keeps, so a session reads
 * it before it loads the tool. Where the settings name no install and
 * this machine's launcher `takesTree`, a call starts the session again
 * on the tree (tree-start.ts), and the rules say so.
 */
export function reloadRules(
	namesInstall: boolean,
	installed: string,
	takesTree = false,
): string[] {
	if (!namesInstall && takesTree) {
		return [
			"When you change this harness's extensions, call reload with onto set to the worktree's harness folder, then exercise the change yourself: on this machine the session is started again on the tree, on this conversation, once the run ends. Do not ask the user to reload, and do not fire the changed code path before a message says the tree runs.",
			"After calling reload, end your turn with no further calls; the start is made when the run ends, and a message starts the next turn.",
			`Reload onto "${installed}" once you have tried the change, so the session stops running the tree; any other start of the session, a park and a wake included, takes up the machine's own harness again by itself.`,
		];
	}
	if (!namesInstall) {
		return [
			`When you change this harness's extensions, try the change in a pi of its own, as a command: \`${treeInItsOwnPi("<tree>")}\`, where <tree> is the worktree's harness folder. This machine's pi settings name no install of the harness for a reload to swap a tree for, so reload with onto set to a worktree is refused here; do not call it to find out.`,
		];
	}
	return [
		"When you change this harness's extensions, call reload with onto set to the worktree, then exercise the change yourself; do not ask the user to reload, and do not fire the changed code path before the reload lands.",
		"After calling reload, end your turn with no further calls; the reload runs when the run ends, and a message starts the next turn.",
		`Reload onto "${installed}" once the change is merged and the install updated, so the session stops running the tree.`,
	];
}
