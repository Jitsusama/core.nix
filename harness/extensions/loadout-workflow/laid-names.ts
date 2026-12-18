/**
 * The package's skills named through the link a room's node lays its
 * harness under, not by the build a session started on.
 *
 * pi names each skill's file in the prompt's skills section, and says
 * the whole section again when any name in it differs. On a room, a
 * worker machine, the launcher follows its node's link once and hands
 * pi the build it leads to, so every name held that build's own folder
 * in the store, and a seat that started again on the next build was
 * told the section whole though no skill had changed. On 18 December,
 * in the logs of one cloud room up to 07:00Z, seats started on another
 * build 119 times and the section was said again 112 times in 42
 * sessions, about 4,600 tokens each time, and in every one only the
 * build's folder differed; each copy is then read on every call until
 * the next compaction.
 *
 * The link stays as builds change, so a skill is named through it: the
 * name reads the same from one build to the next, and the section is
 * said again only when a skill is added, removed or described anew. A
 * machine whose settings name the package by its install's own link
 * already names them so, and has no node's link to go through.
 *
 * Only a name is changed. What a name leads to is the laid build's
 * copy, which is the running build's but for the moments between a lay
 * and the seat's start on it (reload-workflow's room.ts), when a skill
 * read is the newer text. The folder pi loaded a skill from is left as
 * it was: the fence reads it for what a session may read, and the
 * store the link leads into is in its reach already.
 */

import { existsSync, realpathSync } from "node:fs";
import { dirname, join, sep } from "node:path";
import { packageRoot } from "../../lib/internal/fence/package-root.ts";
import { LAID_HARNESS } from "../../lib/internal/reload/laid.ts";

/** What of a skill is named in the prompt: its file. */
interface Named {
	readonly filePath: string;
}

/** Gives each skill the name the prompt says it by. */
export type LaidNames = <S extends Named>(skills: readonly S[]) => S[];

/**
 * The namer for a session that runs the harness at `running`, on a
 * machine whose node lays its harness under `link`.
 *
 * A skill is named through the link where the link leads to a build
 * beside the running one, in the same store, that holds the skill.
 * Every other is left as pi named it: one from outside the harness,
 * one the laid build lacks, and all of them where no link is laid or
 * the session runs a tree on purpose.
 *
 * A name is worked out once and kept for the runtime, so the section
 * holds still while the node lays builds under a seat that has yet to
 * start again.
 */
export function laidNames(
	running: string = packageRoot(),
	link: string = LAID_HARNESS,
): LaidNames {
	const kept = new Map<string, string>();
	const nameOf = (filePath: string): string => {
		let name = kept.get(filePath);
		if (name === undefined) {
			name = throughLink(filePath, running, link) ?? filePath;
			kept.set(filePath, name);
		}
		return name;
	};
	return (skills) =>
		skills.map((skill) => {
			const filePath = nameOf(skill.filePath);
			return filePath === skill.filePath ? skill : { ...skill, filePath };
		});
}

/** `filePath` as `link` reaches it, or nothing where it doesn't. */
function throughLink(
	filePath: string,
	running: string,
	link: string,
): string | undefined {
	if (!filePath.startsWith(`${running}${sep}`)) return undefined;
	let laid: string;
	let runs: string;
	try {
		laid = realpathSync(link);
		runs = realpathSync(running);
	} catch {
		// No link is laid, or it leads nowhere: nothing to name it through.
		return undefined;
	}
	if (dirname(laid) !== dirname(runs)) return undefined;
	const name = join(link, filePath.slice(running.length + sep.length));
	return existsSync(name) ? name : undefined;
}
