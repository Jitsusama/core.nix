/**
 * What the suites of a machine's own hidden places share: the words
 * each refusal closes on, written out here so a case holds a refusal
 * whole, a home's config laid on a disk, and a made-up machine whose
 * config names rows.
 */

import fs from "node:fs";
import { dirname, join } from "node:path";
import type { ConfigLoadResult } from "../../../../../lib/internal/config/loader.ts";
import type { MachineAsk } from "../../../../../lib/internal/fence/fence-hidden.ts";

/**
 * A made-up machine whose config at `path` names `rows`, on a disk
 * with no link on it, where every place lies as it is named.
 */
export const namingRows = (
	path: string,
	rows: readonly { home: string }[],
): MachineAsk => ({
	load: (): ConfigLoadResult => ({
		ok: true,
		path,
		config: { version: 1, sections: { workplace: { hidden: rows } } },
	}),
	links: {
		pointsTo: () => undefined,
		leads: (place) => place,
		stands: () => true,
	},
	env: {},
	followed: (place) => place,
});

/** What every refusal says its reading comes to. */
export const NOTHING_RUNS =
	"so what this machine hides of its own can't be told and nothing fenced runs.";

/** Who mends `what`, and who the refusal doesn't stop. */
export const outside = (what: string) =>
	`No fenced session can mend that ${what}: a session outside the fence does. Sessions outside the fence run as they did.`;

/** The close of a refusal for a link that leads nowhere or can't be followed. */
export const LINK_UNTOLD = `${NOTHING_RUNS} Take the link away, or lay a plain file or folder in its place. ${outside("link")}`;

/** The close of a refusal for a link the rows can't be trusted through. */
export const STRAYED_UNTOLD = `${NOTHING_RUNS} Make the config a plain file in plain folders under the home folder's own .config, reading it first since a command may have written it, or take the config away from where the link leads, and the link with it where a switch writes this machine's settings, since it may write the config there again. ${outside("link")}`;

/** What a link out of the settings does, as its refusal says it. */
export const LEADS_OUT =
	"leads out of the home folder's .config, where the fence keeps nothing from a command";

/** What a link through a second one does, as its refusal says it. */
export const SECOND_LINK =
	"reaches the home folder's .config through a second link, which may lie where the fence keeps nothing from a command";

/** What a link whose target climbs back out of a folder does, as its refusal says it. */
export const CLIMBS_BACK =
	'climbs back with ".." out of a folder it names, which may be a link lying where the fence keeps nothing from a command';

/** A folder row of a made-up tool's. */
export const TOOL = { home: ".local/state/tideline/" };

/** The own config of the home folder `at`. */
export const configOf = (at: string) =>
	join(at, ".config", "pi", "agentic-harness.pi", "config.json");

/** Lay `rows` as the config of the config home `at`. */
export const naming = (at: string, rows: readonly unknown[]): void => {
	const config = join(at, "pi", "agentic-harness.pi", "config.json");
	fs.mkdirSync(dirname(config), { recursive: true });
	fs.writeFileSync(
		config,
		JSON.stringify({ sections: { workplace: { hidden: rows } } }),
	);
};
