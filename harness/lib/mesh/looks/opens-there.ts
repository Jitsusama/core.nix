/**
 * Whether the person's launcher opens what a look raised as a want
 * points at, on the machine they read it on. A look from a machine no
 * launcher reads crosses as its session's want (wants.ts), and the
 * launcher opens only what it can open where it runs: a page or a
 * change on the web or of that machine's own sites, a page that is a
 * place of the launcher itself, a file whose words went with it, and
 * a picture kept in its session's own quest. Of any
 * other look it drew a row that led to the look's session, where the
 * person found nothing to read: four times in an hour on 16 December
 * 2026 ("my look list sent me here, what is up?").
 *
 * So this is the launcher's test, said again here for show_person to
 * refuse by: `pointedBy` in its LookWants.js, and `wordless`, `whole`
 * and `sitePage` in its LookCopies.js. A place is one where target.ts
 * says so, the one list the launcher's own is held equal to. The two
 * are held alike by hand:
 * a launcher that comes to open more makes this refuse a look it would
 * have opened, and one that opens less lets through a look whose row
 * it drops.
 */

import type { WantLook } from "../../internal/session/wants.ts";
import { launcherPlace } from "./target.ts";

/** A page or a change on the web, as the launcher's `WEB` reads one. */
const WEB = /^https:\/\/[^\s/]+(?:\/\S*)?$/u;

/**
 * A page of a machine's own sites, as the launcher's `SITE` reads one:
 * it names no account and holds no backslash, and its path, after the
 * slash that opens it, is read apart from what follows a question mark
 * or a hash.
 */
const SITE =
	/^http:\/\/sites\.localhost:8484\/([^\s\\@?#]*)(?:[?#][^\s\\@]*)?$/u;

/** A site's path with a step holding nothing, as the launcher's `EMPTY_STEP`. */
const EMPTY_STEP = /^\/|\/\//u;

/** What a picture's name ends in, as the launcher's `PICTURE`. */
const PICTURE = /\.(?:png|jpe?g|gif|webp|avif|heic|bmp|ico)$/iu;

/** The most characters of a file a want carries, as the launcher's `TEXT_MOST`. */
const TEXT_MOST = 32_000;

/**
 * Whether `target` is a page of a machine's own sites, which a launcher
 * opens from any machine's look, on the machine it is read on and from
 * that machine's sites.
 */
export function sitePage(target: string): boolean {
	const path = SITE.exec(target)?.[1];
	return path !== undefined && !EMPTY_STEP.test(path);
}

/** Whether `name` is a picture's, by how it ends. */
export function namesPicture(name: string): boolean {
	return PICTURE.test(name);
}

/** What a want's look says that decides whether it opens. */
type Crossed = Pick<WantLook, "kind" | "target"> &
	Partial<Pick<WantLook, "text" | "cut" | "bytes" | "binary" | "copy">>;

/**
 * Whether the launcher opens `look`, raised by a session on `quest`,
 * where the person reads it, rather than drawing a row that leads only
 * to the look's session. A diff and a terminal never open there, nor a
 * page or a change named by anything but https or that machine's own
 * sites, but for a page named by the plain link of a place of the
 * launcher. A file opens by its words where any went, at most what a want
 * carries; with none, only as a picture said to be no text, whose
 * whole file is kept in its session's own quest.
 */
export function opensThere(look: Crossed, quest: string | undefined): boolean {
	if (look.kind === "pr" || look.kind === "page") {
		const at = look.target.trim();
		if (WEB.test(at) || sitePage(at)) return true;
		return look.kind === "page" && launcherPlace(look.target);
	}
	if (look.kind !== "file") return false;
	const { text, copy } = look;
	const worded =
		text !== undefined && text.trim() !== "" && text.length <= TEXT_MOST;
	return (
		worded ||
		(look.binary === true &&
			copy !== undefined &&
			copy.quest === quest &&
			namesPicture(copy.path))
	);
}
