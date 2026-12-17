/**
 * A session told of a sore pain may say it was its own doing, and no
 * cell's to mend, as one session did on 16 December 2026 of five
 * calls its own clock had cut short. It says so by one bash call that
 * only echoes the pain's signature, `mine:` and why. The reading
 * takes the word from that call, keeps it under the session told,
 * says under the echo's own answer what became of it, and then says
 * no more of the pain.
 *
 * The word is one session's of its own calls: it is offered and kept
 * only where that session alone met the pain, and from no session
 * but the one told.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ownAnswer } from "../../../extensions/own-pain-workflow/telling.ts";
import { painsFolder } from "../../../lib/internal/pain/kept.ts";
import { markKept, PUT_WITHIN_MS } from "../../../lib/internal/pain/sore.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { strainsKept } from "../../../lib/mesh/strain.ts";
import { BODY_SIGN } from "../../lib/internal/pain/support/seeded.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";
import { eTold, session } from "./support/a-session.ts";

const root = scratchFolder("own-pain-word-");
beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(new Date("2026-12-16T12:00:00.000Z"));
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

/** What a session's echo of its word prints. */
const WORD = `${BODY_SIGN} mine: A clock of my own cut 5 calls short`;

/** The answers to this session echoing its word, as bash ran it. */
const saysMine = (one: ReturnType<typeof session>) =>
	one.runs(`echo "${WORD}"`, `${WORD}\n`);

/** What the echo's answer reads as once the count has said `line` under it. */
const answered = (line: string) => [
	{
		content: [
			{ type: "text", text: `${WORD}\n` },
			{ type: "text", text: line },
		],
	},
];

/** One session met the seeded refusal five times, and was told. */
async function aTold() {
	const alone = session("a");
	for (let met = 0; met < 5; met++) await alone.refused();
	return alone;
}

describe("a session's word that a pain was its own doing", () => {
	it("is offered to a session that alone met the pain, as one echo", async () => {
		const alone = await aTold();

		expect(alone.told()[0]?.split("\n").slice(-2)).toEqual([
			"",
			`Where it was your own doing and no cell's to mend, as a clock of your own that cut the calls short or a slip you have since put right, say that in place of a need, with one bash call that does nothing else: \`echo "${BODY_SIGN} mine: WHY"\`, WHY being why in a few words. This machine's count reads that call, and says under its answer whether your word was kept; once it is, no more is said of this pain here while its mark lasts.`,
		]);
	});

	it("is kept from the echo, said under its answer, and quiets the pain", async () => {
		const alone = await aTold();

		expect(await saysMine(alone)).toEqual(
			answered(
				`This machine's count kept your word: ${BODY_SIGN} was this session's own doing, and no more is said of it here while its mark lasts.`,
			),
		);

		// Six words of why, made alike as a pain's own are.
		expect((await markKept(painsFolder(), BODY_SIGN))?.own).toEqual({
			at: "2026-12-16T12:00:00.000Z",
			session: "a",
			why: "A clock of my own cut",
		});
		await alone.says("agent_end", { type: "agent_end" });
		expect((await markKept(painsFolder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "a" },
		]);
		// Past the time a told session has to put it: only its word is left.
		vi.setSystemTime(Date.now() + PUT_WITHIN_MS + 60_000);
		const next = session("f");
		await next.refused();
		expect(next.told(), "what the next session to meet it is told").toEqual([]);
	});

	it("is kept once, with one line in the record of strains", async () => {
		const alone = await aTold();
		await saysMine(alone);

		expect(await saysMine(alone)).toEqual(
			answered(
				`This machine's count already keeps a word that ${BODY_SIGN} was a session's own doing.`,
			),
		);

		const moves = await strainsKept(stateDir("mesh-workflow"), Date.now());
		expect(moves.map(({ moved, why }) => ({ moved, why }))).toEqual([
			{
				moved: "stands",
				why: "review_offer refused the same way 5 times in a day, in 1 sessions",
			},
			{
				moved: "unneeded",
				why: "the session told of it said it was its own doing",
			},
		]);
	});

	it("is kept from no session but the one told", async () => {
		await aTold();

		expect(await saysMine(session("z"))).toEqual(
			answered(
				`This machine's count did not keep your word of ${BODY_SIGN}: yours is not the session last told of it.`,
			),
		);

		expect((await markKept(painsFolder(), BODY_SIGN))?.own).toBeUndefined();
	});

	it("is not offered, and not kept, where other sessions met the pain too", async () => {
		const told = await eTold();

		expect(told.told()[0]).not.toContain("mine:");
		expect(await saysMine(told)).toEqual(
			answered(
				`This machine's count did not keep your word of ${BODY_SIGN}: other sessions met it too, and you can speak only for your own calls; put it to the network.`,
			),
		);
		expect((await markKept(painsFolder(), BODY_SIGN))?.own).toBeUndefined();
	});

	it("says so of a pain no mark here holds", async () => {
		expect(await saysMine(session("a"))).toEqual(
			answered(
				`This machine's count did not keep your word of ${BODY_SIGN}: no pain of that signature is marked sore here.`,
			),
		);
	});

	it("says so of a pain already put, as the session that put it reads", async () => {
		const alone = await aTold();
		await alone.sends(`Does a cell take this? ${BODY_SIGN}`);

		expect(await saysMine(alone)).toEqual(
			answered(
				`This machine's count did not keep your word of ${BODY_SIGN}: a session put it to the network already.`,
			),
		);
	});

	it("says so of a program's pain and of a mark that took no write", () => {
		expect([
			ownAnswer(BODY_SIGN, "program"),
			ownAnswer(BODY_SIGN, "unkept"),
		]).toEqual([
			`This machine's count did not keep your word of ${BODY_SIGN}: a program said it, so it was no session's doing.`,
			`This machine's count did not keep your word of ${BODY_SIGN}: its mark could not be written.`,
		]);
	});

	it("is read from a command that only echoes it, and from no other", async () => {
		const alone = await aTold();

		for (const command of [
			`echo "${WORD}" && rm -rf build`,
			`cat notes.txt # ${WORD}`,
			`echo "${BODY_SIGN} mine:"`,
			`echo "${BODY_SIGN} mine: \u00bb"`,
			`echo "${BODY_SIGN} mine: $(cat notes.txt)"`,
			`echo ${BODY_SIGN} mine: a clock; rm -rf build`,
			`echo "pain-nothex mine: A clock of my own"`,
		]) {
			expect(await alone.runs(command, "x"), command).toEqual([undefined]);
		}
		expect(
			await alone.runs(`echo "${WORD}"`, "bash: echo: write error", true),
			"what an echo that failed is answered",
		).toEqual([undefined]);
		expect((await markKept(painsFolder(), BODY_SIGN))?.own).toBeUndefined();
	});

	it("is read from an echo in either quotes or bare, apostrophe and all", async () => {
		for (const command of [
			`echo ${WORD}`,
			`echo '${WORD}'`,
			`echo "${BODY_SIGN} mine: My script's own clock"`,
		]) {
			const alone = session(`alone-${command.length}`);
			for (let met = 0; met < 5; met++) {
				await alone.says("tool_execution_end", {
					type: "tool_execution_end",
					toolCallId: "call-1",
					toolName: `search-${command.length}`,
					result: { content: [{ type: "text", text: "No token." }] },
					isError: true,
					durationMs: 12,
				});
			}
			const sign = /pain-[0-9a-f]{10}/u.exec(alone.told()[0] ?? "")?.[0] ?? "";
			const said = command.replace(BODY_SIGN, sign);

			const answers = await alone.runs(said, "x");

			expect(JSON.stringify(answers), said).toContain("kept your word");
		}
	});
});
