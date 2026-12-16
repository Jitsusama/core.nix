/**
 * Where this machine works, as what gives work its turn or refuses it
 * asks it: the person's own machine for the guards that refuse work
 * there, and the projects whose runs are timed for the queue.
 *
 * The package holds no place's names, so both are told by its config's
 * `workplace` section (`lib/internal/workplace`). It is read when
 * asked, each time, and asked only for a command the answer could
 * change: one set or mended while a session runs counts at its next
 * such command, and one that broke for a moment undoes nothing after
 * it.
 *
 * A machine told nothing does without: its guards refuse nothing, as
 * on any machine that isn't the person's own, and none of its runs is
 * timed. Where the config tried to tell one of the two and it can't be
 * read, the same holds for that one, since nothing says whose machine
 * this is or which projects are timed: a refusal there would stop
 * every World build on a cloud machine for a fault its builder can't
 * mend. What the fault spared is read as written, so a slip in the
 * timed projects turns off no refusal. The person is told instead,
 * once for each way the config breaks: once while it stays broken the
 * same way, and again where it breaks another way or was read since
 * and broke anew. It is said in the reader's fixed words, naming what
 * goes without and no more, with the action that names the file, on
 * the screen where the session has one and on standard error where it
 * has none, so a broken config doesn't pass for one that says nothing.
 * Hand one reader to everything that asks, so one break is said once
 * between them.
 */

import { type AsideContext, asideFor } from "../../ui/aside.ts";
import {
	type KeyUnread,
	type SettledWorkplace,
	settledWorkplace,
	UNREAD_CONFIG,
	type Workplace,
	whyUnread,
} from "../workplace/workplace.ts";
import { mayBeTimed } from "./queue.ts";

/** The place as this machine's config tells it now, for a session. */
export type ToldWorkplace = (ctx: AsideContext) => Promise<Workplace>;

/**
 * The place as this machine's config tells it at each asking: nothing
 * of what the config tried to tell and can't be read, which the
 * session's person is warned of. A read that fails, thrown or
 * rejected, is a config that couldn't be read, never a shell call that
 * fails.
 */
export function toldWorkplace(
	place: () => Promise<SettledWorkplace> = settledWorkplace,
): ToldWorkplace {
	// The fault last said, so the same one is said once and another,
	// as a config mended only halfway, is said anew (council 000028,
	// F56). A good read forgets it.
	let said: string | undefined;
	return async (ctx) => {
		let settled: SettledWorkplace;
		try {
			settled = await place();
		} catch {
			settled = UNREAD_CONFIG;
		}
		const warning = warningOf(settled);
		if (warning !== said) {
			said = warning;
			if (warning !== undefined) asideFor(ctx)(warning, "warning");
		}
		const { ownMachine, timedProjects } = settled;
		return {
			...(ownMachine === undefined ? {} : { ownMachine }),
			...(timedProjects === undefined ? {} : { timedProjects }),
		};
	};
}

/**
 * What a config that can't be read costs this machine, as its person
 * is told: what goes without, why, and where the file is. Nothing for
 * a config read whole.
 */
function warningOf(settled: SettledWorkplace): string | undefined {
	const { ownMachine: own, timedProjects: timed } = settled.unread ?? {};
	const said =
		own !== undefined && own === timed
			? // One fault took both, so it is said once for the two.
				[
					`${UNREFUSED}, and none of its runs is timed: ${whyUnread(own, ["ownMachine", "timedProjects"])}, so nothing says ${WHOSE} or ${WHICH}.`,
				]
			: [unrefused(own), untimed(timed)].filter((line) => line !== undefined);
	return said.length === 0
		? undefined
		: `${said.join(" ")} \`hypha config\` names the file.`;
}

const UNREFUSED =
	"No World build and no elsewhere run is refused on this machine";
const WHOSE = "whether it is the person's own";
const WHICH = "which projects are timed";

/** What a machine whose name went unread goes without, and why. */
function unrefused(how: KeyUnread | undefined): string | undefined {
	return how === undefined
		? undefined
		: `${UNREFUSED}: ${whyUnread(how, ["ownMachine"])}, so nothing says ${WHOSE}.`;
}

/** What a machine whose timed projects went unread goes without, and why. */
function untimed(how: KeyUnread | undefined): string | undefined {
	return how === undefined
		? undefined
		: `None of this machine's runs is timed: ${whyUnread(how, ["timedProjects"])}, so nothing says ${WHICH}.`;
}

/**
 * The words that name a timed project's folder, for reading what kind
 * of work `command` is, as this machine's config tells them now: none
 * for a command that is no timed run or stamp whatever they are, for
 * which nothing is read, and none where the config tells none or can't
 * be read. It warns nobody: what keeps the session's queue says a
 * config that can't be read (`toldWorkplace`), and this is for a reader
 * beside it.
 */
export async function timedProjectsFor(
	command: string,
	place: () => Promise<SettledWorkplace> = settledWorkplace,
): Promise<readonly string[]> {
	if (!mayBeTimed(command)) return [];
	try {
		return (await place()).timedProjects ?? [];
	} catch {
		return [];
	}
}
