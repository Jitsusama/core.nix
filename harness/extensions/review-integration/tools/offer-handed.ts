/**
 * `review_offer merge` with `handed`: the writer of a change another
 * merges leaves its line for the person, and merges nothing.
 *
 * A head that passes its gate is merged by a keeper's loop the second
 * it may, so its writer's merge never runs and the line a merge is
 * held to is never given: the person then reads the landing as one
 * that told them nothing, of a change whose writer had its line ready.
 * Here the writer gives the line all the same. It is written under the
 * description's TL;DR, where a loop on any machine reads it and copies
 * it into the merge commit (lib/internal/session/handed-landing.ts),
 * and noted with the session as a queued change's is (queued.ts), so
 * this session says the landing with its own line where it still runs
 * and whichever machine finds the merge says it where it doesn't.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { BoundTarget } from "../../../lib/core/review/index.ts";
import {
	readPrFields,
	reviseFields,
} from "../../../lib/core/sections/compose.ts";
import {
	type HandedLine,
	handedBlock,
	isHandedBlock,
} from "../../../lib/internal/session/handed-landing.ts";
import { noteQueued } from "../queued.ts";
import { GLYPH } from "../render.ts";
import { confirmWrite } from "./offer-gates.ts";
import {
	type Answer,
	declined,
	type hostedChange,
	refuse,
	say,
} from "./shared.ts";

/** A description's lines without a landing's line an earlier handing left in it. */
function withoutHandedBlock(body: string): string[] {
	const kept: string[] = [];
	let within = false;
	for (const line of body.split("\n")) {
		if (isHandedBlock(line)) within = true;
		else if (within && !line.startsWith(">")) within = false;
		if (!within) kept.push(line);
	}
	return kept;
}

/**
 * A description as its writer's words alone, each line of a landing's
 * line emptied, and `whole`, which puts those lines back into a text
 * of as many lines. The block is this tool's writing and whoever
 * merges the change copies it letter for letter, so no judge of a
 * description's prose reads it and no mend of one rewrites it.
 */
export function handedApart(body: string): {
	own: string;
	whole: (own: string) => string;
} {
	const lines = body.split("\n");
	const left = new Map<number, string>();
	let within = false;
	for (const [at, line] of lines.entries()) {
		if (isHandedBlock(line)) within = true;
		else if (within && !line.startsWith(">")) within = false;
		if (within) left.set(at, line);
	}
	return {
		own: lines.map((line, at) => (left.has(at) ? "" : line)).join("\n"),
		whole: (own) =>
			own
				.split("\n")
				.map((line, at) => left.get(at) ?? line)
				.join("\n"),
	};
}

/**
 * A description with `block` as its landing's line, in place of any it
 * carried. One that is the four sections and nothing else, as this
 * tool writes every description, takes it under its TL;DR, where a
 * stack note sits too. Any other is not written anew from its
 * sections, which would drop whatever stands outside them: it keeps
 * every line it had and takes the block at its end.
 */
export function withHandedBlock(body: string, block: string): string {
	const { fields, context } = readPrFields(body);
	const whole =
		fields.tldr !== undefined && reviseFields(body, {}).trim() === body.trim();
	if (whole) {
		return reviseFields(body, {}, [
			...context.filter((one) => !isHandedBlock(one)),
			block,
		]);
	}
	return `${withoutHandedBlock(body).join("\n").trimEnd()}\n\n${block}\n`;
}

/**
 * Leave `line` on a change another merges, merging nothing. It is
 * noted with `checkout`, where its branch is ended once it lands.
 */
export async function handOver(
	ctx: Parameters<Parameters<ExtensionAPI["registerTool"]>[0]["execute"]>[4],
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	authoring: NonNullable<BoundTarget["provider"]["authoring"]>,
	line: HandedLine,
	checkout?: string,
): Promise<Answer> {
	const current = await bound.provider.changes?.fetch(change);
	if (current === undefined) {
		return refuse(
			`The ${bound.provider.id} provider cannot read this change's description, so your line can't be left where whoever merges it reads it. Nothing was kept and nothing merged: merge it yourself, or say its landing in your reply once it lands.`,
		);
	}
	// A change already merged or closed has nobody left to hand it to,
	// and a note of it would say its landing a second time.
	if (current.state !== "open") {
		return refuse(
			`${change.label} is ${current.state} already, so there is nobody left to hand its line to. Nothing was kept. Where it merged with no line, say in the reply that ends your run what it changes for the person, and that you revert it at their word.`,
		);
	}
	const block = handedBlock(line);
	const body = withHandedBlock(current.body, block);
	const decision = await confirmWrite(
		ctx,
		`Leave the landing's line on ${change.label}`,
		[
			`${GLYPH.target} ${change.label}`,
			"   merges nothing: written under its description for whoever merges it",
			block,
		].join("\n"),
	);
	if (!decision.approved) return declined(decision, "Nothing left or merged.");
	if (body.trim() !== current.body.trim()) {
		await authoring.edit(change, { body: { action: "set", value: body } });
	}
	// After the description, which a loop on another machine reads. A
	// note that can't be written fails the call, saying the line is on
	// the change all the same: asking again tries the note once more.
	try {
		noteQueued(change, {
			...line,
			...(checkout === undefined ? {} : { checkout }),
		});
	} catch (cause) {
		throw new Error(
			`${change.label} carries your line under its description, but it couldn't be noted here, so this session won't say its landing: whoever finds it merged says it with your line.`,
			{ cause },
		);
	}
	return say(
		`${GLYPH.queued} ${change.label} handed to whoever merges it, with your line under its description. Nothing was merged. The person is told when it lands, with your line and what undoes it.`,
		{ ok: true, merged: false, handed: true },
	);
}
