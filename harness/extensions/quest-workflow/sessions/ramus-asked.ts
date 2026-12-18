/**
 * A ramus the mesh asks for, made as the tool's own germinate makes
 * one, and taken back where no lane began for it.
 *
 * `mesh_sprout` given a title starts a piece of the session's hypha as
 * a lane that extends a ramus under it, and asks here for the ramus
 * first (lib/internal/quest/sessions/ramus-ask.ts). It is germinated
 * through the tool's own dispatch, so it takes its turn, is shared from
 * a cloud machine as any is, and leaves the session on its own hypha.
 *
 * A live ramus of the same title already under the hypha is named, and
 * none germinated beside it: a call made twice, an ask again under an
 * earlier answer's name and a ramus germinated before the session
 * learned this call each find the one that stands. Asks are answered
 * one at a time, so two of one title in one message find one ramus;
 * a hypha verb of the same message takes no part in that turn.
 *
 * Only a ramus germinated here for such an ask is taken back, where
 * the session's hypha still leads it and no session was ever recorded
 * on it. It is regressed by the sweep with no row raised for the
 * person's word, as a hypha a sprout's start made goes when nothing
 * was written under it (seeded-hypha-end.ts): the call that made it is
 * the call that takes it back, so it is no work of theirs to close,
 * and a row for each piece that fell back would ask them nothing.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { saidId } from "../../../lib/core/quest/said.ts";
import {
	madeOrder,
	sameLeading,
} from "../../../lib/internal/quest/creation/id.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	answerRamus,
	answerRamusBack,
	type Ramus,
	type RamusBack,
	type RamusWanted,
	type TakenBack,
} from "../../../lib/internal/quest/sessions/ramus-ask.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import type { QuestState } from "../state.ts";
import { handle } from "../transitions.ts";
import { sweepQuests } from "../verbs/sweep.ts";

/** A title as two are compared: its words, with one space between. */
const worded = (title: string): string => title.trim().split(/\s+/u).join(" ");

/**
 * The newest live ramus the hypha `under` leads whose title is `title`,
 * by its id, or nothing where none stands. A ramus made before its
 * hypha took another id names it by the id it had, and is found too.
 */
function standingRamus(
	questsRoot: string,
	under: string,
	title: string,
): string | undefined {
	const { index } = discoverQuests(questsRoot);
	const found = [...index.quests.values()]
		.filter(
			({ doc }) =>
				sameLeading(doc.frontMatter.parent ?? null, under) &&
				doc.frontMatter.kind === "subquest" &&
				!isSealedStatus(doc.frontMatter.status) &&
				worded(doc.title ?? "") === title,
		)
		.map(({ doc }) => doc.frontMatter.id)
		.sort(madeOrder);
	return found.at(-1);
}

/**
 * The ramus `wanted` asks for under the hypha `state`'s session
 * extends: one that stands there under its title, else one germinated
 * now and kept among those `made` here, or why none was.
 */
async function ramusFor(
	state: QuestState,
	pi: ExtensionAPI,
	wanted: RamusWanted,
	made: Set<string>,
): Promise<Ramus> {
	const under = state.questId;
	if (!under) return { none: true };
	const title = worded(wanted.title);
	const stands = standingRamus(state.questsRoot, under, title);
	if (stands) return { ramus: stands, under, made: false };
	const came = await handle(state, pi, wanted.session, {
		action: "create",
		kind: "subquest",
		parent: under,
		title,
		note: wanted.note,
	});
	if (!came.ok) return { refused: came.guidance };
	const id = came.details?.id;
	if (typeof id !== "string") {
		return { refused: "the ramus was germinated and its id was not said" };
	}
	made.add(id);
	return { ramus: id, under, made: true };
}

/**
 * Takes back the ramus `back` names, where it is one of those `made`
 * here, the hypha `state`'s session extends leads it and no session
 * was recorded on it: regressed, with why. Any other is left to stand,
 * and the answer says which it is. A ramus is asked back once: it
 * leaves `made` with the ask, whatever that comes to.
 *
 * The session check sees a lane on this machine alone, since a lane
 * on a machine beside it records its session there. What keeps a
 * ramus from being regressed under a lane is the asker, which asks
 * only where its node said nothing began.
 */
async function takenBack(
	state: QuestState,
	back: RamusBack,
	made: Set<string>,
): Promise<TakenBack> {
	const tag = saidId(back.ramus);
	if (!made.delete(back.ramus)) {
		return { stands: `${tag} was germinated by no ask of this session's` };
	}
	const held = discoverQuests(state.questsRoot).index.quests.get(back.ramus);
	const front = held?.doc.frontMatter;
	if (!front) return { stands: `no hypha ${tag} is read here` };
	if (!state.questId || front.parent !== state.questId) {
		return { stands: `${tag} is no ramus of the hypha this session extends` };
	}
	if (front.sessions.length > 0) {
		return { stands: `a session is recorded on ${tag}` };
	}
	const gone = await sweepQuests(state, "retire", {
		action: "retire",
		id: back.ramus,
		reason: back.why,
	});
	return gone.ok ? { back: true } : { stands: gone.guidance };
}

/**
 * Answer, for the session `state` is of, each ask the mesh makes for a
 * ramus under its hypha and each to take one back.
 */
export function answerRamusAsks(pi: ExtensionAPI, state: QuestState): void {
	if (!pi.events) return;
	// The rami germinated here for an ask, which alone are taken back.
	const made = new Set<string>();
	// One ask at a time: pi runs a message's tool calls together, and
	// two asks for one title would each find none and germinate two.
	let last: Promise<unknown> = Promise.resolve();
	const inTurn = <Came>(ask: () => Promise<Came>): Promise<Came> => {
		const came = last.then(ask);
		last = came.catch(() => undefined);
		return came;
	};
	answerRamus(pi.events, (wanted) =>
		inTurn(() => ramusFor(state, pi, wanted, made)),
	);
	answerRamusBack(pi.events, (back) =>
		inTurn(() => takenBack(state, back, made)),
	);
}
