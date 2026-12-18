/**
 * The person's key on an approval of a session's, read as something
 * of theirs come for the question that stands beside it.
 *
 * A standing question said again as another ask is a new ask only
 * where something of its person's reached the session since it rose
 * (kept-wants.ts), and that was a line or a pick of theirs alone. On
 * 17 December 2026 a session's question rose at 20:59:47Z, its person
 * answered an approval of that session by a key, and at 21:23:28Z the
 * session said another question in its place: the row kept its start
 * and rang nothing, so an ask they had not met stood as one that had
 * waited on them since the first rose.
 *
 * A gate's panel writes one entry as it settles, a guard's report
 * that says the road its answer came by (`lib/ui/panel/panel-answered.ts`),
 * and the guard policy says each on the session's bus. So the key is
 * heard there, and the second it is heard is kept on the question as
 * when theirs first came: the next ask said in its place then ends
 * it, begins at the second it changed, rings and says that time.
 *
 * Only a time is kept. The entry's title, its body, the choice picked
 * and whether a note came are read by nothing here and written
 * nowhere, and the key marks nothing and says nothing: their list
 * shows the question as it stood.
 *
 * Which way they answered is never read, since the key is theirs
 * either way: an entry may say `approved` for Enter with a note its
 * guard took as a refusal, and that changes nothing here. An entry
 * that says `rejected` by the window's road with no key picked and
 * no time on a screen is a panel that was never shown, cancelled by a
 * screen that gave nothing back: nobody pressed a key, and it is
 * counted as none. An Escape of theirs is told from it by the time
 * the panel had the screen, which a panel never shown has none of.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { type GuardReport, onGuardReport } from "../../lib/guardian/report.ts";

/**
 * Whether `report` says the person answered an approval by a key of
 * their own: in its window, where the panel had the screen or a key
 * was picked, or from their list; or, with no panel's answer on it,
 * approved or rejected by a pick where pi draws no panel
 * (`lib/guardian/gate-prompt.ts`). Never a panel a stop or its asker
 * took, which nobody answered.
 */
export function personsKey(report: GuardReport): boolean {
	const answered = report.answered;
	if (answered === undefined) {
		return report.kind === "approved" || report.kind === "rejected";
	}
	if (answered.road === "list") return true;
	if (answered.road !== "window") return false;
	return answered.choice !== undefined || answered.waitedMs > 0;
}

/** What keeps the time a key of the person's came. */
interface KeepsKeys {
	/** Their key came at `at`. */
	keyCame(at: Date): unknown;
}

/**
 * Hear on `bus` each approval of the session's that a key of its
 * person's answered, telling `wanting` the second it is heard, beside
 * a hearing `deaf` stops. A time that can't be kept costs the report
 * nothing: its entry and its telling stand. Answers what stops both.
 */
export function keysHeardToo(
	bus: Pick<EventBus, "on">,
	wanting: KeepsKeys,
	deaf: () => void,
): () => void {
	const unheard = onGuardReport(bus, (report) => {
		if (!personsKey(report)) return;
		try {
			wanting.keyCame(new Date());
		} catch {
			// Unkept, the ask changes in its place, as it did before.
		}
	});
	return () => {
		unheard();
		deaf();
	};
}
