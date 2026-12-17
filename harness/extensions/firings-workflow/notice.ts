/**
 * What the person is told when a mechanism has gone silent, and how.
 *
 * The road adds nothing to any session: a desktop notice
 * (`lib/internal/away/notify.ts`, quiet where there is no desktop to
 * show it on) and a line in the window of the session that found the
 * silence. A message landing in an idle session is itself a thing that
 * stands a warmer down, and wakes a model for a fault no model can
 * mend. A session with neither a desktop nor a window tells nobody and
 * says so, and the silence is left for one that can
 * (`lib/internal/firings/silence.ts`); until then the file is the
 * road, for whatever reads the machine's counts.
 *
 * A silence somebody was told of is raised once a machine, so this
 * says it once and takes nothing back: the mechanism firing again is
 * what ends it. Nothing the person can press mends a silent
 * mechanism, so the notice ends by saying so and what does: a session
 * asked to.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionCell } from "../../lib/core/session/index.ts";
import { type Notice, notify } from "../../lib/internal/away/notify.ts";
import { firingsFolder, type Held } from "../../lib/internal/firings/kept.ts";
import { LINE_JUDGE, LINE_NEED } from "../../lib/internal/firings/line-need.ts";
import { WARMER } from "../../lib/internal/firings/rest.ts";
import { CLASSIFIER } from "../../lib/internal/firings/selection.ts";
import {
	countHeld,
	type Silence,
	silenceUntold,
} from "../../lib/internal/firings/silence.ts";
import { count } from "../../lib/ui/count.ts";

/**
 * The mechanism's own reason, quoted as `whose` words: it may hold a
 * colon or a full stop of its own. Nothing where it gave none.
 */
const whyAs = (whose: string, silence: Silence) =>
	silence.why === undefined
		? ""
		: ` Why, as ${whose} gives it: «${silence.why}».`;

/** How every notice ends: what the person can do about it. */
const NOTHING_TO_PRESS =
	" There is nothing to press: ask a session to mend it.";

/** What each mechanism's silence says: what stopped, and what that costs. */
const WORDS: Readonly<
	Record<string, { title: string; body: (silence: Silence) => string }>
> = {
	[WARMER]: {
		title: "Idle sessions' caches aren't being warmed",
		body: (silence) =>
			`${count(silence.held, "time")} in the last day an idle session ` +
			"passed the moment a warm was due and none was sent, so its cache " +
			"was left to run out, and a wake after that pays to write the " +
			"whole conversation to the cache again." +
			whyAs("idle warming", silence) +
			NOTHING_TO_PRESS,
	},
	[CLASSIFIER]: {
		title: "Compactions are quoting nothing of what they drop",
		body: (silence) =>
			`${count(silence.held, "compaction")} in the last day had no ` +
			"classifier to choose what to quote, so each kept its summary and " +
			"none of the words it dropped." +
			whyAs("the selection", silence) +
			NOTHING_TO_PRESS,
	},
	[LINE_JUDGE]: {
		title: "The lines you type aren't being read for asks beyond their session",
		body: (silence) =>
			`${count(silence.held, "line")} you typed in the last day ` +
			"went unjudged, so one that asked for something beyond the " +
			"session it was typed to stayed with that session alone." +
			whyAs("the judge", silence) +
			NOTHING_TO_PRESS,
	},
	[LINE_NEED]: {
		title: "Lines you typed that ask beyond their session went nowhere",
		body: (silence) =>
			`${count(silence.held, "line")} you typed in the last day ` +
			"asked for something beyond the session it was typed to, and " +
			"none went to the mesh as a need; each session was told it is " +
			"its own to pass on." +
			whyAs("the mesh", silence) +
			NOTHING_TO_PRESS,
	},
};

/** The notice for `silence`, or none for a mechanism with no words here. */
export function silenceNotice(silence: Silence): Notice | undefined {
	const words = WORDS[silence.mechanism];
	if (!words) return undefined;
	return { title: words.title, body: words.body(silence), urgency: "normal" };
}

/**
 * Tell the person of `silence`: in the window of the session that
 * found it where it has one, and on the desktop. Answers whether
 * either was reached. Never throws: `ctx` may have been replaced since
 * the silence was found.
 */
export async function raiseSilence(
	silence: Silence,
	ctx: ExtensionContext,
): Promise<boolean> {
	const notice = silenceNotice(silence);
	if (!notice) return false;
	let said = false;
	try {
		if (ctx.hasUI) {
			ctx.ui.notify(`${notice.title}. ${notice.body}`, "warning");
			said = true;
		}
	} catch {
		// A context the session replaced throws on use; the desktop is next.
	}
	const shown = await notify(notice).catch(() => undefined);
	return said || shown !== undefined;
}

/** The last line the session `id` set out to keep, once it is kept. */
const keeping = (id: string) =>
	sessionCell<Promise<void>>("agentic-harness.pi/firings-keeping", id);

/**
 * Run `keep` after whatever the session `id` is already keeping. A
 * rest and a compaction can be counted in one moment, and two writers
 * that both find the file past its bound would both move it aside,
 * the second over what the first moved. Only the keeping is waited
 * for, never the telling, which a desktop may hold.
 */
function inTurn<T>(id: string, keep: () => Promise<T>): Promise<T> {
	const cell = keeping(id);
	const kept = (cell.get() ?? Promise.resolve()).then(keep);
	cell.set(
		kept.then(
			() => undefined,
			() => undefined,
		),
	);
	return kept;
}

/**
 * Keep `row` in the machine's file, after whatever its session is
 * already keeping, and, where it completes a silence, tell the
 * person; a silence nobody could be told of is left for a session
 * that can. Never throws: the count is all that is lost.
 */
export async function countAndTell(
	row: Held,
	ctx: ExtensionContext,
): Promise<void> {
	try {
		const folder = firingsFolder();
		const silence = await inTurn(row.session, () => countHeld(folder, row));
		if (!silence) return;
		if (!(await raiseSilence(silence, ctx))) {
			await silenceUntold(folder, silence.mechanism);
		}
	} catch {
		// Whatever went wrong, the count is all that is lost.
	}
}
