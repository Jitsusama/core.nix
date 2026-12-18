/**
 * A close of a hypha this machine's files hold no record of.
 *
 * `autolyse` and `regress` of a hypha by its id read this machine's
 * files alone, and a session that started a cell on another machine
 * holds no record of that cell's hypha. On 18 December five such
 * closes in three sessions on one machine were each answered, whole,
 * that the hypha was not found (pain-f5b7ec5125): nothing said the
 * hypha stood anywhere, or what the session could do about it.
 *
 * So where a close is refused for an id this machine's files hold
 * nothing by, the node is asked for the hypha's record, as a read is
 * (far.ts), and the refusal says in that id's place where the hypha
 * is kept and whom to ask to close it. Nothing is closed from here:
 * whose work a hypha is, and so who may close it, is judged from its
 * README, its sessions' logs and its node's word on who asked their
 * start, which only the machine that keeps the record holds. The rest
 * of what the refusal said, of the other hyphae of a batch, stands as
 * it was. A machine that names no node says that, and asks nothing.
 *
 * A node takes few asks at a time, so a batch's hyphae are asked for
 * one after another, and none after an ask the node left unanswered,
 * which is said of the rest too. What a record says is another
 * machine's writing: its title is said inside marks with its own
 * marks taken out, and each line of the refusal is read once, so no
 * such word is read again as a line to replace.
 */

import { join } from "node:path";
import { isTag, saidSeal, tagOf } from "../../../../lib/core/quest/said.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { sameHypha } from "../../../../lib/internal/quest/creation/id.ts";
import { noSuchHypha } from "../../../../lib/internal/quest/fields/structural.ts";
import { type Hypha, isQuestId } from "../../../../lib/mesh/hyphae.ts";
import { nodeSocket } from "../../../../lib/mesh/node.ts";
import {
	createPresences,
	type Presence,
} from "../../../../lib/mesh/presence.ts";
import { workerSocket } from "../../../../lib/mesh/worker-socket.ts";
import type { QuestState } from "../../state.ts";
import type { QuestResult, QuestToolParams } from "../shared.ts";
import { askNode, type FarAsk, keptOn, placeSaid, remember } from "./far.ts";

/** What a close reads of a cell the mesh shows: where it runs and what it extends. */
export type Cell = Pick<
	Presence,
	"addresses" | "machine" | "relayedFrom" | "quest"
>;

/** What a close asks: this machine's node, or none, and the mesh's cells. */
interface Asked {
	readonly ask: FarAsk | undefined;
	readonly present: () => Promise<readonly Cell[]>;
}

/** This machine's node, where it names one, and the mesh as it holds it. */
function fromHere(): Asked {
	return {
		ask:
			workerSocket() === undefined && nodeSocket() === undefined
				? undefined
				: askNode,
		present: () =>
			createPresences(join(stateDir("mesh-workflow"), "presence")).listed(),
	};
}

/** How many of a machine's cells are named; the rest are counted. */
const CELLS_NAMED = 3;

/** Addresses said as one phrase: one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

/** What one close asks with, and how it is spoken of. */
interface Asking extends Asked {
	readonly state: QuestState;
	readonly signal: AbortSignal | undefined;
	/** The act as the tool takes it, `autolyse` or `regress`. */
	readonly act: string;
	/** What a session asked to close it is sent: the id, and a regress's reason. */
	readonly sent: string;
	/** What this machine is called: a room, or a machine. */
	readonly place: string;
}

/** What is said where no machine is named to ask: who can close it, and a search. */
function whoCan({ sent, place }: Asking): string {
	return `Nothing here closes it: where the id is right, a session on the machine that keeps it can, asked by \`mesh_send\` with ${sent}; \`hypha find\` searches by title the hyphae this ${place} holds.`;
}

/**
 * The addresses of the cells the mesh shows on `machine`, once each:
 * the one that extends the hypha `id` first, as the one that knows it.
 */
function cellsOn(
	cells: readonly Cell[],
	machine: string,
	id: string,
): string[] {
	const there = cells.filter(
		(one) => (one.relayedFrom ?? one.machine) === machine,
	);
	const own = there.filter((one) => one.quest === id);
	const addresses = [...own, ...there].flatMap((one) =>
		one.addresses[0] ? [one.addresses[0]] : [],
	);
	return [...new Set(addresses)];
}

/** Whom to ask on `from`, the machine that keeps the hypha `id`, where the node named it. */
async function whomToAsk(
	asking: Asking,
	from: string | undefined,
	id: string,
): Promise<string> {
	const { act, sent, present } = asking;
	if (from === undefined) {
		return `Ask a session on the machine that keeps it to ${act} it, by \`mesh_send\` with ${sent}; \`mesh_groups\` says which machine each session is on.`;
	}
	const there = cellsOn(await present(), from, id);
	const asked = `Ask a session on ${from} to ${act} it, by \`mesh_send\` with ${sent}`;
	if (there.length === 0) {
		return `${asked}; \`mesh_groups\` says which sessions are on ${from}.`;
	}
	const named = there.slice(0, CELLS_NAMED);
	const more = there.length - named.length;
	const listed = SAID_TOGETHER.format(
		more > 0 ? [...named, `${more} more`] : named,
	);
	return `${asked}. On ${from} now: ${listed}.`;
}

/** What a node's answer that is no record of the hypha comes to. */
function noRecord(asking: Asking, given: string, heard: Hypha): string {
	const none = `This ${asking.place}'s files hold no record of ${given}`;
	if ("refused" in heard) {
		return `${none}, and its node, asked which machine keeps it, says: ${heard.refused.replace(/\.$/u, "")}. ${whoCan(asking)}`;
	}
	if ("unanswered" in heard) {
		return `${none}, and its node couldn't be asked which machine keeps it: ${heard.unanswered}. ${whoCan(asking)}`;
	}
	if ("older" in heard) {
		return `${none}, and its node is one from before it could be asked which machine keeps a hypha. ${whoCan(asking)}`;
	}
	return `${none}, and its node named no hypha whose id ends in it. ${whoCan(asking)}`;
}

/** What is said of `given` where nothing is asked: no node, or no id to ask by. */
function unasked(asking: Asking, given: string): string | undefined {
	const none = `This ${asking.place}'s files hold no record of ${given}`;
	if (asking.ask === undefined) {
		return `${none}, and it names no node to ask which machine keeps it. ${whoCan(asking)}`;
	}
	return isTag(given) || isQuestId(given)
		? undefined
		: `${none}, which is neither a hypha's long id nor its tag, so its node was asked nothing. ${whoCan(asking)}`;
}

/**
 * What is said of `given`, a hypha's id or tag this machine's files
 * hold nothing by, once its node answered `heard`: where the node says
 * it is kept and whom to ask there, or why that isn't known.
 */
async function saidOf(
	asking: Asking,
	given: string,
	heard: Hypha,
): Promise<string> {
	if (!("record" in heard)) return noRecord(asking, given, heard);
	const { record, from, asked } = heard;
	// The record is another machine's writing: it is the hypha asked
	// for only where its id is the one given or that hypha's other id,
	// or ends in the tag given.
	if (
		!isQuestId(record.id) ||
		(!sameHypha(record.id, given) && tagOf(record.id) !== given)
	) {
		return noRecord(asking, given, heard);
	}
	remember(asking.state, record);
	// Its title is said inside marks, so its own marks are taken out.
	const title = record.title?.replace(/[«»]/gu, "").trim();
	const copy =
		from !== undefined && asked !== undefined
			? ` ${asked} was asked for it first and said nothing, so what ${from} holds may be a copy.`
			: "";
	return `This ${asking.place}'s files hold no record of ${record.id}${title ? ` («${title}»)` : ""}, which is ${keptOn(from)}, so nothing here closes it: the machine that keeps a hypha's record judges its close from what only it holds. ${await whomToAsk(asking, from, record.id)}${copy}`;
}

/**
 * What is said of each of `none`, the hyphae named that this machine's
 * files hold no record of, by the name given: its node is asked for
 * one after another, and for none after an ask it left unanswered.
 */
async function saidOfEach(
	asking: Asking,
	none: readonly string[],
): Promise<Map<string, string>> {
	const said = new Map<string, string>();
	let silent: Hypha | undefined;
	for (const given of none) {
		const plain = unasked(asking, given);
		if (plain !== undefined || asking.ask === undefined) {
			said.set(given, plain ?? "");
			continue;
		}
		const heard = silent ?? (await asking.ask(given, undefined, asking.signal));
		if ("unanswered" in heard) silent = heard;
		said.set(given, await saidOf(asking, given, heard));
	}
	return said;
}

/**
 * What a close comes to for the hyphae `params.id` names that this
 * machine's files hold no record of: `here`, its own refusal, with
 * each such hypha's line saying where the node says it is kept and
 * whom to ask to close it there. `by` gives this machine's node, none
 * where it names no node, which is said and asks nothing, and the
 * cells the mesh shows. It answers `here` where the refusal is of
 * something else.
 */
export async function closeFar(
	state: QuestState,
	params: QuestToolParams,
	here: QuestResult,
	signal?: AbortSignal,
	by: Asked = fromHere(),
): Promise<QuestResult> {
	if (here.ok) return here;
	const lines = here.guidance.split("\n");
	const named = (params.id ?? "").split(",").map((one) => one.trim());
	const none = [...new Set(named)].filter(
		(one) => one.length > 0 && lines.includes(`- ${noSuchHypha(one)}`),
	);
	if (none.length === 0) return here;
	const retire = params.action === "retire";
	// The mesh is read once, however many hyphae are kept elsewhere.
	let cells: Promise<readonly Cell[]> | undefined;
	const asking: Asking = {
		ask: by.ask,
		present: () => {
			cells ??= by.present();
			return cells;
		},
		state,
		signal,
		act: saidSeal(retire ? "retire" : "conclude"),
		sent: retire ? "the id and the reason" : "the id",
		place: by.ask === undefined ? "machine" : placeSaid(),
	};
	const said = await saidOfEach(asking, none);
	const bare = new Map(none.map((one) => [`- ${noSuchHypha(one)}`, one]));
	const guidance = lines.map((line) => {
		const given = bare.get(line);
		return given === undefined ? line : `- ${said.get(given) ?? ""}`;
	});
	return { ok: false, guidance: guidance.join("\n") };
}
