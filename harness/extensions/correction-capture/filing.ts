/**
 * Filing and removing a learned rule, each held to a line the person
 * typed in answer to a reply that showed the rule (answered.ts), and
 * written into the record as it is done.
 *
 * What can't be filed is kept as a draft beside the rules, so a
 * lesson is never lost with its refusal. A machine whose rules are
 * laid from another's files none into them even on the person's
 * answer: the rule would never reach their source and would stop the
 * machine taking newer rules, so it is kept as a draft that says when
 * they answered, for a session at the source to file.
 */

import type {
	DraftStore,
	NotFiled,
} from "../../lib/core/governance/drafts.ts";
import {
	type Filing,
	fedFromElsewhere,
	recordFiling,
	sumOf,
} from "../../lib/core/governance/filings.ts";
import type {
	GovernanceRule,
	RuleStore,
} from "../../lib/core/governance/index.ts";
import {
	commandLine,
	startDoubted,
} from "../../lib/internal/session/person-behind.ts";
import { count } from "../../lib/ui/count.ts";
import { type Answered, answeredShown } from "./answered.ts";
import {
	fedRemovalSaid,
	fedSaid,
	filesNone,
	neverFiledSaid,
	neverRemovedSaid,
	unansweredRemovalSaid,
	unansweredSaid,
} from "./refused.ts";

/** What a filing or a removal is done with. */
export interface Filed {
	readonly rules: RuleStore;
	readonly drafts: DraftStore;
	/** The rules' own file, whose folder says whether they are laid here. */
	readonly rulesPath: string;
	/** The record of each rule filed or removed. */
	readonly recordPath: string;
	/** The session's log, as pi holds it in memory. */
	readonly branch: readonly unknown[];
	/** The session's environment. */
	readonly env: NodeJS.ProcessEnv;
	readonly session: string;
	/** The hypha the session extends, where it extends one. */
	readonly hypha?: string;
	readonly machine: string;
}

/** What a filing or removal answers, and whether anything was refused. */
export interface FiledAnswer {
	readonly text: string;
	readonly refused: boolean;
	/** How many rules were filed or removed. */
	readonly done: number;
}

/** An ISO time for `at`, or nothing where the log dated no line. */
const isoOf = (at: number | undefined): string | undefined =>
	at === undefined ? undefined : new Date(at).toISOString();

/** The person's line that answered a reply showing `words`, read from `by`'s log. */
function answeredIn(by: Filed, words: string): Answered | undefined {
	return answeredShown(by.branch, words, commandLine(), startDoubted(by.env));
}

/** Keep each of `texts` as a draft not filed for `why`. */
function keepDrafts(
	by: Filed,
	texts: readonly string[],
	why: NotFiled,
	answered: ReadonlyMap<string, Answered> = new Map(),
): void {
	for (const text of texts) {
		const line = isoOf(answered.get(text)?.at);
		by.drafts.keep({
			text,
			why,
			session: by.session,
			...(by.hypha ? { hypha: by.hypha } : {}),
			...(line ? { answered: line } : {}),
		});
	}
}

/**
 * Write into the record that `rule` was `act`ed on the person's line
 * `on`. A rule whose act can't be recorded is put back as `before`
 * held it, so none is filed or removed that the record doesn't say.
 */
function record(
	by: Filed,
	act: Filing["act"],
	rule: GovernanceRule,
	on: Answered,
	before: GovernanceRule[],
): void {
	const line = isoOf(on.at);
	try {
		recordFiling(by.recordPath, {
			at: new Date().toISOString(),
			act,
			rule: rule.id,
			sum: sumOf(rule.text),
			session: by.session,
			...(by.hypha ? { hypha: by.hypha } : {}),
			...(line ? { line } : {}),
		});
	} catch (error) {
		by.rules.replaceAll(before);
		throw error;
	}
}

/** File each of `texts` the person answered, and keep the rest as drafts. */
export function fileRules(by: Filed, texts: readonly string[]): FiledAnswer {
	const never = filesNone(by.env);
	if (never) {
		keepDrafts(by, texts, never);
		return {
			text: neverFiledSaid(by.machine, never, texts),
			refused: true,
			done: 0,
		};
	}
	const answered = new Map<string, Answered>();
	for (const text of texts) {
		const on = answeredIn(by, text);
		if (on) answered.set(text, on);
	}
	const theirs = texts.filter((text) => answered.has(text));
	const unanswered = texts.filter((text) => !answered.has(text));
	keepDrafts(by, unanswered, "unanswered");
	const said: string[] = [];
	let done = 0;
	if (theirs.length > 0 && fedFromElsewhere(by.rulesPath)) {
		keepDrafts(by, theirs, "fed", answered);
		said.push(fedSaid(by.machine, theirs));
	} else if (theirs.length > 0) {
		const filed = theirs.map((text) => {
			const before = by.rules.list();
			const rule = by.rules.add({ text, source: `capture:${by.session}` });
			record(by, "filed", rule, answered.get(text) ?? {}, before);
			return rule;
		});
		by.drafts.drop(theirs);
		done = filed.length;
		said.push(
			`Filed ${count(filed.length, "rule")}:\n${filed.map((rule) => `- [${rule.id}] ${rule.text}`).join("\n")}`,
		);
	}
	if (unanswered.length > 0) said.push(unansweredSaid(by.machine, unanswered));
	return {
		text: said.join("\n\n"),
		refused: done < texts.length,
		done,
	};
}

/** Remove the rule `id`, where the person answered a reply that showed its words. */
export function removeRule(by: Filed, id: string): FiledAnswer {
	const before = by.rules.list();
	const rule = before.find((one) => one.id === id);
	if (!rule) return { text: `No rule with id ${id}.`, refused: false, done: 0 };
	const refusal = (text: string): FiledAnswer => ({
		text,
		refused: true,
		done: 0,
	});
	const never = filesNone(by.env);
	if (never) return refusal(neverRemovedSaid(by.machine, never));
	if (fedFromElsewhere(by.rulesPath)) {
		return refusal(fedRemovalSaid(by.machine));
	}
	const on = answeredIn(by, rule.text);
	if (!on) return refusal(unansweredRemovalSaid(by.machine));
	by.rules.remove(id);
	record(by, "removed", rule, on, before);
	return { text: `Removed rule ${id}.`, refused: false, done: 1 };
}
