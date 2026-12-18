/**
 * A hypha a session makes by its own judgement is that session's to
 * close, with no row for the person.
 *
 * A hypha said the person asked for it wherever a line of theirs
 * stood anywhere in the log of the session that made it, so every
 * ramus made by a session they had ever typed to was theirs. On 18
 * December a session's regress of a ramus it had germinated itself
 * was held for their word on a row, and the end of a trial ramus's
 * session stood on their list 31 minutes. So a hypha is theirs only
 * where it is made in a run on a line of theirs; one made in any
 * other run is the work of the hypha its session is on. And a hypha
 * led by another whose record names no asker is that hypha's work,
 * never theirs: their say stays on the hypha that leads it.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import { recordSays, whoseWork } from "../../../../lib/mesh/whose-work.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

aHomeEachCase("own-to-close-");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "own-to-close-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** Who a hypha's README says asked for it, or nothing where it says none. */
const askerIn = (path: string) =>
	/^asker: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

/** Why a session says it closes a hypha with something open. */
const WHY = "the trial is over";

/**
 * A session on a hypha the person asked for by a line they typed,
 * which the session answered: the verbs asked of it, the row it
 * raised, and the log told that the harness `begins` a turn, that
 * the person `types` a line and that the session `replies`.
 */
const session = async () => {
	const { state, ctx, act, row } = theirSession(root, ["make it so"], true);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const log = ctx.sessionManager as SessionManager;
	const says = (content: string) =>
		log.appendMessage({ role: "user", content, timestamp: Date.now() });
	const replies = () =>
		log.appendMessage({
			role: "assistant",
			stopReason: "stop",
			content: [{ type: "text", text: "It is so." }],
			timestamp: Date.now(),
		} as unknown as Parameters<SessionManager["appendMessage"]>[0]);
	const begins = () => says(automatedText("a peer is asking", "And the gate?"));
	/** Make a hypha the loaded one leads: its id and its README's path. */
	const makesUnder = async (title: string) => {
		const made = succeeded(
			await act({ action: "create", title, parent: state.questId ?? "" }),
		);
		return made.details as { id: string; path: string };
	};
	/** Give the loaded hypha a plan with one item of its work unchecked. */
	const plans = async () => {
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);
	};
	return { state, act, row, types: says, replies, begins, makesUnder, plans };
};

describe("a hypha made in a run no line of the person's began", () => {
	it("names the hypha its session is on as its asker, though they typed to that session before", async () => {
		const { state, replies, begins, makesUnder } = await session();
		replies();
		begins();

		const { path } = await makesUnder("A Trial");

		expect(askerIn(path)).toBe(questAddress(state.questId ?? ""));
	});

	// Counted on 18 December: a regress of a ramus its session had
	// germinated itself was held on a row as work the person asked for.
	it("regresses by id on its session's word, and raises no row", async () => {
		const { state, act, row, replies, begins, makesUnder } = await session();
		replies();
		begins();
		const { id } = await makesUnder("A Trial");

		succeeded(await act({ action: "retire", id, reason: WHY }));

		const made = discoverQuests(state.questsRoot).index.quests.get(id);
		expect(made?.doc.frontMatter.status).toBe("retired");
		expect(row(), "a row was raised for the session's own").toBeUndefined();
	});

	it("autolyses on its session's word with an item of its plan unchecked, and raises no row", async () => {
		const { state, act, row, replies, begins, makesUnder, plans } =
			await session();
		replies();
		begins();
		const { id } = await makesUnder("A Trial");
		await act({ action: "load", id });
		await plans();

		const sealed = succeeded(
			await act({ action: "conclude", id, reason: WHY }),
		);

		expect(sealed.message).toContain("autolysed anyway");
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised for the session's own").toBeUndefined();
	});

	// Counted on 18 December: the end of a trial ramus's session stood
	// on the person's list 31 minutes. A session's own end goes by the
	// same judge of the same record.
	it("is read as a cell's by the judge a session's own end goes by", async () => {
		const { state, replies, begins, makesUnder } = await session();
		replies();
		begins();
		const { id } = await makesUnder("A Trial");

		const judged = whoseWork({
			says: recordSays(discoverQuests(state.questsRoot).index, id),
			node: undefined,
			told: false,
			wrote: () => undefined,
			unanswered: () => undefined,
		});

		expect(judged).toEqual({ whose: "cell" });
	});

	it("leaves the hypha that leads it theirs: its own close is held on a row", async () => {
		const { state, act, row, replies, begins, makesUnder } = await session();
		replies();
		begins();
		await makesUnder("A Trial");

		const held = await act({
			action: "retire",
			id: state.questId ?? "",
			reason: WHY,
		});

		expect(held.ok ? "" : held.guidance).toContain(
			"The person asked for the hypha Calm Water",
		);
		expect(state.questStatus).toBe("active");
		expect(row(), "no row was raised for theirs").toBeDefined();
	});
});

describe("a hypha made in a run a line of the person's began", () => {
	it("names the person as its asker, and its regress is held on a row", async () => {
		const { act, row, replies, begins, types, makesUnder } = await session();
		replies();
		begins();
		replies();
		types("and branch the far gate off it");
		const { id, path } = await makesUnder("The Far Gate");

		const held = await act({ action: "retire", id, reason: WHY });

		expect(askerIn(path)).toBe("person");
		expect(held.ok ? "" : held.guidance).toContain(
			"The person asked for the hypha The Far Gate",
		);
		expect(row(), "no row was raised for theirs").toBeDefined();
	});

	it("names the person where their line came into a run the harness began", async () => {
		const { replies, begins, types, makesUnder } = await session();
		replies();
		begins();
		types("and branch the far gate off it");

		const { path } = await makesUnder("The Far Gate");

		expect(askerIn(path)).toBe("person");
	});
});

describe("a hypha led by another whose record names no asker", () => {
	/** Take the line that says who asked out of the README at `path`. */
	const forgetsItsAsker = (path: string) =>
		writeFileSync(
			path,
			readFileSync(path, "utf8").replace(/^asker: .*\n/mu, ""),
		);

	it("regresses on the word of the session that leads it, though the hypha above it is theirs, and raises no row", async () => {
		const { state, act, row, makesUnder } = await session();
		const { id, path } = await makesUnder("Under It");
		forgetsItsAsker(path);

		succeeded(await act({ action: "retire", id, reason: WHY }));

		const made = discoverQuests(state.questsRoot).index.quests.get(id);
		expect(made?.doc.frontMatter.status).toBe("retired");
		expect(row(), "a row was raised for the session's own").toBeUndefined();
	});

	it("autolyses on that session's word with an item of its plan unchecked, once the line they typed there has its reply", async () => {
		const { state, act, row, replies, makesUnder, plans } = await session();
		replies();
		const { id, path } = await makesUnder("Under It");
		forgetsItsAsker(path);
		await act({ action: "load", id });
		await plans();

		const sealed = succeeded(
			await act({ action: "conclude", id, reason: WHY }),
		);

		expect(sealed.message).toContain("autolysed anyway");
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised for the session's own").toBeUndefined();
	});

	it("leaves a hypha no other leads theirs where it names nobody", async () => {
		const { state, act, row } = await session();
		forgetsItsAsker(join(state.questDir ?? "", "README.md"));

		const held = await act({
			action: "retire",
			id: state.questId ?? "",
			reason: WHY,
		});

		expect(held.ok, "it closed on the session's word").toBe(false);
		expect(state.questStatus).toBe("active");
		expect(row(), "no row was raised for theirs").toBeDefined();
	});
});
