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
 */

import { join } from "node:path";
import { isTag, saidSeal, tagOf } from "../../../../lib/core/quest/said.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { noSuchHypha } from "../../../../lib/internal/quest/fields/structural.ts";
import { type Hypha, isQuestId } from "../../../../lib/mesh/hyphae.ts";
import { nodeSocket } from "../../../../lib/mesh/node.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import { workerSocket } from "../../../../lib/mesh/worker-socket.ts";
import type { QuestState } from "../../state.ts";
import type { QuestResult, QuestToolParams } from "../shared.ts";
import { askNode, type FarAsk, keptOn, placeSaid, remember } from "./far.ts";

/** Reads the addresses of the cells the mesh shows on a machine. */
export type CellsOn = (machine: string) => Promise<readonly string[]>;

/** The realm's mesh as this machine holds it: each cell by where it runs. */
const onMesh: CellsOn = async (machine) => {
	const present = await createPresences(
		join(stateDir("mesh-workflow"), "presence"),
	).listed();
	return present.flatMap((one) => {
		const [address] = one.addresses;
		return (one.relayedFrom ?? one.machine) === machine && address
			? [address]
			: [];
	});
};

/** This machine's node to ask, or none where it names no socket of one. */
function nodeToAsk(): FarAsk | undefined {
	return workerSocket() === undefined && nodeSocket() === undefined
		? undefined
		: askNode;
}

/** How many of a machine's cells are named; the rest are counted. */
const CELLS_NAMED = 3;

/** Addresses said as one phrase: one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en-GB", { type: "conjunction" });

/** What one close asks with: its node, its mesh and how it is spoken of. */
interface Asking {
	readonly state: QuestState;
	readonly ask: FarAsk | undefined;
	readonly cells: CellsOn;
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

/** Whom to ask on `from`, the machine that keeps the hypha, where the node named it. */
async function whomToAsk(
	asking: Asking,
	from: string | undefined,
): Promise<string> {
	const { act, sent, cells } = asking;
	if (from === undefined) {
		return `Ask a session on the machine that keeps it to ${act} it, by \`mesh_send\` with ${sent}; \`mesh_groups\` says which machine each session is on.`;
	}
	const there = [...new Set(await cells(from))];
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

/**
 * What is said of `given`, a hypha's id or tag this machine's files
 * hold nothing by: where its node says it is kept and whom to ask
 * there, or why that isn't known.
 */
async function saidOf(asking: Asking, given: string): Promise<string> {
	const { state, ask, signal, place } = asking;
	const none = `This ${place}'s files hold no record of ${given}`;
	if (ask === undefined) {
		return `${none}, and it names no node to ask which machine keeps it. ${whoCan(asking)}`;
	}
	if (!(isTag(given) || isQuestId(given))) {
		return `${none}, which is neither a hypha's long id nor its tag, so its node was asked nothing. ${whoCan(asking)}`;
	}
	const heard = await ask(given, undefined, signal);
	if (!("record" in heard)) return noRecord(asking, given, heard);
	const { record, from } = heard;
	// The record is another machine's writing: it is the hypha asked
	// for only where its id is the one given, or ends in the tag given.
	if (
		!isQuestId(record.id) ||
		(record.id !== given && tagOf(record.id) !== given)
	) {
		return noRecord(asking, given, heard);
	}
	remember(state, record);
	const title = record.title ? ` («${record.title}»)` : "";
	return `This ${place}'s files hold no record of ${record.id}${title}, which is ${keptOn(from)}, so nothing here closes it: the machine that keeps a hypha's record judges its close from what only it holds. ${await whomToAsk(asking, from)}`;
}

/**
 * What a close comes to for the hyphae `params.id` names that this
 * machine's files hold no record of: `here`, its own refusal, with
 * each such hypha's line saying where the node says it is kept and
 * whom to ask to close it there, `cells` giving the cells the mesh
 * shows on that machine. `ask` is this machine's node, and none where
 * it names no node, which is said and asks nothing. It answers `here`
 * where the refusal is of something else.
 */
export async function closeFar(
	state: QuestState,
	params: QuestToolParams,
	here: QuestResult,
	ask: FarAsk | undefined = nodeToAsk(),
	signal?: AbortSignal,
	cells: CellsOn = onMesh,
): Promise<QuestResult> {
	if (here.ok) return here;
	const named = (params.id ?? "").split(",").map((one) => one.trim());
	const none = [...new Set(named)].filter(
		(one) => one.length > 0 && here.guidance.includes(noSuchHypha(one)),
	);
	if (none.length === 0) return here;
	const retire = params.action === "retire";
	const asking: Asking = {
		state,
		ask,
		cells,
		signal,
		act: saidSeal(retire ? "retire" : "conclude"),
		sent: retire ? "the id and the reason" : "the id",
		place: ask === undefined ? "machine" : placeSaid(),
	};
	const said = await Promise.all(none.map((one) => saidOf(asking, one)));
	let guidance = here.guidance;
	none.forEach((one, at) => {
		guidance = guidance.replaceAll(noSuchHypha(one), () => said[at] ?? "");
	});
	return { ok: false, guidance };
}
