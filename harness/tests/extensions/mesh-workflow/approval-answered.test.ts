/**
 * An answer from away that names an approval a session said: the
 * person's Withdraw on another machine. The session that said the
 * approval as a landing asks, on pi's bus, for it to be taken back,
 * once; an answer that names none it said, or one taken back already,
 * does nothing and says so on their list.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import type { GivenAnswer } from "../../../lib/internal/session/wants.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { talkFile } from "../../../lib/mesh/talk.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-approved";
const AT = "2026-12-14T06:00:00.000Z";
const TALK = "said-1-ab";
const ASKED = "session:approval-withdraw:v1";
const GONE =
	"this session holds no approval said then that still stands, so nothing was taken back";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** A folder of this case's own, gone when it ends. */
function folder(): string {
	const made = mkdtempSync(join(tmpdir(), "approval-answered-"));
	roots.push(made);
	return made;
}

/** An approval as its session said it at {@link AT}, `over` its fields. */
const approved = (over: object = {}) => ({
	at: AT,
	ref: "world#3101",
	what: "Approved Harbour/world#3101",
	approval: {
		change: "https://github.com/Harbour/world/pull/3101",
		review: "77",
		...over,
	},
});

/** A session whose presence keeps `landings`, and what it said on the bus. */
function sessionThatSaid(landings: readonly object[]) {
	const asked: { event: string; data: unknown }[] = [];
	const told: string[] = [];
	const state = {
		peer: { addresses: [ADDRESS], session: SESSION, landings },
		paths: {},
		ctx: {
			isIdle: () => true,
			hasUI: true,
			ui: { notify: (text: string) => told.push(text) },
			sessionManager: { getSessionId: () => SESSION },
		},
		pi: {
			on: () => undefined,
			events: {
				emit: (event: string, data: unknown) => {
					asked.push({ event, data });
				},
				on: () => () => undefined,
			},
		},
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer to an approval reaches.
	const m = state as unknown as MeshState;
	return { m, told, asked: () => asked.filter((one) => one.event === ASKED) };
}

/**
 * Hand the session an answer to an approval from away, as its inbox
 * does, and answer what the answer's talk then says of it for their
 * list.
 */
function answered(
	one: ReturnType<typeof sessionThatSaid>,
	given: GivenAnswer,
	want = `approval:${AT}`,
): { stage: string; why?: string }[] {
	const inbox = inboxOf(folder(), ADDRESS);
	createSteerer(one.m).answerFromAway(
		{ text: "", act: "answer", from: "joel", want, given, file: "f", id: TALK },
		inbox,
	);
	return readFileSync(talkFile(inbox, TALK), "utf8")
		.trim()
		.split("\n")
		.map((line) => {
			const { stage, why } = JSON.parse(line);
			return why === undefined ? { stage } : { stage, why };
		});
}

describe("an answer from away that names an approval", () => {
	it("asks once for the approval this session said then to be taken back", () => {
		const said = approved();
		const one = sessionThatSaid([
			{ at: "2026-12-14T05:00:00.000Z", ref: "core.nix#9", what: "merged" },
			said,
		]);

		const marks = answered(one, { value: "withdraw" });

		expect(one.asked()).toEqual([{ event: ASKED, data: said }]);
		expect(one.told, "nothing is said in its window").toEqual([]);
		expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
	});

	it.each([
		[
			"an approval said at another time",
			[approved()],
			"approval:2026-12-14T06:00:00.001Z",
			{ value: "withdraw" },
		],
		[
			"one taken back already",
			[approved({ withdrawn: { at: AT, how: "dismissed" } })],
			`approval:${AT}`,
			{ value: "withdraw" },
		],
		[
			"a landing that is no approval",
			[{ at: AT, ref: "world#3101", what: "merged" }],
			`approval:${AT}`,
			{ value: "withdraw" },
		],
		["no time", [approved()], "approval:", { value: "withdraw" }],
		[
			"a value that takes nothing back",
			[approved()],
			`approval:${AT}`,
			{ value: "keep" },
		],
		["words", [approved()], `approval:${AT}`, { other: "withdraw" }],
	] as const)(
		"does nothing for an answer that names %s",
		(_, held, want, given) => {
			const one = sessionThatSaid(held);

			const marks = answered(one, given, want);

			expect(one.asked(), "nothing is asked to be taken back").toEqual([]);
			expect(one.told, "and its window says why").toEqual([
				`An answer from outside this window came to take back an approval: ${GONE}.`,
			]);
			expect(marks).toEqual([{ stage: "failed", why: GONE }]);
		},
	);
});
