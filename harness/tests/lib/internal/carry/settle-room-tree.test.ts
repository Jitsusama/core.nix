/**
 * Letting go, at a settle, of a tree the harness cut for a hypha on a
 * room, through real git: by git it is a checkout of its own, as one a
 * person made is, so it goes only where three signs say whose it is,
 * and then only as a worktree does.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	heldUnderOtherNames,
	repositoryIn,
	worktreesBeside,
} from "../../../../lib/internal/carry/settle-room-tree.ts";
import { git } from "../../../support/git-fixture.ts";
import { cloneAt, commit, removeAll } from "./support/machines.ts";
import {
	carriedAway,
	recordedIn,
	roomTree,
	settledSaid,
	stateOf,
} from "./support/settling.ts";

/** Whether this runs as root, whom no folder's mode stops. */
const ROOT = process.getuid?.() === 0;

const HYPHA = "QEST-20261116-SETTLE";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A room with one tree cut for {@link HYPHA}, marked as `mark` says. */
const roomWithTree = (mark?: string | null) => roomTree(made, HYPHA, mark);

/** Carries `tree` for the hypha's one session, then settles on the room. */
async function settledOnRoom(
	at: { home: string; trees: string; from: string },
	tree: string,
	before: () => Promise<unknown> = async () => {},
) {
	await carriedAway(at, HYPHA, [tree]);
	await before();
	return settledSaid(at, { room: { trees: at.trees } });
}

it("lets go of a room's tree cut for the carried hypha, its folder with it, though git calls it a checkout of its own", async () => {
	const at = await roomWithTree();
	await commit(at.tree, "work.txt", "pushed nowhere, carried in a bundle\n");
	writeFileSync(join(at.tree, "README.md"), "changed, carried in a patch\n");

	const { whole, lines, forgot } = await settledOnRoom(at, at.tree);

	expect(lines).toEqual([
		{ kind: "tree", path: at.tree, did: "let go" },
		{ kind: "settled", session: "s-1", let: 1 },
	]);
	expect(whole, "it settled").toBe(true);
	expect(forgot, "its broker record is dropped").toEqual([at.tree]);
	expect(existsSync(at.top), "the tree's folder is gone").toBe(false);
	expect(existsSync(at.trees), "the room's trees stand").toBe(true);
	expect(recordedIn(stateOf(at)), "written down as it went").toEqual([
		{ path: at.tree, did: "going" },
		{ path: at.tree, did: "let go" },
	]);
});

it("lets go of each of two trees cut for the hypha, though neither's repository holds the other's commit", async () => {
	const at = await roomWithTree();
	const second = await cloneAt(at.origin, join(at.trees, "w-second", "src"));
	writeFileSync(join(at.trees, "w-second", ".quest"), `${HYPHA}\n`);
	await commit(at.tree, "one.txt", "carried in a bundle\n");
	await commit(second, "two.txt", "carried in another\n");
	await carriedAway(at, HYPHA, [at.tree, second]);

	const { lines } = await settledSaid(at, { room: { trees: at.trees } });

	expect(lines).toEqual([
		{ kind: "tree", path: at.tree, did: "let go" },
		{ kind: "tree", path: second, did: "let go" },
		{ kind: "settled", session: "s-1", let: 2 },
	]);
});

it("leaves a room's tree whose going can't be written down first, and says the settle isn't whole", async () => {
	const at = await roomWithTree();
	await carriedAway(at, HYPHA, [at.tree]);
	writeFileSync(
		join(at.home, "full"),
		"a file where the record's folder would be\n",
	);

	const { whole, lines } = await settledSaid(at, {
		room: { trees: at.trees },
		temp: { roots: [], state: join(at.home, "full", "carry-settle") },
	});

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "kept",
		why: "It couldn't be written down in this machine's record before it goes, so it stays.",
	});
	expect(whole, "asked again").toBe(false);
	expect(existsSync(join(at.tree, ".git")), "the tree stands").toBe(true);
});

it("judges a room's tree once more as it goes, and leaves one a session of its hypha has taken up since", async () => {
	const at = await roomWithTree();
	await carriedAway(at, HYPHA, [at.tree]);
	const why = "Session s-2 of its hypha runs on this machine, or may.";
	let asked = 0;

	const { whole, lines } = await settledSaid(at, {
		room: { trees: at.trees },
		seated: () => {
			asked += 1;
			return asked > 1 ? why : undefined;
		},
	});

	expect(lines[0]).toEqual({ kind: "tree", path: at.tree, did: "kept", why });
	expect(whole, "asked again").toBe(false);
	expect(existsSync(join(at.tree, ".git")), "the tree stands").toBe(true);
});

it("leaves for a later settle a room's tree that is gone by the time it would go", async () => {
	const at = await roomWithTree();
	const second = await cloneAt(at.origin, join(at.trees, "w-second", "src"));
	writeFileSync(join(at.trees, "w-second", ".quest"), `${HYPHA}\n`);
	await carriedAway(at, HYPHA, [at.tree, second]);
	const elsewhere = join(at.home, "taken");
	let asked = 0;

	// Taken from its place while the second tree is judged, after its
	// own judging found it whole.
	const { whole, lines } = await settledSaid(at, {
		room: { trees: at.trees },
		seated: () => {
			asked += 1;
			if (asked === 2) renameSync(at.tree, elsewhere);
			return undefined;
		},
	});

	expect(lines.slice(0, 2)).toEqual([
		{
			kind: "tree",
			path: at.tree,
			did: "kept",
			why: "It is no longer as it was when this settle judged it, so a settle after this one judges it anew.",
		},
		{ kind: "tree", path: second, did: "let go" },
	]);
	expect(whole, "asked again").toBe(false);
	expect(existsSync(join(elsewhere, ".git")), "what took its place").toBe(true);
});

it("leaves what else lies in the tree's folder, and the folder with it", async () => {
	const at = await roomWithTree();
	writeFileSync(join(at.top, "notes.txt"), "beside the checkout\n");

	await settledOnRoom(at, at.tree);

	expect(existsSync(at.tree), "the checkout is gone").toBe(false);
	expect(
		existsSync(join(at.top, "notes.txt")),
		"what lay beside it stands",
	).toBe(true);
});

it("keeps a room's tree holding a commit the carry lacks, as a worktree is kept", async () => {
	const at = await roomWithTree();

	const { whole, lines } = await settledOnRoom(at, at.tree, () =>
		commit(at.tree, "later.txt", "after the carry\n"),
	);

	expect(lines[0]).toMatchObject({ kind: "tree", path: at.tree, did: "kept" });
	expect(whole, "nothing settled").toBe(false);
	expect(existsSync(at.tree), "the tree stands").toBe(true);
});

it("leaves a room's tree whose repository holds a commit under another name that no remote has", async () => {
	const at = await roomWithTree();
	await git(at.tree, "checkout", "-q", "-b", "aside");
	await commit(at.tree, "aside.txt", "never pushed, never carried\n");
	await git(at.tree, "checkout", "-q", "main");

	const { whole, lines } = await settledOnRoom(at, at.tree);

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why: "Its repository holds 1 commit under other names than the branch carried that no remote's branch there has and the carry didn't take.",
	});
	expect(whole, "it holds no other tree back").toBe(true);
	expect(existsSync(at.tree), "the tree stands").toBe(true);
});

it("says how many commits its other names hold, and takes nothing but a number for none", async () => {
	const unsaid =
		"git couldn't say what its repository holds under its other names.";
	expect(await heldUnderOtherNames(async () => "3", "abc")).toBe(
		"Its repository holds 3 commits under other names than the branch carried that no remote's branch there has and the carry didn't take.",
	);
	expect(await heldUnderOtherNames(async () => undefined, "abc")).toBe(unsaid);
	expect(await heldUnderOtherNames(async () => "", "abc")).toBe(unsaid);
	expect(await heldUnderOtherNames(async () => "0", "abc")).toBeUndefined();
});

it("leaves a room's tree whose repository has a worktree of its own beside it, saying so", async () => {
	const at = await roomWithTree();
	const beside = join(at.home, "beside");
	await git(at.tree, "worktree", "add", "-q", "-b", "beside", beside);

	const { whole, lines } = await settledOnRoom(at, at.tree);

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why: "Its repository has 1 worktree of its own beside it, which would be left without it, so it stays.",
	});
	expect(whole, "it holds no other tree back").toBe(true);
	expect(existsSync(join(beside, ".git")), "the worktree stands").toBe(true);
	expect(await worktreesBeside(async () => undefined)).toBe(
		"git couldn't list its repository's worktrees.",
	);
	const four = ["a", "b", "c", "d"].map((at) => `worktree /${at}\nHEAD 0`);
	expect(await worktreesBeside(async () => four.join("\n\n"))).toBe(
		"Its repository has 3 worktrees of their own beside it, which would be left without it, so it stays.",
	);
});

it("leaves a room's tree in which a repository of its own lies: two folders deep, one deep, or kept for a submodule", async () => {
	const at = await roomWithTree();
	const inner = join(at.tree, "labs", "clone");
	mkdirSync(join(inner, ".git"), { recursive: true });
	const lies = (where: string) =>
		`A repository of its own lies in it at ${where}, which the carry didn't take.`;

	const { whole, lines } = await settledOnRoom(at, at.tree);

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why: lies(inner),
	});
	expect(whole, "it holds no other tree back").toBe(true);
	expect(existsSync(inner), "it stands").toBe(true);
	renameSync(join(at.tree, "labs"), join(at.home, "labs-moved-out"));
	mkdirSync(join(at.tree, "alone", ".git"), { recursive: true });
	expect(repositoryIn(at.tree), "one deep").toBe(lies(join(at.tree, "alone")));
	mkdirSync(join(at.tree, ".git", "modules", "lib"), { recursive: true });
	expect(repositoryIn(at.tree), "a submodule's").toBe(
		lies(join(at.tree, ".git", "modules")),
	);
});

it("leaves a room's tree while another session of its hypha may run on the machine", async () => {
	const at = await roomWithTree();
	const why = "Session s-2 of its hypha runs on this machine, or may.";
	await carriedAway(at, HYPHA, [at.tree]);

	const { whole, lines } = await settledSaid(at, {
		room: { trees: at.trees },
		seated: (hypha, but) =>
			hypha === HYPHA && but === "s-1" ? why : undefined,
	});

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why,
	});
	expect(whole, "it holds no other tree back").toBe(true);
	expect(existsSync(at.tree), "the tree stands").toBe(true);
});

it("leaves a room's tree whose done file names another hypha than the one its scratch is of, though the mark names that one too", async () => {
	const other = "QEST-20261116-OTHER";
	const at = await roomTree(made, HYPHA, `${other.toLowerCase()}\n`);
	await carriedAway(at, HYPHA, [at.tree]);
	const file = doneFileOf(at.from, "s-1");
	const done = { ...JSON.parse(readFileSync(file, "utf8")), quest: other };
	writeFileSync(file, JSON.stringify(done));

	const { lines } = await settledSaid(at, { room: { trees: at.trees } });

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why: `It is a checkout of its own, and its done file names another hypha than ${HYPHA}, in whose scratch that file lies, so it stays.`,
	});
	expect(existsSync(at.tree), "the checkout stays").toBe(true);
});

it("takes at a later settle what a removal cut short left of the tree", async () => {
	const at = await roomWithTree();
	await carriedAway(at, HYPHA, [at.tree]);
	renameSync(at.tree, join(at.top, ".let-go"));

	const { whole, lines, forgot } = await settledSaid(at, {
		room: { trees: at.trees },
	});

	expect(lines).toEqual([
		{ kind: "tree", path: at.tree, did: "let go" },
		{ kind: "settled", session: "s-1", let: 1 },
	]);
	expect(whole, "it settled").toBe(true);
	expect(forgot, "its broker record is dropped").toEqual([at.tree]);
	expect(existsSync(at.top), "what was left is gone, its folder too").toBe(
		false,
	);
	expect(recordedIn(stateOf(at)), "written down as it went").toEqual([
		{ path: at.tree, did: "going" },
		{ path: at.tree, did: "let go" },
	]);
});

it("takes nothing left under that name in a folder that is no longer the hypha's, or where the machine is no room", async () => {
	const at = await roomWithTree();
	await carriedAway(at, HYPHA, [at.tree]);
	const left = join(at.top, ".let-go");
	renameSync(at.tree, left);
	const gone = [
		{ kind: "tree", path: at.tree, did: "gone" },
		{ kind: "settled", session: "s-1", let: 0 },
	];

	const offRoom = await settledSaid(at);
	writeFileSync(join(at.top, ".quest"), "qest-20261116-another\n");
	const another = await settledSaid(at, { room: { trees: at.trees } });

	expect(offRoom.lines).toEqual(gone);
	expect(another.lines).toEqual(gone);
	expect(existsSync(join(left, ".git")), "it stands").toBe(true);
});

it.skipIf(ROOT)(
	"says a room's tree that won't go whole as kept at each settle, and takes what is left once it will",
	async () => {
		const at = await roomWithTree();
		mkdirSync(join(at.tree, "sealed"));
		await commit(at.tree, "sealed/kept.txt", "carried in a bundle\n");
		await carriedAway(at, HYPHA, [at.tree]);
		chmodSync(join(at.tree, "sealed"), 0o555);
		const left = join(at.top, ".let-go");
		const room = { room: { trees: at.trees } };

		const first = await settledSaid(at, room);
		const second = await settledSaid(at, room);
		chmodSync(join(left, "sealed"), 0o755);
		const third = await settledSaid(at, room);

		for (const { whole, lines } of [first, second]) {
			expect(lines).toEqual([
				{
					kind: "tree",
					path: at.tree,
					did: "kept",
					why: expect.stringMatching(
						/^It wouldn't go whole \(.+\); what is left of it lies at .+\.let-go, and a settle after this one takes it\.$/s,
					),
				},
				{
					kind: "failed",
					why: "Some of session s-1's trees wouldn't go whole; run `pi-carry settle` again once what their lines say no longer holds.",
				},
			]);
			expect(whole, "asked again").toBe(false);
		}
		expect(first.forgot, "its broker record is kept").toEqual([]);
		expect(third.lines).toEqual([
			{ kind: "tree", path: at.tree, did: "let go" },
			{ kind: "settled", session: "s-1", let: 1 },
		]);
		expect(third.forgot, "dropped once it is gone").toEqual([at.tree]);
		expect(existsSync(at.top), "its folder is gone").toBe(false);
		expect(recordedIn(stateOf(at)).map((line) => line.did)).toEqual([
			"going",
			"kept",
			"going",
			"kept",
			"going",
			"let go",
		]);
	},
);

it("leaves a marked folder's checkout that is not its `src`, saying so", async () => {
	const at = await roomWithTree();
	const tree = await cloneAt(at.origin, join(at.top, "other"));

	const { lines } = await settledOnRoom(at, tree);

	expect(lines[0]).toMatchObject({
		did: "stays",
		why: expect.stringContaining("does not lie directly in this room's"),
	});
	expect(existsSync(tree), "the checkout stays").toBe(true);
});

it("leaves a checkout on a room whose folder carries no mark, saying so", async () => {
	const at = await roomWithTree(null);

	const { whole, lines } = await settledOnRoom(at, at.tree);

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why: "It is a checkout of its own whose folder carries no mark of a hypha that cut it, so it stays as one a person made.",
	});
	expect(whole, "a checkout staying doesn't stop it settling").toBe(true);
	expect(existsSync(at.tree), "the checkout stays").toBe(true);
});

it("leaves a room's tree whose mark names another hypha, saying so", async () => {
	const at = await roomWithTree("qest-20261116-another\n");

	const { lines } = await settledOnRoom(at, at.tree);

	expect(lines[0]).toEqual({
		kind: "tree",
		path: at.tree,
		did: "stays",
		why: `It is a checkout of its own whose folder's mark names another hypha than ${HYPHA}, the one this session was carried for, so it stays.`,
	});
	expect(existsSync(at.tree), "the checkout stays").toBe(true);
});

it("leaves a room's tree whose mark is a link, as one that carries none", async () => {
	const at = await roomWithTree(null);
	writeFileSync(join(at.trees, "elsewhere"), "qest-20261116-settle\n");
	symlinkSync(join(at.trees, "elsewhere"), join(at.top, ".quest"));

	const { lines } = await settledOnRoom(at, at.tree);

	expect(lines[0]).toMatchObject({
		did: "stays",
		why: expect.stringContaining("carries no mark of a hypha that cut it"),
	});
	expect(existsSync(at.tree), "the checkout stays").toBe(true);
});

it("leaves a checkout that lies deeper than a tree's folder in the room's trees, saying so", async () => {
	const at = await roomWithTree();
	mkdirSync(join(at.top, "labs"));
	const tree = await cloneAt(at.origin, join(at.top, "labs", "src"));

	const { lines } = await settledOnRoom(at, tree);

	expect(lines[0]).toEqual({
		kind: "tree",
		path: tree,
		did: "stays",
		why: "It is a checkout of its own that does not lie directly in this room's folder of trees, so it stays as one a person made.",
	});
	expect(existsSync(tree), "the checkout stays").toBe(true);
});

it("leaves a marked checkout where the machine is no room", async () => {
	const at = await roomWithTree();
	await carriedAway(at, HYPHA, [at.tree]);

	const { lines } = await settledSaid(at);

	expect(lines[0]).toEqual({ kind: "tree", path: at.tree, did: "stays" });
	expect(existsSync(at.tree), "the checkout stays").toBe(true);
});
