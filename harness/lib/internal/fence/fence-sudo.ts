/**
 * Sudo's road out of the agent fence, on a machine whose image says so.
 *
 * The fence's bubblewrap sets no-new-privileges, so sudo inside it can
 * never become root, whatever sudoers says. A machine made for agents
 * alone may give its worker sudo without a password and mean a fenced
 * session to use it (Joel, 10 December: cloud sessions should have admin
 * access). Its image says so by laying one file, `SUDO_ALLOWED`: a
 * regular file root owns, in folders only root can change, whose
 * presence is the whole word. Its content is never read, a link at its
 * name is no word, and no variable stands in for it, since a fenced
 * command can set a variable and can't write `/etc`. Where the file
 * isn't, nothing here changes anything.
 *
 * Where it stands, only a lone sudo call goes out: one simple command,
 * `sudo` and then words that are plain or quoted, read here rather than
 * by a shell (`loneSudo`). It runs as the system's own setuid sudo, found
 * where only root puts programs and never on `PATH`, with the words
 * quoted again, so nothing in the call runs outside the fence as the
 * session's own account and no `sudo` a fenced command planted is run.
 * It is given an environment of its own, the system's `PATH` in it, as
 * the fence's other exemption is (`offload-exemption.ts`): sudo looks
 * the call's program up on `PATH`, and the session's holds folders a
 * fenced command can write. A call that begins with sudo and holds
 * anything more (a pipe, a second command, a redirect, an expansion) is
 * refused before it runs, with the way to say it as one call
 * (`SUDO_ALONE`).
 *
 * A stop reaches it. pi stops a command by killing its shell's group
 * and whatever carries the call's mark, each as the session's account,
 * which may not signal root's program and can't read its environment.
 * So the call runs under a relay in a session of its own (`SUDO_RELAY`),
 * which the kernel tells when the shell above it dies, and which then
 * has root kill its group, sudo and what sudo started. What root's
 * program moved to a session of its own outlives the stop.
 *
 * Only a session's own bash takes the road (`sessionsSudo`): a strict
 * session never does, nor a language server's fence, nor a command
 * fenced for a caller outside pi, nor a fence drawn from a `PI_SANDBOX`
 * that named no sandbox. What goes out reaches root, so on such a
 * machine the fence holds nothing from a session that asks for sudo;
 * the census counts each session it sees there (`fence-census.ts`).
 */

import { lstatSync, type Stats } from "node:fs";
import { posix } from "node:path";
import type { Sandbox } from "../sandbox/sandbox.ts";
import { quoted } from "../sandbox/sandbox-shell.ts";
import { type Look, systemProgram } from "../sandbox/system-program.ts";
import { systemPath } from "./offload-exemption.ts";

/** The file a machine's image lays to let a fenced session's sudo out. */
export const SUDO_ALLOWED = "/etc/pi-fence/sudo-allowed";

/** Root, the only owner whose file is the image's word. */
const ROOT = 0;

/** The bits that let an account other than a folder's owner write in it. */
const OTHERS_WRITE = 0o022;

/** Where a system keeps its setuid programs, sudo among them. */
const SETUID_FOLDERS = ["/run/wrappers/bin"] as const;

/** What is at a path, itself and not where a link there leads, if anything. */
export type Lstat = (
	path: string,
) => Pick<Stats, "uid" | "mode" | "isFile" | "isDirectory"> | undefined;

const lstat: Lstat = (path) => lstatSync(path, { throwIfNoEntry: false });

/** Each folder above `path`, from the root down. */
function foldersAbove(path: string): string[] {
	const parts = path.split("/").filter(Boolean).slice(0, -1);
	return ["/", ...parts.map((_, at) => `/${parts.slice(0, at + 1).join("/")}`)];
}

/**
 * Whether this machine's image lets a fenced session's sudo out: a
 * regular file root owns stands at `at`, each folder above it a real
 * folder root owns that no other account can write in, so nobody else
 * could have moved the file there. A link at any step, another
 * account's file or one that can't be looked at is no word, and its
 * content is never read.
 */
export function sudoAllowed(
	look: Lstat = lstat,
	at: string = SUDO_ALLOWED,
): boolean {
	try {
		for (const folder of foldersAbove(at)) {
			const above = look(folder);
			const rootsAlone =
				above?.isDirectory() === true &&
				above.uid === ROOT &&
				(above.mode & OTHERS_WRITE) === 0;
			if (!rootsAlone) return false;
		}
		const found = look(at);
		return found?.isFile() === true && found.uid === ROOT;
	} catch {
		// A folder above it this account can't look in: no word was read.
		return false;
	}
}

/** The programs the road runs, each by a path only root can change. */
export interface SudoPrograms {
	/** The system's setuid sudo. */
	readonly sudo: string;
	/** What gives the call an environment of its own. */
	readonly env: string;
	/** What puts the relay in a session of its own, out of a stop's reach. */
	readonly setsid: string;
	/** What has the kernel tell the relay when the shell above it dies. */
	readonly setpriv: string;
	/** The shell the relay runs in, and root's kill at a stop. */
	readonly bash: string;
}

/** The road a session's lone sudo call takes out of the fence. */
export interface SudoRoad {
	/** Whether the machine's image allows it, asked as each command starts. */
	allowed(): boolean;
	/** The road's programs, when the system has every one of them. */
	programs(): SudoPrograms | undefined;
}

/**
 * The road as a machine has it: its image's file, its setuid sudo and
 * the system's own programs, none of them looked for on `PATH`.
 */
export function machinesSudo(look?: Look): SudoRoad {
	return {
		allowed: () => sudoAllowed(),
		programs() {
			const sudo = systemProgram("sudo", SETUID_FOLDERS, look);
			const env = systemProgram("env", undefined, look);
			const setsid = systemProgram("setsid", undefined, look);
			const setpriv = systemProgram("setpriv", undefined, look);
			const bash = systemProgram("bash", undefined, look);
			return sudo && env && setsid && setpriv && bash
				? { sudo, env, setsid, setpriv, bash }
				: undefined;
		},
	};
}

const MACHINES_SUDO = machinesSudo();

/**
 * Whether `road` stands: the image allows it and the system has its
 * programs. What a session is told and what the census counts ask this,
 * so neither speaks of a road no call can take.
 */
export function sudoStands(road: SudoRoad = MACHINES_SUDO): boolean {
	return road.allowed() && road.programs() !== undefined;
}

/**
 * `sandbox` as a session's own bash holds it: the agent fence with
 * sudo's road, and any other sandbox as it was. A strict session's has
 * no such road to take, a language server's fence is given none, and
 * neither is a fence drawn from a `PI_SANDBOX` that named no sandbox,
 * which may be a strict session mistyped.
 */
export function sessionsSudo<S extends Sandbox>(
	sandbox: S,
	road: SudoRoad = MACHINES_SUDO,
): S {
	return sandbox.kind === "fence" &&
		sandbox.served !== true &&
		sandbox.note === undefined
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
 * nothing for any other: `sudo` first, then words of plain characters,
 * single-quoted text, double-quoted text that holds nothing a shell
 * expands, or a backslash and the one character it keeps as it is. A
 * line's end is taken only inside quotes. An operator, a redirect, a
 * glob, a tilde, a comment or a second line makes it more than one
 * call or a word whose meaning a shell decides, so it is none.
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
		} else if (char === "\\") {
			// Outside quotes a shell keeps the next character as it is, but
			// joins the next line where that character ends this one.
			const kept = text.charAt(at + 1);
			if (kept === "" || kept === "\n") return undefined;
			word = (word ?? "") + kept;
			at += 1;
		} else if (PLAIN.test(char)) {
			word = (word ?? "") + char;
		} else {
			return undefined;
		}
	}
	if (word !== undefined) words.push(word);
	// The first is `sudo` itself, as the pattern above read it.
	return words.slice(1);
}

/**
 * What a call that begins with sudo and isn't a lone call is told, where
 * the machine's image lets sudo out of the fence: short, and ending on
 * the way, since a session reads it in the middle of its work. Why only
 * a lone call goes out is said once, at the top of this file.
 */
export const SUDO_ALONE =
	"Only a `sudo` call on its own runs outside the fence here: no pipe, redirect, second command, expansion or second line. Say the whole of it as `sudo sh -c '...'`, or write a script and run `sudo bash` on its path, written out in full.";

/** The line the relay's text opens with, which the census tells it by. */
export const SUDO_RELAY_MARK = "# sudo's relay out of the agent fence";

/**
 * The relay a call runs under: bash, then sudo, then the call's words.
 * It starts sudo and waits for it, so its end is the call's. The kernel
 * sends it TERM when the shell above it dies, as at a stop, and it then
 * has root kill its own group, which holds sudo and what sudo started,
 * itself too. Where root won't run that, it tells sudo to end, which
 * sudo passes on to its command.
 */
const SUDO_RELAY = [
	SUDO_RELAY_MARK,
	"bash=$1 sudo=$2; shift",
	"stop() {",
	"\ttrap '' TERM",
	'\t"$sudo" -n "$bash" -c \'kill -KILL -- "-$1"\' _ "$$" 2>/dev/null ||',
	'\t\tkill -TERM "$call" 2>/dev/null',
	'\twait "$call" 2>/dev/null',
	"\texit 137",
	"}",
	"trap stop TERM",
	'"$@" <&0 & call=$!',
	'wait "$call"',
].join("\n");

/** The variables of the session's own that a call keeps, where they are set. */
const KEPT = ["TERM", "LANG", "TZ"] as const;

/** Where a session's sudo call is asked from. */
export interface SudoPlace {
	readonly home: string;
	readonly env: NodeJS.ProcessEnv;
}

/**
 * How a command that begins with sudo runs where `road` lets it out:
 * the shell text that runs a lone call outside the fence, as the
 * system's own sudo with the call's words quoted again, under the relay
 * and in an environment of its own, or why a call holding more is
 * refused. Nothing for any other command, and nothing where there is no
 * road, the image doesn't allow it or the system lacks one of the
 * road's programs: the command then runs fenced, as it always did.
 */
export function sudoOutside(
	command: string,
	road: SudoRoad | undefined,
	place: SudoPlace,
): { readonly text: string } | { readonly refused: string } | undefined {
	if (road === undefined || !BEGINS_WITH_SUDO.test(command.trim())) {
		return undefined;
	}
	if (!road.allowed()) return undefined;
	const programs = road.programs();
	if (programs === undefined) return undefined;
	const words = loneSudo(command);
	if (words === undefined) return { refused: SUDO_ALONE };
	const user = place.env.USER;
	const environment = [
		`HOME=${place.home}`,
		`PATH=${systemPath(user)}`,
		...(user ? [`USER=${user}`, `LOGNAME=${user}`] : []),
		...KEPT.flatMap((name) => {
			const value = place.env[name];
			return value ? [`${name}=${value}`] : [];
		}),
	];
	const { sudo, env, setsid, setpriv, bash } = programs;
	// Named env, since the system's may be coreutils' one binary for every
	// program, which acts by the name it is started with. A new session
	// before the kernel is asked for the signal, since setsid may fork to
	// make one and a fork is told of no death but its own parent's.
	return {
		text: [
			"exec -a env",
			quoted(env),
			"-i",
			...environment.map(quoted),
			quoted(setsid),
			"--wait",
			quoted(setpriv),
			"--pdeathsig TERM",
			quoted(bash),
			"-c",
			quoted(SUDO_RELAY),
			"_",
			quoted(bash),
			quoted(sudo),
			...words.map(quoted),
		].join(" "),
	};
}

/**
 * Whether `process` is the relay a road call runs under, by the words
 * it was started with: a shell running the relay's text.
 */
export function sudoRelay(argv: readonly string[]): boolean {
	return (
		posix.basename(argv[0] ?? "") === "bash" &&
		argv[1] === "-c" &&
		argv[2]?.startsWith(SUDO_RELAY_MARK) === true
	);
}

/** What a fenced session's guidelines say of sudo where the image lets it out. */
export const SUDO_SAID =
	"On this machine a `sudo ...` call on its own, its words plain or quoted with nothing chained, piped, redirected or expanded, runs outside the fence, as root, since inside the fence sudo can't become root. A call holding more is refused, since the rest would run outside the fence too; say more to it as `sudo sh -c '...'`. A stop or a time limit ends it, though not what it moved to a session of its own.";
