import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	ENDS_AFTER_LOOKS,
	endedBy,
	endingCount,
	lookAt,
	type SessionLook,
	stopWatchingForQuestEnd,
	watchForQuestEnd,
} from "../../../../extensions/quest-workflow/endings/ends-with-quest.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { endedForGood } from "../../../../lib/internal/session/ended-for-good.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, succeeded } from "../_helpers.ts";

const ended: SessionLook = { questEnded: true, busy: false };
const busy: SessionLook = { questEnded: true, busy: true };
const open: SessionLook = { questEnded: false, busy: false };

/** The looks given in turn, and how many it took to end. */
function endsAt(
	looks: readonly (SessionLook | undefined)[],
): number | undefined {
	let at = 0;
	let endedAt: number | undefined;
	const tick = endingCount(
		() => looks[at - 1],
		() => {
			endedAt ??= at;
		},
	);
	for (const _ of looks) {
		at += 1;
		tick();
	}
	return endedAt;
}

describe("a session whose hypha has ended", () => {
	it("ends once nothing is left in it for two looks in a row, and only once", () => {
		expect(ENDS_AFTER_LOOKS).toBe(2);
		expect(endsAt([ended, ended, ended])).toBe(2);
		let ends = 0;
		const tick = endingCount(
			() => ended,
			() => {
				ends += 1;
			},
		);
		for (let i = 0; i < 5; i++) tick();
		expect(ends).toBe(1);
	});

	it("starts counting again after a turn, a message or a word typed", () => {
		expect(endsAt([ended, busy, ended, ended])).toBe(4);
	});

	it("keeps running while its hypha is open, or it can't be looked at", () => {
		expect(endsAt([open, open, open])).toBeUndefined();
		expect(endsAt([ended, undefined, ended])).toBeUndefined();
	});
});

describe("a look at a session", () => {
	let tmpRoot: string;
	const envGuard = createEnvGuard();
	beforeEach(() => {
		envGuard.enter();
		tmpRoot = mkdtempSync(join(tmpdir(), "ends-with-quest-"));
	});
	afterEach(() => {
		rmSync(tmpRoot, { recursive: true, force: true });
		envGuard.leave();
	});

	const context = (over: { idle?: boolean; typed?: string } = {}) => ({
		isIdle: () => over.idle ?? true,
		hasPendingMessages: () => false,
		hasUI: true,
		ui: { getEditorText: () => over.typed ?? "" },
	});

	it("reads its hypha as another session left it, and sees what is typed", async () => {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const created = await handle(
			state,
			{ setSessionName: () => {} } as unknown as Parameters<typeof handle>[1],
			{
				cwd: tmpRoot,
				sessionManager: { getSessionId: () => "sess-1" },
			} as unknown as Parameters<typeof handle>[2],
			{ action: "create", title: "Done Elsewhere" },
		);
		if (!created.ok) throw new Error(created.guidance);
		const look = (over?: { idle?: boolean; typed?: string }) =>
			lookAt(state, context(over) as unknown as Parameters<typeof lookAt>[1]);
		expect(look()).toEqual({ questEnded: false, busy: false });

		// Another session concludes it, on disk.
		const readme = join(state.questDir as string, "README.md");
		writeFileSync(
			readme,
			readFileSync(readme, "utf8").replace(
				/^status: \w+$/m,
				"status: concluded",
			),
		);
		expect(look()).toEqual({ questEnded: true, busy: false });
		expect(endedBy(state), "the host's journal names the hypha").toBe(
			`quest-workflow, its hypha ${state.questId} being concluded, by whom this machine's record does not say`,
		);
		expect(look({ typed: "one more thing" })).toEqual({
			questEnded: true,
			busy: true,
		});
		expect(look({ idle: false })).toMatchObject({ busy: true });
	});

	describe("of a hypha the session sealed itself", () => {
		/** A session by its id, and what the quest tool does in it. */
		function sessionNamed(session: string) {
			const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
			const ctx = {
				cwd: tmpRoot,
				sessionManager: {
					getSessionId: () => session,
					isPersisted: () => false,
					getEntries: () => [],
				},
			} as unknown as Parameters<typeof handle>[2];
			const run = async (params: Parameters<typeof handle>[3]) =>
				succeeded(await handle(state, fakePi(), ctx, params));
			return { state, run };
		}

		/** The session sess-1 on a quest of its own. */
		async function onItsOwnQuest() {
			const { state, run } = sessionNamed("sess-1");
			await run({ action: "create", title: "Done Here" });
			return { state, run, id: state.questId as string };
		}

		/** Write the quest's status as another session would, on disk. */
		function elsewhere(questDir: string, status: string): void {
			const readme = join(questDir, "README.md");
			writeFileSync(
				readme,
				readFileSync(readme, "utf8").replace(
					/^status: \w+$/m,
					`status: ${status}`,
				),
			);
		}

		it("says the session ended itself, having concluded it", async () => {
			const { state, run, id } = await onItsOwnQuest();

			await run({ action: "conclude", id });

			expect(endedBy(state)).toBe(`itself, having concluded its hypha ${id}`);
		});

		it("says the session ended itself, having retired it", async () => {
			const { state, run, id } = await onItsOwnQuest();

			await run({ action: "retire", id, reason: "no longer wanted" });

			expect(endedBy(state)).toBe(`itself, having retired its hypha ${id}`);
		});

		it("names the rule again once another session reopened and sealed it", async () => {
			const { state, run, id } = await onItsOwnQuest();
			await run({ action: "conclude", id });
			const look = () =>
				lookAt(state, context() as unknown as Parameters<typeof lookAt>[1]);

			elsewhere(state.questDir as string, "active");
			expect(look(), "reopened elsewhere").toMatchObject({
				questEnded: false,
			});
			elsewhere(state.questDir as string, "retired");
			expect(look(), "sealed elsewhere").toMatchObject({ questEnded: true });

			expect(endedBy(state, "sess-1")).toBe(
				`quest-workflow, its hypha ${id} being retired, by whom this machine's record does not say`,
			);
		});

		it("says it ended itself where the record says it sealed it, though it restarted since", async () => {
			const { state, run, id } = await onItsOwnQuest();
			await run({ action: "conclude", id });

			// A restart keeps nothing in memory of the seal.
			delete state.sealedHere;

			expect(endedBy(state, "sess-1")).toBe(
				`itself, having concluded its hypha ${id}`,
			);
		});

		it("names the session that sealed it, where another did by this machine's record", async () => {
			const { state, id } = await onItsOwnQuest();
			const look = () =>
				lookAt(state, context() as unknown as Parameters<typeof lookAt>[1]);

			await sessionNamed("0199-other-5e55b2c4").run({
				action: "retire",
				id,
				reason: "no longer wanted",
			});
			expect(look(), "sealed by another").toMatchObject({ questEnded: true });

			expect(endedBy(state, "sess-1")).toBe(
				`quest-workflow, its hypha ${id} being retired by the session 5E55B2C4`,
			);
		});

		it("names the rule where the session found it sealed already", async () => {
			const { state, run, id } = await onItsOwnQuest();
			elsewhere(state.questDir as string, "concluded");

			await run({ action: "conclude", id });
			// The watch looks before it ends anything, which reads the status.
			lookAt(state, context() as unknown as Parameters<typeof lookAt>[1]);

			expect(endedBy(state, "sess-1")).toBe(
				`quest-workflow, its hypha ${id} being concluded, by whom this machine's record does not say`,
			);
		});
	});

	describe("asked for its necromass before it ends", () => {
		const ownLine = {
			type: "message",
			message: {
				role: "assistant",
				content: [
					{ type: "text", text: 'necromass: {"learnt": ["a"], "undone": []}' },
				],
			},
		};

		afterEach(() => stopWatchingForQuestEnd());

		/** A session on a quest concluded elsewhere, watched every few ms. */
		async function concludedSession(entries: unknown[]) {
			const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
			const created = await handle(
				state,
				{ setSessionName: () => {} } as unknown as Parameters<typeof handle>[1],
				{
					cwd: tmpRoot,
					sessionManager: { getSessionId: () => "sess-1" },
				} as unknown as Parameters<typeof handle>[2],
				{ action: "create", title: "Done Elsewhere" },
			);
			if (!created.ok) throw new Error(created.guidance);
			const readme = join(state.questDir as string, "README.md");
			const setStatus = (status: string) =>
				writeFileSync(
					readme,
					readFileSync(readme, "utf8").replace(
						/^status: \w+$/m,
						`status: ${status}`,
					),
				);
			setStatus("concluded");
			const shutdown = vi.fn();
			const now = { typed: "" };
			const ctx = {
				...context(),
				ui: { getEditorText: () => now.typed },
				shutdown,
				sessionManager: {
					getSessionId: () => "sess-1",
					getEntries: () => entries,
				},
			} as unknown as Parameters<typeof watchForQuestEnd>[1];
			return { state, ctx, shutdown, setStatus, now };
		}

		/** Long enough for many looks of a watch looking every 5 ms. */
		const manyLooks = () => new Promise((resolve) => setTimeout(resolve, 80));

		it("asks once, then ends at two quiet looks after, with its line", async () => {
			const entries: unknown[] = [];
			const { state, ctx, shutdown } = await concludedSession(entries);
			const asks: string[] = [];
			watchForQuestEnd(state, ctx, 5, {
				ask: (text) => {
					asks.push(text);
					entries.push(ownLine);
				},
			});
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(asks).toHaveLength(1);
			expect(asks[0]).toContain("necromass: {");
			expect(asks[0]).toContain(
				"by whom this machine's record does not say). ",
			);
		});

		it("notes that it ends for good as it asks its close, so what it leaves here is taken", async () => {
			const { state, ctx, shutdown } = await concludedSession([ownLine]);
			watchForQuestEnd(state, ctx, 5);
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(endedForGood("sess-1")).toBe(
				`its hypha ${state.questId} has ended (concluded)`,
			);
		});

		it("takes that note back where its close fails", async () => {
			const { state, ctx, shutdown } = await concludedSession([ownLine]);
			shutdown.mockImplementation(() => {
				throw new Error("this pi can't quit");
			});
			watchForQuestEnd(state, ctx, 5);
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalled());
			stopWatchingForQuestEnd();
			expect(endedForGood("sess-1")).toBeUndefined();
		});

		it("ends without the line too, asking only once", async () => {
			const { state, ctx, shutdown } = await concludedSession([]);
			const ask = vi.fn();
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(ask).toHaveBeenCalledTimes(1);
		});

		it("keeps a session where words were typed after the ask, until they go", async () => {
			const { state, ctx, shutdown, now } = await concludedSession([]);
			const ask = vi.fn(() => {
				now.typed = "wait, one more thing";
			});
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(ask).toHaveBeenCalledTimes(1));
			await manyLooks();
			expect(shutdown, "words typed keep it").not.toHaveBeenCalled();
			now.typed = "";
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(ask, "asked once in all").toHaveBeenCalledTimes(1);
		});

		it("asks nothing of a session whose log ends on its line", async () => {
			const { state, ctx, shutdown } = await concludedSession([ownLine]);
			const ask = vi.fn();
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(ask).not.toHaveBeenCalled();
		});

		it("asks again when its line came before it was given more to do", async () => {
			const given = {
				type: "message",
				message: { role: "user", content: [{ type: "text", text: "more" }] },
			};
			const { state, ctx, shutdown } = await concludedSession([ownLine, given]);
			const ask = vi.fn();
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(ask).toHaveBeenCalledTimes(1);
		});

		it("ends nothing while its hypha is reopened, and asks afresh at its next end", async () => {
			const { state, ctx, shutdown, setStatus } = await concludedSession([]);
			const ask = vi.fn(() => setStatus("active"));
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(ask).toHaveBeenCalledTimes(1));
			await manyLooks();
			expect(shutdown, "a reopened hypha ends nothing").not.toHaveBeenCalled();
			ask.mockImplementation(() => undefined);
			setStatus("concluded");
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(1));
			expect(ask, "its next end asks again").toHaveBeenCalledTimes(2);
		});

		it("tries again at two more quiet looks when its shutdown fails, asking no more", async () => {
			const { state, ctx, shutdown } = await concludedSession([]);
			shutdown.mockImplementationOnce(() => {
				throw new Error("busy closing");
			});
			const ask = vi.fn();
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(shutdown).toHaveBeenCalledTimes(2));
			await manyLooks();
			expect(shutdown, "and stops once it lands").toHaveBeenCalledTimes(2);
			expect(ask).toHaveBeenCalledTimes(1);
		});

		it("ends nothing once the watch is stopped, as a session shuts down", async () => {
			const { state, ctx, shutdown } = await concludedSession([]);
			const ask = vi.fn(() => stopWatchingForQuestEnd());
			watchForQuestEnd(state, ctx, 5, { ask });
			await vi.waitFor(() => expect(ask).toHaveBeenCalledTimes(1));
			await manyLooks();
			expect(shutdown).not.toHaveBeenCalled();
		});
	});

	it("never ends a session with no hypha loaded", () => {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		expect(
			lookAt(state, context() as unknown as Parameters<typeof lookAt>[1]),
		).toMatchObject({ questEnded: false });
	});
});
