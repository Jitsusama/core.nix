/**
 * What laying a head costs a running session's cache, read from two of
 * its requests: the last it sent before the restart and the first it
 * sends after.
 *
 * A provider reads a request's cache by its prefix: the tools, then the
 * system prompt, then the messages, in that order, and a request whose
 * prefix differs anywhere from what was written reads nothing past the
 * difference and writes the rest again. A restart onto a new harness is
 * where a prefix moves unseen. On 16 December 2026, on one cloud
 * machine, a lay that hid one tool cost 40 of 40 first calls their
 * cache at a list price of $150.23, and a lay that asked for the cache
 * to be kept an hour where it was asked for five minutes cost 5 of 5
 * theirs at $24.40: a request marked for another life reads what an
 * identical request wrote and nothing a longer one did.
 *
 * So the two requests are set against each other as the provider sets
 * them: the tools one by one, the system prompt, the messages the
 * session had already sent, the cache life asked for, and the model
 * and thinking, which a cache is kept under. The markers themselves
 * are left out, since pi moves them to each request's end.
 *
 * A pass here is all a writer has before a lay, so what this can't
 * read is never a pass. Two bodies that are no request a session
 * sends say nothing, and are said as that. A request that marks
 * nothing where its last marked is a cost, since the provider reads a
 * cache only where a request marks one. And any other part of the
 * request sent otherwise is a cost too, past the few no cache is kept
 * under, since nothing here knows a cache outlives it.
 */

import { count } from "../../ui/count.ts";
import { isRecord } from "../record.ts";

/** What a restart did to the cache a running session's request reads. */
export interface LayCost {
	/** Why the provider writes again, the head's reasons first; none where it reads. */
	readonly reasons: readonly string[];
	/** What its next request leads with as its last did, for a lay that costs nothing. */
	readonly kept: string;
	/** Why neither can be said, where one of the two is no request a session sends. */
	readonly unread?: string;
}

/** The life a marker asks for where it names none. */
const UNNAMED_LIFE = "5m";

/** The parts of a request each read by a reason of its own. */
const WEIGHED = new Set(["model", "tools", "system", "thinking", "messages"]);

/** The parts no cache is kept under: how long an answer may be, how it comes, who asks. */
const UNKEYED = new Set(["max_tokens", "stream", "metadata"]);

/**
 * What the restart between a session's request `before` it and its
 * first `after` cost: each reason the provider writes what it had
 * cached again, or none.
 */
export function layCost(before: unknown, after: unknown): LayCost {
	const unread = [
		["before", before],
		["after", after],
	].find(([, body]) => !sendsMessages(body));
	if (unread) {
		return {
			reasons: [],
			kept: "",
			unread: `what it sent ${unread[0]} the restart reads as no request a session sends`,
		};
	}
	const was = partsOf(before);
	const is = partsOf(after);
	const reasons = [
		modelMoved(was.model, is.model),
		toolsMoved(was.tools, is.tools),
		systemMoved(was.system, is.system),
		thinkingMoved(was.thinking, is.thinking),
		messagesMoved(was.messages, is.messages),
		lifeMoved(was.lives, is.lives),
		...restMoved(was.rest, is.rest),
	].filter((reason) => reason !== undefined);
	const kept =
		`the same ${count(was.tools.length, "tool")}, system prompt and ` +
		`${count(was.messages.length, "message")} as its last, and asks for the same cache life`;
	return { reasons, kept };
}

/** The cost as the one sentence a writer reads. */
export function sayLayCost(cost: LayCost): string {
	if (cost.unread) {
		return `Nothing says whether laying this keeps a running session's cache: ${cost.unread}.`;
	}
	return cost.reasons.length > 0
		? `Laying this will cost every running session its cache: ${cost.reasons.join("; ")}.`
		: `Laying this keeps a running session's cache: its next request leads with ${cost.kept}.`;
}

/** A request's parts as the provider reads its cache by them. */
interface Parts {
	readonly model: string;
	readonly tools: readonly unknown[];
	readonly system: string;
	readonly thinking: string;
	readonly messages: readonly unknown[];
	/** Each cache life a marker asks for, sorted. */
	readonly lives: readonly string[];
	/** Every other part a cache may be kept under, by its name. */
	readonly rest: ReadonlyMap<string, string>;
}

/** Whether `body` is a request with a conversation, as a session's turn sends. */
function sendsMessages(body: unknown): boolean {
	return (
		isRecord(body) && Array.isArray(body.messages) && body.messages.length > 0
	);
}

/** The parts of a request's body, a body that is no record having none. */
function partsOf(body: unknown): Parts {
	const sent = isRecord(body) ? body : {};
	const unmarked = isRecord(body) ? unmarkedCopy(sent) : {};
	return {
		model: typeof sent.model === "string" ? sent.model : "",
		tools: listOf(unmarked.tools),
		system: textOf(unmarked.system),
		thinking: JSON.stringify(unmarked.thinking ?? null),
		messages: listOf(unmarked.messages),
		lives: [...livesIn(sent)].sort(),
		rest: new Map(
			Object.entries(unmarked)
				.filter(([part]) => !WEIGHED.has(part) && !UNKEYED.has(part))
				.map(([part, held]) => [part, JSON.stringify(held)]),
		),
	};
}

/** `value` when it is a list, and nothing where it isn't. */
function listOf(value: unknown): readonly unknown[] {
	return Array.isArray(value) ? value : [];
}

/**
 * A system prompt's text, sent as one string or as blocks of it. The
 * blocks are read end to end: the provider reads its cache by the
 * words, so a prompt sent as two blocks reads what the same words
 * wrote as one (lib/compaction/folder-breakpoint.ts has the count).
 */
function textOf(system: unknown): string {
	if (typeof system === "string") return system;
	return listOf(system)
		.map((block) =>
			isRecord(block) && typeof block.text === "string" ? block.text : "",
		)
		.join("");
}

/** A copy of `value` with no cache marker anywhere in it. */
function unmarkedCopy(value: Record<string, unknown>): Record<string, unknown> {
	return JSON.parse(
		JSON.stringify(value, (key, held) =>
			key === "cache_control" ? undefined : held,
		),
	);
}

/** Each cache life the markers anywhere in `value` ask for. */
function livesIn(value: unknown, lives = new Set<string>()): Set<string> {
	if (Array.isArray(value)) {
		for (const item of value) livesIn(item, lives);
	} else if (isRecord(value)) {
		const marker = value.cache_control;
		if (isRecord(marker)) {
			lives.add(typeof marker.ttl === "string" ? marker.ttl : UNNAMED_LIFE);
		}
		for (const held of Object.values(value)) livesIn(held, lives);
	}
	return lives;
}

/** Whether two parsed values say the same. */
function same(one: unknown, other: unknown): boolean {
	return JSON.stringify(one) === JSON.stringify(other);
}

/** A tool's name, or how it reads where it has none. */
function nameOf(tool: unknown): string {
	return isRecord(tool) && typeof tool.name === "string"
		? tool.name
		: "a nameless tool";
}

/** Why another model reads nothing, where the model changed. */
function modelMoved(was: string, is: string): string | undefined {
	if (was === is) return undefined;
	return `it asks ${is} where it asked ${was}, and a cache is one model's`;
}

/** How the tools that lead the request moved, where they did. */
function toolsMoved(
	was: readonly unknown[],
	is: readonly unknown[],
): string | undefined {
	const at = firstDifference(was, is);
	if (at === undefined) return undefined;
	const lead = "the tools that lead its request";
	const had = was.map(nameOf);
	const has = is.map(nameOf);
	const [gone, come] = [had[at], has[at]];
	if (gone !== undefined && gone === come) {
		return `${lead} declare ${gone} otherwise, tool ${at + 1} of ${was.length}`;
	}
	if (gone !== undefined && !has.includes(gone)) {
		return `${lead} lose ${gone}, tool ${at + 1} of ${was.length}, so each tool after it moves`;
	}
	if (come !== undefined && !had.includes(come)) {
		return `${lead} gain ${come}, tool ${at + 1} of ${is.length}, so each tool after it moves`;
	}
	return `${lead} come in another order from tool ${at + 1} of ${was.length}, ${come} where ${gone} was`;
}

/** Where two lists first differ, or nothing where they are the same. */
function firstDifference(
	was: readonly unknown[],
	is: readonly unknown[],
): number | undefined {
	const longest = Math.max(was.length, is.length);
	for (let at = 0; at < longest; at++) {
		if (!same(was[at], is[at])) return at;
	}
	return undefined;
}

/** Where the system prompt first differs, where it does. */
function systemMoved(was: string, is: string): string | undefined {
	if (was === is) return undefined;
	let at = 0;
	while (at < was.length && was[at] === is[at]) at++;
	return `its system prompt differs from character ${at + 1} of ${was.length}`;
}

/** Why the conversation is written again, where thinking is asked otherwise. */
function thinkingMoved(was: string, is: string): string | undefined {
	if (was === is) return undefined;
	return "it asks for thinking otherwise, and the provider reads no conversation cached under another";
}

/** Which message the session had sent no longer leads its next request. */
function messagesMoved(
	was: readonly unknown[],
	is: readonly unknown[],
): string | undefined {
	const at = was.findIndex((message, index) => !same(message, is[index]));
	if (at < 0) return undefined;
	return `message ${at + 1} of the ${was.length} it had sent differs, so the conversation from there is written again`;
}

/** Which cache life is asked for now, where it is another. */
function lifeMoved(
	was: readonly string[],
	is: readonly string[],
): string | undefined {
	if (same(was, is) || was.length === 0) return undefined;
	if (is.length === 0) {
		return `it marks nothing to be cached where it marked for ${was.join(" and ")}, and the provider reads a cache only where a request marks one`;
	}
	return `it asks for its cache to be kept ${is.join(" and ")} where it asked ${was.join(" and ")}, and the provider reads what was written under another life only for a request that adds nothing`;
}

/** Each other part of the request sent otherwise, come or gone, by its name. */
function restMoved(
	was: ReadonlyMap<string, string>,
	is: ReadonlyMap<string, string>,
): string[] {
	return [...new Set([...was.keys(), ...is.keys()])]
		.sort()
		.filter((part) => was.get(part) !== is.get(part))
		.map(
			(part) =>
				`it sends ${part} otherwise, and nothing here says a cache outlives that`,
		);
}
