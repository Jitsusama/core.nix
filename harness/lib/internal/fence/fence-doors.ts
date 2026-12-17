/**
 * A machine's doors, as the agent fence lays them.
 *
 * A fenced command finds a program's socket by a name in the runtime
 * folder, which the fence empties, and no variable can point it
 * elsewhere: none whose name says a socket or a credential reaches it.
 * A machine's grant binds a path only where it is, so a machine could
 * lay such a socket's whole folder or nothing. A door is the third
 * thing: a folder under `/run`, where root's unit keeps a relay's
 * socket, bound read-only at a name in the fenced runtime folder, so
 * the command finds the relay where it looks for the program and the
 * program's own socket stays out. Which doors, and what a relay behind
 * one answers, is the machine's to say (`fence-machine-doors.ts` reads
 * and weighs its file); core names no program.
 *
 * Only the ordinary fence takes one. A language server's fence runs code
 * a project picked on a hover, the strict fence draws its own sockets
 * (`../sandbox/strict-rules.ts`) and a run laying the nest hides each
 * door's folder (`fence-nest.ts`), as each does the gcloud door.
 *
 * Its own module, apart from the reading, so `fence.ts` reads it
 * without reading what reads `fence.ts`.
 */

import { join } from "node:path";
import type { Disk } from "./fence-disk.ts";
import { GCLOUD_DOOR } from "./fence-gcloud-door.ts";

/** A door: the name it is laid at in the runtime folder, and its folder outside. */
export interface MachineDoor {
	readonly name: string;
	readonly folder: string;
}

/** What of a fence's place says which doors it takes. */
interface DoorPlace {
	readonly runtimeDir: string | undefined;
	readonly served?: boolean;
	readonly doors?: readonly MachineDoor[];
}

/** Name lookups' socket, which every fence reaches. */
const NAME_LOOKUPS = "/run/nscd/socket";

/** The doors `place` takes: none for a language server, or with nowhere to lay them. */
function taken(place: DoorPlace): readonly MachineDoor[] {
	return place.served || !place.runtimeDir ? [] : (place.doors ?? []);
}

/**
 * bubblewrap's arguments binding each door's folder at its name in the
 * runtime folder, read-only, which a connect doesn't need written: a
 * command then lays no socket of its own there for another to find.
 * A folder this machine lacks is left out, since bubblewrap refuses to
 * bind one. The fence lays these before its own doors, so its own win.
 */
export function doorArgs(place: DoorPlace, disk: Disk): string[] {
	const runtimeDir = place.runtimeDir ?? "";
	return taken(place)
		.filter((door) => disk.kind(door.folder) === "folder")
		.flatMap((door) => ["--ro-bind", door.folder, join(runtimeDir, door.name)]);
}

/**
 * Sockets outside the runtime folder `place` may reach: name lookups, a
 * room's gcloud door (`fence-gcloud-door.ts`) and each machine's door,
 * by its folder whole, so a relay started again under a running command
 * is still reached; one not laid is passed over by landrun's
 * --ignore-missing. A language server's fence reaches only name
 * lookups, since a door acts as the person.
 */
export function socketsElsewhere(place: DoorPlace): readonly string[] {
	return place.served
		? [NAME_LOOKUPS]
		: [NAME_LOOKUPS, GCLOUD_DOOR, ...taken(place).map((door) => door.folder)];
}
