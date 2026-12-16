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

/** A description split into its paragraphs. */
const PARAGRAPHS = /\n\s*\n/;

/**
 * A description with `block` as its landing's line, in place of any it
 * carried: under the TL;DR of one in four sections, where a stack note
 * sits too, and at the end of one in any other shape.
 */
export function withHandedBlock(body: string, block: string): string {
	const { fields, context } = readPrFields(body);
	if (fields.tldr !== undefined) {
		return reviseFields(body, {}, [
			...context.filter((one) => !isHandedBlock(one)),
			block,
		]);
	}
	const kept = body
		.trim()
		.split(PARAGRAPHS)
		.filter((paragraph) => paragraph !== "" && !isHandedBlock(paragraph));
	return `${[...kept, block].join("\n\n")}\n`;
}

/** Leave `line` on a change another merges, merging nothing. */
export async function handOver(
	ctx: Parameters<Parameters<ExtensionAPI["registerTool"]>[0]["execute"]>[4],
	bound: BoundTarget,
	change: NonNullable<ReturnType<typeof hostedChange>>,
	authoring: NonNullable<BoundTarget["provider"]["authoring"]>,
	line: HandedLine,
): Promise<Answer> {
	const current = await bound.provider.changes?.fetch(change);
	if (current === undefined) {
		return refuse(
			`The ${bound.provider.id} provider cannot read this change's description, so your line can't be left where whoever merges it reads it. Nothing was kept and nothing merged: merge it yourself, or say its landing in your reply once it lands.`,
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
	// After the description, which a loop on another machine reads: a
	// note that can't be written fails the call, and asking again writes
	// the same block and tries the note once more.
	noteQueued(change, line);
	return say(
		`${GLYPH.queued} ${change.label} handed to whoever merges it, with your line under its description. Nothing was merged. The person is told when it lands, with your line and what undoes it.`,
		{ ok: true, merged: false, handed: true },
	);
}
