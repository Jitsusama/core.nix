/**
 * Turns shape violations into one instruction the author can act on:
 * every broken rule, where it is, its limit and what was found, with
 * what to do instead. One refusal that says everything costs one
 * rewrite; a refusal per rule costs one each.
 *
 * A caller may let a count run a little over its ceiling. Those go
 * through unsaid when nothing else is wrong, and are said beside a
 * refusal made for something else, since the rewrite that mends the
 * one fault is where a count already over tips into the next.
 */

import { grouped, type ShapeViolation } from "./shape.ts";

/** The section's name as a reader says it: the heading without hashes or emoji. */
function nameOf(heading: string): string {
	if (heading === "") return "The text above the first heading";
	return heading.replace(/^#+\s+/, "").replace(/^[^\p{L}\p{N}]+\s*/u, "");
}

function plural(n: number, one: string, many: string): string {
	return `${n} ${n === 1 ? one : many}`;
}

/** One line per violation, saying what to change. */
function line(v: ShapeViolation): string {
	const name = nameOf(v.section);
	const quoted = v.excerpt ? ` ("${v.excerpt}")` : "";
	switch (v.rule) {
		case "words":
			return v.deeper
				? `${name} opens with ${v.actual} words; its opening may be at most ${v.limit}. This change is large enough to go deeper, so keep the opening to what every reader needs, naming each part, and move the detail into #### parts below it.`
				: `${name} is ${v.actual} words; it may be at most ${v.limit}, so cut ${plural(v.actual - v.limit, "word", "words")}. Keep what the reader needs and cut the rest.`;
		case "sentences":
			return `${name} is ${plural(v.actual, "sentence", "sentences")}; it may be at most ${v.limit}.`;
		case "codeSpans":
			return v.limit === 0
				? `${name} has ${plural(v.actual, "code span", "code spans")}; it may have none. Say what the code does in plain words.`
				: `${name} has ${v.actual} code spans; it may have at most ${v.limit}. Name an identifier only when the reader will type or set it.`;
		case "bullets":
			return v.limit === 0
				? `${name} is a list; write it as prose, saying how one thing leads to the next.`
				: `${name} has ${v.actual} list items; it may have at most ${v.limit}.`;
		case "links":
			return `${name} has ${plural(v.actual, "link", "links")}; it may have ${v.limit === 0 ? "none" : `at most ${v.limit}`}. Put links in a later section.`;
		case "artifactLists":
			return `${name} lists artifacts${quoted}. Say what behaviour changed instead; the diff already shows which files did.`;
		case "sentenceWords":
			return `${name} has a ${v.actual}-word sentence${quoted}; split it so no sentence passes ${v.limit} words.`;
		case "empty":
			return `${name} is empty; say what it is for.`;
		case "above":
			return `${name} must be empty${quoted}; the body opens with the TL;DR. Put an issue line or stack note straight after the TL;DR's text.`;
		case "opener":
			return `${name} opens with "${v.word}"; open with the thing that changed.`;
		case "emphasis":
			return `${name} uses bold; leave emphasis out of it.`;
		case "depth":
			return `${name} has ${plural(v.actual, "subheading", "subheadings")}, which only a change of ${grouped(v.limit)} changed lines or more may carry, and this one gets none: ${v.why ?? "its size is not known"}. Fold the parts into the section's own prose.`;
		case "parts":
			return `${name} has ${v.actual} parts; it may have at most ${v.limit}. Merge the smallest into their neighbours.`;
		case "tableRows":
			return `${name} has a table of ${v.actual} rows; it may have at most ${v.limit}. Keep the results a reader compares and say the rest in prose.`;
		case "cellWords":
			return `${name} has a table cell of ${v.actual} words; a cell may hold at most ${v.limit}. A table holds values; the reasons go in prose.`;
		case "tableNumbers":
			return `${name} has ${plural(v.actual, "table row", "table rows")} with no number${quoted}. A results table holds measured values; say anything else in prose.`;
		case "tableAfter":
			return `${name} ends on a table; follow it with a sentence saying where those checks stop.`;
		case "tablePlace":
			return `${name} has ${plural(v.actual, "table", "tables")}; only Validation may hold one, for measured results. Say the rest in prose.`;
		case "docLinks":
			return `${name} points to a document in the repository${quoted}. The description has to stand alone, so bring what the reader needs from it into the body.`;
	}
}

/** The rules that count, whose count a caller may let run a little over. */
export type CountedRule = "words" | "sentences" | "codeSpans" | "sentenceWords";

/** A counted rule's violation that a caller let through. */
export type NearMiss = ShapeViolation & { readonly rule: CountedRule };

/**
 * One line per count let through: what it is and the ceiling it is
 * over. How far over a caller lets a count run is left unsaid, since a
 * writer told the number aims at it.
 */
function nearLine(near: NearMiss): string {
	const name = nameOf(near.section);
	switch (near.rule) {
		case "words":
			return near.deeper
				? `${name} opens with ${near.actual} words, over its opening's ceiling of ${near.limit}.`
				: `${name} is ${near.actual} words, over its ceiling of ${near.limit}.`;
		case "sentences":
			return `${name} is ${plural(near.actual, "sentence", "sentences")}, over its ceiling of ${near.limit}.`;
		case "codeSpans":
			return `${name} has ${near.actual} code spans, over its ceiling of ${near.limit}.`;
		case "sentenceWords": {
			const quoted = near.excerpt ? ` ("${near.excerpt}")` : "";
			return `${name} has a ${near.actual}-word sentence${quoted}, over the ${near.limit} a sentence may run.`;
		}
	}
}

/**
 * Format the counts a caller let through into a note that follows a
 * refusal made for something else, or "" if there are none.
 *
 * Its lines are indented rather than listed with a dash: the learning
 * sensor counts each dashed line under a refusal as a reason it was
 * refused, and these are not.
 */
export function formatNearBlock(near: readonly NearMiss[]): string {
	if (near.length === 0) return "";
	const sentence = near.some((n) => n.rule === "sentenceWords");
	return [
		"These counts are over their ceilings as well. They went through and",
		"are not why this was refused, but one that grows in the rewrite may",
		"be refused next time, so do not add to them:",
		"",
		...near.map((n) => `  ${nearLine(n)}`),
		...(sentence
			? [
					"",
					"A code span counts as one word of its sentence, so one written out as words lengthens it.",
				]
			: []),
	].join("\n");
}

/** Format shape violations into a block message, or "" if there are none. */
export function formatShapeBlock(
	violations: ShapeViolation[],
	entityLabel: string,
	skill: string,
): string {
	if (violations.length === 0) return "";
	return [
		`This ${entityLabel} body is not yet in the shape the ${skill} skill`,
		"sets for a reader who will not open the diff. Fix every point and",
		"try again:",
		"",
		...violations.map((v) => `- ${line(v)}`),
		"",
		`These checks count and match exactly, so they cannot tell whether the description is true. Before sending it again, read it through the ${skill} skill's Before You Submit questions.`,
	].join("\n");
}
