/**
 * The fence's nest: a program the machine names, run from inside the
 * fence but outside its Landlock, where a sandbox of its own can be made.
 *
 * Some builds run their tests under a bubblewrap of their own
 * (`--unshare-user --unshare-net`, binding a scratch folder at /build,
 * where their compiled binaries look), and the kernel refuses mount(2),
 * a propagation change included, to any process under Landlock's
 * filesystem rules, which no right lifts. So inside the fence no such test
 * ran: "Failed to make / slave: Operation not permitted" (S99IA2, 30
 * November). Landlock binds everything a process starts, so nothing the
 * agent runs can leave it; the nest is a runner pi-fence starts inside
 * the fence's bubblewrap before Landlock, as Landlock's parent, which
 * runs what the agent asks of it through a socket in the fence's own
 * emptied runtime folder.
 *
 * It runs only the programs the machine's config names
 * (`../workplace/nest-programs.ts`), as Nix built them: a program whose
 * real path is in the store, never matched by its name or by `PATH`, so
 * one of that name a command wrote, or a link it made, runs nowhere but
 * under Landlock. A machine whose config is silent runs what the nest
 * ran before configs could say (`nest-told-before.ts`). It sees what
 * the fence's bubblewrap shows, with no bind and no variable of its
 * own, and each run is journalled outside, on a descriptor no fenced
 * command holds (ISXEG8, a62de224, a2390632).
 * It runs only where the machine's owner asks for it, in the grants
 * file only root writes (`machine-grants.ts`), so a machine that doesn't
 * runs as before. A program the nest runs may be any a lane built, so
 * what it reaches is the fence's bubblewrap alone, whatever kind ran it
 * and whichever programs the config names: the finding that a nested
 * program escapes Landlock, MEDIUM, with ISXEG8. Where only
 * Landlock kept a socket shut, the bubblewrap of a run laying the nest
 * hides it too (`hidden`): each absolute `NEVER_THROUGH` socket and the
 * Nix daemon's own, which on the desktop show through the whole disk's
 * bind (#2569's round, C), and on a cloud room its gcloud door and the
 * folder of its door to Nix, the last unless the run took that door. Abstract sockets and signals beyond the fence's
 * pids are Landlock's alone, so a nested program reaches them.
 */

import { lstatSync, mkdirSync, realpathSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { stateDir } from "../paths.ts";
import type { MachineGrants } from "../sandbox/machine-grants.ts";
import { quoted } from "../sandbox/sandbox-shell.ts";
import type { Rule } from "../sandbox/strict-rules.ts";
import {
	type NestProgram,
	nestProgramOf,
	nestProgramsNamed,
	nestProgramWord,
	storeShape,
	toldNestPrograms,
} from "../workplace/nest-programs.ts";
import { NEVER_THROUGH } from "./fence.ts";
import { GCLOUD_DOOR } from "./fence-gcloud-door.ts";
import { ROOM_NIX_DOOR } from "./fence-nix-door.ts";
import { NEST_TOLD_BEFORE } from "./nest-told-before.ts";

/**
 * The folder the socket lies in, in the fence's runtime folder: one of
 * its own, so Landlock's rule for it lets a command reach no other
 * socket laid there.
 */
const NEST_FOLDER_NAME = "pi-nest";

/** The variable naming the nest's socket to a command inside. */
export const NEST_SOCKET_VARIABLE = "PI_NEST_SOCKET";

/** The descriptor the runner is handed its journal on, closed before Landlock. */
export const NEST_JOURNAL_FD = 4;

/** Where Nix keeps what it builds, which no fenced command writes. */
export const NIX_STORE = "/nix/store";

/** The folder the Nix daemon's own socket lies in, which trusts the person. */
const NIX_DAEMON_FOLDER = "/nix/var/nix/daemon-socket";

/**
 * What only Landlock keeps shut inside the fence's bubblewrap, which a
 * run laying the nest hides there too: a room's gcloud door among them,
 * which the ordinary fence reaches and a nested program never may
 * (`fence-gcloud-door.ts`), and the folder of a room's door to Nix,
 * which a strict run reaches only where its launcher asked for it
 * (`fence-nix-door.ts`): a run that took that door is handed it, and
 * its nest leaves the folder unhidden (`layNest`).
 */
export const NEST_HIDES: readonly string[] = [
	...NEVER_THROUGH.filter((name) => name.startsWith("/")),
	NIX_DAEMON_FOLDER,
	GCLOUD_DOOR,
	dirname(ROOM_NIX_DOOR),
];

/** The socket the nest listens on, in the fence's runtime folder. */
export function nestSocket(runtimeDir: string): string {
	return join(runtimeDir, NEST_FOLDER_NAME, "sock");
}

/** The nest as a strict run lays it, where the machine asks for one. */
export interface Nest {
	/** Landlock's rule letting a command reach the socket's folder. */
	readonly rule: Rule;
	/** The variable naming the socket, handed to the command. */
	readonly passed: Readonly<Record<string, string>>;
	/** The file the run's shell opens on {@link NEST_JOURNAL_FD}. */
	readonly journal: string;
	/** The text that runs `inner`, Landlock and all, as the runner's child. */
	served(inner: string): string;
	/** Bubblewrap's words, after the root's, hiding what Landlock alone shut. */
	readonly hidden: readonly string[];
}

/**
 * The nest a strict run lays, when the machine's grants ask for it and
 * the run has a runtime folder to lay its socket in; nothing otherwise,
 * or why it can't be laid. `nixDoor` is the door to Nix the run took,
 * whose folder its nested programs see as the run does. `home` is the
 * home whose config names the programs it runs, or `programs` those
 * programs themselves. `journal` is where its runs are journalled,
 * `store` where its programs must lie, `hide` what it hides and
 * `standing` what stands at a path, in a test.
 */
export function layNest(
	grants: MachineGrants,
	runtimeDir: string | undefined,
	given: {
		readonly journal?: string;
		readonly store?: string;
		readonly hide?: readonly string[];
		/** The folders of the machine's doors, hidden too (`fence-doors.ts`). */
		readonly doors?: readonly string[];
		readonly nixDoor?: string;
		readonly standing?: (path: string) => Standing;
		readonly home?: string;
		readonly programs?: readonly NestProgram[];
	} = {},
): Nest | { readonly refused: string } | undefined {
	const {
		journal = nestJournal(),
		store,
		hide = NEST_HIDES,
		nixDoor,
		standing = standingAt,
	} = given;
	const taken = nixDoor === undefined ? undefined : dirname(nixDoor);
	if (grants.nest !== true || runtimeDir === undefined) return undefined;
	try {
		mkdirSync(dirname(journal), { recursive: true, mode: 0o700 });
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return { refused: `the nest's journal folder couldn't be made: ${why}` };
	}
	const socket = nestSocket(runtimeDir);
	const programs = given.programs ?? machineNestPrograms(given.home);
	return {
		rule: ["--unix", dirname(socket)],
		passed: { [NEST_SOCKET_VARIABLE]: socket },
		journal,
		served: (inner) =>
			`exec ${nestServeWords(socket, ["bash", "-c", inner], store, programs).map(quoted).join(" ")}`,
		hidden: [...hide, ...(given.doors ?? [])]
			.filter((path) => path !== taken)
			.flatMap((path) => hiding(path, standing(path))),
	};
}

/**
 * The programs the nest of the machine whose home is `home` runs: those
 * its config names; what the nest ran before configs could say, where
 * it is silent; and none where it tried to say and can't be read.
 */
export function machineNestPrograms(
	home?: string,
	told = toldNestPrograms(home),
): readonly NestProgram[] {
	if (told.unread !== undefined) return [];
	return told.value ?? NEST_TOLD_BEFORE;
}

/** What stands at a path to hide: a folder, something else, or nothing. */
type Standing = "folder" | "other" | undefined;

/** What stands at `path`, a link there not followed. */
function standingAt(path: string): Standing {
	try {
		return lstatSync(path).isDirectory() ? "folder" : "other";
	} catch {
		// Nothing there to hide.
		return undefined;
	}
}

/**
 * Bubblewrap's words hiding `path`: an empty folder over a folder, the
 * null device over anything else, and nothing where nothing lies, since
 * bubblewrap can't make a mount point on the read-only disk.
 */
function hiding(path: string, there: Standing): string[] {
	if (there === undefined) return [];
	return there === "folder"
		? ["--tmpfs", path]
		: ["--ro-bind", "/dev/null", path];
}

/** The file each nested run is journalled in, outside the fence. */
export function nestJournal(): string {
	return join(stateDir("fence-nest"), "runs.jsonl");
}

/**
 * The words that start the runner in front of `words`, the fence's own
 * Landlock and command: node running pi-fence's `nest-serve`, listening on
 * `socket`, journalling on {@link NEST_JOURNAL_FD} and running
 * `programs` alone.
 */
function nestServeWords(
	socket: string,
	words: readonly string[],
	store: string | undefined,
	programs: readonly NestProgram[],
): string[] {
	return [
		process.execPath,
		// As pi-fence's own wrapper runs it, so no run says the warning.
		"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
		fileURLToPath(new URL("../../../scripts/pi-fence.ts", import.meta.url)),
		"nest-serve",
		"--socket",
		socket,
		"--journal-fd",
		`${NEST_JOURNAL_FD}`,
		...(store === undefined ? [] : ["--store", store]),
		...programs.flatMap((program) => ["--runs", nestProgramWord(program)]),
		"--",
		...words,
	];
}

/** How pi-fence's two nest words are asked, said when they were asked wrongly. */
export const NEST_USAGE =
	"usage: pi-fence nest -- PROGRAM [ARGUMENT...], or pi-fence nest-serve --socket PATH [--journal-fd N] [--store DIR] [--runs NAME[@WORD]]... -- PROGRAM [ARGUMENT...]";

/** What pi-fence's nest words ask: a run of the nest, or its runner. */
export type NestAsked =
	| { readonly nest: readonly string[] }
	| {
			readonly serve: {
				readonly socket: string;
				readonly journalFd?: number;
				readonly store?: string;
				/** The programs it runs, each a `--runs`; none where none is given. */
				readonly programs: readonly NestProgram[];
				readonly words: readonly string[];
			};
	  }
	| { readonly wrong: string };

/**
 * What `args` ask when they open with `nest` or `nest-serve`, or nothing
 * when they open otherwise. The runner's `--store` is for tests, and
 * its `--runs` are whatever its starter gives: one a fenced command
 * starts runs under its Landlock all the same, whatever it names.
 */
export function nestAsked(args: readonly string[]): NestAsked | undefined {
	const [word, ...rest] = args;
	if (word !== "nest" && word !== "nest-serve") return undefined;
	const split = rest.indexOf("--");
	const words = split === -1 ? [] : rest.slice(split + 1);
	if (words.length === 0) {
		return { wrong: `no program follows --. ${NEST_USAGE}` };
	}
	const options = rest.slice(0, split);
	if (word === "nest") {
		return options.length === 0
			? { nest: words }
			: { wrong: `nest takes no option. ${NEST_USAGE}` };
	}
	const given = new Map<string, string>();
	const programs: NestProgram[] = [];
	for (let at = 0; at < options.length; at += 2) {
		const [name, value] = [options[at] ?? "", options[at + 1]];
		if (name === "--runs") {
			const program = nestProgramOf(value ?? "");
			if (program === undefined) {
				return { wrong: `--runs names no program. ${NEST_USAGE}` };
			}
			programs.push(program);
			continue;
		}
		if (
			!["--socket", "--journal-fd", "--store"].includes(name) ||
			given.has(name)
		) {
			return { wrong: `${name} is no option here. ${NEST_USAGE}` };
		}
		if (value === undefined)
			return { wrong: `${name} needs a value. ${NEST_USAGE}` };
		given.set(name, value);
	}
	const socket = given.get("--socket");
	if (socket === undefined)
		return { wrong: `--socket is missing. ${NEST_USAGE}` };
	const fd = given.get("--journal-fd");
	if (fd !== undefined && !/^[0-9]+$/.test(fd)) {
		return { wrong: `--journal-fd ${fd} isn't a descriptor. ${NEST_USAGE}` };
	}
	const store = given.get("--store");
	return {
		serve: {
			socket,
			...(fd === undefined ? {} : { journalFd: Number(fd) }),
			...(store === undefined ? {} : { store }),
			programs,
			words,
		},
	};
}

/**
 * The program at `path` as the nest runs it, its real path, or why it
 * won't: it must be one of `programs` in `store`, once every link to
 * it is followed.
 */
export function nestedProgram(
	path: string,
	programs: readonly NestProgram[],
	store: string = NIX_STORE,
	real: (path: string) => string = realpathSync,
): { readonly program: string } | { readonly refused: string } {
	let program: string;
	try {
		program = real(path);
	} catch {
		// Nothing to follow it to, so nothing the nest could run.
		return { refused: `${path} isn't there` };
	}
	const prefix = `${store}/`;
	const within = program.startsWith(prefix)
		? program.slice(prefix.length)
		: undefined;
	const named =
		within !== undefined &&
		programs.some((one) => storeShape(one).test(within));
	if (named) return { program };
	return {
		refused: `the nest runs ${nestProgramsNamed(programs)}, as Nix built them in ${store}, and ${path} is ${program}`,
	};
}
