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
 * A machine lets through a second kind too: a name of the session's own
 * runtime folder, a socket or a folder a daemon of the person's account
 * keeps there, bound read-only over itself as the fence's own doors are
 * (`fence-machine-through.ts` reads and weighs that file). It is laid
 * first of all, so a machine's door and then the fence's own win.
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
export interface DoorPlace {
	/** `XDG_RUNTIME_DIR`, which the fence empties. */
	readonly runtimeDir: string | undefined;
	/** Drawn for a language server: of `LET_THROUGH`, only Nix's door. */
	readonly served?: boolean;
	/** The doors the machine lays, each at its name. */
	readonly doors?: readonly MachineDoor[];
	/**
	 * The names of the runtime folder the machine lets through, each a
	 * socket or a folder there (`fence-machine-through.ts`).
	 */
	readonly through?: readonly string[];
}

/** Name lookups' socket, which every fence reaches. */
const NAME_LOOKUPS = "/run/nscd/socket";

/** The doors `place` takes: none for a language server, or with nowhere to lay them. */
function taken(place: DoorPlace): readonly MachineDoor[] {
	return place.served || !place.runtimeDir ? [] : (place.doors ?? []);
}

/**
 * Where each name of the runtime folder `place` is let through lies:
 * none for a language server, or with no runtime folder to lie in.
 */
function letThrough(place: DoorPlace): readonly string[] {
	const runtimeDir = place.runtimeDir;
	return place.served || !runtimeDir
		? []
		: (place.through ?? []).map((name) => join(runtimeDir, name));
}

/**
 * bubblewrap's arguments binding each name of the runtime folder the
 * machine lets through over itself, then each door's folder at its name
 * there, all read-only, which a connect doesn't need written: a command
 * then lays no socket of its own there for another to find. A folder
 * this machine lacks is left out, since bubblewrap refuses to bind one,
 * and so is a name where nothing stands, or a link, which it would
 * follow. The fence lays these before its own doors, so its own win.
 */
export function doorArgs(place: DoorPlace, disk: Disk): string[] {
	const runtimeDir = place.runtimeDir ?? "";
	const bound = (path: string) =>
		disk.kind(path) === "file" || disk.kind(path) === "folder";
	return [
		...letThrough(place)
			.filter(bound)
			.flatMap((path) => ["--ro-bind", path, path]),
		...taken(place)
			.filter((door) => disk.kind(door.folder) === "folder")
			.flatMap((door) => [
				"--ro-bind",
				door.folder,
				join(runtimeDir, door.name),
			]),
	];
}

/**
 * The sockets `place` may reach besides the doors the fence lays itself:
 * name lookups, a room's gcloud door (`fence-gcloud-door.ts`), each
 * machine's door, by its folder whole, so a relay started again under a
 * running command is still reached, and each name of the runtime folder
 * the machine lets through; one not laid is passed over by landrun's
 * --ignore-missing. A language server's fence reaches only name
 * lookups, since a door acts as the person.
 */
export function socketsBesides(place: DoorPlace): readonly string[] {
	if (place.served) return [NAME_LOOKUPS];
	return [
		NAME_LOOKUPS,
		GCLOUD_DOOR,
		...taken(place).map((door) => door.folder),
		...letThrough(place),
	];
}
