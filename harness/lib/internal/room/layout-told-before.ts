/**
 * The layout a cloud machine was known by before a config could tell
 * it, read only where a machine's config doesn't tell one.
 *
 * Until December 2026 this package held one place's layout in its own
 * code: the root its cloud machines keep everything under, the name of
 * the bare repository there, that repository's own two folders, the
 * opening one provider gives each cloud machine's name and the path
 * under a home by which the trees are reached. They
 * are a place's to tell now (`../workplace/room.ts`), and the config
 * that tells them reaches a machine apart from this package: a cloud
 * machine keeps the config it was made with and takes a newer harness
 * later. Read as told nothing, such a machine would stop being known as
 * one: its lanes' trees would go to their homes, and no fence there
 * would keep the work folder every lane shares. So a machine whose
 * config tells no layout, or tells one that can't be read, is read as
 * this, which is what the code held, word for word.
 *
 * This file is the one place the package still names them, and it goes
 * whole once every machine's config tells the key: a machine told
 * nothing is then no cloud machine. Nothing is added here.
 */

import type { RoomTold } from "../workplace/room.ts";

/** What the package read before a config told it. */
export const ROOM_BEFORE: RoomTold = {
	root: "/world",
	store: "world.git",
	repositories: [
		["home", "world", "git"],
		["home", "world", "trees"],
	],
	machines: "v2s-gcp-provider-",
	link: ["world", "trees"],
};
