/**
 * A disk made of the paths a test names, for the fence's cases that ask
 * what it binds or refuses without laying a folder: the fence reads a
 * disk only by what kind a path is and what a folder holds.
 */

import type { Disk } from "../../../../../lib/internal/fence/fence-disk.ts";

/**
 * A disk holding exactly `paths`, a folder where one ends in `/` and a
 * file otherwise, with every folder above one there too, and `links`,
 * each a link.
 */
export function diskOf(
	paths: readonly string[],
	links: readonly string[] = [],
): Disk {
	const kinds = new Map<string, "folder" | "file" | "link">();
	const above = (path: string) => path.slice(0, path.lastIndexOf("/"));
	for (const given of paths) {
		const path = given.endsWith("/") ? given.slice(0, -1) : given;
		kinds.set(path, path === given ? "file" : "folder");
		for (let up = above(path); up !== ""; up = above(up)) {
			kinds.set(up, "folder");
		}
	}
	for (const link of links) kinds.set(link, "link");
	return {
		kind: (path) => kinds.get(path),
		entries: (folder) =>
			[...kinds.keys()]
				.filter((path) => above(path) === folder)
				.map((path) => path.slice(folder.length + 1)),
	};
}
