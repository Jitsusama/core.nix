/**
 * A quest the person asked for closes with something open only on
 * their word.
 *
 * Until 15 December a session could conclude its own quest with
 * items of its plan unchecked, child quests live and changes open:
 * each was said as a warning and the quest was "autolysed anyway".
 * What it had waiting on the person went with it, and minutes later
 * the session ended itself. Quests they had asked for closed that
 * way on a merge, with nothing of it on their machines. So a quest
 * says who asked for it as it is made, and one of theirs that a
 * session means to close with something open, or to retire, is held
 * on a row of the session's own: their yes closes it, leaving it
 * keeps it open, and closing what was open needs no word of theirs.
 * The row is raised by a conclude that says why, as each here does:
 * a-conclude-asks-for-their-word-on-purpose.test.ts has the rest.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { chmod } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { clearReviewProviders } from "../../../../lib/core/review/index.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	addWaiting,
	waitingFile,
	waitingFolder,
} from "../../../../lib/mesh/waiting.ts";
import { registerDraftProvider } from "../../../support/stub-provider.ts";
import { aHomeEachCase, doorIn } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

aHomeEachCase("quest-word-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
	clearReviewProviders();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-word-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Who a quest's README says asked for it, or nothing where it says none. */
const askerIn = (readme: string) =>
	/^asker: "?([^"\n]+)"?$/mu.exec(readme)?.[1];

/** Take the line that says who asked out of the README at `path`. */
const forgetsItsAsker = (path: string) =>
	writeFileSync(path, readFileSync(path, "utf8").replace(/^asker: .*\n/mu, ""));

/** Why a session asks for their word. */
const WHY = "what is open is another team's to close";

/**
 * A row's line that opens with `words`: the reason follows them, and
 * the line is cut to its width.
 */
const opening = (words: string) =>
	expect.stringMatching(
		new RegExp(`^${words.replace(/[()]/gu, "\\$&")}[;…]`, "u"),
	);

/** Half a day, the time an act left on its row waits to be asked anew. */
const HALF_A_DAY_MS = 12 * 60 * 60 * 1000;

/**
 * A quest made and loaded in a session whose log holds `lines` as
 * the person's own, its rows `shown` to them as the mesh shows them,
 * or not, and what the session is told of a pick.
 */
const quest = async (lines: string[] = ["make it so"], shown = true) => {
	const { state, act, row, picks, heard, startsAgain, takesBack } =
		theirSession(root, lines, shown);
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
	const concludes = () =>
		act({ action: "conclude", id: state.questId ?? "", reason: WHY });
	const retires = () =>
		act({
			action: "retire",
			id: state.questId ?? "",
			reason: "no longer wanted",
		});
	return {
		state,
		act,
		readme,
		plans,
		concludes,
		retires,
		row,
		picks,
		heard,
		startsAgain,
		takesBack,
	};
};

describe("who asked for a hypha, as it is made", () => {
	it("is the person where the run that makes it is on a line of theirs", async () => {
		const { readme } = await quest();

		expect(askerIn(readme())).toBe("person");
	});

	it("is the hypha of the session that makes it where no line of theirs stands there", async () => {
		const { state, act } = await quest([]);
		const above = state.questId ?? "";

		const made = succeeded(
			await act({ action: "create", title: "Under It", parent: above }),
		);

		const path = (made.details as { path: string }).path;
		expect(askerIn(readFileSync(path, "utf8"))).toBe(questAddress(above));
	});

	it("is left unsaid where no line of theirs stands and the session is on no hypha", async () => {
		const { readme } = await quest([]);

		expect(askerIn(readme())).toBeUndefined();
	});
});

/** Keeps one thing of `quest` as waiting on the person. */
function waitsOnThem(quest: string): void {
	addWaiting(waitingFolder(), {
		id: "sign-in",
		title: "Sign in to the host",
		why: "Only they hold the key.",
		minutes: 2,
		window: null,
		quest,
		ready: true,
		doneWhen: { by: "person" },
	});
}

describe("a hypha the person asked for, closed by its own session", () => {
	it("is held on a row where its plan has items unchecked, and concludes on their yes", async () => {
		const { state, plans, concludes, row, picks, heard } = await quest();
		await plans("- [x] done item", "- [ ] open item");

		const held = refusal(await concludes());

		expect(held).toContain("on a row in their launcher");
		expect(held).toContain("1 item of its plan unchecked");
		// The item is named between the two, to the session alone
		// (a-refused-conclude-names-the-plan-item.test.ts).
		expect(held).toMatch(
			/so this session's word alone doesn't autolyse it\. What is unchecked is item 2 of PLAN-[^,]+, «open item»: .+ The autolyse is held on a row/u,
		);
		expect(held).toContain("on their yes, autolyse by the same call.");
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: autolysing the hypha Calm Water, with 1 item of its plan unchecked",
			),
		});
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Autolyse It",
			"Keep It Open",
		]);
		expect(row()?.asked).toContain(
			"A session holds this for your word, since you asked for this hypha: autolysing",
		);

		expect(picks("Autolyse It"), "the pick was taken").toBe(true);

		expect(heard.at(-1)).toContain("Autolyse It");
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

	// 16 December: six sessions were refused a conclude over a merge
	// not yet on the person's machine, each said the close needed no
	// word of theirs, and none had a call that took its row back.
	it("names in its refusal the door that takes the row back, and by that name the row goes and the hypha stays open", async () => {
		const { state, plans, concludes, row, takesBack, startsAgain } =
			await quest();
		await plans("- [ ] open item");

		const held = refusal(await concludes());

		expect(held).toContain(
			`If it stops being wanted, or needs no word of theirs after all, take it back with the away tool (withdraw: "seal:conclude:${state.questId}", sent alone): that only stops asking them, and nothing is done or closed.`,
		);
		expect(takesBack(doorIn(held) ?? "")?.left, "the name took nothing").toBe(
			false,
		);
		expect(row(), "the row stood on").toBeUndefined();
		expect(state.questStatus, "taking it back closed it").toBe("active");
		expect(startsAgain().row(), "a start raised it again").toBeUndefined();
	});

	it("is asked anew, on one new row, where its session tries the close again after taking it back", async () => {
		const { plans, concludes, row, takesBack } = await quest();
		await plans("- [ ] open item");
		takesBack(doorIn(refusal(await concludes())) ?? "");

		const again = refusal(await concludes());

		expect(again).toContain("The autolyse is held on a row");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: autolysing the hypha Calm Water, with 1 item of its plan unchecked",
			),
		});
	});

	it("names the door at a retire too, and none once they answered Keep It Open", async () => {
		const { state, retires, picks } = await quest();

		expect(doorIn(refusal(await retires()))).toBe(
			`seal:retire:${state.questId}`,
		);

		picks("Keep It Open");
		expect(
			refusal(await retires()),
			"a row they left was said to be one to take back",
		).not.toContain("withdraw");
	});

	it("autolyses on no word once what was open is closed, and its row is lowered", async () => {
		const { state, plans, concludes, row } = await quest();
		const write = await plans("- [ ] open item");
		await concludes();
		expect(row(), "no row was raised").toBeDefined();
		write("- [x] open item");

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(row(), "the row stood on over a hypha concluded").toBeUndefined();
	});

	// On 16 December a close held since 10:41 left their list at 11:39,
	// as its session was started again on a new harness, and no key of
	// theirs had answered it.
	it("stands through a start of its session as the row it was, and concludes on their yes, answered once", async () => {
		const { state, plans, concludes, row, heard, startsAgain } = await quest();
		await plans("- [ ] open item");
		await concludes();
		const was = row();

		const again = startsAgain();

		expect(was?.said).toContain("autolysing");
		expect(again.row(), "its start, its words or its count moved").toEqual(was);
		expect(again.picks("Autolyse It"), "the pick was taken").toBe(true);
		expect(heard).toEqual([expect.stringContaining("Autolyse It")]);
		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
		expect(
			startsAgain().row(),
			"a row answered came back at the next start",
		).toBeUndefined();
	});

	it("is the same wait where the close is tried again after a start: refused, with no second row", async () => {
		const { state, plans, concludes, row, startsAgain } = await quest();
		await plans("- [ ] open item");
		await concludes();
		const was = row();
		const again = startsAgain();

		const held = refusal(await concludes());

		expect(held).toContain("The autolyse is held on a row in their launcher");
		expect(state.questStatus).toBe("active");
		expect(again.row()?.since).toBe(was?.since);
		expect(again.picks("Keep It Open"), "the pick was taken").toBe(true);
		expect(again.row(), "a second row stood beneath it").toBeUndefined();
	});

	it("is asked anew half a day after they answered Keep It Open", async () => {
		const { state, retires, row, picks } = await quest();
		await retires();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		expect(refusal(await retires())).toContain("Keep It Open");
		const later = Date.now() + HALF_A_DAY_MS + 1;
		vi.spyOn(Date, "now").mockReturnValue(later);

		const held = refusal(await retires());

		expect(held).toContain("The regress is held on a row in their launcher");
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Regress It",
			"Keep It Open",
		]);
		expect(state.questStatus).toBe("active");
	});

	it("says of a close held behind another how many it waits behind, and promises no row they can't see", async () => {
		const { plans, concludes, retires, row } = await quest();
		await plans("- [ ] open item");
		await retires();

		const held = refusal(await concludes());

		expect(held).toContain(
			"The autolyse is held behind 1 other act this session holds for the person's word, since their launcher shows them one such act of a session at a time: the person sees it on a row of its own once that one is answered, and you are told their answer at once",
		);
		expect(held).not.toContain("is held on a row in their launcher");
		expect(row()?.said).toContain("regressing the hypha");
	});

	it("lowers the row of a retire once the hypha concludes with nothing open", async () => {
		const { state, retires, concludes, row } = await quest();
		await retires();
		expect(row(), "no row was raised").toBeDefined();

		expect(await concludes()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("concluded");
		expect(
			row(),
			"a retire's row stood on over a hypha concluded",
		).toBeUndefined();
	});

	it("lowers the row of a conclude once the hypha retires on their yes", async () => {
		const { state, plans, concludes, retires, row, picks } = await quest();
		await plans("- [ ] open item");
		// The retire is held first, so it is the row they answer, and the
		// conclude waits behind it.
		await retires();
		await concludes();
		expect(picks("Regress It"), "the pick was taken").toBe(true);

		expect(await retires()).toMatchObject({ ok: true });

		expect(state.questStatus).toBe("retired");
		expect(
			row(),
			"a conclude's row stood on over a hypha retired",
		).toBeUndefined();
	});

	it("says on the row that holds a retire how many drafts of theirs close with it", async () => {
		const { state, retires, row } = await quest();
		keepProposed(ownChangesBeside(stateDir("looks")), state.questId ?? "", [
			"https://github.com/acme/widgets/pull/61",
		]);
		const closed = registerDraftProvider({ writer: "wren" });

		refusal(await retires());

		// The row's words are cut to its width, past the count.
		expect(row()).toMatchObject({
			said: expect.stringContaining(
				"Held for your word: regressing the hypha Calm Water, and closing 1 draft of yours that nobody else touched: no longer",
			),
		});
		expect(closed, "a held retire closed a draft").toEqual([]);
	});

	it("is held on a row at a retire, whatever stands open", async () => {
		const { state, retires, row, picks } = await quest();

		const held = refusal(await retires());

		expect(held).toContain(
			"so this session's word alone doesn't regress it. The regress is held on a row in their launcher",
		);
		expect(held).toContain("on their yes, regress by the same call.");
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: "Held for your word: regressing the hypha Calm Water: no longer wanted",
		});
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Regress It",
			"Keep It Open",
		]);
		expect(picks("Regress It"), "the pick was taken").toBe(true);
		expect(await retires()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("retired");
	});

	it("is held where a hypha it leads of it is still live", async () => {
		const { state, act, concludes, row } = await quest();
		const above = state.questId ?? "";
		succeeded(await act({ action: "create", title: "Under", parent: above }));

		await concludes();

		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: autolysing the hypha Calm Water, with 1 hypha it leads still live",
			),
		});
	});

	it("is held where a thing of it waits on them", async () => {
		const { state, concludes, row } = await quest();
		waitsOnThem(state.questId ?? "");

		await concludes();

		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: autolysing the hypha Calm Water, with 1 thing waiting on you",
			),
		});
	});

	// What holds it among the changes it proposed is asked of their
	// hosts as it concludes: a-change-is-read-on-its-host-at-the-
	// conclude.test.ts has those cases.

	it("is held where what waits on them can't be read, said as that and not as a count, and concludes once it reads", async () => {
		const { state, concludes, row } = await quest();
		const kept = waitingFile(waitingFolder(), state.questId ?? "");
		waitsOnThem(state.questId ?? "");
		writeFileSync(kept, "{ torn");

		const held = refusal(await concludes());

		expect(held).toContain(
			"it has a record of what waits on the person that can't be read",
		);
		expect(state.questStatus).toBe("active");
		expect(row()).toMatchObject({
			said: opening(
				"Held for your word: autolysing the hypha Calm Water, with a record of what waits on you that can't be read",
			),
		});

		rmSync(kept);

		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});

	// One who may read anything lists it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"is held where the folder of hyphae can't be listed, since the hyphae under it are not known, and concludes once it lists",
		async () => {
			const { state, concludes, row } = await quest();
			await chmod(state.questsRoot, 0o300);
			try {
				const held = refusal(await concludes());

				expect(held).toContain("it has a folder of hyphae that can't be read");
				expect(state.questStatus).toBe("active");
				expect(row()).toMatchObject({
					said: opening(
						"Held for your word: autolysing the hypha Calm Water, with a folder of hyphae that can't be read",
					),
				});
			} finally {
				await chmod(state.questsRoot, 0o700);
			}

			expect(await concludes()).toMatchObject({ ok: true });
			expect(state.questStatus).toBe("concluded");
		},
	);

	it("is held where the primary plan it names is not there to read, said as that and not as a count", async () => {
		const { state, plans, concludes } = await quest();
		await plans("- [x] done item");
		const plan = state.documentPath ?? "";
		const words = readFileSync(plan, "utf8");
		rmSync(plan);

		const held = refusal(await concludes());

		expect(held).toContain(
			"a primary plan it names that can't be found or read",
		);
		expect(state.questStatus).toBe("active");

		writeFileSync(plan, words);

		expect(await concludes()).toMatchObject({ ok: true });
	});

	it("is held the same where a list of ids names it", async () => {
		const { state, act, plans, row } = await quest();
		await plans("- [ ] open item");

		await act({
			action: "conclude",
			id: `${state.questId ?? ""},`,
			reason: WHY,
		});

		expect(state.questStatus).toBe("active");
		expect(row(), "no row was raised").toBeDefined();
	});

	it("is theirs where it says no asker and has no hypha above it", async () => {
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

		expect(sealed.message).toContain("autolysed anyway");
		expect(state.questStatus).toBe("concluded");
	});

	it("concludes as before in a session its node says has no person", async () => {
		const { state, plans, concludes, row } = await quest();
		await plans("- [ ] open item");
		await learnNoPerson(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		const sealed = succeeded(await concludes());

		expect(sealed.message).toContain("autolysed anyway");
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised that nobody reads").toBeUndefined();
	});
});

describe("a hypha a session asked for, closed by its own session", () => {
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

		expect(sealed.message).toContain("autolysed anyway");
		expect(row(), "a row was raised for a session's hypha").toBeUndefined();
	});

	it("concludes as before where it says no asker and the hypha above it names a session's", async () => {
		const { state, act, plans, concludes, row } = await quest([]);
		const under = succeeded(
			await act({
				action: "create",
				title: "Under It",
				parent: state.questId ?? "",
			}),
		);
		const above = (under.details as { id: string }).id;
		await act({ action: "load", id: above });
		const made = succeeded(
			await act({ action: "create", title: "Deeper", parent: above }),
		);
		const { id, path } = made.details as { id: string; path: string };
		forgetsItsAsker(path);
		await act({ action: "load", id });
		await plans("- [ ] open item");

		const sealed = succeeded(await concludes());

		expect(sealed.message).toContain("autolysed anyway");
		expect(row(), "a row was raised for a session's hypha").toBeUndefined();
	});
});
