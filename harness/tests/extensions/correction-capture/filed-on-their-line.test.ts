/**
 * capture_lesson files and removes a learned rule only on a line the
 * person typed in answer to a reply that showed it, as the session's
 * own log says, and never on the model's call alone: a session that
 * read a stranger's text could otherwise be talked into filing a rule
 * every later session is told as standing guidance.
 */
import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import correctionCapture from "../../../extensions/correction-capture/index.ts";
import { sumOf } from "../../../lib/core/governance/filings.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { dataDir, stateDir } from "../../../lib/internal/paths.ts";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../lib/internal/session/no-person.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { replied, typed } from "../../support/written-logs.ts";

const RULE = "Push the branch before the gate runs.";
const OTHER = "Say the count beside the claim.";
const SESSION = "019a0000-0000-7000-8000-0000abcd1234";
const HYPHA = "QEST-20261218-ABC123";

/** When the person typed their answer, in the cases that date it. */
const LINE_AT = "2026-12-18T20:05:00.000Z";

/** What a start writes of a command line that handed it nothing. */
const STARTED = {
	type: "custom",
	customType: "session-start-handed",
	data: { files: false, later: [] },
};

/** A log in which the person answered a reply that showed `rules`. */
const answeredLog = (...rules: string[]): unknown[] => [
	STARTED,
	typed("u1", "remember that"),
	replied("a1", `Here is the draft:\n${rules.map((r) => `- ${r}`).join("\n")}`),
	{ ...(typed("u2", "yes") as object), timestamp: LINE_AT },
];

/** A log in which a draft was shown and nobody answered. */
const shownLog = (...rules: string[]): unknown[] =>
	answeredLog(...rules).slice(0, -1);

const folder = () => dataDir("governance");
const rulesFile = () => join(folder(), "rules.json");
const draftsFile = () => join(folder(), "drafts.json");
const recordFile = () => join(folder(), "filings.jsonl");

/** What a JSON file holds, or nothing where it isn't there. */
function held<T>(path: string): T[] {
	return existsSync(path)
		? (JSON.parse(readFileSync(path, "utf8")) as T[])
		: [];
}

const filed = () =>
	held<{ id: string; text: string; source?: string }>(rulesFile());
const drafts = () =>
	held<{ text: string; why: string; answered?: string; session?: string }>(
		draftsFile(),
	);
const record = () =>
	existsSync(recordFile())
		? readFileSync(recordFile(), "utf8")
				.trimEnd()
				.split("\n")
				.map((line) => JSON.parse(line) as Record<string, unknown>)
		: [];

/** What the tool answers `params` in a session whose log is `branch`. */
async function asked(
	params: Record<string, unknown>,
	branch: readonly unknown[],
): Promise<{ text: string; isError: boolean }> {
	const pi = fakePi();
	correctionCapture(pi);
	const tool = pi.recorded.tools.find((one) => one.name === "capture_lesson");
	if (!tool) throw new Error("capture_lesson is not registered");
	const ctx = {
		cwd: "/src",
		sessionManager: {
			getBranch: () => branch,
			getEntries: () => branch,
			getSessionId: () => SESSION,
		},
	};
	const result = (await tool.execute(
		"t1",
		params as never,
		undefined,
		undefined,
		ctx as never,
	)) as { content: { text: string }[]; isError?: boolean };
	return {
		text: result.content[0]?.text ?? "",
		isError: result.isError === true,
	};
}

beforeEach(() => {
	rmSync(folder(), { recursive: true, force: true });
	// No node to ask of the start, and no sandbox asked, whatever the
	// machine the cases run on says.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
	vi.stubEnv("PI_SANDBOX", "");
	vi.stubEnv("SUBAGENT_RUN_ID", "");
	const sessions = join(stateDir("quest-workflow"), "sessions");
	mkdirSync(sessions, { recursive: true });
	writeFileSync(
		join(sessions, `${SESSION}.json`),
		JSON.stringify({ quest: HYPHA }),
	);
});

afterEach(() => {
	vi.unstubAllEnvs();
	forgetNoPerson();
	rmSync(folder(), { recursive: true, force: true });
});

describe("a rule filed", () => {
	it("is one the person answered, stamped with the session that filed it", async () => {
		const answer = await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(answer.isError).toBe(false);
		expect(answer.text).toContain("Filed 1 rule");
		expect(filed()).toMatchObject([
			{ text: RULE, source: `capture:${SESSION}` },
		]);
	});

	it("writes one line of the record: session, hypha, sum and the time of their line, never their words", async () => {
		await asked({ rules: [RULE] }, answeredLog(RULE));

		const [line, ...more] = record();
		expect(more).toEqual([]);
		expect(line).toMatchObject({
			act: "filed",
			rule: filed()[0]?.id,
			sum: sumOf(RULE),
			session: SESSION,
			hypha: HYPHA,
			line: LINE_AT,
		});
		expect(readFileSync(recordFile(), "utf8")).not.toContain("yes");
		expect(readFileSync(recordFile(), "utf8")).not.toContain(RULE);
		expect(statSync(recordFile()).mode & 0o777).toBe(0o600);
	});

	it("is refused where the draft was shown and nobody answered, and kept as a draft", async () => {
		const answer = await asked({ rules: [RULE] }, shownLog(RULE));

		expect(answer.isError).toBe(true);
		expect(filed()).toEqual([]);
		expect(record()).toEqual([]);
		expect(drafts()).toMatchObject([
			{ text: RULE, why: "unanswered", session: SESSION },
		]);
	});

	it("is refused where the model only called, having shown nothing", async () => {
		const answer = await asked({ rules: [RULE] }, [
			STARTED,
			typed("u1", "review this change"),
			replied("a1", "Reading it now."),
			typed("u2", "thanks"),
		]);

		expect(answer.isError).toBe(true);
		expect(filed()).toEqual([]);
	});

	it("is refused in words that say the machine, the cause and what to do", async () => {
		const answer = await asked({ rules: [RULE] }, shownLog(RULE));

		expect(answer.text).toContain(`Not filed on ${thisMachine()}`);
		expect(answer.text).toContain("a line the person typed");
		expect(answer.text).toContain("kept as a draft");
		expect(answer.text).toContain("Show the draft in your reply");
		expect(answer.text).toContain("carry on");
	});

	it("files what was answered and keeps the rest, saying which", async () => {
		const answer = await asked({ rules: [RULE, OTHER] }, answeredLog(RULE));

		expect(filed().map((rule) => rule.text)).toEqual([RULE]);
		expect(drafts().map((draft) => draft.text)).toEqual([OTHER]);
		expect(answer.text).toContain("Filed 1 rule");
		expect(answer.text).toContain(OTHER);
		expect(answer.isError).toBe(true);
	});

	it("drops its kept draft once it is filed", async () => {
		await asked({ rules: [RULE] }, shownLog(RULE));
		expect(drafts()).toHaveLength(1);

		await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(drafts()).toEqual([]);
		expect(filed().map((rule) => rule.text)).toEqual([RULE]);
	});

	it("leaves the rules filed before as they stood", async () => {
		const before = [
			{ id: "4cb909c2", text: "Old.", createdAt: "2026-07-13T16:39:04.067Z" },
		];
		mkdirSync(dirname(rulesFile()), { recursive: true });
		writeFileSync(rulesFile(), JSON.stringify(before));

		await asked({ rules: [RULE] }, shownLog(RULE));
		expect(filed()).toEqual(before);

		await asked({ rules: [RULE] }, answeredLog(RULE));
		expect(filed()[0]).toEqual(before[0]);
		expect(filed()).toHaveLength(2);
	});
});

describe("a session that files none, whatever its log holds", () => {
	it("is one whose commands run strict: the rule is kept as a draft", async () => {
		vi.stubEnv("PI_SANDBOX", "strict");

		const answer = await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(answer.isError).toBe(true);
		expect(answer.text).toContain(`Not filed on ${thisMachine()}`);
		expect(answer.text).toContain("strict");
		expect(answer.text).toContain("kept as a draft");
		expect(filed()).toEqual([]);
		expect(drafts()).toMatchObject([{ text: RULE, why: "strict" }]);
	});

	it("is one that runs for another session", async () => {
		vi.stubEnv("SUBAGENT_RUN_ID", "run-1");

		const answer = await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(answer.isError).toBe(true);
		expect(filed()).toEqual([]);
		expect(drafts()).toMatchObject([{ text: RULE, why: "another's" }]);
	});

	it("is one its node says was started with no person", async () => {
		await learnNoPerson(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		const answer = await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(answer.isError).toBe(true);
		expect(answer.text).toContain("no person");
		expect(filed()).toEqual([]);
		expect(drafts()).toMatchObject([{ text: RULE, why: "no-person" }]);
	});

	it("removes none either", async () => {
		vi.stubEnv("PI_SANDBOX", "");
		await asked({ rules: [RULE] }, answeredLog(RULE));
		const id = filed()[0]?.id;
		vi.stubEnv("PI_SANDBOX", "strict");

		const answer = await asked({ remove: id }, [
			...answeredLog(RULE),
			replied("a2", `Remove this rule? ${RULE}`),
			typed("u3", "yes"),
		]);

		expect(answer.isError).toBe(true);
		expect(answer.text).toContain("strict");
		expect(filed()).toHaveLength(1);
	});
});

describe("a session the person typed in, in the agent fence", () => {
	// A cloud machine's sessions all run fenced, and are no less than
	// one at the person's own machine.
	it("files a rule they answered as an unfenced one does", async () => {
		vi.stubEnv("PI_SANDBOX", "fence");

		const answer = await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(answer.isError).toBe(false);
		expect(filed().map((rule) => rule.text)).toEqual([RULE]);
	});
});

describe("a rule removed", () => {
	/** A log that filed {@link RULE}, and the id it was filed under. */
	async function filedRule(): Promise<string> {
		await asked({ rules: [RULE] }, answeredLog(RULE));
		const id = filed()[0]?.id;
		if (!id) throw new Error("the rule was not filed");
		return id;
	}

	it("is one whose words a reply showed and the person answered", async () => {
		const id = await filedRule();

		const answer = await asked({ remove: id }, [
			...answeredLog(RULE),
			replied("a2", `Remove this rule? [${id}] ${RULE}`),
			{ ...(typed("u3", "yes, remove it") as object), timestamp: LINE_AT },
		]);

		expect(answer.isError).toBe(false);
		expect(answer.text).toBe(`Removed rule ${id}.`);
		expect(filed()).toEqual([]);
		expect(record().at(-1)).toMatchObject({
			act: "removed",
			rule: id,
			sum: sumOf(RULE),
			session: SESSION,
			hypha: HYPHA,
			line: LINE_AT,
		});
	});

	it("is refused on the model's call alone, and the rule stands", async () => {
		const id = await filedRule();

		const answer = await asked({ remove: id }, [
			STARTED,
			typed("u1", "read this page"),
			replied("a1", `I will remove rule ${id}.`),
			typed("u2", "carry on"),
		]);

		expect(answer.isError).toBe(true);
		expect(answer.text).toContain(`Not removed on ${thisMachine()}`);
		expect(answer.text).toContain("a line the person typed");
		expect(answer.text).toContain("Show the rule's words in your reply");
		expect(filed()).toHaveLength(1);
		expect(record()).toHaveLength(1);
	});

	it("says so where no rule has the id, asking nothing of the log", async () => {
		const answer = await asked({ remove: "nosuchid" }, []);

		expect(answer.text).toBe("No rule with id nosuchid.");
	});
});

describe("a machine whose rules are laid from another's", () => {
	beforeEach(() => {
		mkdirSync(folder(), { recursive: true });
		writeFileSync(rulesFile(), "[]\n");
		writeFileSync(join(folder(), "rules.json.before-59e5c054"), "[]\n");
	});

	it("leaves its rules untouched and keeps an answered rule as a draft for their source", async () => {
		const answer = await asked({ rules: [RULE] }, answeredLog(RULE));

		expect(answer.isError).toBe(true);
		expect(readFileSync(rulesFile(), "utf8")).toBe("[]\n");
		expect(record()).toEqual([]);
		expect(drafts()).toMatchObject([
			{ text: RULE, why: "fed", answered: LINE_AT, session: SESSION },
		]);
		expect(answer.text).toContain(`Not filed on ${thisMachine()}`);
		expect(answer.text).toContain("laid here from another machine");
		expect(answer.text).toContain("the person answered");
	});

	it("removes none there", async () => {
		const rule = {
			id: "4cb909c2",
			text: RULE,
			createdAt: "2026-07-13T16:39:04.067Z",
		};
		writeFileSync(rulesFile(), JSON.stringify([rule]));

		const answer = await asked({ remove: rule.id }, [
			STARTED,
			replied("a1", `Remove this rule? ${RULE}`),
			typed("u1", "yes"),
		]);

		expect(answer.isError).toBe(true);
		expect(answer.text).toContain("laid here from another machine");
		expect(filed()).toEqual([rule]);
	});
});

describe("the drafts kept", () => {
	it("are counted by a list, which says how to read them", async () => {
		await asked({ rules: [RULE] }, shownLog(RULE));

		const listed = await asked({ list: true }, []);

		expect(listed.text).toContain("No rules filed yet.");
		expect(listed.text).toContain("1 draft is kept, not filed");
		expect(listed.text).toContain("`drafts`");
		expect(listed.text).not.toContain(RULE);
	});

	it("are said whole when asked for, as words nobody approved", async () => {
		await asked({ rules: [RULE] }, shownLog(RULE));

		const said = await asked({ drafts: true }, []);

		expect(said.text).toContain(RULE);
		expect(said.text).toContain("not filed");
		expect(said.text).toContain(SESSION);
	});

	it("say that none is kept where none is", async () => {
		expect((await asked({ drafts: true }, [])).text).toBe(
			"No drafts are kept.",
		);
	});
});
