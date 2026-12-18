/**
 * The names of a session's own runtime folder a machine's owner lets
 * through the agent fence, read and weighed (`fence-doors.ts` lays
 * them).
 *
 * The fence empties the runtime folder and binds back only the doors it
 * knows by name (`LET_THROUGH`), and a machine's door (`fence-doors.ts`)
 * is a folder under `/run` that only root makes. So a daemon the
 * person's own account runs, which keeps its socket and its records in
 * the runtime folder under names the harness knows nothing of, is
 * reached by no fenced command, however its machine's owner trusts it.
 * Only the machine knows such a daemon, so the machine says it, in a
 * file only root can write, `/etc/pi-sandbox/fence-through.json`, as
 * `{"through": [NAME, ...]}`: each a name within the session's runtime
 * folder, of a socket or of a folder, which the fence then binds
 * read-only over itself as it binds its own doors, and tells Landlock.
 *
 * A file of its own beside the machine's grants, doors and keeps, for
 * the doors' reason: a harness older than a key refuses the file that
 * names it, and one older than this file reads none of it, so a machine
 * names its first door here without a wait. It is honoured under the
 * grants' own check (`rootOnlyJson`): a plain file, root's and writable
 * by root alone, in a folder that is the same. It opens something, so
 * one name that can't be taken refuses the whole file, naming it, and
 * so does a key that isn't `through`.
 *
 * A name is parts joined by single slashes, each begun by a letter or a
 * digit and of at most 64 letters, digits, dots, underscores and
 * hyphens, so never absolute, never `..` and never hidden. It is never
 * one that is, holds or lies in a door the fence lays itself or keeps
 * out (`LET_THROUGH`, `NEVER_THROUGH`), the GitHub door's sessions or
 * anything of pi's own there (`PI_OWN`), nor one that lands in the
 * worker socket's folder. Until this file the emptying alone kept pi's
 * own names out, so no list had to hold them: here the lists are all
 * that stands between a name and what it opens, and a name pi comes to
 * keep in the runtime folder is added to `PI_OWN` with it, or begins
 * `pi-`. What stands at it, and at each
 * folder on the way to it, is read without following: a link anywhere
 * refuses the file, since bubblewrap binds where a link leads, and so
 * does anything at the name that is neither a socket nor a folder.
 *
 * A name that isn't there as the fence is laid is passed over and said
 * once a process: the file is read for each command, so a command begun
 * once the daemon has made it reaches it. A socket named alone is bound
 * as it stood when the command began, so a daemon that makes its socket
 * anew is reached again only by the next command; a folder named whole
 * shows what its daemon makes in it later.
 *
 * Only the ordinary fence is laid one (`doorsLaid`), as only it takes a
 * machine's door: a language server's fence runs code a project picked,
 * and the strict fence reads a stranger's text, which must reach nothing
 * that acts as the person. What a daemon behind a name answers a fenced
 * command is the daemon's to judge: the fence lets the name through
 * whole, so text that steers a fenced session reaches all the daemon
 * lets any caller do. That is what the machine's owner chooses by
 * naming it. Linux only: a Mac's fence lays no runtime folder.
 */

import { dirname, join } from "node:path";
import { QUEST_LOCKS } from "../quest/lock-folder.ts";
import {
	GRANT_DISK,
	type GrantDisk,
	type GrantPlace,
	rootOnlyJson,
} from "../sandbox/machine-grants.ts";
import { NEVER_THROUGH } from "./fence.ts";
import type { DoorPlace } from "./fence-doors.ts";
import { KEPT_OUT, meets } from "./fence-grants.ts";
import { FENCE_RUNTIME_FOLDER, LET_THROUGH } from "./fence-let-through.ts";
import { type DoorsReader, machineDoors } from "./fence-machine-doors.ts";
import { plainRuntimeDir } from "./fence-runtime-dir.ts";
import { WORKER_SOCKET_FOLDER } from "./fence-worker-socket.ts";

/** Where a machine's owner writes the runtime folder's names its fence lets through. */
export const MACHINE_THROUGH = "/etc/pi-sandbox/fence-through.json";

/** What reads those names for a session's place, unless `machineThrough`. */
type ThroughReader = (place: GrantPlace) => readonly string[];

/** What reads a machine's doors of both kinds, where a test hands in its own. */
export interface DoorReaders {
	/** What reads the machine's doors, unless `machineDoors`. */
	readonly doors?: DoorsReader;
	/** What reads the runtime folder's names it lets through, unless `machineThrough`. */
	readonly through?: ThroughReader;
}

/** The shape of the file, as its refusal says it. */
const SHAPE = '{"through": [NAME, ...]}';

/** One part of a name: begun by a letter or a digit, so never `..` or hidden. */
const PART = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/**
 * What pi and its node keep in the runtime folder that no other list
 * names, as paths from it: no daemon of the person's lies in one, and
 * each is the harness's own to open or keep shut.
 */
const PI_OWN: readonly string[] = [
	FENCE_RUNTIME_FOLDER,
	dirname(QUEST_LOCKS),
	"pi-*",
	// What was typed and what runs behind (`../priority/typed.ts`).
	"pi",
	// The node's full socket (`../../mesh/node.ts`): a fenced command
	// reaches its node by the worker socket alone
	// (`fence-worker-socket.ts`).
	"mycelium",
	// Where pi's verbs and the to-do desk are asked (`../verbs/serve.ts`,
	// `../../mesh/to-do-desk.ts`).
	"daemons/pi-verbs.sock",
	"daemons/to-do.sock",
	// Every session's queue and each job's turn (`../priority/folder.ts`).
	"jobs",
	// Where a sweep is armed (`../../core/work/sweep-armed.ts`).
	"integration",
];

/** What the fence lays or keeps out in the runtime folder, and all of pi's own there. */
const NAMES_TAKEN: readonly string[] = [...LET_THROUGH, ...KEPT_OUT, ...PI_OWN];

/** The bits of a mode that say what kind of file it is, and a socket's. */
const KIND_BITS = 0o170000;
const SOCKET_BITS = 0o140000;

/** What every word about the file ends on: who can mend it, and whom to tell. */
const MENDED_BY = "Only root writes that file, so tell the person.";

/** What says a name isn't there, so it is passed over and said. */
const ABSENT = "absent";

/**
 * The names of its runtime folder the machine lets through for the
 * session at `place`, read from `path`: none unless only root could
 * have written it and every name is one the fence can take, and of
 * those only the ones that stand there now.
 */
export function machineThrough(
	place: GrantPlace,
	path: string = MACHINE_THROUGH,
	disk: GrantDisk = GRANT_DISK,
): readonly string[] {
	const runtime = plainRuntimeDir(place.runtimeDir);
	// With no runtime folder there is nowhere to lay one.
	if (runtime === undefined) return [];
	const taken = rootOnlyJson(path, disk);
	// A machine with no such file is most machines, and says nothing.
	if (taken === undefined) return [];
	const refused = (why: string): readonly string[] => {
		disk.say(
			`the agent fence lets through no name ${path} gives: ${why}. ${MENDED_BY}`,
		);
		return [];
	};
	if ("refused" in taken) return refused(taken.refused);
	const named = namesGiven(taken.given);
	if (named === undefined) return refused(`it isn't ${SHAPE}`);
	const through: string[] = [];
	for (const name of named) {
		const why =
			nameRefusal(name, runtime) ?? standingRefusal(name, runtime, disk);
		if (why === ABSENT) {
			disk.say(
				`this machine's ${path} names ${JSON.stringify(name)}, which isn't in this session's runtime folder as its fence is laid, so no command reaches it yet: a command begun once it stands there does.`,
			);
			continue;
		}
		if (why) return refused(`${JSON.stringify(name)} ${why}`);
		through.push(name);
	}
	return through;
}

/** The names a file gives under `through`, or none where it is of another shape. */
function namesGiven(given: unknown): string[] | undefined {
	if (typeof given !== "object" || given === null || Array.isArray(given)) {
		return undefined;
	}
	if (Object.keys(given).some((key) => key !== "through")) return undefined;
	const names: unknown = Reflect.get(given, "through");
	return Array.isArray(names) && names.every((name) => typeof name === "string")
		? names
		: undefined;
}

/** Whether `path` is `folder`, holds it or lies in it. */
function crosses(path: string, folder: string): boolean {
	return (
		path === folder ||
		path.startsWith(`${folder}/`) ||
		folder.startsWith(`${path}/`)
	);
}

/**
 * Why the fence lets no `name` of `runtime` through, whatever stands
 * there, or none where it may: a name of another form, one the fence
 * lays or keeps out itself, or one that lands where it keeps a socket.
 */
function nameRefusal(name: string, runtime: string): string | undefined {
	if (!name.split("/").every((part) => PART.test(part))) {
		return "isn't a name within the runtime folder: parts joined by single slashes, each begun by a letter or a digit and of at most 64 letters, digits, dots, underscores and hyphens";
	}
	const met = NAMES_TAKEN.find((own) => meets(name, own));
	if (met !== undefined) {
		return `is, holds or lies in ${met}, which the fence lays or keeps out itself`;
	}
	const lands = join(runtime, name);
	if (crosses(lands, WORKER_SOCKET_FOLDER)) {
		return `is, holds or lies in the worker socket's folder (${WORKER_SOCKET_FOLDER}), which the fence lays itself`;
	}
	const kept = NEVER_THROUGH.find(
		(socket) => socket.startsWith("/") && crosses(lands, socket),
	);
	return kept === undefined
		? undefined
		: `is, holds or lies in ${kept}, which the fence keeps out`;
}

/**
 * Why what stands at `name` in `runtime`, or at a folder on the way to
 * it, is nothing the fence binds, the highest first; `ABSENT` where one
 * of them isn't there, and none where a socket or a folder stands at
 * the name past folders alone.
 */
function standingRefusal(
	name: string,
	runtime: string,
	disk: GrantDisk,
): string | undefined {
	const parts = name.split("/");
	for (let end = 1; end <= parts.length; end++) {
		const along = join(runtime, ...parts.slice(0, end));
		const found = disk.lstat(along);
		if (found === undefined) return ABSENT;
		if (found.kind === "link") {
			return `is or lies past a link at ${along}, and the fence binds where a link leads`;
		}
		if (found.kind === "folder") continue;
		if (end < parts.length) return `lies past ${along}, which is no folder`;
		if ((found.mode & KIND_BITS) !== SOCKET_BITS) {
			return "is neither a socket nor a folder";
		}
	}
	return undefined;
}

/**
 * The doors of both kinds an ordinary fence at `place` is laid, each
 * left out where the machine has none: its doors (`machineDoors`) and
 * the names of the runtime folder it lets through, by `readers` where
 * they hand in their own. Asked only for a session's own fence: a
 * language server's, the strict fence and a strict run are laid
 * neither, so nothing reads the file for them.
 */
export function doorsLaid(
	place: GrantPlace,
	readers: DoorReaders = {},
): Pick<DoorPlace, "doors" | "through"> {
	const doors = (readers.doors ?? machineDoors)(place);
	const through = (readers.through ?? machineThrough)(place);
	return {
		...(doors.length > 0 ? { doors } : {}),
		...(through.length > 0 ? { through } : {}),
	};
}
