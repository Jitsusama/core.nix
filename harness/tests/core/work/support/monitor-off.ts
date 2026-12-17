/**
 * Whether git's words turn its file monitor off, and an exec that notes
 * each read of a tree's index asked with the monitor left on. Where a
 * repository sets the monitor on, such a read starts a daemon a tree,
 * which never exits.
 */

import type { Exec } from "../../../../lib/core/exec/index.ts";

/** The git commands a sweep runs that read a tree's whole index. */
const READS_INDEX: ReadonlySet<string> = new Set(["status", "ls-files", "add"]);

/** Where git's own command stands in `args`, past the options before it. */
function commandAt(args: readonly string[]): number {
	for (let at = 0; at < args.length; at++) {
		const arg = args[at] ?? "";
		if (arg === "-C" || arg === "-c" || arg === "--config-env") at += 1;
		else if (!arg.startsWith("-")) return at;
	}
	return args.length;
}

/**
 * Whether `args` turn the daemon off with a `-c` given before git's
 * command: the last `core.fsmonitor` set there, since git takes the
 * last, its name in any case, as git reads names; a bare
 * `-c core.fsmonitor`, which git reads as true; and any `--config-env`
 * of it, whose value no args say, as on. Only a plain false is off, so a
 * value git also reads as false fails as on, never the other way.
 * GIT_CONFIG_PARAMETERS and the repository's own config are out of an
 * args check's reach.
 */
export function turnsTheDaemonOff(args: readonly string[]): boolean {
	const before = args.slice(0, commandAt(args));
	const values: string[] = [];
	for (const [at, arg] of before.entries()) {
		const flag = before[at - 1];
		const inline = /^--config-env=(.*)$/.exec(arg)?.[1];
		const setting =
			flag === "-c" ? arg : flag === "--config-env" ? arg : inline;
		if (setting === undefined) continue;
		const equals = setting.indexOf("=");
		const name = equals === -1 ? setting : setting.slice(0, equals);
		if (name.toLowerCase() !== "core.fsmonitor") continue;
		const fromArgs = flag === "-c" && equals !== -1;
		values.push(fromArgs ? setting.slice(equals + 1).toLowerCase() : "on");
	}
	return values.at(-1) === "false";
}

/**
 * `exec`, noting each git command through it that reads a tree's index:
 * `read` holds each one's command and tree, and `leftOn` the words of
 * those that left the monitor as the repository sets it.
 */
export function monitorWatch(exec: Exec) {
	const read: { command: string; tree: string }[] = [];
	const leftOn: string[] = [];
	const watched: Exec = (command, args) => {
		const said = args[commandAt(args)] ?? "";
		if (command === "git" && READS_INDEX.has(said)) {
			read.push({ command: said, tree: args[args.indexOf("-C") + 1] ?? "" });
			if (!turnsTheDaemonOff(args)) leftOn.push(args.join(" "));
		}
		return exec(command, args);
	};
	return { read, leftOn, watched };
}
