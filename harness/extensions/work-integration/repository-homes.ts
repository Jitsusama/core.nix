/**
 * The folders this machine's settings name as homes of repositories,
 * where the work tool looks for a checkout of a repository an ask
 * names by its key alone (`lib/core/work/kept-checkout.ts`).
 *
 * A cloud machine's checkouts come first, where its disk is marked as
 * one: each repository's own checkout lies there, and its home may hold
 * none. Then the home folder's own that the fence keeps read-only,
 * `src` and `world`, and each the person's settings name outside it.
 * The home folder's top is left out: a command can make a repository
 * there and write its settings, so pi's git may refuse to run in one.
 */

import { homedir } from "node:os";
import type { RepositoryHome } from "../../lib/core/work/kept-checkout.ts";
import { repositoryHomes } from "../../lib/internal/fence/fence-home.ts";
import { NAMED_HOME_DEPTH } from "../../lib/internal/fence/fence-repository-homes.ts";
import {
	type RoomLayout,
	roomCheckouts,
	roomLayout,
} from "../../lib/internal/room/layout.ts";
import { MACHINE_DISK, roomWorkFolder } from "../../lib/internal/room/place.ts";

/** The homes of repositories for the home folder `home`, a cloud machine's first. */
export function repositoryHomesHere(
	home: string = homedir(),
	layout: RoomLayout = roomLayout(home),
): RepositoryHome[] {
	const cloud =
		roomWorkFolder(MACHINE_DISK, layout) === undefined
			? []
			: [{ top: roomCheckouts(layout), depth: NAMED_HOME_DEPTH }];
	const own = repositoryHomes(home)
		.filter(({ kept }) => kept)
		.map(({ top, depth }) => ({ top, depth }));
	return [...cloud, ...own];
}
