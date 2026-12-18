/**
 * A session started as a rehearsal says each question and each
 * blocked run as a rehearsal's want, and nothing that releases
 * something.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import {
	forgetRehearsal,
	learnRehearsal,
} from "../../../../lib/internal/session/rehearsal.ts";
import {
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" };

/** Wants bound to a bus, and what the bus heard of them. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants();
	wants.bind(bus);
	return { wants, heard };
}

/** What was heard, by kind, line and mark. */
const said = (heard: readonly WantEvent[]) =>
	heard.map((want) => [
		want.kind,
		want.said,
		"rehearsal" in want ? want.rehearsal : undefined,
	]);

beforeEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

afterEach(() => {
	forgetRehearsal();
	forgetNoPerson();
});

describe("the wants of a session started as a rehearsal", () => {
	it("bear no mark where the session is none", () => {
		const { wants, heard } = bound();

		wants.raise("question", "Which scope?");
		wants.raise("blocked", "Needs a login");

		for (const want of heard) expect(want).not.toHaveProperty("rehearsal");
	});

	it("say a question and a blocked run marked", async () => {
		await learnRehearsal(ROOM, async () => true);
		const { wants, heard } = bound();

		wants.raise("question", "Which scope?");
		wants.raise("blocked", "Needs a login");

		expect(said(heard)).toEqual([
			["question", "Which scope?", true],
			["blocked", "Needs a login", true],
		]);
	});

	it("say an answer to be read marked, and what a want says again", async () => {
		await learnRehearsal(ROOM, async () => true);
		const { wants, heard } = bound();

		const lower = wants.raise(
			"question",
			"Answered you: yes",
			new Date(),
			undefined,
			undefined,
			false,
			true,
		);
		wants.resay?.(lower, "Answered you: no");

		expect(said(heard)).toEqual([
			["question", "Answered you: yes", true],
			["question", "Answered you: no", true],
		]);
	});

	// What releases something is refused where it is laid; one raised
	// all the same is no rehearsal's want, and reaches no list.
	it("say an approval and a secret's ask to nobody", async () => {
		await learnRehearsal(ROOM, async () => true);
		const { wants, heard } = bound();

		wants.raise("approval", "Send the letter");
		wants.raise("secret-ask", "A secret for the registry");
		wants.raiseBeneath?.("approval", "A panel went unanswered");

		expect(heard).toEqual([]);
	});

	it("still say a want from before it was learnt has ended", async () => {
		const { wants, heard } = bound();
		const lower = wants.raise("approval", "Send the letter");
		await learnRehearsal(ROOM, async () => true);

		lower();

		expect(heard.map((want) => want.said)).toEqual(["Send the letter", null]);
	});

	it("say nothing where the start has no person, whatever else it is", async () => {
		await learnNoPerson(ROOM, async () => true);
		await learnRehearsal(ROOM, async () => true);
		const { wants, heard } = bound();

		wants.raise("question", "Which scope?");

		expect(heard).toEqual([]);
	});
});
