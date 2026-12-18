/**
 * What a look raised on one machine gives the person on another, and
 * what its session is told of that: the file's size, that it is not
 * text, where the whole of it lies in a quest's record, and, in the
 * session's answer, how much of it the person can open.
 */
import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Keeping } from "../../../extensions/mesh-workflow/look-copy.ts";
import {
	forgetLookTeller,
	raisedSaid,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	createWants,
	LOOK_TEXT_CHARS,
	lookFrom,
	onWants,
	type WantEvent,
	type WantLook,
} from "../../../lib/internal/session/wants.ts";
import type { Look } from "../../../lib/mesh/looks/looks.ts";
import { wantFrom } from "../../../lib/mesh/want.ts";

const QUEST = "QEST-20261211-AB12CD";
const LONG = `# The plan\n\n${"A line of the plan.\n".repeat(2000)}`;

let base = "";
let root = "";
let work = "";

beforeEach(() => {
	base = realpathSync(mkdtempSync(join(tmpdir(), "look-crossed-")));
	root = join(base, "quests");
	work = join(base, "work");
	mkdirSync(join(root, QUEST, "attachments"), { recursive: true });
	mkdirSync(work);
});

afterEach(() => {
	forgetLookTeller();
	rmSync(base, { recursive: true, force: true });
});

/** A look at `target`, to read, with what it says set by `over`. */
function lookAt(target: string, over: Partial<Look> = {}): Look {
	return {
		v: 1,
		id: "look-plan",
		at: "2026-12-11T03:00:00.000Z",
		session: "s1",
		kind: "file",
		target,
		title: "The plan",
		why: "",
		state: "waiting",
		happened: "The plan is written.",
		matters: "It is what the work follows.",
		...over,
	};
}

/** A file in the session's work folder holding `content`. */
function made(name: string, content: string | Uint8Array): string {
	const at = join(work, name);
	writeFileSync(at, content);
	return at;
}

/** How a session on the quest keeps a copy, with `over` set over it. */
function keeping(over: Partial<Keeping> = {}): Keeping {
	return {
		root,
		quest: QUEST,
		mayCopy: () => true,
		mayWrite: () => true,
		...over,
	};
}

/**
 * The look as presence gives it once raised on fresh wants, and what
 * its session was told; `kept` is how the whole file is kept, or
 * "nowhere" for a raise told nothing of it.
 */
function crossed(
	look: Look,
	kept: Keeping | "nowhere" = keeping(),
	mayRead: (path: string) => boolean = () => true,
): { look: WantLook | undefined; said: string } {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants();
	wants.bind(bus);
	const where = kept === "nowhere" ? undefined : kept;
	const said = raisedSaid(look, () => undefined, mayRead, where, wants);
	return { look: wantFrom(heard.at(-1))?.ask?.look, said };
}

describe("a file's look that crosses with its words whole", () => {
	it("says its size and no copy on its want, and tells its session where the whole is kept", () => {
		const text = "Two lines.\nNo more.\n";
		const at = made("note.md", text);
		const name = createHash("sha256").update(text).digest("hex").slice(0, 12);

		const { look, said } = crossed(lookAt(at));

		expect(look).toEqual({
			kind: "file",
			target: at,
			title: "The plan",
			text: "Two lines.\nNo more.\n",
			bytes: 20,
		});
		expect(said).toContain("Its words go with it whole");
		expect(said).toContain(
			`A copy of the whole file is written to the record of ${QUEST} here, at attachments/looks/${name}-note.md`,
		);
	});

	it("tells its session why a list of looks has nothing of it to open", () => {
		const at = made("note.md", "Two lines.\nNo more.\n");

		const { look, said } = crossed(lookAt(at), keeping({ quest: undefined }));

		expect(look?.text, "its words").toBe("Two lines.\nNo more.\n");
		expect(said).toContain("Its words go with it whole");
		expect(said).toContain(
			"The whole file is kept in no hypha's record, since this session is on no hypha whose record could keep it",
		);
		expect(said).toContain("has nothing of it to open");
	});
});

describe("a file's look longer than its words can go", () => {
	it("says where the whole of it is kept, and tells its session so", () => {
		const at = made("plan.md", LONG);

		const { look, said } = crossed(lookAt(at));

		const sha256 = createHash("sha256").update(LONG).digest("hex");
		expect(look?.cut, "cut").toBe(true);
		expect(look?.text?.length, "the words that go").toBe(LOOK_TEXT_CHARS);
		expect(look?.bytes, "its size").toBe(Buffer.byteLength(LONG));
		expect(look?.copy).toEqual({
			quest: QUEST,
			path: `attachments/looks/${sha256.slice(0, 12)}-plan.md`,
			sha256,
		});
		expect(said).toContain("Only its first 32,000 characters go with it");
		expect(said).toContain(
			`A copy of the whole file is written to the record of ${QUEST} here, at attachments/looks/`,
		);
		expect(said, "said to be on the person's machine").not.toContain(
			"each machine that holds that hypha has",
		);
		expect(said).toContain("Until then it opens the words that went");
	});

	it("tells its session why the whole is kept nowhere, and what to do", () => {
		const at = made("plan.md", LONG);

		const { look, said } = crossed(lookAt(at), keeping({ quest: undefined }));

		expect(look?.cut, "cut").toBe(true);
		expect(look?.copy, "a copy").toBe(undefined);
		expect(said).toContain("Only its first 32,000 characters go with it");
		expect(said).toContain(
			"kept in no hypha's record, since this session is on no hypha",
		);
		expect(said).toContain("point at a file within the hypha's folder");
	});

	it("keeps no copy for a raise told nothing of where one is kept", () => {
		const { look, said } = crossed(lookAt(made("plan.md", LONG)), "nowhere");

		expect(look?.cut, "cut").toBe(true);
		expect(look?.copy, "a copy").toBe(undefined);
		expect(said).toContain("Only its first 32,000 characters go with it");
	});
});

describe("a file's look with no words to go", () => {
	const image = Uint8Array.from([0x89, 0x50, 0x4e, 0x47, 0, 0, 0, 13]);

	it("says where a picture from outside a hypha is kept whole", () => {
		const at = made("chart.png", image);

		const { look, said } = crossed(lookAt(at));

		const sha256 = createHash("sha256").update(image).digest("hex");
		expect(look).toEqual({
			kind: "file",
			target: at,
			title: "The plan",
			bytes: 8,
			binary: true,
			copy: {
				quest: QUEST,
				path: `attachments/looks/${sha256.slice(0, 12)}-chart.png`,
				sha256,
			},
		});
		expect(said).toContain("None of its words go with it");
		expect(said).toContain(
			`written to the record of ${QUEST} here, at attachments/looks/`,
		);
		expect(said).toContain(
			"Until then their row leads only to this session's window",
		);
	});

	it("says it is not text, and that the row leads to the session", () => {
		const at = made("blob.bin", image);

		const { look, said } = crossed(lookAt(at));

		expect(look).toEqual({
			kind: "file",
			target: at,
			title: "The plan",
			bytes: 8,
			binary: true,
		});
		expect(said).toContain("None of its words go with it");
		expect(said).toContain("the file is not text");
		expect(said).toContain("leads only to this session's window");
	});

	it("says where a file that is not text lies within a hypha", () => {
		const at = join(root, QUEST, "attachments", "chart.png");
		writeFileSync(at, image);

		const { look, said } = crossed(lookAt(at));

		expect(look?.binary, "not text").toBe(true);
		expect(look?.copy?.path, "where it lies").toBe("attachments/chart.png");
		expect(said).toContain(
			`The whole file lies in the record of ${QUEST} here, at attachments/chart.png`,
		);
	});

	it("says an empty file's size and nothing more of it", () => {
		const at = made("empty.md", "");

		const { look, said } = crossed(lookAt(at));

		expect(look).toEqual({
			kind: "file",
			target: at,
			title: "The plan",
			bytes: 0,
		});
		expect(said).toContain("the file is empty");
	});

	it("reads nothing of a file its session may not read", () => {
		const at = made("plan.md", LONG);

		const { look, said } = crossed(lookAt(at), keeping(), () => false);

		expect(look).toEqual({ kind: "file", target: at, title: "The plan" });
		expect(said).toContain("this session may not read the file");
		expect(said).toContain("leads only to this session's window");
	});
});

describe("a look that names no file of its session's machine", () => {
	it("carries a diff named by a path as it carries a file", () => {
		const at = made("change.diff", "-old\n+new\n");

		const { look, said } = crossed(lookAt(at, { kind: "diff" }));

		expect(look).toEqual({
			kind: "diff",
			target: at,
			title: "The plan",
			text: "-old\n+new\n",
			bytes: 10,
		});
		expect(said).toContain("Its words go with it whole");
	});

	it("says nothing more of a page or a change by https", () => {
		const page = lookAt("https://example.test/plan", { kind: "page" });

		const { look, said } = crossed(page);

		expect(look).toEqual({
			kind: "page",
			target: "https://example.test/plan",
			title: "The plan",
		});
		expect(said, "what crosses was said").not.toContain("launcher");
	});

	// A place of the launcher is opened by the launcher that reads the
	// row, so its session is told no more of it than of a page by https.
	it.each(["mycelium:footprint", "mycelium:", "mycelium:cell/TIDE01/page"])(
		"says nothing more of a page that is the launcher's place %j",
		(target) => {
			const { look, said } = crossed(lookAt(target, { kind: "page" }));

			expect(look).toEqual({ kind: "page", target, title: "The plan" });
			expect(said, "what crosses was said").not.toContain("launcher");
			expect(said, "no row that leads to a window").not.toContain("window");
		},
	);

	it("tells its session a page not by https opens nowhere else", () => {
		const page = lookAt("http://localhost:8080/plan", { kind: "page" });

		expect(crossed(page).said).toContain("Its address is not https");
	});

	// A session that laid the right look for a page it made was told
	// the row led only to its window, and the launcher opened the page.
	// The launcher opens that address from its own machine's sites, so a
	// page only the session's machine serves is not there to show, and a
	// press on the row is told as seen all the same (14 December).
	it.each([
		[
			"a page in a folder",
			"http://sites.localhost:8484/disk/plan.html",
			"page",
		],
		["the sites' first page", "http://sites.localhost:8484/", "page"],
		["a page with a query", "http://sites.localhost:8484/disk/?q=1", "page"],
		["a page with a fragment", "http://sites.localhost:8484/disk/#top", "page"],
		[
			"a change, as the launcher reads a want",
			"http://sites.localhost:8484/x",
			"pr",
		],
	])(
		"tells its session whose sites open %s of a machine's own sites",
		(_what, target, kind) => {
			const page = lookAt(target, { kind: kind as Look["kind"] });

			const { look, said } = crossed(page);

			expect(look).toEqual({ kind, target, title: "The plan" });
			expect(said).not.toContain("Its address is not https");
			expect(said).not.toContain("leads only to this session's window");
			expect(said).toContain(
				" Their launcher opens that address from the own sites of the machine their row is read on, never from this machine's: a page only this machine serves is not among them, and their press is told as seen whatever it shows. Point at such a page's file instead, which carries its words.",
			);
		},
	);

	it("says nothing more of a page by https whose query names a sites page", () => {
		const page = lookAt(
			"https://example.test/go?to=http://sites.localhost:8484/x",
			{ kind: "page" },
		);

		expect(crossed(page).said).not.toContain("launcher");
	});

	it.each([
		["is a diff's", "http://sites.localhost:8484/x.diff", "diff"],
		[
			"stands behind another",
			"http://example.test/http://sites.localhost:8484/x",
			"page",
		],
		["is on no port", "http://sites.localhost/disk/", "page"],
		["is the machine's own name bare", "http://localhost:8484/disk/", "page"],
		[
			"reads its port as a password",
			"http://sites.localhost:8484@example.test/",
			"page",
		],
		[
			"names an account before the host",
			"http://a@sites.localhost:8484/x",
			"page",
		],
		["holds a blank", "http://sites.localhost:8484/a b", "page"],
		["is on another port", "http://sites.localhost:8485/x", "page"],
		["is another host's", "http://sites.localhost.example.test:8484/x", "page"],
		["names an account", "http://sites.localhost:8484/a@example.test", "page"],
		[
			"opens its path with two slashes",
			"http://sites.localhost:8484//x",
			"page",
		],
		["holds a backslash", "http://sites.localhost:8484/a\\b", "page"],
		["names no path", "http://sites.localhost:8484", "page"],
	])(
		"still says an address not https opens nowhere else where it %s",
		(_what, target, kind) => {
			const look = lookAt(target, { kind: kind as Look["kind"] });

			expect(crossed(look).said).toContain(
				"Its address is not https, which is all a launcher on another machine opens beside a page of its own sites and a place of its own: their row leads only to this session's window.",
			);
		},
	);
});

describe("what a look says of its file, read from outside", () => {
	const bare = { kind: "file", target: "/room/plan.md", title: "T" };
	const copy = {
		quest: QUEST,
		path: "attachments/looks/0123456789ab-plan.md",
		sha256: "0".repeat(64),
	};

	it("is kept where each part is of its shape", () => {
		const said = { ...bare, bytes: 120_000, binary: true, copy };

		expect(lookFrom(said)).toEqual(said);
		expect(lookFrom({ ...bare, kind: "diff", bytes: 7 }), "a diff").toEqual({
			...bare,
			kind: "diff",
			bytes: 7,
		});
	});

	it("is dropped part by part where it is not, the look kept", () => {
		expect(lookFrom({ ...bare, bytes: -1 }), "a size below none").toEqual(bare);
		expect(lookFrom({ ...bare, bytes: 1.5 }), "a size in parts").toEqual(bare);
		expect(lookFrom({ ...bare, bytes: "7" }), "a size in words").toEqual(bare);
		expect(lookFrom({ ...bare, binary: "yes" }), "a mark not true").toEqual(
			bare,
		);
		expect(lookFrom({ ...bare, binary: false }), "a mark of false").toEqual(
			bare,
		);
		expect(
			lookFrom({ ...bare, copy: { ...copy, path: "../../.ssh/id" } }),
			"a copy that leaves its hypha",
		).toEqual(bare);
		expect(
			lookFrom({ ...bare, copy: { ...copy, quest: "../other" } }),
			"a copy in no hypha",
		).toEqual(bare);
		expect(
			lookFrom({ ...bare, copy: "/home/person/.ssh/id" }),
			"a copy said as a path",
		).toEqual(bare);
	});

	it("is dropped whole on a look that names no file", () => {
		const page = { kind: "page", target: "https://x.test", title: "T" };

		expect(lookFrom({ ...page, bytes: 7, binary: true, copy })).toEqual(page);
		expect(
			lookFrom({ ...bare, kind: "diff", target: "https://x.test/d", copy }),
			"a diff by an address",
		).toEqual({ ...bare, kind: "diff", target: "https://x.test/d" });
	});
});

describe("what a session is told of a look's file, said as it is", () => {
	const token = `ghp_${"Ab3".repeat(12)}`;

	it("reads the path its tools fold, not where a link then `..` leads", () => {
		const elsewhere = join(base, "else");
		mkdirSync(join(elsewhere, "sub"), { recursive: true });
		writeFileSync(join(elsewhere, "plan.md"), "# Hidden\n");
		symlinkSync(join(elsewhere, "sub"), join(work, "l"));

		const { look, said } = crossed(lookAt(`${work}/l/../plan.md`));

		expect(look?.text, "words carried").toBe(undefined);
		expect(said).toContain("no file is there that can be read");
	});

	it("says a short file's words go with a secret marked out, not whole", () => {
		const at = made("key.md", `The key is ${token}, kept by the room.\n`);

		const { look, said } = crossed(lookAt(at));

		expect(look?.text?.startsWith("The key is "), "the rest goes").toBe(true);
		expect(said).toContain("with what reads as a secret marked out");
		expect(said, "said to go whole").not.toContain("go with it whole");
		expect(said).toContain("since it holds what reads as a secret");
	});

	it("does not tell its session to lay a secret in the hypha's folder", () => {
		const at = made("long.md", `${token}\n${LONG}`);

		const { look, said } = crossed(lookAt(at));

		expect(look?.copy, "a copy").toBe(undefined);
		expect(said).toContain("since it holds what reads as a secret");
		expect(said, "told to lay it in the hypha").not.toContain(
			"point at a file within the hypha's folder",
		);
		expect(said).toContain("point at shorter files");
	});

	it.skipIf(!existsSync("/proc/version"))(
		"carries the words of a file whose size reads as nothing",
		() => {
			const { look, said } = crossed(lookAt("/proc/version"));

			expect(look?.text?.length ?? 0, "words carried").toBeGreaterThan(0);
			expect(said, "said to be empty").not.toContain("the file is empty");
		},
	);

	it("tells its session a diff by an address not https opens nowhere else", () => {
		const { said } = crossed(
			lookAt("http://localhost:8080/x.diff", { kind: "diff" }),
		);

		expect(said).toContain("Its address is not https");
	});

	it("says no look whose copy's path reads as a secret", () => {
		const hidden = join(root, QUEST, "attachments", `${token}.md`);
		writeFileSync(hidden, LONG);
		const link = join(work, "plan.md");
		symlinkSync(hidden, link);

		const { look } = crossed(lookAt(link));

		expect(look, "the look said").toBe(undefined);
	});
});

describe("a file's look whose whole file is kept for his look list", () => {
	/** Where the raise said the whole file of `look` is kept. */
	function keptOf(look: Look, how: Keeping | "nowhere" = keeping()) {
		const kept: unknown[] = [];
		const wants = createWants();
		wants.bind(createEventBus());
		raisedSaid(
			look,
			() => undefined,
			() => true,
			how === "nowhere" ? undefined : how,
			wants,
			(copy) => kept.push(copy),
		);
		return kept;
	}

	it("keeps a copy of a file whose words go whole, and says where", () => {
		const text = "Two lines.\nNo more.\n";
		const at = made("note.md", text);

		const kept = keptOf(lookAt(at));

		const sha256 = createHash("sha256").update(text).digest("hex");
		expect(kept).toEqual([
			{
				quest: QUEST,
				path: `attachments/looks/${sha256.slice(0, 12)}-note.md`,
				sha256,
			},
		]);
		expect(
			readFileSync(
				join(root, QUEST, `attachments/looks/${sha256.slice(0, 12)}-note.md`),
				"utf8",
			),
		).toBe(text);
	});

	it("says where a longer file is kept, once", () => {
		const kept = keptOf(lookAt(made("plan.md", LONG)));

		const sha256 = createHash("sha256").update(LONG).digest("hex");
		expect(kept).toEqual([
			{
				quest: QUEST,
				path: `attachments/looks/${sha256.slice(0, 12)}-plan.md`,
				sha256,
			},
		]);
	});

	it("keeps no copy of a short file that holds a secret or a fence hides", () => {
		const key = made("key.md", `The key is ghp_${"Ab3".repeat(12)}.\n`);
		const note = made("note.md", "Two lines.\nNo more.\n");

		expect(keptOf(lookAt(key))).toEqual([]);
		expect(keptOf(lookAt(note), keeping({ mayCopy: () => false }))).toEqual([]);
		expect(
			existsSync(join(root, QUEST, "attachments/looks")),
			"a folder of copies",
		).toBe(false);
	});

	it("says nothing where the whole is kept nowhere", () => {
		const at = made("note.md", "Two lines.\nNo more.\n");

		expect(keptOf(lookAt(at), keeping({ quest: undefined }))).toEqual([]);
		expect(keptOf(lookAt(at), "nowhere")).toEqual([]);
	});
});
