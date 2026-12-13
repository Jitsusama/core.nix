/**
 * Which of the extensions' statuses the line says, on pi's own screen
 * and beyond it.
 *
 * Pi draws every status an extension sets. The same line is said in
 * parts on the bus for a window that frames the session (parts.ts),
 * and held from there in the session's presence, which a node may
 * pass, as written, to a viewer on another machine. Who is told how a
 * session's commands are fenced is for the presence's own `fence`
 * field and the node to decide, and a footer passed on as written
 * would say it around them. So a status that says the fence is drawn
 * on pi's own line and never said beyond it, by its key
 * (lib/ui/footer-mark.ts, `staysOnOwnLine`). While one stands, pi
 * keeps its line, since stood down it would be drawn nowhere.
 */

import { staysOnOwnLine } from "../../lib/ui/footer-mark.ts";

/**
 * Each status of `set` that says something, in the order set: every
 * one where the line is `drawn`, pi's own, and where it is `said` in
 * parts only those that may leave pi's own line.
 */
export function statusesOf(
	set: ReadonlyMap<string, string>,
	where: "drawn" | "said",
): string[] {
	return [...set]
		.filter(
			([key, text]) =>
				text.length > 0 && !(where === "said" && staysOnOwnLine(key)),
		)
		.map(([, text]) => text);
}

/** Whether a status of `set` that says something stays on pi's own line. */
export function someStaysOnOwnLine(set: ReadonlyMap<string, string>): boolean {
	return [...set].some(([key, text]) => text.length > 0 && staysOnOwnLine(key));
}
