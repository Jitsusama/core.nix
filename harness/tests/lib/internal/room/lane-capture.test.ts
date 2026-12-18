/**
 * The capture of what is only in a lane's folder, written before the
 * folder goes: the files outside its `.tmp`, and of each repository
 * to six levels, `.tmp` included, its uncommitted changes and the
 * commits no remote holds. A capture that can't be made whole leaves
 * nothing and says why, since the folder then stays.
 */

import {
	mkdirSync,
	readFileSync,
	readlinkSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	CAPTURE_NOTE,
	captureLane,
	type LaneBounds,
} from "../../../../lib/internal/room/lane-capture.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	exec,
	folder,
	lies,
	removeAll,
} from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A lane's folder, and where its capture is asked to go. */
function lane(): { folder: string; into: string } {
	const at = join(folder(made, "lane"), "mmpfvf-1217195545-74670931");
	mkdirSync(at);
	return { folder: at, into: join(folder(made, "record"), "capture") };
}

/** The capture of the lane `at`, as one session's end asks it. */
const capture = (
	at: { folder: string; into: string },
	over: { bounds?: Partial<LaneBounds>; exec?: Exec } = {},
) =>
	captureLane({
		exec,
		...at,
		session: "sess-1",
		at: new Date("2026-12-17T20:00:00Z"),
		...over,
	});

/** The capture, which the case needs made. */
async function kept(at: { folder: string; into: string }) {
	const said = await capture(at);
	if (!said.ok) throw new Error(said.why);
	return said.capture;
}

describe("the capture of what is only in a lane's folder", () => {
	it("keeps the files outside .tmp as they lie, a link as a link, and nothing of .tmp", async () => {
		const at = lane();
		mkdirSync(join(at.folder, "deep", "er"), { recursive: true });
		mkdirSync(join(at.folder, ".tmp", "build"), { recursive: true });
		writeFileSync(join(at.folder, "notes.md"), "kept\n");
		writeFileSync(
			join(at.folder, "deep", "er", "data.bin"),
			Buffer.from([0, 255, 1]),
		);
		symlinkSync("notes.md", join(at.folder, "link"));
		writeFileSync(join(at.folder, ".tmp", "build", "out.o"), "built");

		const said = await kept(at);

		expect([...said.files].sort()).toEqual([
			"deep/er/data.bin",
			"link",
			"notes.md",
		]);
		expect(readFileSync(join(at.into, "files", "notes.md"), "utf8")).toBe(
			"kept\n",
		);
		expect(
			readFileSync(join(at.into, "files", "deep", "er", "data.bin")),
		).toEqual(Buffer.from([0, 255, 1]));
		expect(readlinkSync(join(at.into, "files", "link"))).toBe("notes.md");
		expect(lies(join(at.into, "files", ".tmp"))).toBe("gone");
		expect(said.clones).toEqual([]);
	});

	it("writes down what it holds, the folder and the session, beside it", async () => {
		const at = lane();
		writeFileSync(join(at.folder, "notes.md"), "kept\n");

		const said = await kept(at);

		expect(
			JSON.parse(readFileSync(join(at.into, CAPTURE_NOTE), "utf8")),
		).toEqual(said);
		expect(said).toMatchObject({
			folder: at.folder,
			session: "sess-1",
			at: "2026-12-17T20:00:00.000Z",
		});
	});

	it("keeps of a repository its uncommitted changes and the commits no remote holds, which bring it back", async () => {
		const at = lane();
		const origin = await bareOrigin(made);
		const clone = await cloneAhead(origin, join(at.folder, "app"), "app");
		writeFileSync(join(clone, "work.txt"), "edited since\n");
		writeFileSync(join(clone, "new.txt"), "never added\n");
		const head = await git(clone, "rev-parse", "HEAD");

		const said = await kept(at);

		expect(said.files, "a repository's files are no loose files").toEqual([]);
		expect(said.clones).toEqual([
			{
				path: "app",
				head,
				branch: "topic-app",
				origin,
				commits: 1,
				patch: "clone-1.patch",
				bundle: "clone-1.bundle",
			},
		]);
		const back = await cloneAt(origin, join(folder(made, "back"), "app"));
		await git(
			back,
			"fetch",
			"-q",
			join(at.into, "clone-1.bundle"),
			"refs/heads/*:refs/remotes/lane/*",
		);
		await git(back, "checkout", "-q", "--detach", head);
		await git(back, "apply", "--index", join(at.into, "clone-1.patch"));
		expect(readFileSync(join(back, "work.txt"), "utf8")).toBe("edited since\n");
		expect(readFileSync(join(back, "new.txt"), "utf8")).toBe("never added\n");
	});

	it("keeps every local branch's commits, not only the one checked out", async () => {
		const at = lane();
		const origin = await bareOrigin(made);
		const clone = await cloneAhead(origin, join(at.folder, "app"), "app");
		await git(clone, "checkout", "-q", "main");

		const [one] = (await kept(at)).clones;

		expect(one).toMatchObject({ branch: "main", commits: 1 });
		expect(
			await git(clone, "bundle", "list-heads", join(at.into, "clone-1.bundle")),
		).toContain("refs/heads/topic-app");
	});

	it("names a clean repository whose commits a remote holds, and keeps no file for it", async () => {
		const at = lane();
		const origin = await bareOrigin(made);
		const clone = await cloneAt(origin, join(at.folder, "app"));

		const said = await kept(at);

		expect(said.clones).toEqual([
			{
				path: "app",
				head: await git(clone, "rev-parse", "HEAD"),
				branch: "main",
				origin,
				commits: 0,
			},
		]);
		expect(lies(join(at.into, "clone-1.patch"))).toBe("gone");
		expect(lies(join(at.into, "clone-1.bundle"))).toBe("gone");
	});

	it("looks for a repository six levels down, and in .tmp too", async () => {
		const at = lane();
		const origin = await bareOrigin(made);
		await cloneAhead(origin, join(at.folder, ".tmp", "try", "app"), "tmp");
		await cloneAhead(origin, join(at.folder, "a/b/c/d/e/app"), "deep");

		const said = await kept(at);

		expect(said.clones.map((one) => [one.path, one.commits])).toEqual([
			[".tmp/try/app", 1],
			["a/b/c/d/e/app", 1],
		]);
		expect(said.files).toEqual([]);
	});

	it("keeps a repository inside another apart, and out of the outer one's changes", async () => {
		const at = lane();
		const origin = await bareOrigin(made);
		const outer = await cloneAt(origin, join(at.folder, "app"));
		await cloneAhead(origin, join(outer, "vendor", "lib"), "inner");
		writeFileSync(join(outer, "new.txt"), "never added\n");

		const said = await kept(at);

		expect(said.clones.map((one) => one.path)).toEqual([
			"app",
			"app/vendor/lib",
		]);
		const patch = readFileSync(join(at.into, "clone-1.patch"), "utf8");
		expect(patch).toContain("new.txt");
		expect(patch).not.toContain("vendor");
	});

	it("fails, leaving nothing and saying it holds more than a capture keeps, where more files lie outside .tmp than it keeps", async () => {
		const at = lane();
		writeFileSync(join(at.folder, "one.md"), "1\n");
		writeFileSync(join(at.folder, "two.md"), "2\n");

		const said = await capture(at, { bounds: { files: 1 } });

		expect(said).toEqual({
			ok: false,
			why: "more than 1 file lies in it outside .tmp and outside any repository, which is as many as a capture keeps",
			over: true,
		});
		expect(lies(at.into)).toBe("gone");
	});

	it("fails where those files are larger than it keeps", async () => {
		const at = lane();
		writeFileSync(join(at.folder, "big.bin"), Buffer.alloc(2048));

		const said = await capture(at, { bounds: { bytes: 1024 } });

		expect(said).toMatchObject({ ok: false, over: true });
		expect(!said.ok && said.why).toContain("1024 bytes");
		expect(lies(at.into)).toBe("gone");
	});

	it("fails where a repository lies deeper than it looks, outside .tmp", async () => {
		const at = lane();
		const origin = await bareOrigin(made);
		await cloneAt(origin, join(at.folder, "a/b/c/d/e/f/app"));

		const said = await capture(at);

		expect(said).toMatchObject({ ok: false, over: true });
		expect(!said.ok && said.why).toContain(
			"a repository lies at a/b/c/d/e/f/app, deeper than the six levels a capture looks to",
		);
		expect(lies(at.into)).toBe("gone");
	});

	it("fails where a repository holds more commits no remote holds than it bundles", async () => {
		const at = lane();
		await cloneAhead(await bareOrigin(made), join(at.folder, "app"), "app");

		const said = await capture(at, { bounds: { commits: 0 } });

		expect(said).toMatchObject({ ok: false, over: true });
		expect(!said.ok && said.why).toContain(
			"the repository at app holds 1 commit no remote's branch it views holds, more than the 0 a capture bundles",
		);
		expect(lies(at.into)).toBe("gone");
	});

	it("fails where a repository's changes can't be taken, as one with no commit yet", async () => {
		const at = lane();
		mkdirSync(join(at.folder, "fresh"));
		await git(join(at.folder, "fresh"), "init", "-q");
		writeFileSync(join(at.folder, "fresh", "a.txt"), "a\n");

		const said = await capture(at);

		expect(said).toMatchObject({ ok: false });
		expect(said).not.toHaveProperty("over");
		expect(!said.ok && said.why).toContain("the repository at fresh");
		expect(lies(at.into)).toBe("gone");
	});

	it("fails where a bundle it wrote doesn't read back", async () => {
		const at = lane();
		await cloneAhead(await bareOrigin(made), join(at.folder, "app"), "app");
		const unread: Exec = (command, args) =>
			args.includes("verify")
				? Promise.resolve({ code: 1, stdout: "", stderr: "error: bad bundle" })
				: exec(command, args);

		const said = await capture(at, { exec: unread });

		expect(said).toMatchObject({ ok: false });
		expect(said).not.toHaveProperty("over");
		expect(!said.ok && said.why).toContain("didn't read back");
		expect(lies(at.into)).toBe("gone");
	});

	it("fails where something already lies where it is asked to go", async () => {
		const at = lane();
		mkdirSync(at.into, { recursive: true });
		writeFileSync(join(at.into, "earlier"), "kept before\n");

		const said = await capture(at);

		expect(said).toMatchObject({ ok: false });
		expect(readFileSync(join(at.into, "earlier"), "utf8")).toBe(
			"kept before\n",
		);
	});
});
