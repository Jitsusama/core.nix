/**
 * The home folder by every name the machine gives it, so the agent
 * fence (`fence.ts`) holds and hides it the same by each.
 *
 * A disk may be mounted more than once: all of it at one place, and
 * the home, a folder of it, at another. The home then has a name under
 * each. The fence binds the whole disk writable and lays its holds and
 * hides at the home's own name, so by the other the home stayed as
 * writable and as shown as the disk: a fenced command wrote pi's
 * settings there and read a history file the fence hides (the risk
 * desk, 17 December 2026). So every mount the fence lays in the home
 * is laid again by each other name, after all of its own and in their
 * order: what the home's name keeps read-only or empties is so by the
 * other, and what it leaves writable stays writable there, no more
 * and no less. pi's file tools, which run outside the fence and judge
 * a path by its name, read one by another name as the home's own
 * (`../sandbox/sandbox-files.ts`).
 *
 * The names are read from the machine's mount table as each fence is
 * laid ([`../carry/other-paths.ts`](../carry/other-paths.ts)), never
 * written here, and a name is taken only where it is the home itself,
 * by device and inode: one a later mount lies over is another folder.
 * A mount is laid again only where the path is there by the other
 * name as it is by the home's, since bubblewrap refuses a path it
 * can't find and every command with it.
 *
 * What it costs: a mount more for each the fence lays in the home, and
 * a link between a file by the other name and one outside the home.
 * Each folder the fence binds there is a mount of its own, and a link
 * never crosses a mount, so a carried tree no longer links its twin's
 * packs by that name from inside a fence, and takes the one pack
 * instead ([`../carry/twin-objects.ts`](../carry/twin-objects.ts)).
 *
 * What it doesn't do: hold an entry of the home by a name the table
 * gives that entry alone, apart from the home; pin the folders above
 * another name, which a command that may write them could move; read
 * a Mac's volumes, which have no such table; or lay a path a caller
 * named by the other name as it asked, since the home's own holds go
 * over it.
 */

import { join, relative } from "node:path";
import { otherPathsOf } from "../carry/other-paths.ts";
import { within } from "./fence-config-home.ts";
import type { Disk } from "./fence-disk.ts";
import { mountsOf } from "./fence-pins.ts";

/** `path` as spelt and, where the disk resolves it otherwise, as resolved. */
export function spellings(path: string, disk: Disk): string[] {
	const real = disk.real?.(path);
	return real === undefined || real === path ? [path] : [path, real];
}

/**
 * The other names the mount table gives the home folder `home`, each
 * the same folder by device and inode. None where the disk has no
 * table, the table names the home once, or the home isn't there.
 */
export function otherHomeNames(home: string, disk: Disk): string[] {
	const table = disk.mounts?.();
	if (!table) return [];
	const known = spellings(home, disk);
	const led = known.at(-1) ?? home;
	const mark = disk.identity?.(led);
	if (mark === undefined) return [];
	return otherPathsOf(led, table).filter(
		(other) => !known.includes(other) && disk.identity?.(other) === mark,
	);
}

/**
 * `path` by the home's own name, where it is one of `others` or lies
 * in one; any other path as it is.
 */
export function byHomeName(
	path: string,
	home: string,
	others: readonly string[],
): string {
	const other = others.find((name) => within(path, name));
	return other === undefined ? path : beneath(home, relative(other, path));
}

/** `rest`, a path from a folder, under the folder `name`. */
const beneath = (name: string, rest: string) =>
	rest === "" ? name : join(name, rest);

/**
 * bubblewrap's arguments `args` with each mount they lay in the home
 * folder `home` laid again by each other name the mount table gives it
 * (`otherHomeNames`), after all of them and in their order, a mode
 * going with the mount it is for. A mount is laid where it lands once
 * its links are followed, as bubblewrap lays it: one a link leads out
 * of the home holds that place by its own name already, and isn't laid
 * twice. One a link leads to the home by another name is a mount of the
 * home's too: that name's own mounts, laid after it, would lie over it,
 * so it is laid again among them, and the home's own name is then laid
 * again whole, so the mount is there by it in its order. A mount is
 * left out where its path isn't there by the other name as it is by
 * the home's, and a remount where the mount it follows was.
 */
export function heldByEachName(
	args: readonly string[],
	home: string,
	disk: Disk,
): string[] {
	const others = otherHomeNames(home, disk);
	if (others.length === 0) return [...args];
	const names = spellings(home, disk);
	const mounts = mountsOf(args);
	const all = [...names, ...others];
	// Each mount named in the home by any of its names that lands there,
	// with its path from the home. A mode is no mount: its digits name no
	// path. A link is made where it is named, and one named elsewhere is
	// in a folder of the fence's own, whatever the disk holds by its name.
	const inHome = mounts.flatMap(({ at, option, from, to }, index) => {
		if (to === undefined || option === "--perms") return [];
		if (!all.some((one) => within(to, one))) return [];
		const lands = option === "--symlink" ? to : (disk.real?.(to) ?? to);
		const name = all.find((one) => within(lands, one));
		if (name === undefined) return [];
		const words = args.slice(at, mounts[index + 1]?.at ?? args.length);
		const mode = args[at - 2] === "--perms" ? args.slice(at - 2, at) : [];
		const own = from === to;
		return [
			{ option, lands, name, rest: relative(name, lands), words, mode, own },
		];
	});
	const strays = inHome.some(({ name }) => others.includes(name));
	const again = [...(strays ? names.slice(-1) : []), ...others].flatMap(
		(name) => {
			const laid = new Set<string>();
			return inHome.flatMap(({ option, lands, rest, words, mode, own }) => {
				const there = beneath(name, rest);
				const stands =
					option === "--remount-ro"
						? laid.has(there)
						: disk.kind(there) === disk.kind(lands);
				if (!stands) return [];
				laid.add(there);
				// A bind of a path over itself binds that name over itself.
				const kept = words.slice(0, own ? -2 : -1);
				return [...mode, ...kept, ...(own ? [there] : []), there];
			});
		},
	);
	return [...args, ...again];
}
