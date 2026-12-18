/**
 * What the strip says by itself of the whole of a session's hypha,
 * beyond how many of its changes are on trunk (`count.ts`): how far
 * those came, and what its record still holds open.
 *
 * The strip's three lines are a session's own words, and they say its
 * last step. In the fortnight to 18 December Joel typed twelve lines
 * asking a cell where it stood, nine of them worded «where are we» or
 * «where things stand», every one at a window whose strip showed a
 * Now line and a wait. What he asked for was the whole, which no line
 * of a session's says and its records do.
 *
 * Two things are read, on a clock of the strip's own so they move in
 * a window whose session takes no turn. How far the hypha's landings
 * came against the machines he works at (`lib/mesh/own-record.ts`) is
 * said beside the count: a change on trunk is not one he can use. And
 * what the seal would hold a conclude on (`lib/mesh/open-on-quest.ts`)
 * is a row of its own, Open: the items of its plan left unchecked, the
 * hyphae under it still live and what it has waiting on him. Its open
 * changes are left to the count, which says them already.
 *
 * Neither says what it doesn't know. A landing no machine's build can
 * be held against is said as nothing, never as not there, and a kind
 * of open thing that can't be read is left out. The host is asked what
 * each build holds of a trunk where that isn't kept yet, so a machine
 * that took a merge is read as holding it at the look after.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import type { OpenOnQuest } from "../../lib/mesh/open-on-quest.ts";
import type { OwnReading } from "../../lib/mesh/own-reading.ts";
import { ownLeft, ownReach } from "../../lib/mesh/own-record.ts";
import { count } from "../../lib/ui/count.ts";
import { askWhatBuildsHold, type LandingPlaces } from "./reading.ts";

/** How often a session reads the whole of its hypha again. */
export const WHOLE_EVERY_MS = 5 * 60_000;

/** How long the node is given to say what the machines are built from. */
const BUILT_WAIT_MS = 2_000;

/** What the strip says of the whole, each where there is something to say. */
export interface Whole {
	/** How far the changes on trunk came, said beside their count. */
	readonly reach?: string;
	/** What the hypha's record holds open, the Open row's words. */
	readonly open?: string;
}

/**
 * How far a hypha's landings came, in the count's words: how many are
 * not on a machine of the person's yet, or that those on trunk are.
 * Nothing where none is known either way, so a landing that can't be
 * held against a build is never said as not there.
 */
export function reachSaid(landed: OwnReading["landed"]): string | undefined {
	if (landed.mergedOnly > 0) {
		return `${landed.mergedOnly} not on your machines yet`;
	}
	if (landed.reached === 0) return undefined;
	if (landed.unknown > 0) return `${landed.reached} on your machines`;
	return landed.reached === 1 ? "on your machines" : "all on your machines";
}

/**
 * What `open` holds, in the Open row's words: the plan's items left,
 * the hyphae under it still live and what waits on the person, each
 * where it is known and above none. Its changes are the count's to
 * say. Nothing where none of the three holds anything.
 */
export function openSaid(open: OpenOnQuest): string | undefined {
	const said = [
		open.planUnchecked ? count(open.planUnchecked, "plan item") : undefined,
		open.liveChildren
			? `${count(open.liveChildren, "hypha", "hyphae")} under it`
			: undefined,
		open.waiting ? `${open.waiting} waiting on you` : undefined,
	].filter((one) => one !== undefined);
	return said.length === 0 ? undefined : said.join(", ");
}

/**
 * The whole of the hypha `session` is on at `now`, read from `places`,
 * or nothing where it is on none. A node that says no build leaves how
 * far its landings came unsaid. A session's record, or its hypha's
 * place, that is there and can't be read throws.
 */
export async function wholeFor(
	session: string,
	places: LandingPlaces,
	now: number,
): Promise<Whole | undefined> {
	const quest = await places.questOf(session);
	if (quest === undefined) return undefined;
	const [quests, built = []] = await Promise.all([
		places.questsOf(quest),
		// A node that can't be asked says no build, as one that is silent.
		places.built(BUILT_WAIT_MS).catch(() => undefined),
	]);
	const record = {
		quests,
		ownChanges: places.ownChanges,
		waiting: places.waiting,
	};
	const kept = { trunkHeld: places.trunkHeld, built };
	const reach = reachSaid(ownReach(places.ownChanges, quest, kept));
	askWhatBuildsHold(places, built, quest, now);
	const open = openSaid(ownLeft(record, quest).open);
	return {
		...(reach === undefined ? {} : { reach }),
		...(open === undefined ? {} : { open }),
	};
}

/**
 * Have each session `pi` starts read the whole of its hypha as it
 * starts and every `everyMs` after, and call `moved` where what it
 * says differs from the read before. Only a session somebody can
 * read, on a screen or in a host. A read that fails keeps what the
 * last one said, and the timer never holds pi open. Answers what the
 * session's last read said.
 */
export function wholeWatch(
	pi: Pick<ExtensionAPI, "on">,
	places: LandingPlaces,
	moved: (ctx: ExtensionContext) => void,
	everyMs: number = WHOLE_EVERY_MS,
): () => Whole | undefined {
	let timer: ReturnType<typeof setInterval> | undefined;
	let whole: Whole | undefined;
	let started = 0;
	const stop = () => {
		clearInterval(timer);
		timer = undefined;
		started += 1;
	};
	const look = async (ctx: ExtensionContext, start: number) => {
		const session = ctx.sessionManager.getSessionId();
		const next = await wholeFor(session, places, Date.now());
		// A session started again since reads its own.
		if (start !== started) return;
		const same = next?.reach === whole?.reach && next?.open === whole?.open;
		whole = next;
		if (!same) moved(ctx);
	};
	pi.on("session_start", (_event, ctx) => {
		stop();
		whole = undefined;
		if (!ctx.hasUI && !hosted()) return;
		const start = started;
		const again = () => {
			look(ctx, start).catch(() => {
				// Unreadable now: what was said stands until the next read.
			});
		};
		timer = setInterval(again, everyMs);
		timer.unref();
		again();
	});
	pi.on("session_shutdown", stop);
	return () => whole;
}
