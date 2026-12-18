/**
 * What a look may open, by its kind: the one rule show_person holds a
 * look's target to, and a look read from outside is held to as well, so
 * the person's launcher never opens a target that rule would refuse.
 */

import { isSessionId } from "../../core/session/roster.ts";
import { sessionAddress } from "../address.ts";

/** The scheme of a link the person's desktop hands their launcher. */
const LAUNCHER_LINK = "mycelium:";

/**
 * A name such a link carries, as the desktop's handler takes one: a
 * letter or a digit first, so it is never read as an option, then
 * letters, digits, dots, hyphens and underscores, 64 in all at most.
 */
const NAME = "[A-Za-z0-9][A-Za-z0-9._-]{0,63}";

/**
 * The places of the person's launcher a page's link may name, held
 * here once, each as its link is written, with ADDRESS, ID or NAME
 * standing for the step that names which cell, quest or budget. The
 * other end is the launcher's own list of them (core's
 * modules/quickshell/launcher/Mycelium.js, beside `linked`), which
 * the desktop's handler for the scheme (modules/quickshell/
 * mycelium-link) says to the launcher's `place`. The two lists are
 * to stay equal, string for string: a place added there opens for a
 * look once it is added here, and the launcher's side reads this one
 * by its name in this file, so neither moves without that side.
 * That handler follows more links than these: one that talks to a
 * cell, goes to it, carries it home or starts work acts for the
 * person, and a look only ever opens something for them to read, so
 * none of those is here. A link is held to its plainest writing, with
 * no slashes after the scheme and no machine, query or fragment, so
 * one place folds as one look.
 */
const LAUNCHER_PLACES = [
	"mycelium:",
	"mycelium:health",
	"mycelium:footprint",
	"mycelium:footprint/node",
	"mycelium:cell/ADDRESS/page",
	"mycelium:quest/ID",
	"mycelium:budget/NAME",
] as const;

/**
 * What a step that names which one may be, by the word that stands
 * for it in a place's written link: a cell's address in capitals and
 * digits, twelve at most, and a quest's id or a budget's name.
 */
const NAMING_STEPS: Readonly<Record<string, string>> = {
	ADDRESS: "[A-Z0-9]{1,12}",
	ID: NAME,
	NAME,
};

/** The whole links a place written as `place` is opened by. */
function linksOf(place: string): RegExp {
	const steps = place
		.split("/")
		.map((step) =>
			Object.hasOwn(NAMING_STEPS, step) ? NAMING_STEPS[step] : step,
		);
	return new RegExp(`^${steps.join("/")}$`);
}

/** The links that open a place of the launcher, one shape for each place. */
const PLACE_LINKS: readonly RegExp[] = LAUNCHER_PLACES.map(linksOf);

/**
 * Whether `target` is a link to a place of the launcher, in its
 * plainest writing: what a page may open by beside a web address,
 * and what a launcher opens of a look read from another machine.
 */
export function launcherPlace(target: string): boolean {
	return PLACE_LINKS.some((links) => links.test(target));
}

/** The places a link may name, as a refusal lists them. */
function placesSaid(): string {
	const said = LAUNCHER_PLACES.map((place) =>
		place === LAUNCHER_LINK ? `${place} alone` : place,
	);
	return `${said.slice(0, -1).join(", ")} or ${said.at(-1)}`;
}

/**
 * Why a page can't open by `target`, or nothing when it can: a web
 * address, or a link to one of the launcher's places. Anything else
 * under the launcher's scheme is told which places open, since the
 * desktop would follow it or let it go where no session could see.
 */
function pageRefusal(target: string): string | undefined {
	if (/^https?:\/\//.test(target)) return undefined;
	if (!target.trim().toLowerCase().startsWith(LAUNCHER_LINK)) {
		return "A page opens by its URL.";
	}
	if (launcherPlace(target)) return undefined;
	return `A ${LAUNCHER_LINK} link opens as a page only where it names a place the launcher opens: ${placesSaid()}.`;
}

/**
 * Why show_person refuses `target` for a look of `kind`, or nothing
 * when it opens: a pull request by its web address, a page by its web
 * address or by its link where it is a place of the launcher, a file
 * by its absolute path, so an editor never reads one as an option.
 */
export function targetRefusal(
	kind: string,
	target: string,
): string | undefined {
	if (kind === "page") return pageRefusal(target);
	if (kind === "pr" && !/^https?:\/\//.test(target)) {
		return "A pull request opens by its URL.";
	}
	if (kind === "file" && !target.startsWith("/")) {
		return "A file opens by its absolute path.";
	}
	return undefined;
}

/**
 * How the last sentence of a look's refusal opens: the call that takes
 * the look, by the tool's name and the part to change, so a session
 * refused is told what to send next and never left with the rule alone.
 */
export const CALL_AGAIN = "Call show_person again with";

/**
 * What a look's target is said as in that call, by the look's kind. A
 * terminal's says both names show_person takes: any session's id, and
 * for the session's own terminal the mesh address it signs with, the
 * one name of itself a session is told.
 */
const TARGET_SAID: Readonly<Record<string, string>> = {
	pr: "the pull request's URL, beginning https://",
	page: "the page's URL, beginning https://, or a mycelium: link to a place the launcher opens",
	file: "the file's absolute path, beginning with a slash",
	diff: "the diff's URL, beginning https://, or its file's absolute path, beginning with a slash",
	terminal:
		"the session's id, or this session's own mesh address for its own terminal",
};

/** The call that takes a look of `kind` refused for what it opens. */
export function targetCall(kind: string): string {
	// A kind's own entry alone: a word every object carries is no kind.
	const said = Object.hasOwn(TARGET_SAID, kind) ? TARGET_SAID[kind] : undefined;
	return `${CALL_AGAIN} target set to ${said ?? "what it opens"}.`;
}

/** The session saying a look: its id, and the address it signs with. */
export interface Sayer {
	readonly session: string;
	readonly signature: string;
}

/**
 * What a look of `kind` at `target` opens when `sayer` says it: a
 * terminal named by one of the sayer's own mesh addresses, the one it
 * signs with or its session's own, is its own session's, by its id,
 * and anything else is as it was named. A session is told its address
 * on every line of the mesh and its id on none, so a look at its own
 * terminal named the one thing it knew and was refused (10 December).
 * The id is the tool's to hold.
 */
export function ownTerminal(
	kind: string,
	target: string,
	sayer: Sayer,
): string {
	if (kind !== "terminal") return target;
	const named = target.trim().replace(/^@/, "").toUpperCase();
	if (named === "") return target;
	const own = [sayer.signature, sessionAddress(sayer.session)];
	return own.some((address) => address.toUpperCase() === named)
		? sayer.session
		: target;
}

/**
 * Why a look of `kind` read from another machine can't open `target`,
 * or nothing when it can: whatever show_person refuses, and beyond it
 * a diff that is neither a web address nor an absolute path, and a
 * terminal that names no session by its id, since nobody on this
 * machine checked what such a look's session wrote (48BD93D0, 3
 * December, R-room-look-target-unheld).
 */
export function outsideTargetRefusal(
	kind: string,
	target: string,
): string | undefined {
	const refused = targetRefusal(kind, target);
	if (refused) return refused;
	if (kind === "diff" && !/^(?:https?:\/\/|\/)/.test(target)) {
		return "A diff opens by its URL or its absolute path.";
	}
	if (kind === "terminal" && !isSessionId(target)) {
		return "A terminal opens by its session's id.";
	}
	return undefined;
}
