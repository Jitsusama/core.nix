/**
 * Where this machine works, as what gives work its turn or refuses it
 * asks it: the person's own machine for the guards that refuse work
 * there, the projects whose runs are timed for the queue, and the
 * heavy builders and heavy checkouts only a place knows.
 *
 * The package holds no place's names, so each is told by its config's
 * `workplace` section (`lib/internal/workplace`). It is read when
 * asked, each time: one set or mended while a session runs counts at
 * its next command, and one that broke for a moment undoes nothing
 * after it.
 *
 * A machine told nothing does without: its guards refuse nothing, as
 * on any machine that isn't the person's own, and none of its runs is
 * timed. Where the config tried to tell one of the two and it can't be
 * read, the same holds for that one, since nothing says whose machine
 * this is or which projects are timed: a refusal there would stop
 * every heavy build on a cloud machine for a fault its builder can't
 * mend. What the fault spared is read as written, so a slip in the
 * timed projects turns off no refusal.
 *
 * The heavy work is the one part with something to fall back on: a
 * key the config doesn't tell, or tried to and can't be read, is read
 * as the queue knew it before a config could tell it
 * (`told-before.ts`, which says why and when that ends), so a machine
 * whose config is older than its harness orders its work as it did.
 * It is read so only here, where a machine's config is: what reads a
 * command is handed the lists, and handed none reads nothing as heavy.
 *
 * Of a key that can't be read the person is told,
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
	type Heavy,
	type HeavyKey,
	type SettledPlace,
	settledPlace,
	whyNoHeavy,
} from "../workplace/heavy.ts";
import {
	type KeyUnread,
	UNREAD_CONFIG,
	type Workplace,
	whyUnread,
} from "../workplace/workplace.ts";
import type { Told } from "./told.ts";
import { BEFORE_TOLD } from "./told-before.ts";

/** The place a machine's config tells of: whose it is, its timed projects, its heavy work. */
export type Place = Workplace & Heavy;

/** The place as this machine's config tells it now, for a session. */
export type ToldWorkplace = (ctx: AsideContext) => Promise<Place>;

/** What a config that didn't load settles: every key unread. */
const UNREAD_PLACE: SettledPlace = {
	unread: {
		...UNREAD_CONFIG.unread,
		heavyBuilders: "config",
		heavyCheckouts: "config",
	},
};

/**
 * The heavy work as `settled` tells it, each key it doesn't tell read
 * as the queue knew it before a config could (`told-before.ts`).
 */
export function heavyOf(settled: Heavy): Required<Heavy> {
	return {
		heavyBuilders: settled.heavyBuilders ?? BEFORE_TOLD.heavyBuilders,
		heavyCheckouts: settled.heavyCheckouts ?? BEFORE_TOLD.heavyCheckouts,
	};
}

/**
 * The place as this machine's config tells it at each asking: nothing
 * of what the config tried to tell and can't be read, which the
 * session's person is warned of. A read that fails, thrown or
 * rejected, is a config that couldn't be read, never a shell call that
 * fails.
 */
export function toldWorkplace(
	place: () => Promise<SettledPlace> = settledPlace,
): ToldWorkplace {
	// The fault last said, so the same one is said once and another,
	// as a config mended only halfway, is said anew (council 000028,
	// F56). A good read forgets it.
	let said: string | undefined;
	return async (ctx) => {
		let settled: SettledPlace;
		try {
			settled = await place();
		} catch {
			settled = UNREAD_PLACE;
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
			...heavyOf(settled),
		};
	};
}

/**
 * What a config that can't be read costs this machine, as its person
 * is told: what goes without, why, and where the file is. Nothing for
 * a config read whole.
 */
function warningOf(settled: SettledPlace): string | undefined {
	const {
		ownMachine: own,
		timedProjects: timed,
		heavyBuilders: builders,
		heavyCheckouts: checkouts,
	} = settled.unread ?? {};
	const said = [
		...(own !== undefined && own === timed
			? // One fault took both, so it is said once for the two.
				[
					`${UNREFUSED}, and none of its runs is timed: ${whyUnread(own, ["ownMachine", "timedProjects"])}, so nothing says ${WHOSE} or ${WHICH}.`,
				]
			: [unrefused(own), untimed(timed)]),
		...(builders !== undefined && builders === checkouts && builders !== "shape"
			? // One fault took both, and names neither's shape.
				[`${asBefore("builders and checkouts")}: ${whyUnread(builders, [])}.`]
			: [
					unheavy("heavyBuilders", "builders", builders),
					unheavy("heavyCheckouts", "checkouts", checkouts),
				]),
	].filter((line) => line !== undefined);
	return said.length === 0
		? undefined
		: `${said.join(" ")} \`quest config\` names the file.`;
}

const UNREFUSED =
	"No heavy build and no elsewhere run is refused on this machine";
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

/** What a machine whose heavy `what` went unread reads instead. */
function asBefore(what: string): string {
	return `This machine's heavy ${what} are read as the queue knew them before a config told any`;
}

/** What a machine whose heavy builders or checkouts went unread reads instead, and why. */
function unheavy(
	key: HeavyKey,
	what: string,
	how: KeyUnread | undefined,
): string | undefined {
	return how === undefined
		? undefined
		: `${asBefore(what)}: ${whyNoHeavy(how, key)}.`;
}

/**
 * What this machine's config tells the queue of its place now, for
 * reading what kind of work a command is: the words that name a timed
 * project's folder, none where the config tells none or can't be
 * read, and the heavy builders and checkouts ({@link heavyOf}). It
 * warns nobody: what keeps the session's queue says a config that
 * can't be read (`toldWorkplace`), and this is for a reader beside it.
 */
export async function toldByConfig(
	place: () => Promise<SettledPlace> = settledPlace,
): Promise<Told> {
	try {
		const settled = await place();
		const { timedProjects } = settled;
		return {
			...(timedProjects === undefined ? {} : { timedProjects }),
			...heavyOf(settled),
		};
	} catch {
		return heavyOf({});
	}
}
