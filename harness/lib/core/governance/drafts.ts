/**
 * The drafts kept beside the learned rules: what a refused filing
 * leaves, so a lesson is not lost with the refusal.
 *
 * A rule is filed only on a line the person typed in answer to a
 * reply that showed it (extensions/correction-capture). One that was
 * not is kept here in its own file, where the session that drafted
 * it, or a later one on the machine, reads it by asking and files it
 * once the person has answered. A draft is nobody's rule: it is never
 * rendered into a prompt, and a list of the rules only counts them.
 *
 * The file holds the newest {@link DRAFTS_MOST}, since what a session
 * was talked into drafting could otherwise grow it without end, and
 * the same words are kept once, as they were kept last.
 */

import { randomBytes } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

/** The most drafts the file keeps, the newest. */
export const DRAFTS_MOST = 50;

/**
 * Why a draft was not filed: nobody `unanswered` a reply that showed
 * it; its session's commands run `strict`, it runs for `another's`,
 * or its start has `no-person`; or its machine's rules are `fed`
 * from another's, where only their source files one.
 */
export type NotFiled =
	| "unanswered"
	| "strict"
	| "another's"
	| "no-person"
	| "fed";

/** A rule's words kept unfiled. */
export interface KeptDraft {
	/** A short id, its own within the file. */
	readonly id: string;
	/** The rule as it would be filed. */
	readonly text: string;
	/** When it was kept, as an ISO time. */
	readonly keptAt: string;
	readonly why: NotFiled;
	/** The session that asked to file it. */
	readonly session?: string;
	/** The hypha that session extended. */
	readonly hypha?: string;
	/**
	 * When the person typed the line that answered a reply showing it,
	 * as an ISO time, where they did and it still could not be filed.
	 */
	readonly answered?: string;
}

/** A draft to keep, without what the store assigns. */
export type NewDraft = Omit<KeptDraft, "id" | "keptAt">;

/** The drafts kept in one file. */
export interface DraftStore {
	/** Every draft, oldest first. */
	list(): KeptDraft[];
	/** Keep a draft, in place of any with the same words. */
	keep(draft: NewDraft): KeptDraft;
	/** Drop each draft whose words are among `texts`. */
	drop(texts: readonly string[]): void;
}

const WHYS: readonly string[] = [
	"unanswered",
	"strict",
	"another's",
	"no-person",
	"fed",
];

/** Whether `value` reads as a draft the store kept. */
function isDraft(value: unknown): value is KeptDraft {
	const draft = value as Partial<KeptDraft> | null;
	return (
		typeof draft === "object" &&
		draft !== null &&
		typeof draft.id === "string" &&
		typeof draft.text === "string" &&
		typeof draft.keptAt === "string" &&
		typeof draft.why === "string" &&
		WHYS.includes(draft.why)
	);
}

/** The drafts the file at `path` holds, none where it reads as no list. */
function read(path: string): KeptDraft[] {
	try {
		const parsed: unknown = JSON.parse(readFileSync(path, "utf8"));
		return Array.isArray(parsed) ? parsed.filter(isDraft) : [];
	} catch {
		// No file yet, or one that is no JSON: no draft is kept.
		return [];
	}
}

/** Write `drafts` whole, so a reader never sees half of them. */
function write(path: string, drafts: readonly KeptDraft[]): void {
	mkdirSync(dirname(path), { recursive: true });
	const tmp = join(
		dirname(path),
		`.drafts.${randomBytes(4).toString("hex")}.tmp`,
	);
	writeFileSync(tmp, `${JSON.stringify(drafts, null, 2)}\n`, "utf8");
	renameSync(tmp, path);
}

/**
 * Open the drafts kept in the file at `path`. Every call reads
 * through to the file, as the rule store does, so two sessions see
 * each other's drafts.
 */
export function openDraftStore(path: string): DraftStore {
	return {
		list() {
			return read(path);
		},
		keep(draft) {
			const text = draft.text.trim();
			const kept: KeptDraft = {
				...draft,
				id: randomBytes(4).toString("hex"),
				text,
				keptAt: new Date().toISOString(),
			};
			const others = read(path).filter((one) => one.text !== text);
			write(path, [...others, kept].slice(-DRAFTS_MOST));
			return kept;
		},
		drop(texts) {
			const gone = new Set(texts.map((text) => text.trim()));
			const current = read(path);
			const next = current.filter((one) => !gone.has(one.text));
			if (next.length !== current.length) write(path, next);
		},
	};
}
