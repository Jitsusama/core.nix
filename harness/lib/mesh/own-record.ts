/**
 * A session's own record, counted for its own reading (own-reading.ts):
 * who its quest's record names as asker, how many things the quest
 * named are open, how many changes of its own that record says are on
 * trunk since its mission was stated, the mission, and what of the
 * mesh is put to the session itself.
 *
 * Every count is read from a record a machine keeps and none from a
 * log: the quest's README and primary plan, the record of the changes
 * the quest proposed and how each stands on its host (looks/
 * own-landed.ts), and what the quest has waiting on the person
 * (waiting.ts). A landing is one of the quest's own changes that
 * record says is on trunk, never a landing a session said: a change a
 * gate's seat merges is said landed by the gate's session, not its
 * author's.
 *
 * How far a landing came is held against the machines the person
 * works at, which are the ones that say what they are built from
 * (built-from.ts): a landing is reached once the build furthest behind
 * holds its merge, and merged and no more until then (looks/reach.ts).
 * Two kinds of machine have no point to hold against, and they are
 * not read alike. One whose host gave no answer of the trunk yet may
 * hold the merge or not, and a later look can tell: until it does the
 * trunk is held against nobody, so one machine's answer never stands
 * for the one that gave none. One whose build the repository doesn't
 * hold is, for that trunk, a machine that says no build: it is left
 * out of the deciding and named as not known, since a count that
 * could never fall would tell a session nothing (the design's holder,
 * 16 December). Where no machine's point can be read the landing is
 * not known as reached: never reached, and never not reached. A merge
 * that a later merge undid still reads as reached.
 *
 * What is open is the seal's own count (open-on-quest.ts), so a
 * reading never says nothing is open of a quest the seal would hold.
 * That takes in the changes it merged that are not on a machine of
 * the person's (looks/undelivered.ts), counted by the seal's own
 * function from the points this machine keeps: the seal asks the
 * host and a reading does not, so a reading can trail it by one.
 * Where a record can't be read, the count leans the way the seal's
 * does (extensions/quest-workflow/verbs/seal-asked.ts): a quest that
 * can't be read names nobody, which is read as the person, and each
 * of the four things counted as open that is there and can't be read
 * counts as one thing open, never as none.
 */

import type { QuestIndex } from "../internal/quest/discovery/discovery.ts";
import { askerSaid } from "../internal/quest/fields/asker.ts";
import { missionFrom } from "../internal/quest/fields/mission.ts";
import { isSealedStatus } from "../internal/quest/status.ts";
import { isRecord } from "../internal/record.ts";
import type { QuestFrontMatter } from "../quest/index.ts";
import { FROM_PERSON, isAddress, questAddress } from "./address.ts";
import type { BuiltFrom } from "./built-from.ts";
import { isCurrent, type Lease } from "./lease.ts";
import { groundsOf } from "./looks/grounds.ts";
import { machineKept } from "./looks/machine-held.ts";
import {
	landingsOf,
	type OwnChange,
	ownChanges,
	repositoryOf,
} from "./looks/own-landed.ts";
import { landingsReached, reachCounted } from "./looks/reach.ts";
import {
	heldReadOn,
	type MachineHeld,
	machinesReadOn,
} from "./looks/reach-read.ts";
import type { Trunk } from "./looks/trunk-held.ts";
import { trunksOf, undeliveredOf } from "./looks/undelivered.ts";
import type { Message } from "./message.ts";
import {
	type OpenOnQuest,
	openCount,
	openOnQuest,
	questsListed,
} from "./open-on-quest.ts";
import { type FlowSigns, stretchOf } from "./own-flow.ts";
import type { Asker, OwnReading } from "./own-reading.ts";
import { unanswered } from "./unanswered.ts";

/** Where a machine keeps the records a reading counts. */
export interface OwnRecordPlaces {
	/** The folder that holds every quest's folder. */
	readonly quests: string;
	/** The folder of what each quest proposed (looks/own-changes.ts). */
	readonly ownChanges: string;
	/** The folder of what each quest has waiting on the person. */
	readonly waiting: string;
}

/** What the mesh holds of a session itself, as its peer counts it. */
export interface OwnOnMesh {
	/** Who asked each question put to it and unanswered, oldest first. */
	readonly unanswered: readonly string[];
	/** How many waits it names that have not lapsed. */
	readonly waits: number;
}

/** A quest's README as the machine holds it, and its folder. */
interface Held {
	readonly dir: string;
	readonly said: QuestFrontMatter;
}

/** Who the record names as asker, by what its `asker` line says. */
function askerOf(said: string | undefined): Asker {
	if (said === undefined) return { by: "nobody" };
	if (said === FROM_PERSON) return { by: "person" };
	return isAddress(said) ? { by: "cell", address: said } : { by: "cell" };
}

/**
 * The quest `id` as the machine holds it under `questsRoot`, who its
 * record names as asker and every quest read beside it: nobody, and
 * nothing held, where the quests can't be read or hold no such quest.
 */
function questHeld(
	questsRoot: string,
	id: string,
): {
	readonly asker: Asker;
	readonly held?: Held;
	readonly index?: QuestIndex;
} {
	try {
		const index = questsListed(questsRoot);
		if (!index) return { asker: { by: "nobody" } };
		const entry = index.quests.get(id);
		return {
			index,
			asker: askerOf(askerSaid(index, id)),
			...(entry
				? { held: { dir: entry.dir, said: entry.doc.frontMatter } }
				: {}),
		};
	} catch {
		// Quests that can't be read name nobody, which is read as the person.
		return { asker: { by: "nobody" } };
	}
}

/** The changes `quest` proposed, or none where their record can't be read. */
function changesOf(dir: string, quest: string): OwnChange[] {
	try {
		return ownChanges(dir, quest);
	} catch {
		// There and unreadable: no landing is counted, and it counts as open.
		return [];
	}
}

/** What a reading holds a quest's landings against. */
export interface ReachKept {
	/** The folder of what each commit holds of each trunk (looks/trunk-held.ts). */
	readonly trunkHeld: string;
	/**
	 * The machines that say what they are built from (built-from.ts),
	 * each with the code its living sessions run (code-run.ts).
	 */
	readonly built: readonly BuiltFrom[];
}

/**
 * What each machine of `reach` is kept as holding of `trunks`, and
 * which of them its host gave no answer of, with no host asked.
 */
function machinesKept(
	reach: ReachKept,
	trunks: readonly Trunk[],
): MachineHeld[] {
	return reach.built.map((one) => machineKept(reach.trunkHeld, one, trunks));
}

/**
 * How far `changes` came against `machines`: the landings since
 * `since` by kind, and, where there is a landing and a machine, the
 * machines reach was read on and those it could not be. A trunk one
 * machine gave no answer of is held against none of them.
 */
function reachOf(
	changes: readonly OwnChange[],
	machines: readonly MachineHeld[],
	since: number | undefined,
): Pick<OwnReading, "landed" | "machines"> {
	const readBy = heldReadOn(machines);
	const landed = reachCounted(
		landingsReached(
			changes,
			readBy.flatMap((one) => one.held),
		),
		since,
	);
	const landedOn = new Set(
		landingsOf(changes).flatMap(({ change }) =>
			groundsOf(repositoryOf(change.url), change.stands?.moves),
		),
	);
	const read = machinesReadOn(readBy, landedOn);
	return read ? { landed, machines: read } : { landed };
}

/**
 * How far every landing of `quest` came against what `reach` keeps of
 * the person's machines, by kind, as the record of what it proposed in
 * `dir` keeps them: the count a window says beside how many are on
 * trunk, so it is bounded by no mission's time. Every landing is not
 * known where the record can't be read or no machine's point is kept.
 */
export function ownReach(
	dir: string,
	quest: string,
	reach: ReachKept,
): OwnReading["landed"] {
	const changes = changesOf(dir, quest);
	const machines = machinesKept(reach, trunksOf(changes));
	return reachOf(changes, machines, undefined).landed;
}

/**
 * The trunk of each repository `quest` has a landing on, once each, as
 * the record of what it proposed in `dir` keeps them: what a host is
 * asked of a machine's build about (looks/trunk-held.ts). None where
 * the record isn't there or can't be read.
 */
export function trunksLanded(dir: string, quest: string): Trunk[] {
	return trunksOf(changesOf(dir, quest));
}

/** A mission as a reading says it, from what the README states. */
function missionOf(said: QuestFrontMatter): OwnReading["mission"] {
	const stated = missionFrom(said._extra);
	if (stated === undefined) return undefined;
	return {
		at: Date.parse(stated.at),
		by: stated.by,
		end: "when" in stated.end ? "condition" : stated.end.standing,
	};
}

/**
 * What the records in `places` hold of the session on `quest`, with
 * what the mesh holds of it (`mesh`), as its reading counts them. A
 * session on no quest has no record to count, so only the mesh's part
 * is above zero. Open is what the seal counts (open-on-quest.ts): the
 * quest's unchecked plan items, the quests under it still live, its
 * changes that may be open and what it has waiting on the person;
 * and, where `reach` is given, its changes merged and not on a
 * machine of the person's, as the seal counts them.
 * Landings are its changes kept as on trunk since the mission was
 * stated, or all of them where none is, each by how far it came
 * against what `reach` keeps of the person's machines; with no
 * `reach`, or no machine in it, each is not known as reached.
 */
export function ownRecordCounted(
	places: OwnRecordPlaces,
	quest: string | undefined,
	mesh: OwnOnMesh,
	reach?: ReachKept,
): OwnReading {
	const onMesh = { unanswered: [...mesh.unanswered], waits: mesh.waits };
	const none = { reached: 0, mergedOnly: 0, unknown: 0 };
	if (quest === undefined) {
		return { asker: { by: "no-quest" }, open: 0, landed: none, ...onMesh };
	}
	const { asker, held: kept, index } = questHeld(places.quests, quest);
	const mission = kept ? missionOf(kept.said) : undefined;
	const changes = changesOf(places.ownChanges, quest);
	const machines = reach ? machinesKept(reach, trunksOf(changes)) : [];
	const open = openOnQuest(
		{
			questDir: kept?.dir,
			index,
			ownChanges: places.ownChanges,
			waiting: places.waiting,
		},
		quest,
		reach ? undeliveredOf(changes, machines) : undefined,
	);
	return {
		asker,
		open: openCount(open),
		...reachOf(changes, machines, mission?.at),
		...(mission ? { mission } : {}),
		...onMesh,
	};
}

/**
 * What a session that ends unfinished leaves on `quest`, as the
 * records in `places` hold it (remains.ts): what stands open by kind,
 * as the seal counts it, with the quest's folder and title where the
 * machine holds the quest. Where `reach` is given, what it merged
 * that is not on a machine of the person's is counted beside the
 * rest, as {@link ownRecordCounted} counts it.
 */
export function ownLeft(
	places: OwnRecordPlaces,
	quest: string,
	reach?: ReachKept,
): {
	readonly open: OpenOnQuest;
	readonly dir?: string;
	readonly title?: string;
} {
	const { held, index } = questHeld(places.quests, quest);
	const title = index?.quests.get(quest)?.doc.title;
	const changes = reach ? changesOf(places.ownChanges, quest) : [];
	return {
		open: openOnQuest(
			{
				questDir: held?.dir,
				index,
				ownChanges: places.ownChanges,
				waiting: places.waiting,
			},
			quest,
			reach
				? undeliveredOf(changes, machinesKept(reach, trunksOf(changes)))
				: undefined,
		),
		...(held ? { dir: held.dir } : {}),
		...(title === undefined ? {} : { title }),
	};
}

/** The most hyphae above one that are read for a seal. */
const MOST_ABOVE = 16;

/**
 * The nearest sealed hypha at or above `quest` in `index`, by its
 * tag: its own where that is concluded or retired, else the first one
 * above it that is. A paused or blocked hypha is at rest, not sealed.
 * What is above is read from the index's own account of what branches
 * from what, so no field's name is leant on here.
 */
function sealedAbove(index: QuestIndex, quest: string): FlowSigns["movedOn"] {
	const aboveOf = (id: string) =>
		[...index.children].find(
			([above, under]) => above !== "" && under.includes(id),
		)?.[0];
	const seen = new Set<string>();
	let at: string | undefined = quest;
	while (at !== undefined && !seen.has(at) && seen.size <= MOST_ABOVE) {
		seen.add(at);
		if (isSealedStatus(index.quests.get(at)?.doc.frontMatter.status)) {
			return { hypha: questAddress(at), own: at === quest };
		}
		at = aboveOf(at);
	}
	return undefined;
}

/**
 * What the mission of the session on `quest` says of its end, read
 * once from the records in `places`: the stretch it sets before quiet
 * reads as a sign (own-flow.ts), in milliseconds, who its record names
 * as asker, and the hypha at or above it that is sealed, where one is.
 *
 * The stretch is what its README states, or a day where it states
 * none. Nothing where its mission stands by design, and nothing where
 * that can't be told: for a session on no quest, which is on no
 * mission and is most often a window the person opened; where the
 * quest can't be read; and where its README says its mission stands
 * but states it not whole. Not knowing leans toward saying nothing.
 */
export function ownMission(
	places: Pick<OwnRecordPlaces, "quests">,
	quest: string | undefined,
): {
	readonly stretchMs: number | undefined;
	readonly asker: Asker;
	readonly movedOn?: NonNullable<FlowSigns["movedOn"]>;
} {
	if (quest === undefined) {
		return { stretchMs: undefined, asker: { by: "no-quest" } };
	}
	const { asker, held, index } = questHeld(places.quests, quest);
	if (held === undefined) return { stretchMs: undefined, asker };
	const mission = missionOf(held.said);
	const extra: unknown = held.said._extra;
	const stands =
		mission === undefined
			? isRecord(extra) && "standing" in extra
			: mission.end !== "condition";
	const movedOn = index === undefined ? undefined : sealedAbove(index, quest);
	return {
		stretchMs: stretchOf(held.said._extra, stands),
		asker,
		...(movedOn === undefined ? {} : { movedOn }),
	};
}

/**
 * Who asked each question among `messages` that is put to the session
 * going by `own` addresses and that it has not answered, oldest first:
 * the open questions the mesh counts (unanswered.ts), so none older
 * than two hours, none the machine's node vouched for as its own and
 * none from another realm.
 * `aliases` gives every address a peer goes by, from any one of them.
 */
export function putHereUnanswered(
	messages: readonly Message[],
	aliases: (address: string) => readonly string[],
	own: readonly string[],
	now: number,
): string[] {
	const mine = new Set(own);
	return unanswered(messages, aliases, now)
		.filter(({ waitingOn }) => waitingOn.some((address) => mine.has(address)))
		.map(({ message }) => message.from);
}

/** How many of `leases` are waits that have not lapsed at `now`. */
export function waitsNamed(leases: readonly Lease[], now: number): number {
	return leases.filter(
		(lease) => lease.kind === "wait" && isCurrent(lease, now),
	).length;
}
