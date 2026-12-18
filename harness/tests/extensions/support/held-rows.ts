/**
 * What the cases of a row a session raises share: a home of their
 * own for each case, the rows heard as the person's launcher hears
 * them, and the name a refusal quotes for taking its act back.
 */

import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, vi } from "vitest";
import { forgetNoPerson } from "../../../lib/internal/session/no-person.ts";
import { forgetRehearsal } from "../../../lib/internal/session/rehearsal.ts";
import {
	answerWant,
	forgetWants,
	onWants,
	sessionWants,
	showWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { told } from "./asked-review.ts";

/**
 * Give each case of the file a home and a state folder of its own,
 * named by `prefix`, with no node to ask, no want standing and
 * nothing told; what a case learnt of having no person is forgotten
 * after it.
 */
export function aHomeEachCase(prefix: string): void {
	let home: string;
	beforeEach(() => {
		home = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
		vi.stubEnv("HOME", home);
		vi.stubEnv("XDG_STATE_HOME", join(home, ".local", "state"));
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
		forgetWants();
		told.length = 0;
	});
	afterEach(() => {
		forgetNoPerson();
		forgetRehearsal();
		forgetWants();
		rmSync(home, { recursive: true, force: true });
	});
}

/**
 * The name a refusal quotes for the door that takes its held act
 * back, as a session reads it there, or nothing where it names none.
 */
export function doorIn(refused: string): string | undefined {
	return /take it back with the away tool \(withdraw: "([^"]+)", sent alone\)/u.exec(
		refused,
	)?.[1];
}

/**
 * End the session's process, as a start of it on a new harness
 * does: what it held in memory for the person's word goes, and its
 * wants with it, lowered by nobody. What it kept on disk stays. Some
 * milliseconds pass before the next begins, as they do between two
 * processes: wants count their raisings from the clock, and those of
 * the next are past every count the first gave.
 */
export function processEnds(): void {
	for (const kept of [
		"pi:held-for-the-persons-word",
		"pi:typed-yes-met-held-acts",
	]) {
		delete (globalThis as Record<symbol, unknown>)[Symbol.for(kept)];
	}
	forgetWants();
	// A real pause is the point: the next process's clock must be past this one's counts.
	Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20);
}

/**
 * Hear the rows this session raises from here on, its wants `shown`
 * to the person as the mesh shows them, or not: the row that stands,
 * and a pick of the answer it offers as `label`, naming the count
 * the row showed as a launcher's pick does, which answers nothing
 * where no row offers it.
 */
export function rowsHeard(shown = true) {
	if (shown) showWants();
	const heard: WantEvent[] = [];
	const bus = createEventBus();
	onWants(bus, (want) => heard.push(want));
	sessionWants().bind(bus);
	const row = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const picks = (label: string) => {
		const standing = row();
		const choice = standing?.ask?.choices.find((one) => one.label === label);
		if (standing === undefined || choice === undefined) return false;
		return answerWant(
			wantId("approval", standing.since),
			{ value: choice.value },
			undefined,
			standing.ask?.raised,
		);
	};
	return { row, picks };
}
