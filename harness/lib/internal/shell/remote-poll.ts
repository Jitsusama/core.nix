/**
 * A loop that polls a remote, which a sense watches in its place.
 *
 * On 17 December 2026 five background loops on the cloud machines
 * ran `git fetch` or `git ls-remote` of one repository's main every 20
 * to 120 s until a pull request landed, and the day's logs held the
 * same from six more cells. Each round costs its machine a git and the
 * host a call, and the cell hears nothing between rounds, where a
 * sense (mesh_sense, or `mycelium sensed --wait` in a script) is told
 * the moment the node's receptor sees the move.
 *
 * A poll is read as a loop that holds both a wait and a read of a
 * remote. What is no poll is left alone: a fetch with no loop, a loop
 * that waits on a file or a process, a retry of a fetch that failed
 * (the fetch alone decides when the loop ends), a fetch of each thing
 * a list names, a fetch from a folder on disk, a read of nothing but
 * refs no sense watches (a sense watches a branch or a pull request,
 * so a ref outside `refs/heads` and `refs/pull` has none to be sent
 * to), and a fetch the loop
 * reaches only past a test of its own: after `||`, after a test in
 * brackets, or in the body of an `if`. That last was read as a poll
 * until the day the guard reached a cloud machine, when a cell's loop
 * that read a file on its own machine each minute, and fetched only
 * where the file named a commit its checkout lacked, was refused.
 *
 * Nor is a read whose own loop waits on a sense, with `mycelium sensed
 * --wait`: that loop took the road the refusal names, and its sleep is
 * the pause it takes where the wait itself failed. Three times that
 * same day one cell's watch of main was refused for such a pause,
 * though each round waited on a sense and fetched only once it moved.
 * Whether the loop reads what the sense printed before it fetches is
 * not judged, so one that fetches when the time passes too goes ahead.
 *
 * The command is read with its heredocs and quoted data taken out, as
 * the other shell habits read it, with two things kept that they drop:
 * a command substitution inside double quotes, where a loop's test
 * most often reads the remote, and the words handed to a shell of its
 * own with `-c`, which is how a loop is given to nohup or a service.
 */

import { stripHeredocBodies } from "../../shell/index.ts";

/** A quoted string that is a shell's own script: what `sh -c` is given. */
const HANDED_TO_A_SHELL =
	/(?:^|[\s;&|(])(?:ba|da|z)?sh(?:\s+-[A-Za-z]+)*\s+-[A-Za-z]*c\s+$/;

/** How much of what was read is looked back over for a shell's `-c`. */
const LOOKED_BACK = 48;

/** Where a scan of quoted or bracketed text stopped, and what it ran. */
interface Scanned {
	readonly text: string;
	readonly end: number;
}

/**
 * The text of `command` a shell would run from `from` on: quoted data
 * dropped, and the commands inside a substitution or a `-c` script
 * kept. With `closes` set it stops at the bracket that closes a
 * substitution opened before `from`.
 */
function ranFrom(command: string, from: number, closes: boolean): Scanned {
	let text = "";
	let depth = 0;
	let wordStart = true;
	let at = from;
	while (at < command.length) {
		const ch = command.charAt(at);
		if (ch === "\\") {
			text += command.slice(at, at + 2);
			at += 2;
			wordStart = false;
			continue;
		}
		if (ch === "'" || ch === '"') {
			const script = HANDED_TO_A_SHELL.test(text.slice(-LOOKED_BACK));
			const quoted = ch === "'" ? single(command, at) : double(command, at);
			text += script ? `\n${ranFrom(quoted.raw, 0, false).text}\n` : quoted.ran;
			at = quoted.end;
			wordStart = false;
			continue;
		}
		if (ch === "`") {
			const close = command.indexOf("`", at + 1);
			const end = close === -1 ? command.length : close;
			text += ` \`${ranFrom(command.slice(at + 1, end), 0, false).text}\` `;
			at = end + 1;
			wordStart = false;
			continue;
		}
		if (ch === "#" && wordStart) {
			const line = command.indexOf("\n", at);
			at = line === -1 ? command.length : line;
			continue;
		}
		if (ch === "(") depth += 1;
		if (ch === ")") {
			if (depth === 0 && closes) return { text, end: at + 1 };
			depth = Math.max(0, depth - 1);
		}
		text += ch;
		wordStart = /[\s;&|()]/.test(ch);
		at += 1;
	}
	return { text, end: command.length };
}

/** A quoted string: what it holds, what of it runs, and where it ends. */
interface Quoted {
	readonly raw: string;
	readonly ran: string;
	readonly end: number;
}

/** A single-quoted string opening at `open`: data, and nothing run. */
function single(command: string, open: number): Quoted {
	const close = command.indexOf("'", open + 1);
	const end = close === -1 ? command.length : close;
	return { raw: command.slice(open + 1, end), ran: "''", end: end + 1 };
}

/**
 * A double-quoted string opening at `open`: its data is dropped and
 * each command substitution inside it kept, since the shell runs it.
 */
function double(command: string, open: number): Quoted {
	let raw = "";
	let ran = "";
	let at = open + 1;
	while (at < command.length) {
		const ch = command.charAt(at);
		if (ch === '"') break;
		if (ch === "\\") {
			raw += command.charAt(at + 1);
			at += 2;
			continue;
		}
		if (ch === "$" && command.charAt(at + 1) === "(") {
			const inner = ranFrom(command, at + 2, true);
			raw += command.slice(at, inner.end);
			ran += ` $(${inner.text}) `;
			at = inner.end;
			continue;
		}
		raw += ch;
		at += 1;
	}
	return { raw, ran: `"${ran}"`, end: at + 1 };
}

/** A redirect that joins two streams, whose `&` is no command's end. */
const JOINED_STREAMS = /\d*>&\d*-?|&>>?/g;

/** What `command` runs, as one text the patterns below read. */
function ran(command: string): string {
	const text = ranFrom(stripHeredocBodies(command), 0, false).text;
	return text.replace(JOINED_STREAMS, " ");
}

/** A loop's opening word or its `done`, where a command may begin. */
const LOOP_WORD =
	/(?:^|[;&|(){}\n`]|\b(?:do|then|else)\b)\s*(while|until|for|done)\b/g;

/** The loops of `text` that stand in no other loop, each whole. */
function loops(text: string): string[] {
	const found: string[] = [];
	let depth = 0;
	let start = 0;
	for (const mark of text.matchAll(LOOP_WORD)) {
		const word = mark[1] ?? "";
		const at = mark.index + mark[0].length - word.length;
		if (word !== "done") {
			if (depth === 0) start = at;
			depth += 1;
		} else if (depth > 0) {
			depth -= 1;
			if (depth === 0) found.push(text.slice(start, at + word.length));
		}
	}
	// A loop with no `done` is one the reading lost the end of.
	if (depth > 0) found.push(text.slice(start));
	return found;
}

/**
 * The loop of `loop` that `at` stands in: the innermost that opens
 * before it and has not closed by it, or `loop` whole.
 */
function loopAround(loop: string, at: number): string {
	const open: number[] = [];
	for (const mark of loop.matchAll(LOOP_WORD)) {
		const word = mark[1] ?? "";
		const from = mark.index + mark[0].length - word.length;
		if (word !== "done") {
			open.push(from);
			continue;
		}
		const start = open.pop();
		// Loops close innermost first, so the first to span it is its own.
		if (start !== undefined && start <= at && at < from) {
			return loop.slice(start, from + word.length);
		}
	}
	const unclosed = open.filter((start) => start <= at).pop();
	return unclosed === undefined ? loop : loop.slice(unclosed);
}

/** A wait on a sense: `mycelium sensed` given a time to wait. */
const SENSE_WAIT = /(?<![\w.-])mycelium\s+sensed\b[^;&|\n`]*\s--wait(?=[\s=])/;

/** A wait a loop rests in: a sleep, or a read that gives up after a time. */
const WAIT =
	/(?<![\w./-])(?:sleep\s+\S|read\b[^;&|\n]*\s-[A-Za-z]*t(?=[\s\d]))/;

/** A git command that asks a remote what it holds, and what it is given. */
const REMOTE_READ =
	/(?<![\w.-])git((?:\s+(?:-[Cc]\s*\S+|--[\w-]+(?:=\S+)?))*)\s+(fetch|ls-remote|pull|remote\s+update)\b([^;&|)\n`]*)/g;

/** A place git reads from that is a folder on this machine. */
const ON_DISK = /^(?:\/|\.\.?(?:\/|$)|~|file:\/\/)/;

/** What a `for` loop names each thing of its list. */
const NAMED_EACH = /\bfor\s+([A-Za-z_]\w*)\s+in\b/g;

/** The words before a command that is the whole of a loop's own test. */
const LOOP_TESTS_IT = /(?:\buntil|\bwhile\s+!)\s+(?:timeout\s+\S+\s+)?$/;

/** What follows a command whose own success ends the loop. */
const ITS_SUCCESS_ENDS_IT =
	/^\s*(?:&&\s*|;\s*then\s+)(?:break|exit|return)\b|^\s*[;\n]\s*do\b/;

/** A ref named whole among what git is given, with what it is fetched as. */
const WHOLE_REF = /^\+?(refs\/[^\s:]+)(?::\S*)?$/;

/** A ref a sense can watch, or a pattern that may take one in. */
const SENSED_REF = /^refs\/(?:heads|pull)\/|\*/;

/** Where what git is given ends and a redirect of its output begins. */
const REDIRECT = /^\d*[<>]/;

/**
 * Whether all `asked` of a remote, the words after its name, is refs
 * no sense watches: at least one, each named whole.
 */
function unsensed(asked: readonly string[]): boolean {
	const end = asked.findIndex((word) => REDIRECT.test(word));
	const refs = end === -1 ? asked : asked.slice(0, end);
	return (
		refs.length > 0 &&
		refs.every((word) => {
			const ref = WHOLE_REF.exec(word)?.[1];
			return ref !== undefined && !SENSED_REF.test(ref);
		})
	);
}

/** What stands before a command the shell runs only past a test. */
const PAST_A_TEST = /(?:\|\||\]\s*&&)\s*$/;

/** A word of an `if`, where the shell reads it as one. */
const IF_WORD =
	/(?<=(?:^|[;&|(){}\n`])\s*|\b(?:do|then|else)\s+)(if|then|elif|else|fi)\b/g;

/**
 * Whether the place `before` leads up to lies in the body of an `if`
 * still open there: past its `then` or `else`, not in its test, which
 * runs each round.
 */
function inAnIfsBody(before: string): boolean {
	const open: boolean[] = [];
	for (const [word] of before.matchAll(IF_WORD)) {
		if (word === "if") open.push(false);
		else if (word === "fi") open.pop();
		else if (open.length > 0) open[open.length - 1] = word !== "elif";
	}
	return open.includes(true);
}

/**
 * Whether one read of a remote, found in `loop`, is the loop's poll:
 * not when it reads a folder on disk, something the loop's list names
 * anew each round, nothing but refs no sense watches, is reached only
 * past a test of the loop's own, stands in a loop that waits on a
 * sense, or is retried until it works and nothing more.
 */
function polls(
	loop: string,
	read: RegExpMatchArray,
	each: readonly string[],
): boolean {
	const [whole, before = "", verb = "", given = ""] = read;
	const [place, ...asked] = given
		.split(/\s+/)
		.filter((word) => word && !/^-/.test(word));
	if (place && ON_DISK.test(place)) return false;
	if (unsensed(asked)) return false;
	const said = `${before} ${given}`;
	if (each.some((name) => new RegExp(`\\$\\{?${name}\\b`).test(said))) {
		return false;
	}
	const at = read.index ?? 0;
	const led = loop.slice(0, at);
	if (PAST_A_TEST.test(led) || inAnIfsBody(led)) return false;
	if (SENSE_WAIT.test(loopAround(loop, at))) return false;
	const rest = loop.slice(at + whole.length);
	// A listing asked for its exit code waits for a branch to be there.
	const waitsOnIt = verb === "ls-remote" && /\s--exit-code\b/.test(given);
	const tested = LOOP_TESTS_IT.test(led);
	const retried =
		ITS_SUCCESS_ENDS_IT.test(rest) &&
		(tested || !/^\s*[;\n]\s*do\b/.test(rest));
	return waitsOnIt || !retried;
}

/** Whether `loop` waits beside a read of a remote that it polls. */
function pollsARemote(loop: string): boolean {
	if (!WAIT.test(loop)) return false;
	const each = [...loop.matchAll(NAMED_EACH)].map((named) => named[1] ?? "");
	return [...loop.matchAll(REMOTE_READ)].some((read) =>
		polls(loop, read, each),
	);
}

/**
 * What a loop that polls a remote is told. Both wants were read as
 * taken on a cloud machine and on the person's own on 17 December
 * 2026: a pull request by its host, owner, name and number, and a
 * main branch's head by the repository's word in the machine's table,
 * of which only core's is the same word on both. `mycelium sensed`
 * answers the cell that holds a sense, so it is named for that cell.
 * The cell that leads the mesh's words read it before it was said.
 */
const SENSE_IN_ITS_PLACE =
	"This loop asks a remote again and again, as one waiting for a pull request to land or a branch to move does, and each round costs this machine a fetch and the host a call. A sense watches it without polling: mesh_sense (tool_search loads it) with action want and said `changes/github.com/OWNER/NAME/NUMBER on=state,queue` for a pull request (its queue too, since a queue that refuses or drops it leaves it open), or `refs/core/main on=head` for core's main (another repository's branch may have no word on this machine, and a want for one is then refused at the want: wait on its pull request's state), `refs/core/mycelium/green on=head` for mycelium's green ref, or, for a merge's writer waiting on a machine's node to run it, `machines/NODE/NAME on=revision into=revision revision=TIME..`, TIME the merge commit's committer time as `2026-12-18T07:18:38Z`, then action wait, whose word arrives as a message of its own; the want's answer says whether this machine's node took it. A script that must wait inside one call runs `mycelium sensed --cell ADDRESS --after SEQ --wait SECONDS` in the loop's place: it prints a line once a sense this session's cell holds moves, and nothing when the time passes.";

/**
 * Why a command holding a loop that polls a remote is refused, or
 * nothing. It is asked of the command as it was sent, in the
 * background or not: a loop sent in the session is moved to the
 * background by its sleep or its length, and polls on from there.
 */
export function remotePollRefusal(command: string): string | undefined {
	if (!/\bgit\b/.test(command)) return undefined;
	return loops(ran(command)).some(pollsARemote)
		? SENSE_IN_ITS_PLACE
		: undefined;
}
