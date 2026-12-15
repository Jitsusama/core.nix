/**
 * A script file the production cloud gate can't read as calls: a
 * program's, or a shell's too long to read within the budget. It is
 * judged by what its text names.
 */

import { type ReadBudget, withinBudget } from "./cloud-shell.ts";
import {
	type CloudJudgement,
	hasGraveCloudCall,
	namedProjects,
	type ProductionFindings,
} from "./production-cloud-gate.ts";

/** Cloud programs a script of another language names when it runs one. */
const NAMES_CLOUD_PROGRAM =
	/(?<![\w.-])(gcloud|gsutil|bq|kubectl|helm|terraform|tofu|pulumi)(?![\w-])/g;

/** The flag by which a call of each says which project it goes to. */
const POINTS_GCLOUD: Record<string, RegExp> = {
	gcloud: / --project[= ]/,
	gsutil: / -p /,
	bq: / --project_id[= ]/,
};

/** The flag by which a call of each says which cluster it goes to. */
const POINTS_KUBECTL: Record<string, RegExp> = {
	kubectl: / --context[= ]/,
	helm: / --kube-context[= ]/,
};

/** How many of a program's namings of a cloud program are read as calls. */
const MOST_NAMINGS = 200;

/** How many lines one call written in a program is read over. */
const MOST_CALL_LINES = 8;

/** How many characters one call written in a program is read over. */
export const MOST_CALL_CHARS = 4000;

/** How many characters of a call written in a program are said back. */
const MOST_SAID = 120;

/** How a change found in a program's script ends, after its path. */
const CALLS_UNREAD = " (a program's script, whose calls can't be read)";

/** What a program's change opens with, before the program it was handed to. */
const SCRIPT_BY = "script by ";

/** A line's end that says the call it writes goes on at the next. */
const GOES_ON = /[,([{+\\]\s*$/;

/**
 * What a program's script does to production, as far as its text
 * says: nothing unless it names a cloud program and a production
 * project is named in it, beside it or pointed at; then one change, grave
 * where a call it writes is ({@link writesGraveCall}). The change is
 * worded so that its first five words, which the record keeps, say
 * what ran it and which programs it names, and hold no path.
 */
export function programFindings(
	run: { readonly by?: string; readonly path: string },
	text: string,
	beside: readonly string[],
	judgement: CloudJudgement,
	budget: ReadBudget,
): ProductionFindings[] {
	const runs = [
		...new Set(Array.from(text.matchAll(NAMES_CLOUD_PROGRAM), (m) => m[1])),
	].filter((name): name is string => name !== undefined);
	if (runs.length === 0) return [];
	const named = [
		...new Set([...beside, ...namedProjects(text, judgement.projects)]),
	];
	const ambient = [
		...(leftToAmbient(text, POINTS_GCLOUD)
			? [judgement.ambient?.gcloudProject ?? ""]
			: []),
		...(leftToAmbient(text, POINTS_KUBECTL)
			? [judgement.ambient?.kubeContext ?? ""]
			: []),
	];
	const pointed = namedProjects(ambient.join("\n"), judgement.projects).filter(
		(id) => !named.includes(id),
	);
	const projects = [...named, ...pointed];
	if (projects.length === 0) return [];
	const said = `${SCRIPT_BY}${run.by ?? "path"} naming ${runs.join(",")} in ${run.path}${CALLS_UNREAD}`;
	return [
		{
			command: text,
			projects,
			pointed,
			writes: [said],
			grave: writesGraveCall(text, budget) ? [said] : [],
		},
	];
}

/**
 * Whether a program's text names one of `points`' programs in a call
 * with no flag of that program's saying where it goes, which is so
 * left to where the machine points. Past {@link MOST_NAMINGS} it is
 * taken to.
 */
function leftToAmbient(text: string, points: Record<string, RegExp>): boolean {
	const namings = Array.from(text.matchAll(NAMES_CLOUD_PROGRAM)).filter(
		(naming) => points[naming[1] ?? ""] !== undefined,
	);
	return (
		namings.length > MOST_NAMINGS ||
		namings.some(
			(naming) =>
				!points[naming[1] ?? ""]?.test(callWritten(text, naming.index)),
		)
	);
}

/**
 * Whether a program's text writes a grave call: at each place it
 * names a cloud program, the words from the name to the end of what
 * it writes there, over the lines a list or a joined string runs on,
 * are read as that program's call and judged as the gate judges one.
 * So `delete` counts where it follows `gcloud` in a call, and not as a
 * word of the language. Text too long to read within the budget, or
 * that names cloud programs more than {@link MOST_NAMINGS} times,
 * counts, since nobody read it.
 */
function writesGraveCall(text: string, budget: ReadBudget): boolean {
	const at = graveAt(text, budget, 1);
	return at === "unread" || at.length > 0;
}

/**
 * Where in a program's text the grave calls it writes begin, the
 * first `most` of them, or that the text wasn't read: it is too long
 * to read within the budget, or names cloud programs more than
 * {@link MOST_NAMINGS} times.
 */
function graveAt(
	text: string,
	budget: ReadBudget,
	most: number,
): readonly number[] | "unread" {
	const namings = Array.from(text.matchAll(NAMES_CLOUD_PROGRAM));
	if (namings.length > MOST_NAMINGS) return "unread";
	const found = withinBudget(() => {
		const at: number[] = [];
		for (const naming of namings) {
			if (at.length >= most) break;
			if (hasGraveCloudCall(callWritten(text, naming.index), budget))
				at.push(naming.index);
		}
		return at;
	});
	return found ?? "unread";
}

/** Where a file's text writes grave calls, and the first as it was read. */
export interface GraveWritten {
	/** How many places in the text read as a grave call. */
	readonly places: number;
	/** The line the first is named on, counted from 1. */
	readonly line: number;
	/** The bare words read there as the call. */
	readonly words: string;
}

/**
 * The grave calls a file's text writes, as {@link programFindings}
 * reads them: how many places read as one, the line the first names
 * its cloud program on, and the bare words read there as the call,
 * without the marks a sentence ends on, {@link MOST_SAID} characters
 * of them at most and marked where they are cut. Nothing where it
 * writes none, and where the text wasn't read, which counts as grave
 * and stands on no line.
 */
export function graveWrittenAt(
	text: string,
	budget: ReadBudget,
): GraveWritten | undefined {
	const at = graveAt(text, budget, MOST_NAMINGS);
	const first = at === "unread" ? undefined : at[0];
	if (at === "unread" || first === undefined) return undefined;
	const words = callWritten(text, first).replace(/[^A-Za-z0-9]+$/, "");
	return {
		places: at.length,
		line: text.slice(0, first).split("\n").length,
		words: words.length > MOST_SAID ? `${words.slice(0, MOST_SAID)}…` : words,
	};
}

/**
 * Whether `change` is worded whole as {@link programFindings} words
 * one of the script at `path`: such a file was judged by its text, as
 * {@link graveWrittenAt} reads it again. A call's own words stand
 * among the changes too and can open and end as one does, so before
 * its ending it must be five words: its opening's two, the one of
 * what ran it, `naming` and the one of the programs named. A call
 * shaped so hands its cloud program `naming` or `in` as its first
 * word.
 */
export function ofProgramScript(change: string, path: string): boolean {
	const ending = ` in ${path}${CALLS_UNREAD}`;
	if (!change.endsWith(ending)) return false;
	const said = change.slice(0, -ending.length).split(" ");
	return (
		said.length === 5 && change.startsWith(SCRIPT_BY) && said[3] === "naming"
	);
}

/**
 * The call a program's text writes from `at`, as bare words: its line,
 * and each next one while the line before ends as a list or a joined
 * string goes on, with every mark of the language taken for a space.
 */
function callWritten(text: string, at: number): string {
	const lines = text
		.slice(at, at + MOST_CALL_CHARS)
		.split("\n", MOST_CALL_LINES);
	const last = lines.findIndex((line) => !GOES_ON.test(line));
	return lines
		.slice(0, last < 0 ? lines.length : last + 1)
		.join(" ")
		.replace(/[^A-Za-z0-9_.:/=@%~-]+/g, " ");
}
