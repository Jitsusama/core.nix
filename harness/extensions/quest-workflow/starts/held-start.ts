/**
 * The session that holds a hypha, told to the launcher before it opens
 * anything for a start on it.
 *
 * A hypha has one live session (sessions/one-at-the-tip.ts), and a
 * start on one a session holds would be refused where that session
 * stands, which the person would meet as a plain error in the window
 * they asked for. So the launcher asks first, through
 * scripts/spawn-decide.ts, and goes to the session named here, waking
 * it where it is parked, rather than start a second.
 *
 * Who holds it is the judge's to say (hypha-holder.ts), and the judge
 * cost a start about 310 ms more on a cloud machine holding 512
 * presences (18 December 2026): it loads the mesh's readers, reads
 * every presence and asks the machine. Most starts are on a hypha no
 * session could hold, so the judge is loaded only where one could: the
 * hypha's record here names a session still attached, or a presence
 * file here says the hypha and no end. Those are what the judge counts
 * from, read as they lie on disk, so a hypha that passes neither has
 * no holder and the start goes on at once. This file decides no holder
 * itself: it only spares the judge where it would find none.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { stateDir } from "../../../lib/internal/paths.ts";
import { loadOnce } from "../../../lib/internal/process/single-flight.ts";
import { isHyphaId } from "../../../lib/internal/quest/creation/id.ts";
import { parseQuestDoc } from "../../../lib/internal/quest/documents/quest-doc.ts";
import { sessionsRead } from "../../../lib/internal/quest/sessions/seat-sessions.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import type { QuestSession } from "../../../lib/quest/index.ts";
import { questWorkflowNow } from "../config.ts";

/** The judge of who holds a hypha, loaded on its first use. */
const holderModule = loadOnce(() => import("./hypha-holder.ts"));

/** A session that holds a hypha, as the launcher is told it. */
export interface Holder {
	/** The address its presence signs with, or `-` where it has none. */
	readonly address: string;
	/** The machine it is on, as its realm names it, or `-` where unknown. */
	readonly machine: string;
	readonly session: string;
	/** `parked` where it rests until it is woken, else `live`. */
	readonly state: "live" | "parked";
}

/** How the session that holds a hypha is asked after. */
export type HolderAsked = (hypha: string) => Promise<Holder | undefined>;

/** The line the launcher reads a holder from: four fields after `held`. */
export function heldLine(holder: Holder): string {
	return `held ${holder.address} ${holder.machine} ${holder.session} ${holder.state}`;
}

/**
 * The sessions the record of `hypha` under `quests` names that are
 * still attached: its README's, with a room's own laid over
 * (seat-sessions.ts). None where it has no record here, since no
 * session of this machine then holds it by one.
 */
export function attachedIn(quests: string, hypha: string): QuestSession[] {
	if (!isHyphaId(hypha)) return [];
	const dir = join(quests, hypha);
	let text: string;
	try {
		text = readFileSync(join(dir, "README.md"), "utf8");
	} catch {
		// No record of the hypha here: nothing to read a session from.
		return [];
	}
	const listed = parseQuestDoc(text)?.frontMatter.sessions ?? [];
	return sessionsRead(dir, listed).filter((one) => one.status !== "detached");
}

/**
 * Whether a presence file in `folder` may be a live cell's on `hypha`:
 * it says the hypha as the one it extends and says no end, or it can't
 * be read as a presence at all, which is the judge's to make of. A
 * folder that can't be listed may hold one too. Wider than the judge,
 * never narrower: the judge counts a presence only where it says the
 * hypha, on one line as every presence is read (lib/mesh/presence.ts),
 * and no end.
 */
export function presenceMaySay(folder: string, hypha: string): boolean {
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch (error) {
		// No folder holds no presence; any other failure may hide one.
		return !(isRecord(error) && error.code === "ENOENT");
	}
	return names.some((name) => {
		if (!name.endsWith(".json")) return false;
		let text: string;
		try {
			text = readFileSync(join(folder, name), "utf8");
		} catch {
			// Gone since the listing, as a session ending takes its file.
			return false;
		}
		let said: unknown;
		try {
			said = JSON.parse(text);
		} catch {
			// Half written, or no presence: not this file's to say it holds none.
			return true;
		}
		if (!isRecord(said) || typeof said.quest !== "string") return false;
		const ended = typeof said.ended === "string" && said.ended !== "";
		return oneLine(said.quest) === hypha && !ended;
	});
}

/**
 * Who holds a hypha on this machine's reading, as it is now: nobody,
 * at once, where no session could, and otherwise the judge's answer.
 */
export function liveHolder(
	env: Readonly<Record<string, string | undefined>>,
): HolderAsked {
	return async (hypha) => {
		const { questsRoot } = await questWorkflowNow();
		const attached = attachedIn(questsRoot, hypha);
		const presences = join(stateDir("mesh-workflow"), "presence");
		if (attached.length === 0 && !presenceMaySay(presences, hypha))
			return undefined;
		const { holderOf, liveHolderFacts } = await holderModule();
		return holderOf(hypha, liveHolderFacts(env, attached));
	};
}
