/**
 * mesh_settle: a cell says what it holds of work it shares with
 * another, into its quest's own record, or reads what each session on
 * its quest has said (lib/mesh/overlap.ts).
 *
 * Two overlaps are said here. The quest itself, shared by every live
 * session on it: each says its side into the one record they all read,
 * so nothing is sent. And work shared with cells on other quests, which
 * the cells found in their own talk: the saying is kept in this cell's
 * record and told to each of the others once, as an fyi, so each says
 * its own side into its own record and both show it.
 */

import { join } from "node:path";
import { StringEnum } from "@earendil-works/pi-ai";
import { Type } from "@sinclair/typebox";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { isAddress } from "../../../lib/mesh/address.ts";
import { othersOnQuest } from "../../../lib/mesh/on-quest.ts";
import {
	ABOUT_QUEST,
	HELD,
	type Holds,
	heldWords,
	holdsSaid,
	keepOverlap,
	keptWords,
	listed,
	MOST_ABOUT_CHARS,
	MOST_WITH,
	type OnQuest,
	type OverlapLine,
	overlapsOf,
	type QuestStanding,
	questStanding,
	type Stance,
} from "../../../lib/mesh/overlap.ts";
import { type Answer, answer, type Local, peers, tell } from "./local.ts";

/** Who a cell may say found an overlap its harness did not tell it of. */
const FOUND_BY = ["cells", "hub", "person", "merge"] as const;

interface SettleParams {
	readonly how?: Stance;
	readonly holds?: string;
	readonly with?: string;
	readonly about?: string;
	readonly found?: (typeof FOUND_BY)[number];
}

/** The tool as it is registered, but for what runs it. */
export const SETTLE_TOOL = {
	name: "mesh_settle",
	// Of use only to a cell that shares work with another: loaded on demand.
	exposure: "deferred" as const,
	label: "Mesh",
	promptSnippet:
		"Say what this cell holds of work it shares with another cell (an overlap, a clash, the same hypha), into its hypha's record, or read what each session on its hypha has said.",
	description:
		"Settle an overlap between cells, with no hub ruling: say what this cell holds of work it shares with another, or read what has been said. The rule: one holds the whole and the others end or take a named part, or each holds a named part of one purpose; agree it with the other cells by mesh_send first. With how, the saying is written into this cell's hypha's record (a line a count reads, and its Journey). With nothing but how and holds it is about this session's own hypha, shared with every other live session on it, each of which says its own side there. With `with` and about it is about work shared with cells on other hyphae, each of which is told once and says its side in its own record. Without how, read who else is live on this session's hypha and what each has said. What the cells can't settle goes to the network as a need (mesh_send to: need), never to a steward or orchestrator for a ruling.",
	parameters: Type.Object({
		how: Type.Optional(
			StringEnum(["whole", "part", "none"] as const, {
				description:
					"What this cell holds of what is shared: whole (all of it; the others end or take a named part), part (a named part, which holds says), none (it leaves it to the others). Left out, nothing is written and what has been said is read.",
			}),
		),
		holds: Type.Optional(
			Type.String({
				description:
					"With how: what this cell holds from now, in a sentence another cell can act on, such as the part by name; for none, what it does instead.",
			}),
		),
		with: Type.Optional(
			Type.String({
				description:
					"Comma-separated addresses of the cells on other hyphae the work is shared with, each of which is told. Left out, the overlap is this session's own hypha and its other live sessions.",
			}),
		),
		about: Type.Optional(
			Type.String({
				description:
					"With `with`: what is shared, in a few words both cells would use, such as the files, the outcome or the ask; said the same by each cell.",
			}),
		),
		found: Type.Optional(
			StringEnum(FOUND_BY, {
				description:
					"Who found the overlap, where this session's own harness did not tell it: cells (the cells themselves, in their own talk; the default), hub (a steward, an orchestrator or a lead said so), person (the person said so), merge (a merge or a rebase clashed).",
			}),
		),
	}),
};

/** How a quest's standing reads, a line a session and what it said. */
function standingSaid(
	hypha: string,
	self: string,
	standing: QuestStanding,
): string {
	const { others, own, said, unsaid, clash } = standing;
	if (others.length === 0) {
		return `No other live session is on ${hypha}, so nothing on it is shared and there is nothing to settle.`;
	}
	const lines = [
		`${others.length === 1 ? "One other live session is" : `${others.length} other live sessions are`} on ${hypha}.`,
		own
			? `${holdsSaid(`This session (${self})`, own)}.`
			: `This session (${self}) has not said what it holds.`,
		...said.map(
			({ by, holds }) => `${holdsSaid(by.addresses[0] ?? "", holds)}.`,
		),
		...(unsaid.length > 0 ? [`Not said yet: ${listed(unsaid)}.`] : []),
		standing.settled
			? "Settled: every live session on it has said what it holds, and what they said fits."
			: clash === "two-whole"
				? "Not settled: more than one says it holds the whole."
				: clash === "all-none"
					? "Not settled: every session says it holds none of it, so nobody holds the hypha."
					: "Not settled yet: not every live session has said.",
	];
	return lines.join("\n");
}

/** The addresses a `with` names, or the first that is none. */
function addressesIn(text: string): string[] | { readonly not: string } {
	const each = text
		.split(",")
		.map((one) => one.trim().replace(/^@/, "").toUpperCase())
		.filter((one) => one !== "");
	const bad = each.find((one) => !isAddress(one));
	return bad !== undefined ? { not: bad } : [...new Set(each)];
}

/**
 * Whether the record's `lines` hold that a harness told of this
 * overlap: this session of one of `cells`, or a session of theirs of
 * this one, `about` the shared quest alone or about anything else. A
 * cell that says a hub found what a harness told it of would count a
 * hub's finding where there was none.
 */
function toldByHarness(
	lines: readonly OverlapLine[],
	self: OnQuest,
	cells: readonly string[],
	onQuest: boolean,
): boolean {
	return lines.some(
		(line) =>
			line.kind === "told" &&
			(line.about === ABOUT_QUEST) === onQuest &&
			(line.session === self.session
				? line.with.some((one) => cells.includes(one))
				: cells.includes(line.cell) &&
					line.with.some((one) => self.addresses.includes(one))),
	);
}

/** Say what this cell holds of what it shares, or read what was said. */
export async function settle(at: Local, params: SettleParams): Promise<Answer> {
	const hypha = at.peer.quest;
	if (hypha === undefined || at.quests === undefined) {
		return answer(
			"This session is on no hypha whose record it can write, so it has nowhere to say what it holds. Settle it with the other cell by mesh_send; a cell on a hypha says it with mesh_settle.",
		);
	}
	const questDir = join(at.quests, hypha);
	const self: OnQuest = {
		session: at.peer.session,
		addresses: at.peer.addresses,
	};
	const sig = at.peer.signature;
	const named = params.with?.trim() ?? "";
	const about = keptWords(params.about ?? "", MOST_ABOUT_CHARS);
	if (named === "") {
		if (about !== "") {
			return answer(
				"Nothing was written: about names work shared with cells on other hyphae, so say which with `with`; leave both out for this session's own hypha.",
			);
		}
		const others = await othersOnQuest(
			{ session: self.session, quest: hypha },
			at.presences.all(),
		);
		const before = overlapsOf(questDir);
		if (params.how === undefined) {
			return answer(
				standingSaid(hypha, sig, questStanding(self, others, before)),
			);
		}
		if (others.length === 0) {
			return answer(
				`Nothing was written: no other live session is on ${hypha}, so nothing on it is shared. For work shared with a cell on another hypha, name it with \`with\` and say what is shared with about.`,
			);
		}
		const holds = heldOr(params);
		if (holds === undefined) return answer(NEEDS_HOLDS);
		const told = toldByHarness(
			before,
			self,
			others.flatMap((one) => one.addresses),
			true,
		);
		const line: Holds = {
			kind: "holds",
			at: new Date().toISOString(),
			quest: hypha,
			cell: sig,
			session: self.session,
			about: ABOUT_QUEST,
			with: others.slice(0, MOST_WITH).flatMap((one) => one.addresses[0] ?? []),
			how: params.how,
			holds,
			found: told ? "harness" : (params.found ?? "cells"),
		};
		if (!keepOverlap(questDir, line)) return answer(NOT_KEPT);
		appendJourneyByPath(
			questDir,
			`Overlap on this hypha with ${listed(others)}: ${sig} said it holds ${HELD[line.how]}: ${heldWords(holds)}.`,
		);
		return answer(
			`Written into ${hypha}'s record.\n${standingSaid(hypha, sig, questStanding(self, others, [...before, line]))}`,
			{ line },
		);
	}
	const cells = addressesIn(named);
	if (!Array.isArray(cells)) {
		return answer(
			`Nothing was written: ${JSON.stringify(cells.not)} is no cell's address. \`with\` takes addresses such as those mesh_groups lists, comma-separated.`,
		);
	}
	const theirs = cells.filter((one) => !at.peer.addresses.includes(one));
	if (theirs.length === 0 || theirs.length > MOST_WITH) {
		return answer(
			`Nothing was written: \`with\` names ${theirs.length === 0 ? "no cell but this one" : `more than ${MOST_WITH} cells`}.`,
		);
	}
	if (params.how === undefined) {
		const mine = overlapsOf(questDir).filter(
			(line): line is Holds =>
				line.kind === "holds" &&
				line.session === self.session &&
				line.with.some((one) => theirs.includes(one)),
		);
		return answer(
			mine.length === 0
				? `This session has said nothing it holds of work shared with ${theirs.join(", ")}. What they said is in their own hyphae's records, and in what they sent.`
				: mine
						.map(
							(line) =>
								`About ${heldWords(line.about, MOST_ABOUT_CHARS)} with ${line.with.join(", ")}: ${holdsSaid(`this session (${sig})`, line)}.`,
						)
						.join("\n"),
		);
	}
	if (about === "") {
		return answer(
			"Nothing was written: say what is shared with about, in a few words both cells would use.",
		);
	}
	const holds = heldOr(params);
	if (holds === undefined) return answer(NEEDS_HOLDS);
	const line: Holds = {
		kind: "holds",
		at: new Date().toISOString(),
		quest: hypha,
		cell: sig,
		session: self.session,
		about,
		with: theirs,
		how: params.how,
		holds,
		found: toldByHarness(overlapsOf(questDir), self, theirs, false)
			? "harness"
			: (params.found ?? "cells"),
	};
	if (!keepOverlap(questDir, line)) return answer(NOT_KEPT);
	appendJourneyByPath(
		questDir,
		`Overlap with ${theirs.join(", ")} about ${heldWords(about, MOST_ABOUT_CHARS)}: ${sig} said it holds ${HELD[line.how]}: ${heldWords(holds)}.`,
	);
	const standing = await peers(at);
	const there = new Set(standing.present.flatMap((one) => one.addresses));
	const told: string[] = [];
	const absent: string[] = [];
	for (const one of theirs) {
		if (!there.has(one)) {
			absent.push(one);
			continue;
		}
		tell(
			at,
			one,
			`${sig} said its side of an overlap with this cell, about ${heldWords(about, MOST_ABOUT_CHARS)}: it holds ${HELD[line.how]}: ${heldWords(holds)}. That is written in its hypha's record. Say this cell's side in its own with mesh_settle (with: ${sig}, about in the same words), which tool_search loads, or answer ${sig} if it should stand otherwise.`,
		);
		told.push(one);
	}
	return answer(
		[
			`Written into ${hypha}'s record: about ${heldWords(about, MOST_ABOUT_CHARS)} with ${theirs.join(", ")}, this session (${sig}) holds ${HELD[line.how]}.`,
			told.length > 0
				? `Told once, as an fyi that starts no turn: ${told.join(", ")}. It is settled once each has said its own side in its own record.`
				: "",
			absent.length > 0
				? `Not on the mesh now, so not told: ${absent.join(", ")}.`
				: "",
		]
			.filter(Boolean)
			.join("\n"),
		{ line },
	);
}

const NEEDS_HOLDS =
	"Nothing was written: with whole or part, say what this cell holds from now with holds, in a sentence another cell can act on.";

const NOT_KEPT =
	"Nothing was written: this hypha's record could not be written here, or the words ran past what a line keeps. Nothing is settled that the record doesn't hold; say it shorter, or try again.";

/** What the cell holds, in its words, or nothing where it must say. */
function heldOr(params: SettleParams): string | undefined {
	const said = keptWords(params.holds ?? "");
	if (said !== "") return said;
	return params.how === "none" ? "none of it" : undefined;
}
