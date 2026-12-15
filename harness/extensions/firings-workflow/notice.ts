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
import { type Notice, notify } from "../../lib/internal/away/notify.ts";
import { WARMER } from "../../lib/internal/firings/rest.ts";
import type { Silence } from "../../lib/internal/firings/silence.ts";
import { count } from "../../lib/ui/count.ts";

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
			(silence.why === undefined
				? ""
				: ` Why, as idle warming gives it: ${silence.why}.`) +
			" There is nothing to press: ask a session to mend it.",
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
