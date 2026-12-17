/**
 * The standing rules a quest's sessions read: another quest's Context,
 * and its own where that stands.
 *
 * A quest names in its own README the quest whose Context it works
 * to (`works-to`, quest/fields/works-to.ts), and that section, and
 * only it, is put in the prompt of each of its sessions as a
 * standing context (lib/prompt): it freezes into the system prompt at
 * the first turn, and a later edit to the section, or the quest
 * naming another, is said once as a message. The quest so named is
 * told nothing and orders nothing by it.
 *
 * Until that field, only a mark did this: the Context of a hypha
 * marked an orchestrator was pushed into every hypha below it, since
 * each session had been told to read that README before starting and
 * the mission's was 49 KB, of which the Context is about 4 KB. No
 * mark is read now: a hypha that names none reads none.
 *
 * A quest whose README says `context-stands: true` carries its own
 * Context after them, for a session whose whole work is its Context,
 * such as a router: read once by hand, an edit would never reach it.
 */

import { readFileSync, statSync } from "node:fs";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import { extractSection } from "../../../lib/internal/quest/documents/quest-doc.ts";
import {
	WORKS_TO,
	worksTo,
} from "../../../lib/internal/quest/fields/works-to.ts";
import { readmeFor } from "../../../lib/internal/quest/workspace/above.ts";
import type { StandingContextWording } from "../../../lib/prompt/index.ts";

const LABEL = "[Standing rules]";

/** How the standing rules read in the prompt and when they change. */
export const STANDING_RULES: StandingContextWording = {
	// The name session logs already hold it under, so one told before
	// this is not told again.
	customType: "orchestrator-standing-rules",
	inPrompt: (text) => `\n\n${LABEL} ${text}`,
	changed: (text) =>
		text === null
			? `${LABEL} Now: no standing rules apply. This supersedes the standing rules given earlier.`
			: `${LABEL} Now: ${text} This supersedes the standing rules given earlier.`,
};

/**
 * What the rules end with where the named README is a copy a
 * carry brought: an edit made since, on the machine the quest lives
 * on, is not in it.
 */
const CARRIED =
	"These were read from a copy of that README brought here with this session's carry, as old as that carry: the hypha itself lives on another machine, and an edit made there since is not in them.";

/** Reads a quest's README by id, or undefined when it has none. */
export type ReadmeReader = (quest: string) => string | undefined;

/**
 * The standing rules for a session on this quest: the Context section
 * of the hypha its README names as the one it works to, then its own
 * when its README says it stands, or null when neither has any.
 */
export function standingRulesFor(
	quest: string,
	read: ReadmeReader,
): string | null {
	return rulesOf(quest, sourceOf(quest, read), read);
}

/**
 * Whose Context `quest` reads: the hypha its own README names, or
 * none where it names none.
 */
function sourceOf(quest: string, read: ReadmeReader): string | undefined {
	const own = read(quest);
	const said = own ? parseQuestFrontMatter(own)?.frontMatter : undefined;
	return said ? worksTo(said) : undefined;
}

/**
 * The rules of the quest `from` names, said to be `carried` where they
 * were read from a copy, then the quest's own Context where it stands.
 */
function rulesOf(
	quest: string,
	from: string | undefined,
	read: ReadmeReader,
	carried = false,
): string | null {
	const above = from === undefined ? null : namedIn(from, read(from));
	const parts = [
		above !== null && carried ? `${above}\n\n${CARRIED}` : above,
		ownContextOf(quest, read(quest)),
	].filter((part) => part !== null);
	return parts.length === 0 ? null : parts.join("\n\n");
}

/**
 * The standing rules for whichever quest is loaded, read again only
 * when the loaded quest changes, or a README it read or looked for:
 * its own (the name it works to, its own Context) and the one it
 * names. The prompt asks on every
 * turn, so each is only looked at, by where it is read from and when
 * it was written. One that wasn't there is looked for again each
 * time: a room is brought the quests above a session's own after the
 * session first asked, and rules kept as absent until its own README
 * changed were never read. `workspaces` names the quests' scratches:
 * on a machine the session was carried to, the named README
 * is read from the copy its carry laid beside them, where no quest of
 * that id lives here (quest/workspace/above.ts), and the rules say so.
 */
export function standingRules(
	questsRoot: () => string,
	workspaces?: () => string,
): (quest: string | null) => string | null {
	let last:
		| {
				quest: string;
				/** Each README asked for, by quest, as it then stood. */
				read: ReadonlyMap<string, string>;
				rules: string | null;
		  }
		| undefined;
	return (quest) => {
		if (!quest) return null;
		const found = (id: string) =>
			readmeFor(
				questsRoot(),
				id,
				workspaces === undefined
					? undefined
					: { workspaces: workspaces(), quest },
			);
		// Where a README is read from and when it was written: one a carry
		// laid a copy of, or the quests were brought since, stands otherwise.
		const standsAs = (id: string) => {
			const { path } = found(id);
			return `${path} ${modified(path)}`;
		};
		const same =
			last?.quest === quest &&
			[...last.read].every(([id, stood]) => standsAs(id) === stood);
		if (!same || last === undefined) {
			const asked = new Map<string, string>();
			const read: ReadmeReader = (id) => {
				asked.set(id, standsAs(id));
				return textAt(found(id).path);
			};
			const from = sourceOf(quest, read);
			const copy = from === undefined ? undefined : found(from).copy;
			last = { quest, read: asked, rules: rulesOf(quest, from, read, copy) };
		}
		return last.rules;
	};
}

/** The Context section of a README, or nothing where it has none. */
function contextIn(readme: string | undefined): string {
	const body = readme ? parseQuestFrontMatter(readme)?.body : undefined;
	return body ? extractSection(body, "context").join("\n").trim() : "";
}

/**
 * The Context of the quest this one's README names as the one it
 * works to, said as its own choice; that no README of it is here,
 * where none is, since a name that reads nothing would pass unseen.
 */
function namedIn(named: string, readme: string | undefined): string | null {
	const chosen = `This hypha's own README names ${named} as the hypha whose Context it works to (\`${WORKS_TO}\`)`;
	if (readme === undefined) {
		return `${chosen}, and this machine holds no README of it, so none of that Context is here: read it where that hypha lives, or name another with hypha config.`;
	}
	const context = contextIn(readme);
	if (!context) return null;
	return `${chosen}, so that README need not be read for it:\n\n${context}`;
}

function ownContextOf(
	quest: string,
	readme: string | undefined,
): string | null {
	const parsed = readme ? parseQuestFrontMatter(readme) : undefined;
	if (parsed?.frontMatter._extra?.["context-stands"] !== true) return null;
	const context = extractSection(parsed.body, "context").join("\n").trim();
	if (!context) return null;
	return `This hypha, ${quest}, sets these in its own README's Context section, so its README need not be read for them:\n\n${context}`;
}

/** The README at `path`, or nothing where none can be read. */
function textAt(path: string): string | undefined {
	try {
		return readFileSync(path, "utf8");
	} catch {
		// No README, no rules of it.
		return undefined;
	}
}

function modified(path: string): number | undefined {
	try {
		return statSync(path).mtimeMs;
	} catch {
		// The README went away; its rules go with it.
		return undefined;
	}
}
