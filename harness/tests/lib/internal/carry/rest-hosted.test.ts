/**
 * What `pi-carry` leaves of a quest for a host on this machine: a
 * session a host's roster keeps that no pi runs, and, while a roster
 * can't be read, each session resting here, with the trees it holds;
 * and what it leaves where it can't see, a session whose pi is counted
 * in a pid namespace the carry wasn't asked from, as another cloud
 * room's is.
 */

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { UNSEEN_WHY } from "../../../../lib/internal/carry/rest.ts";
import { git } from "../../../support/git-fixture.ts";
import { commit, exec, folder, removeAll } from "./support/machines.ts";
import {
	carryResting as carry,
	QUEST,
	questHere,
	restingHome,
} from "./support/resting.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A home with clones of one origin at `~/src/<name>` for each name. */
const homeWith = (...names: string[]) => restingHome(made, ...names);

/** A session file for `id`, as pi keeps one. */
function sessionFile(id: string): string {
	const file = join(folder(made, "sessions"), `2026-11-07_${id}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id })}\n`);
	return file;
}

/** Work at `tree` that nothing else has. */
async function worked(tree: string): Promise<void> {
	await git(tree, "checkout", "-q", "-b", "work");
	await commit(tree, "work.txt", "its work\n");
}

/** The session `id` as the host `work-background` keeps it. */
const kept = (id: string) => ({ id, host: "work-background" });

/** Why a session that host keeps stays, and what ends it. */
const HOSTED =
	"a session the work-background host on this machine keeps that no pi runs can't be told to carry itself, and that host would take it up here again, a second writer on its log; ask the carry again once that host runs it. Starting the host is for whoever keeps this machine, never for a session in the middle of work, since it restarts every session that host runs: systemctl --user restart pi-host-work-background.service";

/** What a reading says where a roster couldn't be read. */
const DOUBT =
	"a host's roster here couldn't be read (/state/host-rosters/work-background.json), so whether a host keeps a session of this hypha can't be told until each is mended by hand or moved away, which has its host forget what it kept";

/** What a tree's line says of a session a doubt leaves it with. */
const doubted = (session: string) =>
	`session ${session} of this hypha holds it and wrote no done file, and a host's roster here couldn't be read; the failed line says what ends that`;

/** The why of the last line said, where it is the failed one. */
function failedWhy(said: readonly { kind: string; why?: string }[]): string {
	const last = said.at(-1);
	return last?.kind === "failed" ? (last.why ?? "") : "";
}

describe("carrying what a hypha's steered sessions left, beside a host", () => {
	it("leaves a session a host keeps, and the trees it holds, where they are", async () => {
		const { home, trees, into } = await homeWith("kept", "listed");
		await worked(trees.kept ?? "");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				hosted: [kept("s-hosted")],
				sessions: new Set(["s-hosted"]),
				held: [{ path: trees.kept ?? "", sessions: ["s-hosted"] }],
				trees: [trees.listed ?? "", trees.kept ?? ""],
			}),
		);

		expect(whole, "a hypha with a session left here is not whole").toBe(false);
		expect(said).toEqual([
			{
				kind: "tree",
				under: "s-hosted",
				path: trees.kept,
				did: "refused",
				why: "its session s-hosted stays here, kept by the work-background host; the failed line says what ends that",
			},
			{ kind: "tree", under: QUEST, path: trees.listed, did: "carried" },
			{ kind: "done", files: [join(into, `${QUEST}.done.json`)] },
			{
				kind: "failed",
				why: `one thing was refused, so the carry isn't whole: session s-hosted stays here: ${HOSTED}`,
			},
		]);
		expect(
			readHandover(join(into, `${QUEST}.done.json`))?.trees.map(
				(tree) => tree.path,
			),
		).toEqual(["~/src/listed"]);
		expect(
			existsSync(join(into, "s-hosted.done.json")),
			"no done file is written for a session that stays",
		).toBe(false);
	});

	it("says once the sessions one host keeps, and names each host", async () => {
		const { home, trees, into } = await homeWith("listed");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				hosted: [
					kept("s-one"),
					{ id: "s-other", host: "home-attended" },
					kept("s-two"),
				],
				trees: [trees.listed ?? ""],
			}),
		);

		expect(whole, "a hypha with a session left here is not whole").toBe(false);
		expect(said.map((line) => line.kind)).toEqual(["tree", "done", "failed"]);
		expect(failedWhy(said)).toBe(
			`2 things were refused, so the carry isn't whole: sessions s-one, s-two stay here: ${HOSTED}; session s-other stays here: ${HOSTED.replaceAll("work-background", "home-attended")}`,
		);
	});

	// A file of that name is all a fenced command needs to write, so only
	// a done file that reads as this session's of this quest excuses one.
	it("leaves a hosted session whose done file is a name and nothing more", async () => {
		const { home, trees, into } = await homeWith("kept");
		mkdirSync(into, { recursive: true });
		writeFileSync(join(into, "s-hosted.done.json"), "");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				hosted: [kept("s-hosted")],
				sessions: new Set(["s-hosted"]),
				held: [{ path: trees.kept ?? "", sessions: ["s-hosted"] }],
			}),
		);

		expect(whole, "a name alone excuses no session").toBe(false);
		expect(said.map((line) => [line.kind, "did" in line && line.did])).toEqual([
			["tree", "refused"],
			["done", false],
			["failed", false],
		]);
	});

	it("leaves a hosted session whose done file is another hypha's", async () => {
		const { home, trees, into } = await homeWith("kept");
		await carryAway({
			exec,
			into,
			home,
			quest: "another-quest",
			session: { id: "s-hosted", cwd: trees.kept ?? "" },
			trees: [],
		});

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				hosted: [kept("s-hosted")],
				sessions: new Set(["s-hosted"]),
			}),
		);

		expect(whole, "another hypha's done file excuses no session").toBe(false);
		expect(failedWhy(said)).toContain(`session s-hosted stays here: ${HOSTED}`);
	});

	// It is another quest's by now, so this quest's carry fails for it
	// only where it holds a tree that would otherwise go from under it.
	it("leaves a hosted session that moved on only where it holds a tree", async () => {
		const { home, trees, into } = await homeWith("kept", "listed");
		const moved = { ...kept("s-moved"), elsewhere: true as const };

		const without = await carry(
			home,
			into,
			questHere({ hosted: [moved], sessions: new Set(["s-moved"]) }),
		);
		const holding = await carry(
			home,
			into,
			questHere({
				hosted: [moved],
				sessions: new Set(["s-moved"]),
				held: [{ path: trees.kept ?? "", sessions: ["s-moved"] }],
				trees: [trees.listed ?? ""],
			}),
		);

		expect(without.whole, "one that holds nothing holds nothing back").toBe(
			true,
		);
		expect(holding.whole, "one that holds a tree keeps it").toBe(false);
		expect(failedWhy(holding.said)).toBe(
			`one thing was refused, so the carry isn't whole: session s-moved stays here: ${HOSTED}`,
		);
		expect(
			readHandover(join(into, `${QUEST}.done.json`))?.trees.map(
				(tree) => tree.path,
			),
		).toEqual(["~/src/listed"]);
	});

	// Carried without the tree it works in, it would start where nothing
	// of its work is, while that work moves on here under another.
	it("leaves a resting session that holds a tree with one that stays", async () => {
		const { home, trees, into } = await homeWith("shared", "own");
		const file = sessionFile("s-rest");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				hosted: [kept("s-hosted")],
				resting: [{ id: "s-rest", cwd: trees.shared ?? "", file }],
				sessions: new Set(["s-hosted", "s-rest"]),
				held: [
					{ path: trees.own ?? "", sessions: ["s-rest"] },
					{ path: trees.shared ?? "", sessions: ["s-hosted", "s-rest"] },
				],
			}),
		);

		expect(whole, "a hypha with a session left here is not whole").toBe(false);
		expect(said).toEqual([
			{
				kind: "tree",
				under: "s-hosted",
				path: trees.shared,
				did: "refused",
				why: "its session s-hosted stays here, kept by the work-background host; the failed line says what ends that",
			},
			{
				kind: "tree",
				under: "s-rest",
				path: trees.own,
				did: "refused",
				why: "its session s-rest stays here, since it holds a tree with a session that stays; the failed line says which",
			},
			{ kind: "done", files: [] },
			{
				kind: "failed",
				why: `2 things were refused, so the carry isn't whole: session s-hosted stays here: ${HOSTED}; session s-rest stays here: it holds ${trees.shared} with session s-hosted, which stays`,
			},
		]);
		expect(
			existsSync(join(into, "s-rest.done.json")),
			"no done file is written for a session that stays",
		).toBe(false);
	});

	it("carries no resting session while a roster can't be read, and leaves its trees", async () => {
		const { home, trees, into } = await homeWith("app", "listed");
		await worked(trees.app ?? "");
		const file = sessionFile("s-rest");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				resting: [{ id: "s-rest", cwd: trees.app ?? "", file }],
				sessions: new Set(["s-rest"]),
				held: [{ path: trees.app ?? "", sessions: ["s-rest"] }],
				trees: [trees.listed ?? ""],
				doubt: DOUBT,
			}),
		);

		expect(whole, "a hypha with a session left here is not whole").toBe(false);
		expect(said).toEqual([
			{
				kind: "tree",
				under: "s-rest",
				path: trees.app,
				did: "refused",
				why: doubted("s-rest"),
			},
			{ kind: "tree", under: QUEST, path: trees.listed, did: "carried" },
			{ kind: "done", files: [join(into, `${QUEST}.done.json`)] },
			{
				kind: "failed",
				why: `one thing was refused, so the carry isn't whole: session s-rest stays and one tree a session of this hypha holds stays here: ${DOUBT}`,
			},
		]);
		expect(
			existsSync(join(into, "s-rest.done.json")),
			"no done file is written for a session that stays",
		).toBe(false);
		expect(
			existsSync(join(into, "2026-11-07_s-rest.jsonl")),
			"its log isn't copied",
		).toBe(false);
	});

	it("says one doubt once, whatever it leaves", async () => {
		const { home, trees, into } = await homeWith("one", "two", "three");

		const { said } = await carry(
			home,
			into,
			questHere({
				resting: [
					{ id: "s-one", cwd: trees.one ?? "" },
					{ id: "s-two", cwd: trees.two ?? "" },
				],
				sessions: new Set(["s-one", "s-two", "s-quit"]),
				held: [
					{ path: trees.one ?? "", sessions: ["s-one"] },
					{ path: trees.two ?? "", sessions: ["s-two"] },
					{ path: trees.three ?? "", sessions: ["s-quit"] },
				],
				doubt: DOUBT,
			}),
		);

		expect(failedWhy(said)).toBe(
			`one thing was refused, so the carry isn't whole: sessions s-one, s-two stay and 3 trees sessions of this hypha hold stay here: ${DOUBT}`,
		);
	});

	// A roster that can't be read may keep any session, one whose record
	// says it closed among them, as a roster that reads names such a one.
	it("leaves the tree of a session that isn't resting while a roster can't be read", async () => {
		const { home, trees, into } = await homeWith("quit", "listed");

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				sessions: new Set(["s-quit"]),
				held: [{ path: trees.quit ?? "", sessions: ["s-quit"] }],
				trees: [trees.listed ?? "", trees.quit ?? ""],
				doubt: DOUBT,
			}),
		);

		expect(whole, "a tree left for a doubt leaves the carry not whole").toBe(
			false,
		);
		expect(said).toEqual([
			{
				kind: "tree",
				under: "s-quit",
				path: trees.quit,
				did: "refused",
				why: doubted("s-quit"),
			},
			{ kind: "tree", under: QUEST, path: trees.listed, did: "carried" },
			{ kind: "done", files: [join(into, `${QUEST}.done.json`)] },
			{
				kind: "failed",
				why: `one thing was refused, so the carry isn't whole: one tree a session of this hypha holds stays here: ${DOUBT}`,
			},
		]);
	});

	it("says a hosted session by its host and a resting one by the doubt, in one run", async () => {
		const { home, into } = await homeWith("app");

		const { said } = await carry(
			home,
			into,
			questHere({
				hosted: [kept("s-hosted")],
				resting: [{ id: "s-rest", cwd: home }],
				sessions: new Set(["s-hosted", "s-rest"]),
				doubt: DOUBT,
			}),
		);

		expect(failedWhy(said)).toBe(
			`2 things were refused, so the carry isn't whole: session s-hosted stays here: ${HOSTED}; session s-rest stays here: ${DOUBT}`,
		);
	});

	it("doubts no session whose done file is written already", async () => {
		const { home, trees, into } = await homeWith("app", "kept");
		const session = { id: "s-went", cwd: trees.app ?? "" };
		for (const [id, tree] of [
			["s-went", trees.app ?? ""],
			["s-hosted", trees.kept ?? ""],
		] as const) {
			await carryAway({
				exec,
				into,
				home,
				quest: QUEST,
				session: { id, cwd: tree },
				trees: [tree],
			});
		}

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				resting: [session],
				hosted: [kept("s-hosted")],
				sessions: new Set(["s-went", "s-hosted"]),
				held: [
					{ path: trees.app ?? "", sessions: ["s-went"] },
					{ path: trees.kept ?? "", sessions: ["s-hosted"] },
				],
				doubt: DOUBT,
			}),
		);

		expect(whole, "what went before isn't doubted").toBe(true);
		expect(said).toEqual([{ kind: "done", files: [] }]);
	});

	// One that carried itself is gone from here, so a tree the records
	// say it holds that its done file doesn't name goes with the quest.
	it("carries the late tree of a session that went, while a roster can't be read", async () => {
		const { home, trees, into } = await homeWith("app", "late");
		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-went", cwd: trees.app ?? "" },
			trees: [trees.app ?? ""],
		});

		const { whole, said } = await carry(
			home,
			into,
			questHere({
				sessions: new Set(["s-went"]),
				held: [{ path: trees.late ?? "", sessions: ["s-went"] }],
				doubt: DOUBT,
			}),
		);

		expect(whole, "a session that went is not doubted").toBe(true);
		expect(said).toEqual([
			{ kind: "tree", under: QUEST, path: trees.late, did: "carried" },
			{ kind: "done", files: [join(into, `${QUEST}.done.json`)] },
		]);
	});

	it("carries a hypha's own trees whole while a roster can't be read", async () => {
		const { home, trees, into } = await homeWith("listed");

		const { whole, said } = await carry(
			home,
			into,
			questHere({ trees: [trees.listed ?? ""], doubt: DOUBT }),
		);

		expect(whole, "a doubt with no session resting holds nothing").toBe(true);
		expect(said.at(-1)).toEqual({
			kind: "done",
			files: [join(into, `${QUEST}.done.json`)],
		});
	});
});

// 09ALWV, 18 December: from one cloud room a live pi in another read as
// gone, and its session would have been carried from under it.
describe("carrying what a hypha's steered sessions left, beside a pi it can't see", () => {
	const apart = (trees: Record<string, string>) =>
		questHere({
			unseen: ["s-unseen"],
			sessions: new Set(["s-unseen"]),
			held: [{ path: trees.apart ?? "", sessions: ["s-unseen"] }],
			trees: [trees.listed ?? "", trees.apart ?? ""],
		});

	it("leaves a session whose pi it can't see, and the trees it holds, where they are", async () => {
		const { home, trees, into } = await homeWith("apart", "listed");
		await worked(trees.apart ?? "");

		const { whole, said } = await carry(home, into, apart(trees));

		expect(whole, "a session it can't see keeps the carry open").toBe(false);
		expect(said.filter((line) => line.kind === "tree")).toEqual([
			{
				kind: "tree",
				under: "s-unseen",
				path: trees.apart,
				did: "refused",
				why: "its session s-unseen stays here, since whether its pi runs can't be told from the pid namespace asked from; the failed line says what ends that",
			},
			{ kind: "tree", under: QUEST, path: trees.listed, did: "carried" },
		]);
		expect(failedWhy(said)).toBe(
			`one thing was refused, so the carry isn't whole: session s-unseen stays here: ${UNSEEN_WHY}`,
		);
		expect(
			existsSync(join(into, "s-unseen.done.json")),
			"a session that may run is written no done file",
		).toBe(false);
	});

	it("leaves nothing of one whose own done file says it carried itself", async () => {
		const { home, trees, into } = await homeWith("apart", "listed");
		mkdirSync(into, { recursive: true });
		const went = { session: "s-unseen", quest: QUEST, cwd: "~", trees: [] };
		writeFileSync(join(into, "s-unseen.done.json"), JSON.stringify(went));

		const { whole, said } = await carry(home, into, apart(trees));

		expect(whole, "a session that went holds nothing back").toBe(true);
		expect(failedWhy(said), "nothing is refused").toBe("");
	});
});
