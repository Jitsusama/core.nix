/**
 * What a regress of a ramus gives up, said to the session of the
 * hypha that leads it.
 *
 * A ramus is its leading hypha's to close, so its regress raises no
 * row for the person (../fields/ramus-leading.ts). The person may
 * have asked for that piece all the same, in words to the session of
 * the hypha it was cut off, and a regress that went on in silence
 * would leave them waiting on work nobody holds. So a regress is
 * never silent: once it has gone on, the session of the leading hypha
 * is told what was given up and why, and says it in its next reply to
 * the person where they asked for the piece in words or it can't
 * tell, which only it can judge. A line in a reply costs them
 * nothing, and a silence could.
 *
 * Where that session regresses the ramus itself, the act's own answer
 * tells it. Where another does, as the ramus's own session or one
 * that names it by id, the words go to the leading hypha by its
 * address, over the mesh's road for harness code
 * (lib/mesh/address-road.ts): a session that regresses its hypha
 * often ends in the same turn, so no model's call is counted on.
 * Where they reach nobody, the session that regressed is told so,
 * with the two ways left to say them.
 *
 * It goes at every regress of a ramus read as its leading hypha's,
 * since a record keeps no word of whose line its making was on. An
 * autolyse gives nothing up, and what it leaves unticked goes to the
 * leading hypha already (../documents/unticked-at-seal.ts).
 *
 * The hypha extension's dispatcher reads this before the regress and
 * says it after (extensions/quest-workflow/transitions.ts).
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { saidId } from "../../../core/quest/said.ts";
import type { QuestResult } from "../../../core/quest/verbs/shared.ts";
import { questAddress } from "../../../mesh/address.ts";
import { findAddressRoad } from "../../../mesh/address-road.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { sameHypha } from "../creation/id.ts";
import { discoverQuests } from "../discovery/discovery.ts";
import type { LoadedHypha, SealAsked } from "../documents/unticked-at-seal.ts";
import { ledAtClose } from "../fields/ramus-leading.ts";
import { isSealedStatus } from "../status.ts";

/** A ramus a regress would give up, and the hypha that leads it. */
interface Ramus {
	readonly ramus: string;
	/** How it is said: its title in marks, or its id where it has none. */
	readonly named: string;
	readonly leading: string;
	/** Whether the session that regresses it is on the hypha that leads it. */
	readonly byLeading: boolean;
}

/** What a regress would give up, read before it goes on. */
export interface GivenUp {
	readonly questsRoot: string;
	/** Why the session gives the rami up, as its call says. */
	readonly reason: string;
	readonly rami: readonly Ramus[];
}

/** The bus of the session that regressed, where it has one. */
type Bus = Pick<EventBus, "emit"> | undefined;

/** What the session of a leading hypha does with what it is told. */
const SAY_IT =
	"Where they asked for that piece in words, or you can't tell whether they did, say in your next reply to them that it was given up and why.";

/**
 * The live rami `asked` would regress, whole and for real, that are
 * read as the work of the hypha that leads each, as the session with
 * `loaded` asks it, and why it says it gives them up. None for any
 * other call: an autolyse, a dry run or a document's end.
 */
export function ramiAtRegress(
	loaded: LoadedHypha,
	asked: SealAsked & { readonly reason?: string | undefined },
): GivenUp {
	const { questsRoot } = loaded;
	const reason = oneLine(asked.reason?.trim() ?? "");
	if (
		asked.action !== "retire" ||
		asked.scope === "document" ||
		asked.dryRun === true
	) {
		return { questsRoot, reason, rami: [] };
	}
	const { index } = discoverQuests(questsRoot);
	const named = new Set((asked.id ?? "").split(",").map((id) => id.trim()));
	const rami = [...named].flatMap((ramus): Ramus[] => {
		const doc = index.quests.get(ramus)?.doc;
		const leading = ledAtClose(index, ramus);
		if (
			doc === undefined ||
			leading === undefined ||
			isSealedStatus(doc.frontMatter.status)
		) {
			return [];
		}
		return [
			{
				ramus,
				named: doc.title ? `«${doc.title}»` : ramus,
				leading,
				byLeading: !!loaded.questId && sameHypha(leading, loaded.questId),
			},
		];
	});
	return { questsRoot, reason, rami };
}

/** What became of words put to `to`, said as `whom`: the message, or why none was had. */
async function putTo(
	bus: Bus,
	to: string,
	whom: string,
	text: string,
): Promise<{ readonly message: string | undefined } | string> {
	const road = bus === undefined ? undefined : findAddressRoad(bus);
	if (road === undefined) {
		return `this session is off the mesh, so it has no road to ${whom}`;
	}
	const unsent = (said: string) =>
		`the mesh did not send it to ${whom} (${oneLine(said)})`;
	try {
		const went = await road({ to, text });
		if (!went.sent) return unsent(went.said);
		// Words the mesh took for an address no live cell answers to, as
		// a hypha's that no session extends, are read by nobody.
		return went.reached.length > 0
			? { message: went.message }
			: `the mesh took it for ${whom}, and reached no cell by that address`;
	} catch (error) {
		return unsent(error instanceof Error ? error.message : String(error));
	}
}

/**
 * What the session that regressed `one` for `reason` is told of it,
 * the regress having gone on.
 */
async function toldOf(one: Ramus, reason: string, bus: Bus): Promise<string> {
	if (one.byLeading) {
		return `${one.named} was a ramus of the hypha this session extends, which is that hypha's to close, so the person is told of its regress by nothing but you. ${SAY_IT}`;
	}
	const to = questAddress(one.leading);
	const whom = `${to}, the hypha that leads ${one.named}`;
	const went = await putTo(
		bus,
		to,
		whom,
		`The ramus ${one.named} (${one.ramus}), which the hypha you extend leads, was regressed by the session that sends this: «${reason}». A ramus is its leading hypha's to close, so the person is told of its regress by nothing but you. ${SAY_IT}`,
	);
	if (typeof went === "string") {
		return `What was given up was said to nobody: ${went}. Say to ${to} by its address that the ramus was regressed and why or, where no cell answers there, write it into that hypha's Journey (\`journal\` with the id ${saidId(one.leading)}), before this session ends.`;
	}
	const as = went.message === undefined ? "" : ` (${went.message})`;
	return `What was given up and why was said to ${whom}${as}: its session says it to the person where they asked for that piece or it can't tell.`;
}

/**
 * The answer `result` of a regress, with what each ramus it
 * regressed of those `given` up said to the session of the hypha that
 * leads it: after the answer where that is the session that
 * regressed, and else by the leading hypha's address over `bus`, the
 * answer saying where the words went. A refusal is answered as it
 * was, and a ramus the call left open is said to nobody.
 */
export async function withGivenUpTold(
	result: QuestResult,
	given: GivenUp,
	bus: Bus,
): Promise<QuestResult> {
	if (!result.ok || given.rami.length === 0) return result;
	const { index } = discoverQuests(given.questsRoot);
	const gone = given.rami.filter(
		(one) => index.quests.get(one.ramus)?.doc.frontMatter.status === "retired",
	);
	const said = await Promise.all(
		gone.map((one) => toldOf(one, given.reason, bus)),
	);
	return said.length === 0
		? result
		: { ...result, message: `${result.message} ${said.join(" ")}` };
}
