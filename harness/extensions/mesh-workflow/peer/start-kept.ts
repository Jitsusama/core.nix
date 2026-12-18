/**
 * What a start picks up again: what the session noted before its
 * peer was made, and what outlives a reload in its log and on the
 * board, its wants, waits, acts and leases; and what its node says
 * of the first words its start handed it, asked once its presence is
 * said.
 */

import { setTimeout as later } from "node:timers/promises";

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { hosted, sessionEnv } from "../../../lib/core/session/index.ts";
import {
	noteOpenedTheirs,
	openedWith,
} from "../../../lib/internal/session/first-prompt-slot.ts";
import {
	personLastSpoke,
	START_ASKED,
	startAskedOf,
	startAskedSaid,
	startDoubted,
} from "../../../lib/internal/session/person-behind.ts";
import { showWants } from "../../../lib/internal/session/wants.ts";
import { MESH_SESSION_ENV } from "../../../lib/mesh/hand.ts";
import { ownLeases } from "../../../lib/mesh/lease.ts";
import { lineSha } from "../../../lib/mesh/line-need.ts";
import { NODE_PATIENCE_MS, nodeSocket } from "../../../lib/mesh/node.ts";
import {
	drivenBeforeRoll,
	spokenBeforeRoll,
} from "../../../lib/mesh/own-window.ts";
import type { Peer } from "../../../lib/mesh/peer.ts";
import {
	askWasStartedAt,
	type StartAsked,
	startAsked,
	startTheirs,
	type WasStartedAnswer,
	withinPatience,
} from "../../../lib/mesh/typed-mark.ts";
import { usageFromLog, withLogSpans } from "../../../lib/mesh/usage.ts";
import { heldAgain, keptIn } from "../../../lib/mesh/worker-leases.ts";
import { createActs } from "../acts.ts";
import { type Entry, saidIn } from "../glances.ts";
import { markOwnerRunning, sayToDos, settleFromVerdicts } from "../wait.ts";
import { keepOwnChanges } from "./bus.ts";
import { waitsInPresence } from "./carry-tells.ts";
import { offerFooter } from "./footer-tones.ts";
import type { Handing } from "./handing.ts";
import type { HeavyWork } from "./heavy.ts";
import type { MeshState } from "./mesh.ts";
import { ownWindowNow } from "./own-window.ts";
import type { Waits } from "./waits.ts";

/** The variable a start a node makes hands a pi of its own its first text in. */
const FIRST_TEXT = "QUEST_WORKFLOW_FIRST_TEXT";

/**
 * The first text `env` says a start handed a pi of its own, whole and
 * as it came, or none: read as an extension loads, since the start's
 * first reader takes the variable away (lib/core/session/env.ts) and
 * lays a header on the words.
 */
export function handedText(env: NodeJS.ProcessEnv): string | undefined {
	return hosted() ? undefined : env[FIRST_TEXT] || undefined;
}

/**
 * Ask the machine's node, once for this start, whether the person's
 * own login asked it with the first text it handed the session, and
 * typed that text: `handed` on a pi of its own, the open's first
 * words in a pi host. Asked now the peer's presence is said, since a
 * node answers only the process it proves holds the session: on the
 * worker link where the session has one, which holds its presence,
 * and at the node's own socket anywhere else. What the node said is
 * kept in the log, and only its yes marks the session as one the
 * person drives, from when the node saw them ask. A node answers
 * for a start once, so a log that keeps its word of this text is
 * asked of no more. Nothing here throws, and no start waits on it.
 */
export async function vouchStart(
	m: MeshState,
	started: ExtensionContext,
	branch: readonly Entry[],
	peer: Peer,
	handed: string | undefined,
): Promise<void> {
	const text = handed ?? openedWith(started);
	if (text === undefined) return;
	const asked: StartAsked = { session: peer.session, sha: lineSha(text) };
	if (startAskedOf(branch, asked.sha)) return;
	const link = m.workerLink;
	const answer = await startAsked(
		() =>
			link
				? withinPatience(link.started(asked))
				: askWasStartedAt(nodeSocket(m.env), asked),
		// Held by no session's end: the wait keeps no process alive.
		() => later(NODE_PATIENCE_MS, undefined, { ref: false }),
	).catch((): WasStartedAnswer => ({ kind: "unreached" }));
	try {
		m.pi.appendEntry(START_ASKED, startAskedSaid(asked.sha, answer));
		const mark = startTheirs(answer);
		if (mark === undefined) return;
		noteOpenedTheirs(started);
		if (m.peer === peer) peer.setDriven(mark.at);
	} catch {
		// A session ended or replaced while its node answered has no log
		// to keep the word in: it stays a start's words, as unasked.
	}
}

/**
 * Give the new `peer` what the session noted and kept before it;
 * `reloaded` where the start is a reload, whose runtime heard every
 * line the log holds.
 */
export function pickUpKept(
	m: MeshState,
	f: Waits & Handing & HeavyWork,
	started: ExtensionContext,
	branch: readonly Entry[],
	peer: Peer,
	reloaded = false,
): void {
	for (const want of m.wanting.values()) peer.want(want);
	// After its wants: a row raised again is said before its name goes.
	const heldAsks = m.heldAsks?.get(peer.session);
	if (heldAsks) peer.holds(heldAsks);
	if (m.strip?.session === peer.session) peer.setStrip(m.strip.strip);
	const footer = m.footers?.get(peer.session);
	if (footer) offerFooter(m, peer, footer);
	if (m.person?.session === peer.session) peer.setPerson(m.person.word);
	const code = m.codes?.get(peer.session);
	if (code) peer.setCode(code);
	// A move asked before a reload goes on waiting for the session.
	if (peer.moving) m.moving.look();
	// Read from the log pi holds, so the cutover need read no log.
	// A rolled log holds none of their words: its roll's record says it.
	// Their lines are read as the gate on acting in their name reads
	// them (person-behind.ts), so a line a start handed pi is none: on
	// 15 December a cell's sprout put a session's first words on pi's
	// command line, and its presence said the person spoke then.
	const spoke = personLastSpoke(branch, undefined, startDoubted(m.env));
	if (spoke !== undefined || drivenBeforeRoll(branch)) {
		// A time held already is the one their input said. The log dates
		// the same line later, as it is appended, so reading it at a
		// reload would move the time with nobody writing. Any other start
		// takes the later of the two, as the peer keeps a time: a line no
		// peer of this session heard, as one written while its presence
		// stood on another machine, is dated by the log alone.
		const read = spoke?.at ?? spokenBeforeRoll(branch);
		const heard = reloaded && peer.spokenAt !== undefined;
		peer.setDriven(heard ? undefined : read);
	}
	// Said in its presence from the start, for a sender to read.
	ownWindowNow(m);
	// Today's usage, carried in its last presence or counted from its
	// log, and its hour, week and month from the log where the presence
	// carried none, as one a version before them wrote.
	const now = new Date();
	peer.setUsage(
		withLogSpans(peer.usage ?? usageFromLog(branch, now), branch, now),
	);
	// The jobs its host noted before this peer was made, as at a reload.
	waitsInPresence(m, peer);
	m.hideWants?.();
	m.hideWants = showWants();
	for (const landing of m.unlanded.splice(0)) peer.landed(landing);
	for (const event of m.undone.splice(0)) peer.did(event);
	const proposed = m.unproposed.splice(0);
	if (proposed.length > 0) keepOwnChanges(m, proposed);
	// A line a hand laid before anything watched its folder.
	m.sayHandLines();
	if (m.onNoModelUntold) f.tellNoModel(m.onNoModelUntold);
	if (m.waiting) {
		settleFromVerdicts(m.waiting);
		markOwnerRunning(m.waiting, true);
		// A peer made anew holds none: what it took up is said now.
		sayToDos(m.waiting, peer);
		// The first look learns what waits; what settles after is told.
		try {
			m.settleWatch?.settled();
		} catch {
			// A file being replaced: the next change this session makes looks again.
		}
		f.watchSettled();
		void f.judgeOwn();
	}
	// Named to whatever this process starts, so a subagent knows whose
	// hands it is.
	if (hosted()) sessionEnv(started).set(MESH_SESSION_ENV, peer.session);
	else m.env[MESH_SESSION_ENV] = peer.session;
	m.glances.recover(branch);
	f.answerTurns.recover(branch);
	m.damper.recover(saidIn(branch));
	m.acts?.stop();
	m.acts = createActs(peer.session, m.settling, (waiting) => {
		// Counted as heard and not yet handed over until it is (handing.ts).
		void f.under(() => f.settled(waiting));
	});
	m.resumes?.stop();
	m.resumes = createActs(peer.session, m.settling, f.resumed);
	// Its holds and waits outlive a reload; what a run claimed does not.
	// Where a node keeps its lease file, the node took that away as the
	// last connection closed, so its log says what it held.
	m.own = m.workerLink
		? heldAgain(m.board, peer.session, keptIn(branch, peer.session))
		: ownLeases(m.board, peer.session);
	// Restored after a reboot, nothing it claimed is under way.
	m.leasing.forgetEarlierBoots();
	for (const event of m.unowned.splice(0)) f.claim(event);
	for (const [toolCallId, jobId, label] of m.takenUnowned.splice(0))
		f.heavyCalls.takenUp(toolCallId, jobId, label);
	clearInterval(m.waitClock);
	m.waitClock = undefined;
	f.watchWaits();
}
