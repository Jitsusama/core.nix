/**
 * The kinds of work a session is started for, and which model each
 * runs on on a machine.
 *
 * A session may be started on a role in a model's place: `role/find`
 * goes wherever a model's name does (pi's `--model`, a settings
 * default, `/model`), and the machine the session starts on reads its
 * own table for what the role runs on there. So one start works on a
 * machine with three makers' models and on a machine with one maker's.
 *
 * A table gives each role its candidates in order, each a provider, a
 * model id and an effort after a colon:
 *
 *     { "table": { "find": ["anthropic/claude-opus-5-5:high",
 *                           "openai/gpt-6.3-astra:high"] } }
 *
 * The first whose model the session can ask is taken. A role with no
 * candidate the session can ask, or one the table leaves out, resolves
 * to nothing, and its caller falls back to what the machine starts a
 * session on with no model named.
 */

import { isRecord } from "../internal/record.ts";
import { isThinkingLevel, type ThinkingLevel } from "../thinking/index.ts";

/** The provider a role is listed under, as a model's name: `role/find`. */
export const ROLE_PROVIDER = "role";

/**
 * The entry a session's log keeps of the role it was started under:
 * written once, before its first request, by whoever moved it onto
 * what the role runs on. Its `role` is the role's name.
 */
export const ROLE_ENTRY = "started-on-role";

/** The roles, and the work each is for. */
export const WORK_ROLES = {
	build: "change code, plan, review a change, or research that must be right",
	find: "find a fault's cause, or answer a question about code or a running system",
	lead: "put work to other sessions, weigh what they answer, and decide",
	config:
		"a settings change, reading a screen, a few lines on where things stand",
	report:
		"a report for a reader who was not there, or research from documentation",
	list: "a long list of like items worked unattended",
	watch: "wait on something and say when it moves",
} as const;

/** One of the roles. */
export type WorkRole = keyof typeof WORK_ROLES;

/** Whether `word` is one of the roles. */
export function isWorkRole(word: string): word is WorkRole {
	return Object.hasOwn(WORK_ROLES, word);
}

/** Every role, in the order they are said. */
export const WORK_ROLE_NAMES: readonly WorkRole[] =
	Object.keys(WORK_ROLES).filter(isWorkRole);

/** A model and the effort it is asked at. */
export interface RoleCandidate {
	readonly provider: string;
	readonly id: string;
	/** The effort, where the candidate names one. */
	readonly level?: ThinkingLevel;
}

/** A table: the candidates of each role it names, first to last. */
export type RolesTable = Readonly<
	Partial<Record<WorkRole, readonly RoleCandidate[]>>
>;

/** What a role resolves to on a machine. */
export interface ResolvedRole {
	readonly role: WorkRole;
	/** What it runs on, or nothing where the session can ask none of its candidates. */
	readonly candidate?: RoleCandidate;
	/** Which of the role's candidates it is, from zero; -1 where it is none of them. */
	readonly rank: number;
	/** The candidates ahead of it that the session can't ask, as written. */
	readonly passed: readonly string[];
}

/**
 * `provider/id[:level]` read: split at the first slash, since a model's
 * id may hold slashes, and at the last colon only where an effort
 * follows it, since an id may hold colons too.
 */
export function candidateFrom(word: string): RoleCandidate | undefined {
	const slash = word.indexOf("/");
	if (slash <= 0 || slash === word.length - 1) return undefined;
	const colon = word.lastIndexOf(":");
	const ending = colon > slash ? word.slice(colon + 1) : "";
	const level = isThinkingLevel(ending) ? ending : undefined;
	const id = word.slice(slash + 1, level === undefined ? undefined : colon);
	if (id.length === 0) return undefined;
	return {
		provider: word.slice(0, slash),
		id,
		...(level === undefined ? {} : { level }),
	};
}

/** A candidate as it is written. */
export function candidateWord(candidate: RoleCandidate): string {
	const level = candidate.level === undefined ? "" : `:${candidate.level}`;
	return `${candidate.provider}/${candidate.id}${level}`;
}

const SHAPE =
	"a provider and a model id with a slash between, and an effort after a colon where one is meant, such as anthropic/claude-opus-5-5:high";

/** A list of candidates read, or nothing where any of it is out of shape. */
function candidatesFrom(words: unknown): RoleCandidate[] | undefined {
	if (!Array.isArray(words)) return undefined;
	const read = words.map((word: unknown) =>
		typeof word === "string" ? candidateFrom(word) : undefined,
	);
	const whole = read.filter((one) => one !== undefined);
	return whole.length === read.length ? whole : undefined;
}

/**
 * A table read from `value`, as the package's own file and a machine's
 * config both hold one, each complaint opening with `where`. Nothing
 * at all is a table that names no role. A role the package has no word
 * for, a key beside `table` and a candidate out of shape are each
 * refused by name rather than dropped, since a table read in part
 * would run a role on a model its writer did not choose.
 */
export function parseRolesTable(
	value: unknown,
	where: string,
): { ok: true; value: RolesTable } | { ok: false; error: string } {
	if (value === undefined) return { ok: true, value: {} };
	if (!isRecord(value)) {
		return { ok: false, error: `${where} must be an object` };
	}
	const stray = Object.keys(value).find((key) => key !== "table");
	if (stray !== undefined) {
		return {
			ok: false,
			error: `${where} holds ${stray}, and only table is read`,
		};
	}
	const rows = value.table ?? {};
	if (!isRecord(rows)) {
		return { ok: false, error: `${where}.table must be an object` };
	}
	const table: Partial<Record<WorkRole, readonly RoleCandidate[]>> = {};
	for (const [role, words] of Object.entries(rows)) {
		if (!isWorkRole(role)) {
			return {
				ok: false,
				error: `${where}.table names ${role}, which is none of ${WORK_ROLE_NAMES.join(", ")}`,
			};
		}
		const candidates = candidatesFrom(words);
		if (candidates === undefined) {
			return {
				ok: false,
				error: `${where}.table.${role} must be a list, each ${SHAPE}`,
			};
		}
		table[role] = candidates;
	}
	return { ok: true, value: table };
}

/**
 * What `role` runs on: its first candidate `has` answers for. A start
 * whose first choice could not be reached asks again with a `has` that
 * answers for none that failed.
 */
export function resolveRole(
	table: RolesTable,
	role: WorkRole,
	has: (candidate: RoleCandidate) => boolean,
): ResolvedRole {
	const passed: string[] = [];
	for (const [rank, candidate] of (table[role] ?? []).entries()) {
		if (has(candidate)) return { role, candidate, rank, passed };
		passed.push(candidateWord(candidate));
	}
	return { role, rank: -1, passed };
}
