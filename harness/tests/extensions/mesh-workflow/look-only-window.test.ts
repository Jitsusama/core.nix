/**
 * A look that asks nothing back and would open only a session's
 * window is refused as it is laid: a terminal on every machine, and on
 * a worker machine whatever the person's launcher can't open where
 * they read it. Joel met four such rows in an hour on 16 December
 * 2026, each leading to a session with nothing to read or answer.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import type { Keeping } from "../../../extensions/mesh-workflow/look-copy.ts";
import { carriedBy } from "../../../extensions/mesh-workflow/tools/look-carried.ts";
import {
	offersNoChoice,
	onlyWindowRefusal,
} from "../../../extensions/mesh-workflow/tools/look-only-window.ts";
import { sessionWants } from "../../../lib/internal/session/wants.ts";
import { looksIn, type Pointing } from "../../../lib/mesh/looks/looks.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { fixture, onQuest, session, startSession } from "./support/mesh.ts";

/** The fixture's quest, whose harness log a refusal is kept in. */
const QUEST = "QEST-20261021-7M6JKG";

/** A look to read: it offers no choice and takes no words. */
const shows = {
	title: "The status bar at narrow widths",
	happened: "Your status bar keeps the model and the cost at 76 columns.",
	matters: "It showed only the folder there.",
	act: "Just See",
};

/** The same look asking for a pick. */
const asks = {
	...shows,
	act: "Pick One",
	choices: ["Keep It", "Roll It Back"],
	follows: ["It stays as it is.", "I put the old bar back."],
};

/** What show_person answers a terminal that asks nothing back. */
const TERMINAL =
	"⊘ Nothing was added. A look that asks nothing back can't open a session's window. Call show_person with `kind` and `target` set to what you report (a page, a change, a file) and `happened` to what changed for them, or say it in your reply and lay no look.";

/** What it answers a look only this machine opens, for `why`. */
const onlyHere = (why: string) =>
	`⊘ Nothing was added. A look that asks nothing back must open on the person's machine; this one can't: ${why}. Call show_person again with \`kind\` and \`target\` set to what opens there (an https page or change, a place of their launcher by its mycelium: link, a file whose words go with it), or say it in your reply to them and lay no look.`;

const NO_DIFF = "their launcher opens no diff";
const NOT_WEB =
	"their launcher opens only an https address, a page of its own sites or a place of its own";

/**
 * A session that keeps looks, on the fixture's quest unless told not,
 * and its show_person: on a worker machine where `worker`, whose looks
 * cross as wants, else where a launcher reads the list.
 */
async function showing(worker: boolean, quest = true) {
	if (quest) onQuest();
	fixture.paths = { ...fixture.paths, looks: join(fixture.root, "looks") };
	const { tools, fire } = await startSession();
	// Named once the session stands: its peer reaches no node by it, and
	// only a look's crossing reads the name, as each look is said.
	if (worker) vi.stubEnv(WORKER_SOCKET_VARIABLE, "/run/mycelium/worker.sock");
	const ctx = {
		cwd: fixture.root,
		sessionManager: { getBranch: () => [], getSessionId: () => session },
	};
	const show = async (params: Record<string, unknown>) => {
		const said = await tools
			.get("show_person")
			?.execute("call-s", params, undefined, undefined, ctx);
		return said?.content[0]?.text ?? "";
	};
	const kept = () => looksIn(join(fixture.root, "looks"));
	return Object.assign(show, { kept, runEnds: () => fire("agent_end") });
}

describe("what show_person says of itself", () => {
	it("teaches no terminal look but one with choices, and says what a read is refused for", async () => {
		const { tools } = await startSession();
		const tool = tools.get("show_person") as
			| {
					description: string;
					promptSnippet?: string;
					parameters?: {
						properties?: Record<string, { description?: string }>;
					};
			  }
			| undefined;

		expect(tool?.promptSnippet).not.toContain("terminal");
		expect(tool?.description).not.toContain("session's terminal");
		expect(tool?.description).toContain(
			"A read is refused where all it would open is a session's window",
		);
		expect(tool?.description).toContain(
			"or say it in your reply to them and lay no look.",
		);
		expect(tool?.parameters?.properties?.kind?.description).toContain(
			"terminal (a session's window, taken only with choices",
		);
	});
});

/** A file under the test's folder holding `content`. */
function made(name: string, content: string | Uint8Array): string {
	const at = join(fixture.root, name);
	writeFileSync(at, content);
	return at;
}

describe("a terminal look that asks nothing back", () => {
	it.each([
		["a machine whose launcher reads the list", false],
		["a worker machine", true],
	])("is refused on %s, and nothing is kept", async (_where, worker) => {
		const show = await showing(worker);
		try {
			const own = await show({ ...shows, kind: "terminal", target: "7M6JKG" });
			const other = await show({ ...shows, kind: "terminal", target: session });

			expect(own).toBe(TERMINAL);
			expect(other).toBe(TERMINAL);
			expect(show.kept(), "no look was kept").toEqual([]);
			expect(
				sessionWants().stands?.("approval") ?? false,
				"and none was raised as a want",
			).toBe(false);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it("names both roads, another look or its reply, in at most 240 characters", () => {
		const refusal = TERMINAL.replace("⊘ Nothing was added. ", "");

		expect(refusal.length).toBeLessThanOrEqual(240);
		expect(refusal).toContain("Call show_person with");
		expect(refusal).toContain("or say it in your reply");
		expect(refusal).toBe(
			onlyWindowRefusal(
				{ ...pointing("terminal", session), choices: [] },
				false,
				QUEST,
				() => undefined,
			),
		);
	});

	it.each([
		["a machine whose launcher reads the list", false],
		["a worker machine", true],
	])(
		"is kept with choices on %s, which is how a session asks",
		async (_where, worker) => {
			const show = await showing(worker);
			try {
				const said = await show({
					...asks,
					kind: "terminal",
					target: "7M6JKG",
				});

				expect(said).toContain("What they pick comes back as a message.");
				expect(show.kept().map((look) => look.kind)).toEqual(["terminal"]);
			} finally {
				vi.unstubAllEnvs();
			}
		},
	);

	it("is still taken back", async () => {
		const show = await showing(false);
		await show({ ...asks, kind: "terminal", target: "7M6JKG" });

		const back = await show({
			kind: "terminal",
			target: "7M6JKG",
			withdraw: true,
		});

		expect(back).toContain("Taken back");
	});

	it("leaves its rule in the hypha's harness log, with no word of the look", async () => {
		const show = await showing(false);

		await show({ ...shows, kind: "terminal", target: "7M6JKG" });
		show.runEnds();

		const log = readFileSync(
			join(fixture.paths.quests, QUEST, "harness.log"),
			"utf8",
		);
		expect(log).toContain(
			"show_person refused: A look that asks nothing back can't open a session's window\n",
		);
		expect(log).not.toContain("status bar");
	});
});

describe("a look that asks nothing back, laid on a worker machine", () => {
	it.each([
		["a diff by its path", "diff", "/work/change.diff", NO_DIFF],
		["a diff by its address", "diff", "https://example.com/c.diff", NO_DIFF],
		["a page not https", "page", "http://example.com/tour", NOT_WEB],
		["a change not https", "pr", "http://example.com/o/r/pull/7", NOT_WEB],
	])(
		"is refused for %s, which only this machine opens",
		async (_what, kind, target, why) => {
			const show = await showing(true);
			try {
				expect(await show({ ...shows, kind, target })).toBe(onlyHere(why));
				expect(show.kept(), "no look was kept").toEqual([]);
			} finally {
				vi.unstubAllEnvs();
			}
		},
	);

	// A place crosses only as target.ts says one is written: the bare
	// link of a place the launcher shows. Any other link of that scheme
	// is refused for its target, as on every machine, and never crosses.
	it.each([
		["has the launcher do a thing", "mycelium:cell/TIDE01/go"],
		["says more after the place", "mycelium:footprint?from=page"],
		["names no place it shows", "mycelium:spend"],
	])("is refused for a launcher's link that %s", async (_what, target) => {
		const show = await showing(true);
		try {
			const said = await show({ ...shows, kind: "page", target });

			expect(said).toContain(
				"A mycelium: link opens as a page only where it names a place the launcher opens:",
			);
			expect(show.kept(), "no look was kept").toEqual([]);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it.each([
		["a page", "page", "https://example.com/tour"],
		["a change", "pr", "https://example.com/o/r/pull/7"],
		[
			"a page of the reader's own sites",
			"page",
			"http://sites.localhost:8484/disk/",
		],
		["a place of their launcher", "page", "mycelium:footprint"],
		["a cell's page in their launcher", "page", "mycelium:cell/TIDE01/page"],
	])("is kept for %s", async (_what, kind, target) => {
		const show = await showing(true);
		try {
			const said = await show({ ...shows, kind, target });

			expect(said).not.toContain("Nothing was added");
			expect(show.kept().map((look) => look.target)).toEqual([target]);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it("is refused for a file none of whose words go with it, and keeps no copy", async () => {
		const show = await showing(true);
		const gone = join(fixture.root, "no-such.md");
		const blob = made("blob.bin", new Uint8Array([1, 0, 2, 0, 3]));
		try {
			expect(await show({ ...shows, kind: "file", target: gone })).toBe(
				onlyHere(
					"none of its words go with it, since no file is there that can be read",
				),
			);
			expect(await show({ ...shows, kind: "file", target: blob })).toBe(
				onlyHere("none of its words go with it, since the file is not text"),
			);
			expect(show.kept(), "no look was kept").toEqual([]);
			expect(
				existsSync(join(fixture.paths.quests, QUEST, "attachments")),
				"and nothing was written to its hypha's record",
			).toBe(false);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it("is kept for a file whose words go with it", async () => {
		// On no quest, so no copy is kept and no node is asked to share one.
		const show = await showing(true, false);
		const plan = made("plan.md", "# The plan\n\nTwo lines.\n");
		try {
			const said = await show({ ...shows, kind: "file", target: plan });

			expect(said).toContain("Its words go with it whole");
			expect(show.kept().map((look) => look.target)).toEqual([plan]);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it.each([
		["a diff by its path", "diff", "/work/change.diff"],
		["a page not https", "page", "http://example.com/tour"],
		["a file that is not there", "file", "/work/no-such.md"],
	])(
		"is kept with choices for %s, since its row is answered in place",
		async (_what, kind, target) => {
			const show = await showing(true, false);
			try {
				const said = await show({ ...asks, kind, target });

				expect(said).toContain("What they pick comes back as a message.");
				expect(show.kept().map((look) => look.target)).toEqual([target]);
			} finally {
				vi.unstubAllEnvs();
			}
		},
	);
});

describe("a look that asks nothing back, laid where a launcher reads the list", () => {
	it.each([
		["a diff by its path", "diff", "/work/change.diff"],
		["a diff by its address", "diff", "https://example.com/c.diff"],
		["a page not https", "page", "http://example.com/tour"],
		["a file that is not there", "file", "/work/no-such.md"],
		["a page", "page", "https://example.com/tour"],
		["a change", "pr", "https://example.com/o/r/pull/7"],
	])(
		"is kept for %s, which that machine opens itself",
		async (_what, kind, target) => {
			const show = await showing(false);

			const said = await show({ ...shows, kind, target });

			expect(said).toContain("On the person's look list");
			expect(show.kept().map((look) => look.target)).toEqual([target]);
		},
	);
});

/** A pointing of `kind` at `target` that asks nothing back. */
function pointing(kind: Pointing["kind"], target: string): Pointing {
	return { kind, target, why: "", ask: "", ...shows };
}

describe("a picture laid on a worker machine, asking nothing back", () => {
	/** A folder of quests holding the fixture's, and how a session on it keeps a copy. */
	function keeping(over: Partial<Keeping> = {}): Keeping {
		const root = join(fixture.root, "quests");
		mkdirSync(join(root, QUEST), { recursive: true });
		return {
			root,
			quest: QUEST,
			mayCopy: () => true,
			mayWrite: () => true,
			...over,
		};
	}

	/** Why a look at `target` is refused for a session that keeps by `how`. */
	function refusalOf(target: string, how: Keeping): string | undefined {
		const look = { kind: "file" as const, target };
		return onlyWindowRefusal(
			pointing("file", target),
			true,
			how.quest,
			(kept) => carriedBy(look, () => true, kept ? how : undefined),
		);
	}

	it("is taken where its whole file is kept in its session's own hypha", () => {
		const shot = made("shot.png", new Uint8Array([137, 80, 78, 71, 0, 1]));
		const how = keeping();

		expect(refusalOf(shot, how)).toBeUndefined();
		expect(
			existsSync(join(how.root, QUEST, "attachments", "looks")),
			"its copy is kept, as the look then needs it",
		).toBe(true);
	});

	it("is refused where no record keeps it, saying why", () => {
		const shot = made("shot.png", new Uint8Array([137, 80, 78, 71, 0, 1]));

		expect(refusalOf(shot, keeping({ quest: undefined }))).toBe(
			onlyHere(
				"it is a picture no hypha's record keeps, since this session is on no hypha whose record could keep it",
			).replace("⊘ Nothing was added. ", ""),
		);
	});

	it("is refused where another hypha's record keeps it", () => {
		const how = keeping();
		const other = join(how.root, "QEST-20261021-5GV2AH", "attachments");
		mkdirSync(other, { recursive: true });
		writeFileSync(join(other, "shot.png"), new Uint8Array([137, 80, 0, 1]));

		expect(refusalOf(join(other, "shot.png"), how)).toBe(
			onlyHere(
				"it is a picture kept in another hypha's record than this session's own",
			).replace("⊘ Nothing was added. ", ""),
		);
	});

	it("keeps no copy of a file that is no picture, which opens nowhere else", () => {
		const blob = made("blob.bin", new Uint8Array([1, 0, 2, 0, 3]));
		const how = keeping();

		expect(refusalOf(blob, how)).toContain("the file is not text");
		expect(
			existsSync(join(how.root, QUEST, "attachments")),
			"and no copy of it was kept",
		).toBe(false);
	});
});

/** What a session is told of choices that give nothing to choose. */
const NO_CHOICE =
	"This one's choices gave the person nothing to choose (one alone, or all with the same `follows`), so it asks nothing back. Where one press would grant something, ask with the no beside it: two choices that lead to different things, each with its own `follows`.";

/** A look whose one press only says it was read. */
const acknowledges = {
	...shows,
	act: "Got It",
	choices: ["Got It"],
	follows: ["Nothing changes."],
};

describe("a look whose choices give the person nothing to choose", () => {
	it.each([
		["one choice alone", acknowledges],
		[
			"choices that all lead to one thing",
			{ ...asks, follows: ["Nothing changes.", "nothing changes. "] },
		],
	])(
		"is refused at a session's window for %s, as one with no choices is",
		async (_what, look) => {
			const show = await showing(false);

			const said = await show({ ...look, kind: "terminal", target: "7M6JKG" });

			expect(said).toBe(`${TERMINAL} ${NO_CHOICE}`);
			expect(show.kept(), "no look was kept").toEqual([]);
		},
	);

	it("tells a session whose one press would grant something to put the no beside it", async () => {
		const show = await showing(false);

		const said = await show({
			...shows,
			act: "Grant It",
			choices: ["Grant Access"],
			follows: ["I open the build's door for a day."],
			kind: "terminal",
			target: "7M6JKG",
		});

		expect(said).toContain(
			"Where one press would grant something, ask with the no beside it: two choices that lead to different things, each with its own `follows`.",
		);
	});

	it("goes as a look to read where it opens something, and says so", async () => {
		const show = await showing(false);

		const said = await show({
			...acknowledges,
			kind: "page",
			target: "https://example.com/tour",
		});

		expect(said).toContain(
			`${NO_CHOICE} It went as a look to read, and no pick comes back.`,
		);
		expect(said).not.toContain("What they pick comes back as a message.");
		expect(show.kept().map((look) => look.choices)).toEqual([undefined]);
	});

	it("is refused from a worker machine where a read would open nothing there", async () => {
		const show = await showing(true);
		try {
			const said = await show({
				...acknowledges,
				kind: "diff",
				target: "https://example.com/c.diff",
			});

			expect(said).toBe(`${onlyHere(NO_DIFF)} ${NO_CHOICE}`);
		} finally {
			vi.unstubAllEnvs();
		}
	});

	it.each([
		["names no choices", {}, false],
		["names one choice", { choices: ["Got It"] }, true],
		[
			"names two that lead to different things",
			{ choices: ["Keep It", "Drop It"], follows: ["It stays.", "It goes."] },
			false,
		],
		[
			"names two that lead to one thing",
			{ choices: ["Keep It", "Fine"], follows: ["It stays.", "It stays."] },
			true,
		],
		[
			"takes his own words beside one choice",
			{ choices: ["Got It"], words: true },
			false,
		],
	])("reads a look that %s", (_what, said, hollow) => {
		expect(
			offersNoChoice({
				...pointing("page", "https://example.com/tour"),
				...said,
			}),
			"whether it offers no choice",
		).toBe(hollow);
	});
});
