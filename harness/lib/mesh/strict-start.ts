/**
 * What a node says of a strict start on a machine, before and after:
 * whether that machine starts an agent's session in its strict fence,
 * as it declares, and the end of a hold that began in another.
 *
 * A machine whose launcher can't start a session strict says so in its
 * declaration (`holds_no_agent` on its strict fence), since its
 * launcher would refuse one only in a held window nobody reads; one
 * that can declares a launcher for the fence and no such word. Every
 * node of the realm says each machine's declaration in its `Machines`
 * answer, so whoever would start a strict session there reads the
 * machine's own word first, and keeps no list of which machines can.
 *
 * The declaration is the machine's word for what it would do. What it
 * did is the `fence` its node says in the start's answer (node.ts),
 * and a hold that began in any other is ended by the same node, asked
 * as the cell that started it.
 */

import { isRecord } from "../internal/record.ts";
import {
	askAt,
	hearAt,
	isWords,
	PLACE_PATIENCE_MS,
	START_PATIENCE_MS,
} from "./node.ts";
import { NOTHING_SHOWN, shownLines } from "./shown-line.ts";

/** Whether a machine starts an agent's session strict, as its node declares. */
export type StrictDeclared =
	/** It declares a launcher for its strict fence, and that it holds an agent. */
	| { readonly kind: "starts" }
	/** It declares that it starts none, and `why` says which word says so. */
	| { readonly kind: "starts none"; readonly why: string }
	/** Nothing read says either, and `why` says what was missing. */
	| { readonly kind: "unknown"; readonly why: string };

/** The most of a node's refusal to end a hold that is quoted. */
const MOST_REFUSAL = 300;

/**
 * What `machine` declares of its strict fence in a node's `Machines`
 * answer. A word that keeps an agent out is read in any shape but
 * `false` and `null`, so one a later build wrote keeps it out no less.
 */
export function strictDeclaredFrom(
	line: string,
	machine: string,
): StrictDeclared {
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Not an answer this reader knows: it says nothing of the machine.
	}
	const machines =
		isRecord(reply) && isRecord(reply.Ok) ? reply.Ok.Machines : undefined;
	if (!Array.isArray(machines)) {
		return {
			kind: "unknown",
			why: "the node asked what it declares answered no list of machines",
		};
	}
	const one: unknown = machines.find(
		(each) => isRecord(each) && each.name === machine,
	);
	if (!isRecord(one)) {
		return {
			kind: "unknown",
			why: "the node asked what it declares names no such machine",
		};
	}
	const fences = isRecord(one.declared) ? one.declared.fence : undefined;
	if (!isRecord(fences)) {
		return {
			kind: "unknown",
			why: "its node says no fences that it declares",
		};
	}
	const strict = fences.strict;
	if (!(isRecord(strict) && isWords(strict.runs))) {
		return {
			kind: "starts none",
			why: "it declares no launcher for its strict fence",
		};
	}
	const shut = strict.holds_no_agent;
	if (shut !== undefined && shut !== null && shut !== false) {
		return {
			kind: "starts none",
			why: "it declares that no agent's session starts in its strict fence",
		};
	}
	return { kind: "starts" };
}

/**
 * What `machine` declares of its strict fence, as the node serving
 * `socket` says it; unknown where none answers within `patience`.
 */
export async function strictDeclaredAt(
	socket: string | undefined,
	machine: string,
	patience: number = PLACE_PATIENCE_MS,
): Promise<StrictDeclared> {
	const line = await askAt(socket, "Machines", patience);
	return line === undefined
		? {
				kind: "unknown",
				why: "no mycelium node answered what it declares",
			}
		: strictDeclaredFrom(line, machine);
}

/** What asking a node to end a hold came to. */
export type HoldEnded =
	| { readonly ok: true }
	| { readonly ok: false; readonly reason: string };

/** A node's answer to an end read: ended, or its reason as it shows. */
export function holdEndedFrom(line: string): HoldEnded {
	let reply: unknown;
	try {
		reply = JSON.parse(line);
	} catch {
		// Fall through to the answer this reader can't read.
	}
	if (isRecord(reply) && isRecord(reply.Ok) && isRecord(reply.Ok.Ended)) {
		return { ok: true };
	}
	const refused = isRecord(reply) ? reply.Err : undefined;
	return {
		ok: false,
		reason:
			typeof refused === "string"
				? shownLines(refused, MOST_REFUSAL) ||
					`the node refused and said ${NOTHING_SHOWN}`
				: "the node answered what this harness can't read",
	};
}

/**
 * Asks the node serving `socket` to end the hold `held` for good, on
 * whichever machine holds it, as the cell that started it may.
 */
export async function endHeldAt(
	socket: string | undefined,
	held: string,
	patience: number = START_PATIENCE_MS,
): Promise<HoldEnded> {
	const heard = await hearAt(socket, { End: { held } }, patience);
	if (heard.kind === "answered") return holdEndedFrom(heard.line);
	return {
		ok: false,
		reason:
			heard.kind === "silent"
				? `the node took the ask and answered nothing within ${patience / 1000} s`
				: "no mycelium node answered",
	};
}
