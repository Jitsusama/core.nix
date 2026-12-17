/**
 * A quest says which realm it was made in, so what reads quests across
 * realms (Estuary's inlet) can let only the right ones cross, and an
 * unmarked quest never does. It says how that realm came too: the
 * word of the starter that chose it, or nothing where its maker only
 * took the realm its machine starts in.
 */

import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { realmChosenIn } from "../../../../lib/internal/carry/above-realm.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	parseQuestFrontMatter,
	serializeQuestFrontMatter,
} from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { presence } from "../../../support/worker-node.ts";
import { createEnvGuard } from "../_helpers.ts";

let tmpRoot: string;

function fakeCtx() {
	return {
		cwd: tmpRoot,
		sessionManager: { getSessionId: () => "sess-1" },
	} as unknown as Parameters<typeof handle>[2];
}

/** The front matter of a quest made by a session in `realm`, if any. */
async function madeIn(realm: string | undefined, parent?: string) {
	if (realm !== undefined) vi.stubEnv("MYCELIUM_REALM", realm);
	const questsRoot = join(tmpRoot, "quests");
	const result = await handle(
		createQuestState({ questsRoot }),
		fakePi(),
		fakeCtx(),
		parent === undefined
			? { action: "create", title: "Somewhere" }
			: { action: "create", title: "Below", kind: "subquest", parent },
	);
	if (!result.ok) throw new Error(result.guidance);
	const id = (result.details as { id: string }).id;
	const path = readdirSync(questsRoot, { recursive: true })
		.map(String)
		.find((one) => one.endsWith(join(id, "README.md")));
	if (path === undefined) throw new Error(`no README for ${id}`);
	const readme = readFileSync(join(questsRoot, path), "utf8");
	return {
		id,
		readme,
		frontMatter: parseQuestFrontMatter(readme)?.frontMatter,
	};
}

const envGuard = createEnvGuard();
let savedHome: string | undefined;
beforeEach(() => {
	envGuard.enter();
	vi.stubEnv("MYCELIUM_REALM", "");
	vi.stubEnv("PI_HOME_REALM", "");
	tmpRoot = mkdtempSync(join(tmpdir(), "realm-"));
	savedHome = process.env.HOME;
	process.env.HOME = tmpRoot;
});
afterEach(() => {
	vi.unstubAllEnvs();
	if (savedHome !== undefined) process.env.HOME = savedHome;
	else delete process.env.HOME;
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

describe("the realm a quest was made in", () => {
	it("is written as the session's realm when the quest is made", async () => {
		const { readme, frontMatter } = await madeIn("work");
		expect(
			[frontMatter?.realm, /^realm: work$/m.test(readme)],
			"the realm, read back and on disk",
		).toEqual(["work", true]);
	});

	it("is left out when the session names no realm", async () => {
		const { readme, frontMatter } = await madeIn(undefined);
		expect(
			[frontMatter?.realm, readme.includes("realm:")],
			"no realm at all",
		).toEqual([undefined, false]);
	});

	it("is left out when the realm named couldn't be a folder", async () => {
		const { frontMatter } = await madeIn("Work Stuff");
		expect(frontMatter?.realm, "an unnamed realm marks nothing").toBe(
			undefined,
		);
	});

	it("is its parent's for a subquest, when the parent has one", async () => {
		const marked = await madeIn("work");
		const below = await madeIn("home", marked.id);
		vi.stubEnv("MYCELIUM_REALM", "");
		const unmarked = await madeIn(undefined);
		const belowUnmarked = await madeIn("home", unmarked.id);
		expect(
			[below.frontMatter?.realm, belowUnmarked.frontMatter?.realm],
			"the parent's realm, else the session's",
		).toEqual(["work", "home"]);
	});

	it("survives a rewrite of the front matter", async () => {
		const { frontMatter } = await madeIn("work");
		if (frontMatter === undefined) throw new Error("no front matter");
		const again = parseQuestFrontMatter(
			`${serializeQuestFrontMatter(frontMatter)}\n# Somewhere\n`,
		);
		expect(again?.frontMatter.realm, "still work").toBe("work");
	});
});

describe("how the realm a quest was made in came", () => {
	beforeEach(() => {
		vi.stubEnv("XDG_STATE_HOME", join(tmpRoot, "state"));
	});

	/** Lay the presence of the session that makes quests, saying `more`. */
	async function present(more: object): Promise<void> {
		const presences = createPresences(
			join(stateDir("mesh-workflow"), "presence"),
		);
		presences.publish({ ...presence("sess-1"), ...more });
		await presences.settle();
	}

	it("is said as the starter's word, where one chose the realm of the session that made it", async () => {
		await present({ realmChosenBy: "launcher" });

		const { readme, frontMatter } = await madeIn("tern");

		expect(
			[frontMatter?.realm, /^realm-chosen-by: launcher$/m.test(readme)],
			"the realm, and the word on a line of its own",
		).toEqual(["tern", true]);
	});

	it("is read back as the road of a typed line reads it", async () => {
		await present({ realmChosenBy: "launcher" });

		const { readme } = await madeIn("tern");

		expect(realmChosenIn(readme)).toBe("launcher");
	});

	it("is left unsaid where the session only took the realm its machine starts in", async () => {
		await present({});

		const { readme, frontMatter } = await madeIn("tern");

		expect(
			[frontMatter?.realm, readme.includes("realm-chosen-by")],
			"the realm, and no word of how it came",
		).toEqual(["tern", false]);
	});

	it("is left unsaid where the session has no presence yet", async () => {
		const { readme } = await madeIn("tern");

		expect(realmChosenIn(readme)).toBeUndefined();
	});

	it("is its parent's for a subquest, with its parent's realm", async () => {
		await present({ realmChosenBy: "launcher" });
		const above = await madeIn("tern");
		await present({});

		const below = await madeIn("skiff", above.id);

		expect(
			[below.frontMatter?.realm, realmChosenIn(below.readme)],
			"the parent's realm, and how it came",
		).toEqual(["tern", "launcher"]);
	});

	it("is unsaid for a subquest of a parent whose realm was taken, made by a session that chose another", async () => {
		await present({});
		const above = await madeIn("tern");
		await present({ realmChosenBy: "launcher" });

		const below = await madeIn("skiff", above.id);

		expect(
			[below.frontMatter?.realm, realmChosenIn(below.readme)],
			"the parent's realm, which nobody chose",
		).toEqual(["tern", undefined]);
	});

	it("survives a rewrite of the front matter", async () => {
		await present({ realmChosenBy: "launcher" });
		const { frontMatter } = await madeIn("tern");
		if (frontMatter === undefined) throw new Error("no front matter");

		const again = `${serializeQuestFrontMatter(frontMatter)}\n# Somewhere\n`;

		expect(realmChosenIn(again)).toBe("launcher");
	});
});
