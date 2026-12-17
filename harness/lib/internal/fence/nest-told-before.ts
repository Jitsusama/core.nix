/**
 * The programs the nest ran before a machine's config named them
 * (`../workplace/nest-programs.ts`), for a machine whose config tells
 * none yet.
 *
 * A harness reaches a machine apart from its config: a cloud machine
 * made before the key keeps the config it was made with and takes each
 * new harness as it is laid. So a harness that ran only what a config
 * names would, on such a machine, run nothing in a nest its owner
 * grants, and every test of its build would fail there until the
 * machine was made again. These two rows are what the nest ran on
 * every machine until then, read only where the config is silent: a
 * config that names programs, or none, is the whole of what runs, and
 * one that can't be read runs none.
 *
 * This file goes once every machine whose grants lay a nest tells its
 * programs, and nothing is added to it.
 */

import type { NestProgram } from "../workplace/nest-programs.ts";

/** What the nest ran before a config could say. */
export const NEST_TOLD_BEFORE: readonly NestProgram[] = [
	{ bin: "tec" },
	{ bin: "run", numbered: "testPartition" },
];
