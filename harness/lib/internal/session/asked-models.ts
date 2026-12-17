/**
 * Whether a fleet or a review round may run on a model the agent named.
 *
 * Sessions spread their fleets and councils across models, GPT and
 * Gemini beside Claude, for a variety of views, and on 1 November Joel
 * judged it worth nothing: the spread a fleet needs comes from its
 * personas, on one model. So a model the agent names itself, on a job,
 * a run's defaults or a round's `who`, must be the one the run uses when
 * nothing names one: the config's, else the session's. Another is
 * refused unless the person named that model in what they typed to this
 * session. The config stays the person's to set, so what it names is
 * never refused.
 *
 * A session started for their work hears no line of theirs, so a model
 * they named to its starter was refused there. A sprout now says
 * what they named ({@link modelsNamedIn}): the tool that asks the
 * start reads it from the asking session's log and the models it can
 * run, never from what the model calls it with, each name with when
 * they typed it. The started session reads it from its seed
 * (../quest/sessions/sprout-seed.ts) and takes it as their naming
 * only where its node says a person is behind its start
 * (./person-behind.ts). It goes one start and no further, since only
 * lines typed to the asking session are read.
 *
 * What a carried naming is worth: a seed is whoever started pi's to
 * write, and this gate is one on the person's money, so a seed alone
 * names nothing. With its node's word it is worth what that word is:
 * the node's reading of who asked the start. Of what was named with
 * it the node keeps the asking session's word alone, and leaves it
 * out where a command that session fenced or started through a
 * shell says it. When they typed it is carried and judged by nothing.
 */

import { isRecord } from "../record.ts";

/**
 * How many of the person's messages are kept to look for a model in:
 * enough for a request made a few messages before the fleet it is for.
 */
const MOST_REMEMBERED = 20;

/** What the person typed to this session, newest last. */
export interface PersonsWords {
	/** A message the person typed arrived. */
	heard(text: string): void;
	readonly said: readonly string[];
}

/** An empty memory of what the person typed, holding the newest few. */
export function personsWords(most = MOST_REMEMBERED): PersonsWords {
	const said: string[] = [];
	return {
		heard(text) {
			said.push(text);
			if (said.length > most) said.splice(0, said.length - most);
		},
		said,
	};
}

/** A model the person named, as a start carries it. */
export interface NamedModel {
	/** Its id, or the one word of it they typed, in small letters. */
	readonly model: string;
	/** When they typed the line that named it, in milliseconds. */
	readonly at: number;
}

/** A line the person typed, and when. */
export interface TypedLine {
	readonly text: string;
	/** When they typed it, in milliseconds. */
	readonly at: number;
}

/** The most names a start carries, the newest first. */
export const MOST_NAMED = 8;

/**
 * The shape a carried name has: a name's, in small letters, so it
 * goes to a program as one word and holds no sentence.
 */
const NAME = /^[a-z0-9][a-z0-9._-]{0,63}$/u;

/**
 * What the person named in `lines`, oldest first, of the models
 * `known` that a session whose usual model is `usual` can run: each
 * as they typed it ({@link saidOf}), once, newest first, with when
 * they typed its line. Only the lines {@link personsWords} would
 * still hold are read, and no more than {@link MOST_NAMED} names
 * are said. A model whose id isn't in a name's shape is left out when
 * they typed it whole.
 */
export function modelsNamedIn(
	lines: readonly TypedLine[],
	known: readonly string[],
	usual: string | undefined,
): NamedModel[] {
	const others = known.filter(
		(model) => usual === undefined || !sameModel(model, usual),
	);
	const named: NamedModel[] = [];
	for (const line of lines.slice(-MOST_REMEMBERED).reverse()) {
		for (const model of others) {
			const name = saidOf(line.text, model, usual ?? "");
			if (name === undefined || !NAME.test(name)) continue;
			if (named.some((one) => one.model === name)) continue;
			if (named.length === MOST_NAMED) return named;
			named.push({ model: name, at: line.at });
		}
	}
	return named;
}

/**
 * The named models `said` holds, as a seed says them: each entry
 * that is a name in shape and a time at or past the epoch, the first
 * {@link MOST_NAMED} of them. Anything else is passed over, and what
 * is no list says none.
 */
export function namedModelsFrom(said: unknown): NamedModel[] {
	if (!Array.isArray(said)) return [];
	return said
		.flatMap((one) => {
			if (!isRecord(one)) return [];
			const { model, at } = one;
			return typeof model === "string" &&
				NAME.test(model) &&
				typeof at === "number" &&
				Number.isFinite(at) &&
				at >= 0
				? [{ model, at }]
				: [];
		})
		.slice(0, MOST_NAMED);
}

/**
 * Why `named` is refused for a fleet or a round whose usual model is
 * `usual`, or nothing when it may run: it is the usual model, nothing
 * is usual, the person named it in `said`, or the session's starter
 * carried it as one they named there (`carried`).
 */
export function refusedModel(
	named: string,
	usual: string | undefined,
	said: readonly string[],
	carried: readonly NamedModel[] = [],
): string | undefined {
	if (usual === undefined || sameModel(named, usual)) return undefined;
	if (said.some((text) => namesModel(text, named, usual))) return undefined;
	if (carried.some((one) => namesModel(one.model, named, usual))) {
		return undefined;
	}
	return `${named} is refused: fleets and review rounds run on ${usual}, the model they use when nothing names one, and get their spread from personas rather than other models. Leave the model out and give each job or reviewer a distinct persona instead. Another model runs only when the person asks for it by name, or when the config names it.`;
}

/** Whether `a` and `b` are one model, one written without its provider. */
function sameModel(a: string, b: string): boolean {
	const x = a.toLowerCase();
	const y = b.toLowerCase();
	if (x === y) return true;
	if (x.includes("/") && y.includes("/")) return false;
	return idOf(x) === idOf(y);
}

/**
 * Whether the person's `text` names `model`: its id however it is
 * spaced or punctuated ("claude opus 4.1" for `claude-opus-4-1`), or a
 * word of its id that `usual`'s doesn't share ("gemini" for
 * `gemini-3-pro`, "sonnet" for `claude-sonnet-5` beside Opus).
 */
function namesModel(text: string, model: string, usual: string): boolean {
	return saidOf(text, model, usual) !== undefined;
}

/**
 * What of `model` the person's `text` says, in small letters: its id
 * where the text holds it whole, else the first word of its id that
 * `usual`'s doesn't share and the text holds. Nothing where the text
 * names it neither way.
 */
function saidOf(
	text: string,
	model: string,
	usual: string,
): string | undefined {
	const said = text.toLowerCase();
	const id = idOf(model.toLowerCase());
	if (squeezed(said).includes(squeezed(id))) return id;
	const shared = new Set(wordsOf(idOf(usual.toLowerCase())));
	return wordsOf(id)
		.filter((word) => !shared.has(word))
		.find((word) => new RegExp(`\\b${word}\\b`).test(said));
}

/** A model's id without its provider. */
function idOf(model: string): string {
	return model.slice(model.lastIndexOf("/") + 1);
}

/** Only the letters and digits of `text`. */
function squeezed(text: string): string {
	return text.replace(/[^a-z0-9]/g, "");
}

/** The words of letters in a model's id. */
function wordsOf(id: string): string[] {
	return id.match(/[a-z]+/g) ?? [];
}
