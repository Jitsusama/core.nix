/**
 * The clock a start sets over the person's looks: those whose change
 * or quest ended are resolved, asks follow what they are of, and what
 * every quest has waiting is swept, and what the person said of
 * themselves in a seat on another machine is taken as this machine's
 * word.
 */

import { hosted, withSession } from "../../../lib/core/session/index.ts";
import { takeSeatsWord } from "../../../lib/internal/away/from-seats.ts";
import { onRoom } from "../../../lib/internal/away/room.ts";
import { singleFlight } from "../../../lib/internal/process/single-flight.ts";
import { loadedQuest } from "../../../lib/mesh/address.ts";
import { census } from "../../../lib/mesh/liveness.ts";
import type { HandedOn } from "../../../lib/mesh/looks/handed-on.ts";
import {
	type Look,
	looksIn,
	looksListed,
} from "../../../lib/mesh/looks/looks.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import { type Presence, questEnded } from "../../../lib/mesh/presence.ts";
import { seatsSaying } from "../../../lib/mesh/presence-person.ts";
import { sumsAgain } from "../look-copy.ts";
import {
	countBeside,
	endLooksThrough,
	heldToList,
	lookCopiedAgain,
	lowerLook,
	pickTeller,
	standAgain,
} from "../look-want.ts";
import {
	endPickedLook,
	looksSays,
	sayListedLooks,
	sumLooksAgain,
} from "../looks-clock.ts";
import { markOwnerRunning, sayToDos } from "../wait.ts";
import { takeLeftQuestsFrom } from "./left-quests.ts";
import { keepLooksFor, LOOKS_CHECK_MS } from "./looks.ts";
import { looksTriedAgain } from "./looks-again.ts";
import { tellUnread } from "./looks-unread.ts";
import type { MeshState } from "./mesh.ts";
import { askAboutThisQuests, sayUntoldOfThisQuests } from "./own-landed.ts";
import {
	carriedFromHere,
	setAsideInto,
	sweepWaits,
	wentFromHere,
} from "./waits-swept.ts";

/** The looks from before a rollover, as a start hands them to its clock. */
interface LooksHanding {
	/**
	 * The handing on its start began: how many were handed on and how
	 * many stayed, or nothing where it failed whole.
	 */
	readonly first: Promise<HandedOn | undefined>;
	/** The same handing on, begun again. */
	readonly again: () => Promise<HandedOn | undefined>;
}

/** What a clock has begun, for one that must wait on it rather than on a time. */
interface LooksClock {
	/** Settles once its first word of its looks was said, or couldn't be. */
	readonly first: Promise<void>;
	/** Settles once its last tick's keeping of the looks has ended. */
	kept(): Promise<void>;
}

/**
 * Set the clock anew for `peer`, where this machine keeps looks.
 * `handing` is what its start still hands it, the looks from before a
 * rollover, answering how many stayed behind: the first word of its
 * looks waits on it, and no tick does. Those that stayed are tried
 * again at each tick, by a try of their own that holds no tick up. The
 * session is told of them only where this clock still stands by then,
 * so one that ended meanwhile, or another started in its place, is
 * told nothing. Answers what it has begun: a tick that comes while the
 * first word still reads is passed over, so a test that would have a
 * tick keep the looks waits on the first word, then on the tick.
 */
export function keepLooksClock(
	m: MeshState,
	peer: Peer,
	handing?: LooksHanding,
): LooksClock {
	clearInterval(m.looksClock);
	const looksDir = m.paths.looks;
	let said = Promise.resolve();
	let kept = Promise.resolve();
	if (looksDir) {
		const asking = peer.session;
		const questsDir = m.paths.quests;
		// A tick that comes while the last still reads is passed over.
		const keeping = singleFlight<string, void>();
		/** The session and the quest it has loaded now. */
		const holding = () => {
			const quest = loadedQuest(asking, m.paths.sessions);
			return { session: asking, ...(quest ? { quest } : {}) };
		};
		// A quest ended in another session, or before this one began.
		const ended = (one: string) => questEnded(questsDir, one);
		// A look that also stands as a want ends with it, both ways
		// (look-want.ts): a pick on the want ends the look through this
		// start's peer, and a look a tick finds ended lowers its want.
		const lower = (kind: string, target: string, showing?: number) =>
			withSession(asking, () => lowerLook(kind, target, undefined, showing));
		// Counted as a question of the session's is said beside them.
		withSession(asking, () => countBeside(looksDir, holding));
		withSession(asking, () =>
			endLooksThrough((look, given) =>
				endPickedLook(peer, looksDir, holding(), look, given),
			),
		);
		// A file written again since its look was laid is said with the
		// sum it has now, on the look and on its want.
		const summed = sumsAgain(questsDir);
		const sayListed = (
			owner: ReturnType<typeof holding>,
			held: readonly Look[],
			before: number,
		) => {
			const moved = sumLooksAgain(looksDir, owner, held, summed, (look, copy) =>
				withSession(asking, () => lookCopiedAgain(look, copy)),
			);
			const now = moved ? looksIn(looksDir) : held;
			const said = sayListedLooks(peer, looksDir, owner, now, before, lower);
			// What is kept of a list a launcher reads follows that list, so a
			// look gone by a road that lowers nothing hides no question.
			const own = said.filter((look) => look.session === asking);
			withSession(asking, () => heldToList(own));
		};
		// What the start's handing on leaves behind, tried again.
		const left = handing ? looksTriedAgain(m.pi, handing.again) : undefined;
		m.looksClock = setInterval(() => {
			const owner = holding();
			// Shutdown clears the clock, and a new start replaces it.
			const clock = m.looksClock;
			const stands = () => m.looksClock === clock;
			// A call that lays a look while this tick reads says its own.
			const before = looksSays(peer);
			kept = keeping(looksDir, () =>
				keepLooksFor(
					m.pi,
					looksDir,
					owner,
					ended,
					stands,
					m.presences,
					(held) => sayListed(owner, held, before),
					(errors) => tellUnread(errors, m.ctx),
				),
			).catch(() => {
				// The looks unreadable now: kept again on the next tick.
			});
			// Outside the ticks' one flight, so a try that is slow to list
			// the folder passes no tick over.
			left?.tick(stands).catch(() => {
				// It could not be tried now: tried again on the next tick.
			});
			// What he said of himself in a seat on another machine is this
			// machine's word once read here; a room keeps no word.
			if (!onRoom()) {
				// A plain pi reads the folder off the thread once a minute, at
				// its minute's look, and keeps each file's parse by its stamp:
				// here it asks on the thread, the folder's names and a stat a
				// file, parsing only one that moved since, which reads a seat's
				// word as this tick finds it on disk. A second read off the
				// thread each minute, a promise a file, was at 393 presences
				// 7.5 of the 17.4 CPU seconds an hour such a pi spent at rest.
				// A host's sessions ask its one mirror, off the thread. Asked
				// inside the promise, so a read that throws is caught below.
				new Promise<Presence[]>((resolve) => {
					resolve(hosted() ? m.presences.listed() : m.presences.all());
				})
					.then((all) => takeSeatsWord(seatsSaying(all)))
					.catch(() => {
						// Unreadable now: read again on the next tick.
					});
			}
			// An ordered carry kept through its refusal goes once nothing
			// holds it (order-stands.ts); it throws nothing. A mesh made
			// in part, as a test's is, keeps none.
			void m.ordering?.look();
			// How the quest's own changes stand, for the count on its strip.
			askAboutThisQuests(m, asking);
			// A change of the quest's found on trunk that nobody said landed.
			sayUntoldOfThisQuests(m, asking);
			// The same for the quests no session is left on, a few a turn.
			takeLeftQuestsFrom(m, asking);
			// An ask follows what it is of: closed once that left his
			// list, opened where it stands with none said.
			void m.asksTrue?.(ended);
			// Asks a session of this quest left as it ended come here, so
			// Needs You sends the person to one that runs.
			if (m.waiting) {
				markOwnerRunning(m.waiting, true);
				// What the desktop settled or readied since, and what it took up.
				sayToDos(m.waiting, peer);
				const { folder, locked } = m.waiting;
				// What every quest has waiting, once in a while by one session.
				sweepWaits({
					folder,
					session: asking,
					presences: m.presences,
					judge: census,
					ended,
					locked: (quest, change) =>
						locked ? locked(quest, change) : change(),
					carried: (session) => carriedFromHere(session, Date.now()),
					named: (session) => wentFromHere(session, Date.now()),
					asideInto: setAsideInto(),
				}).catch(() => {
					// Unreadable or unwritable now: swept again at a later turn.
				});
			}
		}, LOOKS_CHECK_MS);
		m.looksClock.unref?.();
		// A start, a reload and a rollover each make a peer that holds no
		// looks, so those that stand are said now and not a tick from now:
		// read off the thread, and none of a quest that has ended, which
		// the first tick resolves.
		const clock = m.looksClock;
		const first = async () => {
			// Waited on outside the ticks' one flight, so a handing on that
			// never ends passes no tick over.
			const handed = await handing?.first;
			if (m.looksClock !== clock) return;
			left?.began(handed);
			const before = looksSays(peer);
			await keeping(looksDir, async () => {
				const listed = await looksListed(looksDir);
				if (m.looksClock !== clock) return;
				const live = (look: Look) =>
					look.quest === undefined || !ended(look.quest);
				const standing = listed.filter(live);
				const said = sayListedLooks(
					peer,
					looksDir,
					holding(),
					standing,
					before,
				);
				// A want lives in the pi that raised it, and this one may be new
				// on its session: its own looks' wants are raised where none
				// stands, or his row for one leads to a session not waiting.
				// By the reading that was said, which a call's taking back is in.
				// Where a launcher reads the list they are kept as asking with
				// no want, so a question one of them asks is not a second row.
				const own = said.filter(
					(look) => look.session === asking && live(look),
				);
				withSession(asking, () => standAgain(own, pickTeller(m.pi)));
			});
		};
		said = first().catch(() => {
			// The looks unreadable now: said at the first tick.
		});
	}
	return { first: said, kept: () => kept };
}
