/**
 * A quest the person asked for closes with something open only on
 * their word.
 *
 * Until 15 December a session could conclude its own quest with
 * items of its plan unchecked, child quests live and changes open:
 * each was said as a warning and the quest was "concluded anyway".
 * What it had waiting on the person went with it, and minutes later
 * the session ended itself. Quests they had asked for closed that
 * way on a merge, with nothing of it on their machines. So a quest
 * says who asked for it as it is made, and one of theirs that a
 * session means to close with something open, or to retire, is held
 * on a row of the session's own: their yes closes it, leaving it
 * keeps it open, and closing what was open needs no word of theirs.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { tellHeldThrough } from "../../../../lib/guardian/wanted.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { aHomeEachCase, rowsHeard } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";

type Asked = Parameters<typeof handle>[3];

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

aHomeEachCase("quest-word-");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-word-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Who a quest's README says asked for it, or nothing where it says none. */
const askerIn = (readme: string) => /^asker: (.+)$/mu.exec(readme)?.[1];

/**
 * A quest made and loaded in a session whose log holds `lines` as
 * the person's own, its rows `shown` to them as the mesh shows them,
 * or not, and what the session is told of a pick.
 */
const quest = async (lines: string[] = ["make it so"], shown = true) => {
	const sessionManager = SessionManager.inMemory(root);
	for (const content of lines) {
		sessionManager.appendMessage({
			role: "user",
			content,
			timestamp: Date.now(),
		});
	}
	const ctx = {
		cwd: root,
		hasUI: false,
		sessionManager,
	} as unknown as Parameters<typeof handle>[2];
	const state = createQuestState({ questsRoot: join(root, "quests") });
	const { row, picks } = rowsHeard(shown);
	const heard: string[] = [];
	tellHeldThrough(ctx, (text) => heard.push(text));
	const act = (asked: Asked) => handle(state, fakePi(), ctx, asked);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const readme = () =>
		readFileSync(join(state.questDir ?? "", "README.md"), "utf8");
	/** Give the loaded quest a plan whose work is `items`, a line each. */
	const plans = async (...items: string[]) => {
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		const path = state.documentPath ?? "";
		const write = (...lines: string[]) =>
			writeFileSync(path, `# The plan\n\n## Work\n${lines.join("\n")}\n`);
		write(...items);
		return write;
	};
	const concludes = () => act({ action: "conclude", id: state.questId ?? "" });
	const retires = () =>
		act({
			action: "retire",
			id: state.questId ?? "",
			reason: "no longer wanted",
		});
	return { state, act, readme, plans, concludes, retires, row, picks, heard };
};

describe("who asked for a quest, as it is made", () => {
	it("is the person where a line of theirs stands in the session that makes it", async () => {
		const { readme } = await quest();

		expect(askerIn(readme())).toBe("person");
	});

	it("is the quest of the session that makes it where no line of theirs stands there", async () => {
		const { state, act } = await quest([]);
		const above = state.questId ?? "";

		const made = succeeded(
			await act({ action: "create", title: "Under It", parent: above }),
		);

		const path = (made.details as { path: string }).path;
		expect(askerIn(readFileSync(path, "utf8"))).toBe(questAddress(above));
	});

	it("is left unsaid where no line of theirs stands and the session is on no quest", async () => {
		const { readme } = await quest([]);

		expect(askerIn(readme())).toBeUndefined();
	});
});

describe("a quest the person asked for, closed by its own session", () => {
	it("is held on a row where its plan has items unchecked, and concludes on their yes", async () => {
		const { state, plans, concludes, row, picks, heard } = await quest();
		await plans("- [x] done item", "- [ ] open item");

		const held = refusal(await concludes());

		expect(held).toContain("on a row in their launcher");
		expect(held).toContain("1 item of its plan unchecked");
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: "Held for your word: concluding the quest Calm Water, with 1 item of its plan unchecked",
		});
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Conclude It",
			"Keep It Open",
		]);

		expect(picks("Conclude It"), "the pick was taken").toBe(true);

		expect(heard.at(-1)).toContain("Conclude It");
		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});

	it("stays open where they answer Keep It Open, and the session is told so", async () => {
		const { state, plans, concludes, picks, heard } = await quest();
		await plans("- [ ] open item");
		await concludes();

		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		expect(heard.at(-1)).toContain("Keep It Open");
		const again = refusal(await concludes());
		expect(again).toContain("Keep It Open");
		expect(again, "a row was promised again").not.toContain(
			"on a row in their launcher",
		);
		expect(state.questStatus).toBe("active");
	});

	it("concludes on no word once what was open is closed, and its row is lowered", async () => {
		const { state, plans, concludes, row } = await quest();
		const write = await plans("- [ ] open item");
		await concludes();
		expect(row(), "no row was raised").toBeDefined();
		write("- [x] open item");

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(row(), "the row stood on over a quest concluded").toBeUndefined();
	});

	it("is held on a row at a retire, whatever stands open", async () => {
		const { state, retires, row, picks } = await quest();

		const held = refusal(await retires());

		expect(held).toContain("on a row in their launcher");
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: "Held for your word: retiring the quest Calm Water: no longer wanted",
		});
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Retire It",
			"Keep It Open",
		]);
		expect(picks("Retire It"), "the pick was taken").toBe(true);
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("is held the same where a list of ids names it", async () => {
		const { state, act, plans, row } = await quest();
		await plans("- [ ] open item");

		await act({ action: "conclude", id: `${state.questId ?? ""},` });

		expect(state.questStatus).toBe("active");
		expect(row(), "no row was raised").toBeDefined();
	});

	it("is theirs where it says no asker and has no quest above it", async () => {
		const { state, plans, concludes, row } = await quest([]);
		await plans("- [ ] open item");

		await concludes();

		expect(state.questStatus).toBe("active");
		expect(row(), "no row was raised").toBeDefined();
	});

	it("concludes as before with nothing open", async () => {
		const { state, plans, concludes, row } = await quest();
		await plans("- [x] done item");

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised with nothing open").toBeUndefined();
	});

	it("raises no row where its record is not whole, and is refused as before", async () => {
		const { state, plans, concludes, row } = await quest();
		await plans("- [ ] open item");
		writeFileSync(join(state.questDir ?? "", "stray.txt"), "left here");

		expect(refusal(await concludes())).toContain("record is not whole");

		expect(row(), "a row was raised for a call that can't go").toBeUndefined();
	});

	it("concludes as before where nothing shows its rows to them", async () => {
		const { state, plans, concludes } = await quest(["make it so"], false);
		await plans("- [ ] open item");

		const sealed = succeeded(await concludes());

		expect(sealed.message).toContain("concluded anyway");
		expect(state.questStatus).toBe("concluded");
	});
});

describe("a quest a session asked for, closed by its own session", () => {
	it("concludes as before with items of its plan unchecked, and raises no row", async () => {
		const { state, act, plans, concludes, row } = await quest([]);
		const made = succeeded(
			await act({
				action: "create",
				title: "Under It",
				parent: state.questId ?? "",
			}),
		);
		await act({ action: "load", id: (made.details as { id: string }).id });
		await plans("- [ ] open item");

		const sealed = succeeded(await concludes());

		expect(sealed.message).toContain("concluded anyway");
		expect(row(), "a row was raised for a session's quest").toBeUndefined();
	});
});
