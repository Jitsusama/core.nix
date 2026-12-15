/**
 * What the person is told when a mechanism has gone silent, and how.
 *
 * The road adds nothing to any session: a desktop notice
 * (`lib/internal/away/notify.ts`, quiet where there is no desktop to
 * show it on) and a line in the window of the session that found the
 * silence. A message landing in an idle session is itself a thing that
 * stands a warmer down, and wakes a model for a fault no model can
 * mend. On a machine with no desktop the file is the road: whatever
 * reads the machine's counts reads the silence's mark beside them.
 *
 * A silence is raised once a machine (`lib/internal/firings/silence.ts`),
 * so this says it once and takes nothing back: the mechanism firing
 * again is what ends it.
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
			"was left to run out; a wake after that writes the whole " +
			"conversation to the cache again." +
			(silence.why === undefined ? "" : ` Idle warming says: ${silence.why}.`),
	},
};

/** The notice for `silence`, or none for a mechanism with no words here. */
export function silenceNotice(silence: Silence): Notice | undefined {
	const words = WORDS[silence.mechanism];
	if (!words) return undefined;
	return { title: words.title, body: words.body(silence), urgency: "normal" };
}

/**
 * Tell the person of `silence`: on the desktop, and in the window of
 * the session that found it where it has one. Never waited on, and
 * never throws: `ctx` may have been replaced since the silence was
 * found, and a notice nobody could be shown is only a notice lost.
 */
export function raiseSilence(silence: Silence, ctx: ExtensionContext): void {
	const notice = silenceNotice(silence);
	if (!notice) return;
	void notify(notice).catch(() => undefined);
	try {
		if (ctx.hasUI) ctx.ui.notify(`${notice.title}. ${notice.body}`, "warning");
	} catch {
		// A context the session replaced throws on use; the desktop was told.
	}
}
