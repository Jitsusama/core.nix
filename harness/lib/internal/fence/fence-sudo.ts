/**
 * Sudo's road out of the agent fence, on a machine whose image says so.
 *
 * The fence's bubblewrap sets no-new-privileges, so sudo inside it can
 * never become root, whatever sudoers says. A machine made for agents
 * alone may give its worker sudo without a password and mean a fenced
 * session to use it (Joel, 10 December: cloud sessions should have admin
 * access). Its image says so by laying one file, `SUDO_ALLOWED`: a
 * regular file root owns, whose presence is the whole word. Its content
 * is never read, a link at its name is no word, and no variable stands
 * in for it, since a fenced command can set a variable and can't write
 * `/etc`. Where the file isn't, nothing here changes anything.
 *
 * Where it stands, only a lone sudo call goes out: one simple command,
 * `sudo` and then words that are plain or quoted, read here rather than
 * by a shell (`loneSudo`). It runs as the system's own setuid sudo, found
 * where only root puts programs and never on `PATH`, with the words
 * quoted again, so nothing in the call runs outside the fence as the
 * session's own account and no `sudo` a fenced command planted is run.
 * A call that begins with sudo and holds anything more (a pipe, a
 * second command, a redirect, an expansion) is refused before it runs,
 * with the way to say it as one call (`SUDO_ALONE`).
 *
 * Only a session's own bash takes the road (`sessionsSudo`): a strict
 * session never does, nor a language server's fence, nor a command
 * fenced for a caller outside pi. What goes out reaches root, so on such
 * a machine the fence holds nothing from a session that asks for sudo;
 * the census counts each session it sees there (`fence-census.ts`).
 */

import { lstatSync, type Stats } from "node:fs";
import type { Sandbox } from "../sandbox/sandbox.ts";
import { quoted } from "../sandbox/sandbox-shell.ts";
import { systemProgram } from "../sandbox/system-program.ts";

/** The file a machine's image lays to let a fenced session's sudo out. */
export const SUDO_ALLOWED = "/etc/pi-fence/sudo-allowed";

/** Root, the only owner whose file is the image's word. */
const ROOT = 0;

/** Where a system keeps its setuid programs, sudo among them. */
const SETUID_FOLDERS = ["/run/wrappers/bin"] as const;

/** What is at a path, itself and not where a link there leads, if anything. */
export type Lstat = (path: string) => Pick<Stats, "uid" | "isFile"> | undefined;

const lstat: Lstat = (path) => lstatSync(path, { throwIfNoEntry: false });

/**
 * Whether this machine's image lets a fenced session's sudo out: a
 * regular file root owns stands at `SUDO_ALLOWED`. A link there, a
 * folder, another account's file or one that can't be looked at is no
 * word, and its content is never read.
 */
export function sudoAllowed(look: Lstat = lstat): boolean {
	try {
		const found = look(SUDO_ALLOWED);
		return found?.isFile() === true && found.uid === ROOT;
	} catch {
		// A folder above it this account can't look in: no word was read.
		return false;
	}
}

/** The road a session's lone sudo call takes out of the fence. */
export interface SudoRoad {
	/** Whether the machine's image allows it, asked as each command starts. */
	allowed(): boolean;
	/** The system's setuid sudo, by a path only root can change, if it has one. */
	program(): string | undefined;
}

/** The road as a machine has it: its image's file and its own sudo. */
const MACHINES_SUDO: SudoRoad = {
	allowed: () => sudoAllowed(),
	program: () => systemProgram("sudo", SETUID_FOLDERS),
};

/**
 * `sandbox` as a session's own bash holds it: the agent fence with
 * sudo's road, and any other sandbox as it was. A strict session's has
 * no such road to take, and a language server's fence is given none.
 */
export function sessionsSudo<S extends Sandbox>(
	sandbox: S,
	road: SudoRoad = MACHINES_SUDO,
): S {
	return sandbox.kind === "fence" && sandbox.served !== true
		? { ...sandbox, sudo: road }
		: sandbox;
}

/** Whether a command's first word is sudo, whatever follows it. */
const BEGINS_WITH_SUDO = /^sudo(?![^\s])/;

/** The characters a plain word is made of: none means anything to a shell. */
const PLAIN = /[A-Za-z0-9._/@:=+^%,-]/;

/** What a shell would expand between double quotes. */
const EXPANDS = /[$`\\]/;

/**
 * The words after `sudo` in a command that is a lone sudo call, or
 * nothing for any other: one line, `sudo` first, then words of plain
 * characters, single-quoted text, or double-quoted text that holds
 * nothing a shell expands. An operator, a redirect, a glob, a tilde, a
 * comment, a backslash or a second line makes it more than one call or
 * a word whose meaning a shell decides, so it is none.
 */
export function loneSudo(command: string): string[] | undefined {
	const text = command.trim();
	if (!BEGINS_WITH_SUDO.test(text)) return undefined;
	const words: string[] = [];
	let word: string | undefined;
	for (let at = 0; at < text.length; at++) {
		const char = text.charAt(at);
		if (char === " " || char === "\t") {
			if (word !== undefined) words.push(word);
			word = undefined;
		} else if (char === "'" || char === '"') {
			const end = text.indexOf(char, at + 1);
			if (end === -1) return undefined;
			const held = text.slice(at + 1, end);
			if (char === '"' && EXPANDS.test(held)) return undefined;
			word = (word ?? "") + held;
			at = end;
		} else if (PLAIN.test(char)) {
			word = (word ?? "") + char;
		} else {
			return undefined;
		}
	}
	if (word !== undefined) words.push(word);
	// A first word quoted into `sudo` isn't the word the road is told by.
	return words[0] === "sudo" ? words.slice(1) : undefined;
}

/**
 * What a call that begins with sudo and isn't a lone call is told, where
 * the machine's image lets sudo out of the fence.
 */
export const SUDO_ALONE =
	"This machine lets a sudo call out of the agent fence only when it is alone: `sudo` and its words, plain or quoted, with no pipe, redirect, second command, expansion, glob or second line, since whatever else the call held would run outside the fence too. Inside the fence sudo can't become root. Say the whole of it to sudo as one call, `sudo sh -c '...'` with the rest inside the single quotes, or write the steps to a script under $TMPDIR and run `sudo bash <script>`.";

/**
 * How a command that begins with sudo runs where `road` lets it out:
 * the shell text that runs a lone call outside the fence, as the
 * system's own sudo with the call's words quoted again, or why a call
 * holding more is refused. Nothing for any other command, and nothing
 * where there is no road, the image doesn't allow it or the system has
 * no sudo only root can change: the command then runs fenced, as it
 * always did.
 */
export function sudoOutside(
	command: string,
	road: SudoRoad | undefined,
): { readonly text: string } | { readonly refused: string } | undefined {
	if (road === undefined || !BEGINS_WITH_SUDO.test(command.trim())) {
		return undefined;
	}
	if (!road.allowed()) return undefined;
	const program = road.program();
	if (program === undefined) return undefined;
	const words = loneSudo(command);
	return words === undefined
		? { refused: SUDO_ALONE }
		: { text: [program, ...words].map(quoted).join(" ") };
}

/** What a fenced session's guidelines say of sudo where the image lets it out. */
export const SUDO_SAID =
	"On this machine a `sudo ...` call on its own, its words plain or quoted with nothing chained, piped, redirected or expanded, runs outside the fence, as root; say more to it as `sudo sh -c '...'`.";
