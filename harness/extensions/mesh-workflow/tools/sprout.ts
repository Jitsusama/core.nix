/**
 * mesh_sprout: new work fed in from inside pi, started by the node as a
 * cell of its own and tied to this one, as the launcher's Start New
 * Work and `mycelium sprout` start it.
 *
 * From a session a worker's account runs it begins a lane instead,
 * below the session's own hold or on a machine beside its own. Every
 * start is asked under a name, the call's own where it brings none,
 * so that asking again joins it.
 *
 * A call says the kind of work it hands over, which goes with the
 * start: the machine it lands on reads what the new session runs on
 * from it (lib/mesh/sprout-kind.ts).
 */

import { StringEnum } from "@earendil-works/pi-ai";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Type } from "@sinclair/typebox";
import { FENCED_AT_HOME } from "../../../lib/internal/fence/fence-begun.ts";
import { STRICT, sandboxName } from "../../../lib/internal/sandbox/sandbox.ts";
import {
	modelsNamedIn,
	type NamedModel,
} from "../../../lib/internal/session/asked-models.ts";
import {
	handsOn,
	personBehind,
	personsTypedLines,
} from "../../../lib/internal/session/person-behind.ts";
import { mintedAt } from "../../../lib/internal/void-line/minted.ts";
import type { NodeStarted } from "../../../lib/mesh/node.ts";
import { STAYS_SAID } from "../../../lib/mesh/presence-stays.ts";
import {
	callsName,
	type DeclaredFence,
	freshName,
	type Lane,
	type RunProgram,
	runProgram,
	type SproutAnswer,
	type Sprouting,
	shapedAsName,
	sprout,
} from "../../../lib/mesh/sprout.ts";
import {
	askedOfACloudMachine,
	tookNoNeed,
} from "../../../lib/mesh/sprout-cloud.ts";
import {
	kindRefused,
	kindUnsaid,
	kindWent,
	nodeTookNoKind,
} from "../../../lib/mesh/sprout-kind.ts";
import { seedReaches } from "../../../lib/mesh/sprout-left-out.ts";
import {
	BEFORE_STAYS,
	sayingStays,
	staysRefused,
} from "../../../lib/mesh/sprout-stays.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import {
	KIND_SAYS,
	WORK_KINDS,
	type WorkKind,
} from "../../../lib/roles/index.ts";
import { type Answer, answer } from "./local.ts";

/** What mesh_sprout is called with. */
export interface SproutParams {
	readonly words: string;
	/**
	 * The kind of work handed over, which chooses what the new session
	 * runs on. The tool's declaration asks every call for one
	 * ({@link kindOwed}); a start made in code that names none names
	 * no model, as before a kind was said.
	 */
	readonly kind?: WorkKind;
	readonly folder?: string;
	readonly machine?: string;
	/** The name an earlier answer said to ask again under. */
	readonly name?: string;
	/** The fence the session it starts must run its commands in. */
	readonly fence?: "strict";
	/** Why the session it starts stays on the machine it starts on. */
	readonly stays?: string;
}

/** Where the session asking sits, as far as a sprout must know. */
export interface Seat {
	/** It reaches its node through the worker socket, as a room's seat does. */
	readonly worker: boolean;
	/**
	 * The name of this call's start, when the call brings none; another
	 * for the start it asks `again` as plain work.
	 */
	readonly name?: (again?: string) => string;
	/**
	 * The person is behind the session as it calls, by a line of
	 * theirs or a start they asked themselves
	 * (lib/internal/session/person-behind.ts), so each start it makes
	 * says so. One they are behind by its starter's word says nothing,
	 * and neither does a strict session, the kind that reads a
	 * stranger's text, as a spawn's start says nothing for one
	 * (extensions/quest-workflow/verbs/spawn-behind.ts).
	 */
	readonly behind?: true;
	/**
	 * The models the person named in lines they typed to the session,
	 * of those it can run, each with when they typed it
	 * (lib/internal/session/asked-models.ts): read from its log as the
	 * call is made, never from the call. A naming its own starter said
	 * to it is no line of theirs here, so it goes one start and no
	 * further, and a strict session says none.
	 */
	readonly personsModel?: readonly NamedModel[];
	/**
	 * The session runs strict, so each start it makes says nothing of
	 * who is behind it, whatever else its seat says, and the answer
	 * says so: its model reads the tool's promise as any session's
	 * does.
	 */
	readonly strict?: true;
	/**
	 * Mints the id of the hypha the session a start begins makes, so
	 * the answer can say that cell's address, the id's tag, at once.
	 * A seat that mints none asks as before, and its answer says the
	 * address follows.
	 */
	readonly mints?: () => string;
}

/** What of a session a seat is read from: its log, and its models where it has them. */
type Sitting = Pick<ExtensionContext, "sessionManager"> &
	Partial<Pick<ExtensionContext, "model" | "modelRegistry">>;

/** A model as a fleet or a round names one: its provider, then its id. */
const written = (model: { provider: string; id: string }): string =>
	`${model.provider}/${model.id}`;

/**
 * The models the person named in the lines of theirs `session`'s log
 * holds, of those it can run, beside the one it runs on.
 */
function namedTo(session: Sitting): NamedModel[] {
	const known = session.modelRegistry?.getAvailable().map(written) ?? [];
	if (known.length === 0) return [];
	return modelsNamedIn(
		personsTypedLines(session.sessionManager.getEntries()),
		known,
		session.model ? written(session.model) : undefined,
	);
}

/**
 * Where `session` sits as it makes the tool call `call`: whether it
 * reaches its node through the worker socket, whether the person is
 * behind it and which models they named to it, each read as the
 * call is made, and the name its
 * start goes under, drawn from the call's own id so the same call
 * made twice joins the start it began. It mints a hypha's id as the
 * void's line does, dated in UTC, which is the only one the session
 * started makes its hypha under (quest/sessions/seeded-id.ts).
 */
export async function seatOf(session: Sitting, call: string): Promise<Seat> {
	const worker = workerSocket() !== undefined;
	const name = (again = "") =>
		callsName(session.sessionManager.getSessionId(), `${call}${again}`);
	const mints = () => mintedAt(Date.now());
	if (sandboxName() === STRICT) return { worker, name, mints, strict: true };
	const { behind } = await personBehind(session, {
		branch: session.sessionManager.getEntries(),
	});
	const said = handsOn(behind) ? { behind: true as const } : {};
	const models = namedTo(session);
	const named = models.length > 0 ? { personsModel: models } : {};
	return { worker, name, mints, ...said, ...named };
}

/** A person's own machine, whose sessions ask the node itself. */
const AT_THE_NODE: Seat = { worker: false };

/**
 * When a session starts a cell. The tool's own words said to use it
 * when the person says to, and its line in the index of tools a
 * session may load said no rule: on 16 December 2026 the person said
 * "i have to tell cells to make cells". It opens "When", as the
 * index carries only a rule that does (loadout-workflow's
 * loadable.ts), and names a look first, since the same piece judged
 * twice is otherwise two cells. A piece of the hypha's own gets a
 * ramus: until 18 December 2026 it was sent to a session on the hypha
 * itself, and seven lanes stood at one tip (one-at-the-tip.ts). From a
 * cloud machine it is a hypha of its own and no ramus yet: a ramus
 * germinated there is not on the machine its session stands on, whose
 * extend of it is refused.
 */
const SPROUT_UNASKED =
	"When the work in hand holds a piece with an outcome of its own that is not this hypha's, start it as a cell of its own with mesh_sprout, by your own judgement and asking nobody, unless hypha find shows a live hypha that already holds it, which is handed it by mesh_send instead: say in its words what done is, and carry on with what is yours. A piece of this hypha's own never goes to a second session on this hypha: germinate a ramus under it (kind ramus, a title naming the piece, a note saying what done is) and hypha inoculate the ramus, or where that starts nothing, as from a cloud machine, start it with mesh_sprout, naming no hypha for it to extend, since its session makes a hypha of its own.";

/**
 * The tool as it is registered, but for what runs it. A strict
 * session, the kind that reads a stranger's text, is told no rule to
 * start one unasked.
 */
export function sproutTool(strict = sandboxName() === STRICT) {
	return {
		name: "mesh_sprout",
		// Loaded on demand: declared, its words cost every turn of every
		// session, where the index carries its rule in one line.
		exposure: "deferred" as const,
		label: "Mesh",
		promptGuidelines: strict ? [] : [SPROUT_UNASKED],
		...SPROUT_SAYS,
	};
}

/** What the tool says of itself and takes. */
const SPROUT_SAYS = {
	description:
		"Start new work as a cell of its own, in one step: words or a link (a PR, an issue, a Slack thread) go to the node, which starts a new pi session in the work's repository, on the machine named or, naming none, on a cloud machine the node chooses (this machine or another where none takes it, which the answer says). That session makes its own top-level hypha, which records that it split from this cell; or, where a hypha that stands already holds the work's link, it joins that one, which doesn't. It takes no hypha to work on. For a piece of this hypha's own, germinate a ramus under it first (kind ramus, a title naming the piece, a note saying what done is), then use hypha inoculate with the ramus's id, which shares the ramus with the machine it names before the session starts. Where hypha inoculate starts nothing or is refused, as from a cloud room, sprout the piece all the same and name no hypha for its session to extend: it makes a hypha of its own, named for the piece. Where this session holds a line of the person's own, or they asked its start themselves, the start says they are behind it, so the session it starts may post in their name as this one may; that goes one start and no further, so a session started on such a word says nothing with a start of its own, and the one it starts posts by their list alone. The answer says so where this machine's mycelium or its node is from before the word. A strict session's start says nothing of who is behind it, whoever is; the answer to a start that began, or may have, says that too. A model the person named in a line they typed to this session goes with the start as well, with when they typed it: the tool reads it from this session's log, never from this call, and the session it starts may then name that model for a fleet or a review round as this one may, where its node says a person is behind its start. That goes one start and no further too, a strict session's start says none, and the answer says where this machine's mycelium or its node takes none. Use it by your own judgement, asking nobody, when the work in hand holds a piece with an outcome of its own that is not this hypha's, as when the person says to start, branch out or hand off a piece of work rather than do it here. Nothing opens on their screen: the answer says how to reach it. The answer says the address the new session will stand as, or that none is known yet. Where the node sends it, a finding follows once that session stands, opening with the address it stands as. A start the person asked for is told to them with its address in the first reply that reads one.",
	parameters: Type.Object({
		words: Type.String({
			description:
				"The work: a link alone, or the words for it, yours or the person's, which the new session reads first",
		}),
		kind: StringEnum(WORK_KINDS, { description: KIND_SAYS }),
		folder: Type.Optional(
			Type.String({
				description:
					"The folder it works in: a repository's, or one within it such as a zone's, which it starts in as named; left out, the link's repository under ~/src, else this session's folder when it is a repository. Never home. From a session on a cloud machine naming no machine, leave it out: the lane begins in a tree its machine cuts for it of what this session's own tree is cut of, its zone or its repository. Where none is cut for it, as for a strict lane, a session cut no tree or a node that cuts none, it begins with no repository and its session cuts a tree of its own, or it ends at once; so say the repository or zone in the words all the same. A folder named is refused unless it lies within where that machine cuts its trees and the machine's node can read it, so a zone's path, the session's own tree and the machine's checkout are each refused. From one naming a cloud machine beside its own, never left out, since nothing of this session's is there and a start that leaves it out is refused: the zone alone, as a path within that machine's checkout, never an absolute folder, or the word none for work with no repository, which begins there in a folder of its own. Or another repository by its host, as <host>:<owner>/<repo>, such as github:owner/repo, with a machine or none. From a session on a cloud machine the lane begins in a tree that machine cuts of its own checkout of the repository, and is refused where it cuts none or holds no checkout of it; from any other session it begins in the checkout here, or with no repository where none here is of it.",
			}),
		),
		machine: Type.Optional(
			Type.String({
				description:
					"The machine it starts on, by its mycelium node's name; left out, a cloud machine the node chooses, so name this one to keep the work here. From a session on a cloud machine, a cloud machine beside its own is named with a folder, which says what the work begins in there.",
			}),
		),
		name: Type.Optional(
			Type.String({
				description:
					"Only when asking again: the name an earlier answer said to ask again under, with the same words, folder and machine, which joins the start if it began and begins no second. Left out on a first ask",
			}),
		),
		fence: Type.Optional(
			Type.Literal("strict", {
				description: `Say strict when the session it starts will read what a stranger wrote, or build or run it: its node is asked to declare the strict fence for it, so its commands run in the strict sandbox or it doesn't start. Nothing starts where this machine's mycelium or its node takes no such word. The answer says the fence its node declared; hand a stranger's text only to one it says is strict. Left out, the node chooses, and the answer says what it chose where it says. ${FENCED_AT_HOME} A sprout takes no none: start work needing one of them with hypha inoculate, fence none and a reason`,
			}),
		),
		stays: Type.Optional(
			Type.String({
				description: `Say ${STAYS_SAID}. Nothing starts where this machine's mycelium or its node takes no such word, or where the start lands on a cloud machine`,
			}),
		),
	}),
};

/**
 * Sprouts what `params` asks from `cwd`, tied to the cell at `address`
 * when this session is on the mesh, answering where it started and how
 * to reach it, or why nothing started. Every start is asked under a
 * name, the one the call brings or the one drawn for this call, which
 * the answer gives back wherever asking again may be wanted. Where
 * this machine's mycelium takes no name at its node's own socket, a
 * start the call brought none for is asked once more under none. A
 * call that brings a name out of shape, or one no longer taken,
 * starts nothing.
 */
export async function sproutFrom(
	params: SproutParams,
	cwd: string,
	address: string | undefined,
	run: RunProgram = runProgram,
	signal?: AbortSignal,
	seat: Seat = AT_THE_NODE,
): Promise<Answer> {
	const given = params.name?.trim();
	const refused = nameRefused(given);
	if (refused) return answer(`⊘ Nothing was sprouted: ${refused}`, {});
	const unsaid = staysRefused(params.stays);
	if (unsaid) return answer(`⊘ Nothing was sprouted: ${unsaid}`, {});
	// Said on every ask of this start, and never left out to get one.
	const stays = sayingStays(run, params.stays);
	const named = (again?: string) => given || (seat.name ?? freshName)(again);
	const name = named();
	// Only a worker's start on a machine it names beside its own is
	// answered once its lane's session stands; any other is answered as
	// its node takes the ask, so it is said only to be asked.
	const waited = seat.worker && Boolean(params.machine?.trim());
	const madeAs = mintedFor(params, seat);
	const { kind } = params;
	const sprouting: Sprouting = {
		words: params.words,
		...(kind === undefined ? {} : { kind }),
		...(params.folder !== undefined ? { folder: params.folder } : {}),
		...(params.machine !== undefined ? { on: params.machine } : {}),
		...(address ? { from: address } : {}),
		once: name,
		...(seat.worker ? { worker: true } : {}),
		...(seat.behind && !seat.strict ? { behind: true } : {}),
		...(seat.personsModel?.length && !seat.strict
			? { personsModel: seat.personsModel }
			: {}),
		...(params.fence === "strict" ? { fence: "strict" } : {}),
		...(madeAs ? { madeAs } : {}),
	};
	// A start its node places says it needs a cloud machine, as a need's
	// own start does (lib/mesh/sprout-cloud.ts).
	const placed = askedOfACloudMachine(sprouting);
	// A name mycelium itself refused reached no node, so nothing began:
	// the start is asked under none, as it was before a call named one.
	// One the call brought is an earlier answer's, and its start may
	// stand, so that refusal is the answer.
	// A node from before a sprout said a kind refuses the ask for
	// saying one, so nothing began either: the start is asked saying
	// none, as it was before a call said one. A kind this machine's
	// mycelium refused is left out by the sprout itself, which says so.
	// Each refusal is met once, in whichever order they come, so a node
	// that takes neither a name nor a kind still starts the work.
	let nodeTookNone = false;
	const asks = async (asked: Sprouting): Promise<SproutAnswer> => {
		let plain = asked;
		let went = await sprout(plain, cwd, stays.run, signal);
		for (let again = 0; again < 2 && !went.ok; again += 1) {
			if (plain.kind !== undefined && nodeTookNoKind(went)) {
				const { kind: _refused, ...unkinded } = plain;
				plain = unkinded;
				nodeTookNone = true;
			} else if (went.unnamed && !given && plain.once !== undefined) {
				const { once: _refused, ...unnamed } = plain;
				plain = unnamed;
			} else {
				break;
			}
			went = await sprout(plain, cwd, stays.run, signal);
		}
		return went;
	};
	// What became of its kind, said of every start that began. One that
	// only may have is told only of a kind this machine's mycelium or
	// its node took none of, since no answer of its says whether a kind
	// it said went with it.
	const kindSaid = (said: Answer, went: SproutAnswer): Answer => {
		if (kind === undefined) return said;
		if (nodeTookNone || went.kindUnsaid) {
			return saying(said, kindUnsaid(kind));
		}
		return went.ok ? saying(said, kindWent(kind)) : said;
	};
	const first = await asks(placed ?? sprouting);
	// Where no cloud machine takes it, it is asked again as plain work:
	// nothing the caller asked for is refused for a need it never named.
	const fell = placed ? fallenBack(first) : undefined;
	// A node that refused the first ask may answer one under its name
	// the same, so the plain one goes under a name of its own.
	const answered =
		fell === undefined
			? first
			: await asks({ ...sprouting, once: named(PLAIN) });
	if (stays.unknown()) {
		return answer(`⊘ Nothing was sprouted: ${BEFORE_STAYS}`, {});
	}
	if (!answered.ok) {
		const outside =
			folderRefused(answered, params, seat) ??
			folderOwed(answered, params, seat);
		if (outside) {
			return answer(
				`⊘ Nothing was sprouted: ${outside}${given ? keptUnder(given) : ""}`,
				given ? { name: given } : {},
			);
		}
		const said = unstarted(
			fell === undefined
				? answered
				: { ...answered, reason: `${answered.reason}. ${fell.first}` },
		);
		if (!answered.mayLand) return said;
		// A start that may have begun began as a strict one's does.
		return kindSaid(seat.strict ? saying(said, STRICT_UNSAID) : said, answered);
	}
	// Said where a word of the person never left, or nobody knows what
	// holds the session it started.
	const whole = (said: Answer): Answer => {
		if (seat.strict) return kindSaid(saying(said, STRICT_UNSAID), answered);
		const behind = answered.behindUnsaid ? saying(said, BEHIND_UNSAID) : said;
		return kindSaid(
			answered.personsModelUnsaid
				? saying(behind, PERSONS_MODEL_UNSAID)
				: behind,
			answered,
		);
	};
	const asked = params.fence === "strict";
	// The id's tag is the cell's address only where the id went with
	// the ask that began it.
	const stands = answered.madeAsUnsaid ? undefined : tagOf(madeAs);
	if ("sprouted" in answered) {
		const lane = answered.sprouted;
		const said = began(lane, waited ? name : undefined, stands);
		const fence = fenceSaid(lane.fence, asked);
		return whole(fence ? saying(said, fence) : said);
	}
	// A worker's ask names no cell to tie to, and its seat has no launcher.
	const said = started(
		answered.started,
		seat.worker ? undefined : address,
		seat,
		stands,
	);
	// A session's start answers no fence, so one asked strict is said
	// to be one nobody's word holds strict.
	const fence = fenceSaid(undefined, asked);
	const landed =
		fell === undefined
			? said
			: saying(said, fell.landed(answered.started.machine));
	return whole(fence ? saying(landed, fence) : landed);
}

/**
 * Why a call of mesh_sprout that names no kind of work, or a word
 * that is none, starts nothing, in the words its answer says. A
 * session's own call is held to a kind by the tool's declaration
 * before it runs; this holds a call that came by another road.
 */
export function kindOwed(params: {
	readonly kind?: unknown;
}): Answer | undefined {
	const refused = kindRefused(params.kind, "mesh_sprout");
	return refused ? answer(`⊘ Nothing was sprouted: ${refused}`, {}) : undefined;
}

/** How an answer names each fence a node declares. */
const FENCE_NAMED = {
	strict: "the strict fence",
	fence: "the agent fence",
	none: "no fence",
} as const;

/**
 * What a start's answer says of the fence its node `declared` for it,
 * where the call `asked` strict or not: the node's word of what it
 * asked of the machine that begins the session, which runs it so or
 * refuses it. A start asked strict that its node declared anything
 * else for, or said no fence of, is said to be one no stranger's text
 * goes to, since nothing then says its commands run strict. Nothing
 * where no fence was asked and none said. The agent fence is said
 * as what its node's word is: the launcher the start ran in and the
 * doors that opens, never a sandbox round the session's own commands,
 * which a machine's launcher may start with none.
 */
function fenceSaid(
	declared: DeclaredFence | undefined,
	asked: boolean,
): string | undefined {
	if (declared === "strict") {
		return "Its node declared the strict fence for its start, so its session's commands run in the strict sandbox or it doesn't start: that is its node's word, and the session is told its own sandbox as it starts, so it can say it when asked.";
	}
	if (asked) {
		const why = declared
			? `its node declared ${FENCE_NAMED[declared]} for its start`
			: "its node's answer says no fence";
		return `It was asked strict and ${why}, so nothing says its commands run strict: give it no stranger's text and nothing a stranger wrote to build or run, and end it if that is what it was for.`;
	}
	if (declared === undefined) return undefined;
	if (declared === "fence") {
		return "Its node declared the agent fence for its start, not the strict one. That word names the launcher its start ran in and the doors that launcher opens, and says nothing of whether its session's own commands run in a sandbox: only the strict fence says that. Give it no stranger's text to read, build or run.";
	}
	return `Its node declared ${FENCE_NAMED[declared]} for its start, not the strict one: give it no stranger's text to read, build or run.`;
}

/** What the answer to a strict session's start says, where it began or may have. */
const STRICT_UNSAID =
	"This session runs strict, so the start it asked said nothing of who is behind this session: the session that start begins posts in the person's name only where their list allows, and what it would post past that it is told to tell this session.";

/** What a start says whose word that the person is behind its asker went nowhere. */
const BEHIND_UNSAID =
	"This machine's mycelium or its node is from before a start could say the person is behind the session that asks, so that went unsaid: the session this starts posts in their name only where their list allows, and what it would post past that it tells this session, to post from here.";

/** What a start says whose list of the models the person named went nowhere. */
const PERSONS_MODEL_UNSAID =
	"This machine's mycelium or its node is from before a start could say a model the person named, so a model the person named to this session went unsaid: the session this starts runs its fleets and review rounds on its usual model, unless they name another to it there.";

/** What tells the name of a call's second ask, as plain work, from its first. */
const PLAIN = "\nplain";

/** What an ask for a cloud machine that fell back to plain work says. */
interface Fell {
	/** Of the first ask, where the second starts nothing either. */
	readonly first: string;
	/** Of where it starts, once the second lands on `machine`. */
	readonly landed: (machine: string) => string;
}

/**
 * What to say of `first`, the answer to an ask for a cloud machine,
 * where it is asked again as plain work, or nothing where it stands as
 * the answer. It is asked again only where the node itself refused, so
 * nothing began and a node ruled, or where this machine's mycelium
 * takes no need on a sprout, which it says before it asks anything. An
 * ask that may have started is never asked twice, and neither is one
 * that failed in mycelium's own words or answered what this harness
 * can't read: no node said no cloud machine took it, so saying so
 * would be a guess.
 */
function fallenBack(first: SproutAnswer): Fell | undefined {
	if (first.ok || first.mayLand) return undefined;
	if (first.nothingStarted && !first.unreached) {
		const why = first.reason;
		return {
			first: `Asked first for a cloud machine, the node said: ${why}`,
			// A spawn's answer says the same words, which a count reads.
			landed: (machine) =>
				`No cloud machine took it (${why}), so it starts as plain work on ${machine}.`,
		};
	}
	if (!tookNoNeed(first)) return undefined;
	return {
		first:
			"Asked first for a cloud machine, which this machine's mycelium takes no need for",
		landed: (machine) =>
			`This machine's mycelium takes no need on a sprout, so it was asked as plain work and starts on ${machine}.`,
	};
}

/** A start's answer with `more` said after it. */
function saying(said: Answer, more: string): Answer {
	return {
		...said,
		content: said.content.map((part) => ({
			...part,
			text: `${part.text} ${more}`,
		})),
	};
}

/**
 * Why a call that brings the name `given` starts nothing, if it does:
 * a name is a model's words, said on to mycelium and back into the
 * conversation.
 */
function nameRefused(given: string | undefined): string | undefined {
	if (!given) return undefined;
	return shapedAsName(given)
		? undefined
		: "a name is the one an earlier answer gave, of letters, digits, dots and dashes alone, so give it as it was written";
}

/**
 * The words only a room's node says, and only where it refuses the
 * folder a lane below its asker's hold was to begin in, one that
 * isn't there, isn't a folder or isn't within that hold's tree. They
 * stand in the sentence its refusal ends on, after what was wrong and
 * a colon, which says how mycelium's own command names a folder:
 * words no tool here takes. A node of 17 December 2026 words that
 * sentence anew and keeps these, so they are all that is matched.
 */
const FOLDER_REFUSED = " a folder within its asker's tree";

/**
 * What a room's session is told to ask in place of a folder its node
 * refused. On 16 December 2026 one was refused three folders running
 * before a fourth took: a zone's path, which mycelium joins to the
 * session's own folder, its home; its own tree, which only its
 * account reads and its node runs as another; and the room's
 * checkout, which lies outside its hold's tree. Each refusal ended on
 * asking again with the same folder, and none said that the folder
 * left out begins the lane.
 *
 * A node of 17 December 2026 begins a lane in a tree its machine cuts
 * of a repository named by its host, so that is said too, as
 * `repository`: but not of a `folder` that itself spells one, which
 * only a node from before that day refuses as a folder.
 */
function leaveFolderOut(folder: string): string {
	const repository = SPELLS_REPOSITORY.test(folder.trim())
		? ""
		: " To begin it in another repository, name that repository as folder by its host, such as github:owner/repo.";
	return `Don't ask again with this folder. From a session on a cloud machine that names no machine, call mesh_sprout with folder left out: the lane begins in a tree its machine cuts for it of what this session's own tree is cut of, its zone or its repository, or, where none is cut for it, with no repository where that machine cuts its trees, its session then cutting a tree of its own; so say the repository or zone in the words all the same. This machine's node takes a folder only within where it cuts its trees and only one its own account can read, which a zone's path, a session's own tree and the machine's checkout are not.${repository} To have a tree cut for a zone before the lane starts, name a cloud machine beside this one in machine, with the zone as folder.`;
}

/**
 * A folder that spells a repository by its host, `<host>:<owner>/<repo>`,
 * as mycelium reads one (its sprout/spelled.rs): a word before a colon,
 * then an owner and a name with one slash between.
 */
const SPELLS_REPOSITORY = /^[^:/\s]+:[^/\s]+\/[^/\s]+$/u;

/**
 * What is said where the node of a worker's `seat` refused the folder
 * `params` names for a lane on its own machine: the node's own words
 * of what was wrong with it, then what to ask in its place. Nothing
 * where the refusal is of anything else, which is said as any is.
 * No name is made for it: the node judged the folder before it
 * started anything, and the ask that works is another ask. A name
 * the call brought is said on by its caller ({@link keptUnder}).
 */
function folderRefused(
	answered: Extract<SproutAnswer, { ok: false }>,
	params: SproutParams,
	seat: Seat,
): string | undefined {
	if (!seat.worker || answered.mayLand) return undefined;
	const folder = params.folder?.trim();
	if (!folder || params.machine?.trim()) return undefined;
	const named = answered.reason.indexOf(FOLDER_REFUSED);
	if (named < 0) return undefined;
	// The colon that opens the sentence those words stand in.
	const ends = answered.reason.lastIndexOf(": ", named);
	if (ends < 0) return undefined;
	return `${answered.reason.slice(0, ends)}. ${leaveFolderOut(folder)}`;
}

/**
 * What goes after such an answer where the call brought the name
 * `given`, an earlier answer's: that earlier ask may have begun a
 * lane, which only an ask under its name joins, so the name stays in
 * the words and in the details, and a next ask draws no fresh one
 * that would begin a second lane beside it.
 */
function keptUnder(given: string): string {
	return ` This ask came under name: "${given}", an earlier answer's: ask under it again only with what that earlier ask named, so a lane it began is joined and none begun twice.`;
}

/**
 * Words a node says where a start on a machine beside its asker's
 * names nothing that machine cuts a tree of, as mycelium writes them
 * (`names_none` in its node's worker/sprout/repository.rs). It says
 * them of a folder named that is no zone too, so they answer a start
 * with no folder only by {@link folderOwed}'s own guard on the
 * folder. A node of 17 December 2026 goes on to name a repository
 * too and keeps these, so they are all that is matched; reworded
 * there, the refusal is said as it came.
 */
const NAMES_NOTHING_BESIDE =
	" names a zone, a path of plain parts within its checkout";

/**
 * What a cloud machine's session is told to name where it named a
 * machine beside its own and no folder. On 17 December 2026 one
 * machine counted five such starts refused in a day, in four
 * sessions: the folder's own words said it may be left out, each
 * refusal ended on asking again with the same words, folder and
 * machine, and no refusal named the word for no repository.
 */
const NAME_ONE_OF_THREE =
	"Don't ask again with folder left out. With a cloud machine beside this one named, folder says what the lane begins in there, since nothing of this session's is on that machine, and it is one of three: a zone, as a path within that machine's checkout, which it cuts a tree for; a repository by its host, such as github:owner/repo, where that machine cuts trees of one; or the word none, for work with no repository, which begins there in a folder of its own. To keep it on this machine, name this machine in machine with folder left out; with machine left out too, the node chooses a cloud machine.";

/**
 * What is said where the node of a worker's `seat` refused a start
 * `params` names a machine for and no folder, since it named nothing
 * that machine begins a lane in: the node's own words, then what to
 * name. Nothing where a folder was named, which the node's words
 * judge as it is, or where the refusal is of anything else. No name
 * is made for it: the node judged the start before it began
 * anything, and the ask that works is another ask. A name the call
 * brought is said on by its caller ({@link keptUnder}).
 */
function folderOwed(
	answered: Extract<SproutAnswer, { ok: false }>,
	params: SproutParams,
	seat: Seat,
): string | undefined {
	if (!seat.worker || answered.mayLand) return undefined;
	if (params.folder?.trim() || !params.machine?.trim()) return undefined;
	if (!answered.reason.includes(NAMES_NOTHING_BESIDE)) return undefined;
	return `${answered.reason}. ${NAME_ONE_OF_THREE}`;
}

/**
 * What a sprout that didn't begin, or may have, says: why, and the name
 * it was asked under wherever mycelium ran under one, since only an ask
 * under that name is sure to begin no second lane.
 */
function unstarted(answered: Extract<SproutAnswer, { ok: false }>): Answer {
	const under = "under" in answered ? answered.under : undefined;
	const named = under ? { name: under } : {};
	const how = `call mesh_sprout with the same words, folder and machine, and name: "${under}"`;
	if (answered.mayLand) {
		const again = under ? ` To ask again, ${how}.` : "";
		return answer(`The sprout may have started; ${answered.reason}.${again}`, {
			mayLand: true,
			...named,
		});
	}
	const retry = under
		? `. If you ask again, ${how}, so a lane this ask did begin is joined and none begun twice.`
		: "";
	return answer(`⊘ Nothing was sprouted: ${answered.reason}${retry}`, named);
}

/**
 * What a start that began, or was asked, says of the address of its
 * session where no id minted for its hypha went with the ask. The
 * node answers before that session stands, so such an answer holds
 * no address, and a session that read nothing of one coming told the
 * person a machine and a hold, which name no cell they can follow.
 * The node's finding is then the one place the address is said.
 */
const ADDRESS_FOLLOWS =
	"Its address is not in this answer: where the node sends it, a finding that opens with the address comes to this session once the new session stands. Where the person asked for this start, tell them in this reply that its address follows, and say it to them in the reply that reads that finding.";

/**
 * What such a start says of it where the id went: the address its
 * session's cell will stand as, `stands`, which the id's tag is,
 * since the person asked on 9 December 2026 for the cell's id as it
 * is made, to follow along. It is no proof the session stands, and a
 * session that joins a live hypha, or whose harness leaves the id
 * unused, stands as another, so the node's finding is still named as
 * the proof. Given no address, that it follows.
 */
function addressSaid(stands: string | undefined): string {
	if (!stands) return ADDRESS_FOLLOWS;
	return `Its address will be ${stands}, unless its session joins a live hypha or makes its own under another id. Where the node sends it, a finding still comes to this session once the new session stands, opening with the address it stands as. Where the person asked for this start, tell them in this reply that it will stand as ${stands}; where the finding names another address, say that one to them in the reply that reads it.`;
}

/**
 * The id the session `params` starts makes its hypha under, where
 * `seat` mints one and it can reach that session. An ask again under
 * a name mints none: the start it joins may have begun under the id
 * of the ask before. Neither do words whose seed never reaches the
 * session, since the id goes with the seed.
 */
function mintedFor(params: SproutParams, seat: Seat): string | undefined {
	if (params.name?.trim()) return undefined;
	if (!seedReaches(params.words, seat.worker ? "worker" : "own")) {
		return undefined;
	}
	return seat.mints?.();
}

/** The address of the cell whose hypha is made under `id`: its tag. */
function tagOf(id: string | undefined): string | undefined {
	return id?.slice(id.lastIndexOf("-") + 1);
}

/**
 * What the `lane` a sprout was answered with says. Given the `name` of
 * a start on a machine its asker named beside its own, the answer
 * waited for the lane's session, so it began. Given none it came
 * before the lane's program stood, and one that exited in the second
 * it was asked was answered the same: such a start is said to be
 * asked, no more. Either says the address its cell will stand as,
 * `stands`, where one is known.
 */
function began(
	lane: Lane,
	name: string | undefined,
	stands: string | undefined,
): Answer {
	const reached =
		"It runs in no window, and nothing here opens it: it is reached over the mesh once it joins, like any peer.";
	const at = `on ${lane.machine}, held there as ${lane.held}`;
	if (!name) {
		return answer(
			`Asked ${at}: its node took the ask to begin a lane of its own from this session's cell, and answered before the lane's program stood, so this says it was asked, not that it runs. The node tells this session in a finding if it ends at once. ${reached} ${addressSaid(stands)}`,
			{ sprouted: lane },
		);
	}
	return answer(
		`Sprouted ${at}: a lane of its own starts on the work, begun from this session's cell as its node has it. ${reached} ${addressSaid(stands)}`,
		{ sprouted: lane, name },
	);
}

/**
 * What a session the node `cell` started says: where, the cell at
 * `address` a quest it makes splits from when one was named, the
 * address its own cell will stand as, `stands`, where one is known,
 * and how to reach it, through the launcher only from a seat that has
 * one.
 */
function started(
	cell: NodeStarted,
	address: string | undefined,
	seat: Seat,
	stands: string | undefined,
): Answer {
	const { machine, folder, attach } = cell;
	const split = address
		? ` A hypha it makes records that it split from this cell, ${address}; one it joins doesn't.`
		: "";
	const reach = seat.worker
		? "join it"
		: "Go To on it in the launcher's Agents opens it, or join it";
	return answer(
		`Sprouted on ${machine} in ${folder}: a session of its own makes its hypha, or joins a live one already holding the work, and starts on it. ${addressSaid(stands)}${split} It runs in no window; ${reach} from a terminal with: ${attach.join(" ")}`,
		{ started: cell },
	);
}
