/**
 * A command as the reader in `cloud-shell.ts` hands it over, and what
 * it hands on: the program a word names, where a command's own program
 * stands past the words that run it, the shells a script may be fed
 * to, and the scripts a command's words hand to another shell.
 */

import { type ReadBudget, spend } from "./cloud-read-budget.ts";
import { type HeredocNaming, RUNNERS } from "./cloud-shell-ends.ts";

/** One word of a command, as the shell would hand it over. */
export interface ShellWord {
	readonly text: string;
	/** Whether any part of it was quoted, so it can't name a program. */
	readonly quoted: boolean;
}

/** One simple command: its words, and whether a pipe feeds it. */
export interface ShellCommand {
	readonly words: readonly ShellWord[];
	readonly piped: boolean;
}

/** The words one shell takes for a descriptor and another hands on. */
const EITHER = new WeakSet<ShellWord>();

/**
 * A command's word of `text`, marked where it is one in `either`
 * shell alone ({@link eitherWay}).
 */
export function wordOf(
	text: string,
	quoted: boolean,
	either: boolean,
): ShellWord {
	const word = { text, quoted };
	if (either) EITHER.add(word);
	return word;
}

/** How many such words of one command are each read both ways apart. */
const MOST_APART = 4;

/**
 * The command of `words` as each shell runs it, none where it has
 * no word: whole, and where some shell takes a word of it for the
 * descriptor a redirection moves, once more for every choice of
 * such words gone that leaves a word, since one shell takes the
 * `12` of `12>log` and hands `{fd}` on and another does neither.
 * Past {@link MOST_APART} of them a command is read by their kind
 * alone: every number one way and every name in braces one way.
 * The whole one keeps `words` itself, which a heredoc names its
 * command by.
 */
export function eitherWay(words: ShellWord[], piped: boolean): ShellCommand[] {
	if (words.length === 0) return [];
	const marked = words.filter((word) => EITHER.has(word));
	const number = (word: ShellWord) => /^\d+$/.test(word.text);
	const kinds = [marked.filter(number), marked.filter((w) => !number(w))];
	const apart = marked.length <= MOST_APART;
	const sets = (apart ? marked.map((word) => [word]) : kinds).filter(
		(set) => set.length > 0,
	);
	const ways: ShellCommand[] = [{ words, piped }];
	for (let way = 1; way < 2 ** sets.length; way += 1) {
		const chosen = (_: ShellWord[], nth: number) =>
			Math.floor(way / 2 ** nth) % 2 === 1;
		const gone = sets.filter(chosen).flat();
		const left = words.filter((word) => !gone.includes(word));
		if (left.length > 0) ways.push({ words: left, piped });
	}
	return ways;
}

/** A heredoc waiting for its body, which starts at the next line. */
export interface Heredoc extends HeredocNaming {
	/** The command the heredoc feeds, filled in as it is read. */
	readonly owner: ShellWord[];
}

/** Shells whose `-c` string, heredoc or here-string is a script. */
const SHELLS = new Set(["bash", "sh", "zsh", "dash", "ksh", "fish"]);

/** A command's word in command position, by its last path part. */
export function programName(word: string): string {
	return word.slice(word.lastIndexOf("/") + 1);
}

/** No flag: what a wrapper holds that takes no word after any of its own. */
export const NONE: ReadonlySet<string> = new Set();

/** Words of the shell's own that stand before the command they run. */
const KEYWORDS = new Set([
	"if",
	"then",
	"elif",
	"else",
	"do",
	"while",
	"until",
	"!",
	"{",
]);

/**
 * Words a compound command opens with. Past `coproc`, the word before
 * an unquoted one of these is the coproc's name and runs nothing, as
 * `gen` in `coproc gen { bash deploy.sh; }`; before any other word it
 * is the program `coproc` runs (measured on bash 5.3). A bracket is
 * not among them, since a command's words end at one.
 */
const OPENERS = new Set([
	"{",
	"if",
	"while",
	"until",
	"for",
	"case",
	"select",
	"[[",
]);

/** The flags `listed`, a blank between them, that each hold the next word. */
const holding = (listed: string): ReadonlySet<string> =>
	new Set(listed.split(" "));

/**
 * Words a command starts with that run the rest of it, each with its
 * flags that hold the next word, as `sudo -u NAME`. A flag or a
 * number is passed without being named here, and a flag written with
 * its value in one word, as `--unit=job`, is a flag.
 */
const WRAPPERS = new Map<string, ReadonlySet<string>>([
	["sudo", holding("-u -g -h -p -D -R -U --user")],
	["doas", holding("-u")],
	["env", holding("-u -C --unset --chdir")],
	["timeout", holding("-s --signal")],
	["stdbuf", holding("-i -o -e")],
	["time", NONE],
	["nice", NONE],
	["ionice", NONE],
	["nohup", NONE],
	["exec", NONE],
	["command", NONE],
	["builtin", NONE],
	["setsid", NONE],
	["taskset", NONE],
	["chroot", holding("--userspec --groups")],
	["chrt", holding("-T -P -D --sched-runtime --sched-period --sched-deadline")],
	["flock", holding("-w --wait --timeout -E --conflict-exit-code")],
	["nsenter", holding("-t --target -S --setuid -G --setgid")],
	["watch", holding("-n --interval -q --equexit -s --shotsleep")],
	[
		"runuser",
		holding(
			"-u --user -g --group -G --supp-group -s --shell -w --whitelist-environment",
		),
	],
	[
		"xargs",
		holding(
			"-I -J -d -a -E -n -L -P -s --arg-file --delimiter --eof --max-args --max-lines --max-procs --max-chars --process-slot-var",
		),
	],
	[
		"strace",
		holding(
			"-e -o -p -s -u -E -a -b -I -O -P -S -U -X --trace --output --attach --string-limit --user --env",
		),
	],
	[
		"unshare",
		holding(
			"-S -G -R -w --setuid --setgid --root --wd --map-user --map-group --map-users --map-groups --propagation --setgroups --monotonic --boottime --load-interp",
		),
	],
	[
		"systemd-run",
		holding(
			"-u --unit -p --property --description --slice -E --setenv --uid --gid --nice --working-directory -M --machine -H --host --service-type --on-active --on-boot --on-startup --on-unit-active --on-unit-inactive --on-calendar --timer-property --path-property --socket-property --json",
		),
	],
	[
		"parallel",
		holding(
			"-j --jobs -N -n --max-args -L --max-lines -S --sshlogin -a --arg-file -I -P --max-procs --results --joblog --delay --timeout --colsep --tagstring --retries --halt --wd --workdir --tmpdir --env --load --memfree",
		),
	],
]);

/**
 * The wrappers taken for the program they name by any path, as
 * `/usr/bin/env` and `./sudo` are. Any other may be a file of its name
 * where it is written by a path, and a `cd` past one moves that
 * program and not the shell, unless the one passed is `builtin`.
 */
const ANYWHERE = new Set(
	"sudo doas env timeout stdbuf time nice ionice nohup exec command setsid".split(
		" ",
	),
);

/**
 * How many words of its own, flags aside, a wrapper takes before the
 * command it runs: `flock FILE`, `taskset MASK`, `chroot FOLDER` and
 * `chrt PRIORITY`, whatever the word is.
 */
const TAKES = new Map([
	["flock", 1],
	["taskset", 1],
	["chroot", 1],
	["chrt", 1],
]);

/** The words past which `find` runs what follows, to a `;` or a `{} +`. */
const FIND_RUNS = new Set(["-exec", "-execdir", "-ok", "-okdir"]);

/**
 * Where a command's own program stands: past the shell's keywords,
 * each `NAME=value`, and a wrapper with its flags, its numbers and its
 * own `NAME=value`, as in `sudo -E env TZ=UTC timeout 30 ./deploy.sh`
 * and `then bash deploy.sh`, and past the name a function is given
 * where its body stands on the same line. A `coproc` is passed as a
 * keyword is, and its name with it where it has one ({@link OPENERS}).
 * Bash's own `time` stands before a keyword too, so `time { ...; }`
 * starts past both. Where the program is a `find` that runs commands,
 * it is the first of those that is found ({@link ranByFind}). The
 * shell runs the word there as a program however it is quoted.
 * `passed` takes where each word stands that is passed as a wrapper
 * or such a `find` and isn't one taken for it {@link ANYWHERE}.
 */
export function startsAt(
	words: readonly ShellWord[],
	passed?: number[],
): number {
	const at = standsAt(words, 0, passed);
	const [first] = execsFrom(words, at);
	if (first === undefined) return at;
	passed?.push(at);
	return standsAt(words, first[0]);
}

/**
 * Where the program of the command that starts at `from` stands, and
 * in `passed` each wrapper before it that {@link startsAt} keeps.
 */
function standsAt(
	words: readonly ShellWord[],
	from: number,
	passed?: number[],
): number {
	let at = pastKeywords(words, from);
	if (words[at]?.text === "time") {
		let past = at + 1;
		while (/^(-p|--)$/.test(words[past]?.text ?? "")) past += 1;
		const led = pastKeywords(words, past);
		if (led > past) at = led;
	}
	let holds: ReadonlySet<string> | undefined;
	let takes = 0;
	while (at < words.length) {
		const text = words[at]?.text ?? "";
		const name = programName(text);
		const wrapper = WRAPPERS.get(name);
		if (/^[A-Za-z_]\w*=/.test(text)) at += 1;
		else if (wrapper !== undefined) {
			holds = wrapper;
			takes = TAKES.get(name) ?? 0;
			if (!ANYWHERE.has(name)) passed?.push(at);
			at += 1;
		} else if (holds === undefined) break;
		else if (holds.has(text)) at += 2;
		else if (text.startsWith("-")) at += 1;
		else if (takes > 0) {
			takes -= 1;
			at += 1;
		} else if (/^\d+(\.\d+)?[smhd]?$/.test(text)) at += 1;
		else break;
	}
	return at;
}

/** Where the words past the shell's keywords start, from `from` on. */
function pastKeywords(words: readonly ShellWord[], from: number): number {
	let at = from;
	for (;;) {
		const text = words[at]?.text ?? "";
		if (text === "function") at += 2;
		else if (text === "coproc") at += named(words, at + 1) ? 2 : 1;
		else if (KEYWORDS.has(text)) at += 1;
		else return at;
	}
}

/**
 * The commands a `find` runs, where the program of `words` is one:
 * the words of each, from past an `-exec` or its like to its end.
 * None where it is another program or runs nothing.
 */
export function ranByFind(words: readonly ShellWord[]): ShellWord[][] {
	return execsFrom(words, standsAt(words, 0)).map(([from, to]) =>
		words.slice(from, to),
	);
}

/**
 * Where each command starts and ends that a `find` standing at `at`
 * runs: at the word past an `-exec`, and at the `;` or the `+` after
 * braces that ends it, or the last word where neither does.
 */
function execsFrom(
	words: readonly ShellWord[],
	at: number,
): [from: number, to: number][] {
	if (programName(words[at]?.text ?? "") !== "find") return [];
	const found: [number, number][] = [];
	for (let from = at + 1; from < words.length; from += 1) {
		if (!FIND_RUNS.has(words[from]?.text ?? "")) continue;
		let to = from + 1;
		while (to < words.length && !endsExec(words, to)) to += 1;
		found.push([from + 1, to]);
		from = to;
	}
	return found;
}

/** Whether the word at `at` ends what a `find` runs: a `;`, or a `+` after braces. */
function endsExec(words: readonly ShellWord[], at: number): boolean {
	const text = words[at]?.text;
	return text === ";" || (text === "+" && words[at - 1]?.text === "{}");
}

/**
 * Whether the word at `at`, the one past a `coproc`, is the name it is
 * given: it opens no compound command itself and the word after it does.
 */
function named(words: readonly ShellWord[], at: number): boolean {
	return !opens(words[at]) && opens(words[at + 1]);
}

/** Whether `word` opens a compound command, as only an unquoted one does. */
function opens(word: ShellWord | undefined): boolean {
	return word !== undefined && !word.quoted && OPENERS.has(word.text);
}

/** Whether a heredoc's command is a shell, which runs its body. */
export function feedsAShell(owner: readonly ShellWord[]): boolean {
	return owner.some((w) => !w.quoted && SHELLS.has(programName(w.text)));
}

/**
 * Whether a command runs what a file among its words holds, as a
 * shell does, and `source` or `.`: a `<( )` there writes its script.
 */
export function runsItsFile(words: readonly ShellWord[]): boolean {
	const runs = (w: ShellWord) => !w.quoted && /^(source|\.)$/.test(w.text);
	return feedsAShell(words) || words.some(runs);
}

/**
 * The scripts a command hands to another shell: a shell's `-c` string,
 * `eval`'s words, and a runner's quoted word, as `watch 'gcloud ...'`.
 * Each is read as a script, and so is the string `env -S` splits into
 * a command's words and runs, though no shell reads that one.
 */
export function scriptsWithin(
	command: ShellCommand,
	budget: ReadBudget | undefined,
	handed: (script: string) => readonly ShellCommand[],
	asMain = false,
): ShellCommand[] {
	const found: ShellCommand[] = [];
	// One at a time: a script may hold more commands than a call takes
	// as arguments.
	const read = (script: string) => {
		for (const within of handed(script)) found.push(within);
	};
	const words = command.words;
	let runner = false;
	// Whether nothing but the shell's own words stands before a word,
	// so the word is the command's own: kept as the words go by, so no
	// word is looked at twice.
	let leads = true;
	for (const [at, word] of words.entries()) {
		const name = word.quoted ? "" : programName(word.text);
		// Each of these looks through the words after it.
		const looks = name === "gcloud" || name === "eval" || name === "env";
		if (SHELLS.has(name) || looks) spend(budget, words.length);
		if (name === "env") {
			const code = splitByEnv(words.slice(at + 1));
			if (code) read(code);
		}
		if (SHELLS.has(name)) {
			const flag = words
				.slice(at + 1)
				.findIndex((w) => /^-\w*c\w*$/.test(w.text));
			const code = flag < 0 ? undefined : words[at + 1 + flag + 1];
			if (code) read(code.text);
		}
		// `gcloud compute ssh --command '...'` hands its quoted word to the
		// `ssh` runner below; only the joined `--command=...` needs reading
		// here, since its script follows the flag in one word.
		if (name === "gcloud") {
			for (const flag of words.slice(at + 1)) {
				const code = /^--command=([\s\S]+)$/.exec(flag.text)?.[1];
				if (code) read(code);
			}
		}
		if (name === "eval") {
			read(
				words
					.slice(at + 1)
					.map((w) => w.text)
					.join(" "),
			);
		}
		// `trap 'script' EXIT` runs its first word when the signal comes.
		if (name === "trap" && !asMain && leads) {
			const code = words.slice(at + 1).find((w) => w.text !== "--");
			if (code && !code.text.startsWith("-")) read(code.text);
		}
		leads &&= /^(then|else|do|\{)$/.test(word.text);
		if (word.quoted && runner) read(word.text);
		if (RUNNERS.has(name)) runner = true;
	}
	return found;
}

/**
 * The string among `words`, those past an `env`, that it splits and
 * runs: the word after its `-S` or `--split-string`, or the rest of
 * the word that flag is written in.
 */
function splitByEnv(words: readonly ShellWord[]): string | undefined {
	const at = words.findIndex((w) => /^(-S|--split-string)/.test(w.text));
	const flag = words[at]?.text ?? "";
	const joined = /^(?:-S|--split-string=)([\s\S]+)$/.exec(flag)?.[1];
	return joined ?? (at < 0 ? undefined : words[at + 1]?.text);
}

/**
 * A call's words that aren't flags or a flag's value: a flag written
 * with `=`, or one `bare` names, holds no next word; any other holds
 * the next word unless it is a flag itself. After `--` every word is
 * the command's own.
 */
export function positionals(
	words: readonly string[],
	bare: ReadonlySet<string> = new Set(),
): string[] {
	const kept: string[] = [];
	for (let i = 0; i < words.length; i++) {
		const word = words[i] ?? "";
		if (word === "--") return [...kept, ...words.slice(i + 1)];
		if (!word.startsWith("-") || word === "-") {
			kept.push(word);
			continue;
		}
		if (word.includes("=") || bare.has(word)) continue;
		if (!(words[i + 1] ?? "-").startsWith("-")) i += 1;
	}
	return kept;
}
