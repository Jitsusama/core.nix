/**
 * The other names a folder has on a machine whose disk is mounted more
 * than once, read from the machine's own mount table.
 *
 * A disk, or a folder of it, may be mounted at several places: all of
 * it at one, and one of its folders at another as well, as a home laid
 * over a wider volume is. A file then has a name under each, and git
 * can't link between two of them though they are one disk, since a
 * link never crosses a mount. By the other name the same two files lie
 * under one mount, and link ([`twin-objects.ts`](twin-objects.ts)).
 *
 * The table is Linux's `/proc/self/mountinfo`, a line a mount: its id,
 * its parent's, the device, the folder of the device mounted there (its
 * root), where it is mounted, and more this doesn't read. Nothing here
 * names a machine's mounts: what a table says is all it goes by, and a
 * machine with no such table has no other names.
 *
 * What it doesn't do: say whether a name it answers is reachable, since
 * a later mount may lie over it; its caller checks that the name is the
 * same folder before it writes there.
 */

import { posix } from "node:path";

/** A mount, as a line of the table says it. */
interface Mount {
	readonly device: string;
	readonly root: string;
	readonly at: string;
}

/** A path of the table as written, its spaces and the like said in octal. */
const plain = (path: string) =>
	path.replace(/\\([0-7]{3})/g, (_, code: string) =>
		String.fromCharCode(Number.parseInt(code, 8)),
	);

/** Whether `path` is `folder` or lies within it. */
const within = (folder: string, path: string) =>
	path === folder || path.startsWith(folder === "/" ? "/" : `${folder}/`);

/**
 * The other paths `table` gives the folder at `path`: the same folder
 * of the same device, reached through each other mount of that device
 * whose root holds it. Nothing where the table names no mount that
 * holds `path`, or no other.
 */
export function otherPathsOf(path: string, table: string): string[] {
	const mounts = table.split("\n").flatMap((line): Mount[] => {
		const [, , device, root, at] = line.split(" ");
		return device === undefined || root === undefined || at === undefined
			? []
			: [{ device, root: plain(root), at: plain(at) }];
	});
	// The mount that holds it: the deepest above it, the last laid there.
	let holding: Mount | undefined;
	for (const mount of mounts) {
		if (
			within(mount.at, path) &&
			mount.at.length >= (holding?.at.length ?? 0)
		) {
			holding = mount;
		}
	}
	if (holding === undefined) return [];
	const { device } = holding;
	const inside = posix.join(holding.root, path.slice(holding.at.length));
	const others = mounts
		.filter((mount) => mount.device === device && within(mount.root, inside))
		.map((mount) => posix.join(mount.at, inside.slice(mount.root.length)));
	return [...new Set(others)].filter((other) => other !== path);
}
