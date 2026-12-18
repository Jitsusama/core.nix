/** Trees a launcher cut, listed by git but never recorded by the broker. */
import { existsSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import * as machine from "../../../lib/core/work/busy-among.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { git } from "../../support/git-fixture.ts";
import { checkout, scratchDir, work } from "./worked.ts";

afterEach(() => {
	vi.restoreAllMocks();
});

async function beside(name: string): Promise<string> {
	const path = join(scratchDir(), name, "src");
	await git(checkout(), "worktree", "add", "-q", "--detach", path);
	return path;
}

it("keeps a process's folder, an open file and a session's folder with no broker records", async () => {
	const cwd = await beside("cwd");
	const opened = await beside("opened");
	const session = await beside("session");
	const spare = await beside("spare");
	vi.spyOn(machine, "busyAmong").mockImplementation((paths) =>
		machine.busyAmongBy(paths, {
			openFiles: async () => `fcwd\nn${cwd}/sub\nf3\nn${opened}/notes\n`,
			sessionFolders: async () => [join(session, "sub")],
			readdir: async () => [],
			readlink: async () => "",
		}),
	);
	const tidy = await work({ action: "tidy", tree: checkout() });
	const reclaim = await work({ action: "reclaim", tree: checkout() });
	expect(tidy.details).toMatchObject({ reclaimable: 1 });
	expect(reclaim.details).toMatchObject({ reclaimed: 1 });
	for (const answer of [tidy, reclaim]) {
		expect(answer.text).toContain("Kept 3 trees");
		for (const path of [cwd, opened, session]) {
			expect(answer.text).toContain(
				`${displayPath(path)}: a process or session`,
			);
			expect(existsSync(path), `${path} is in use`).toBe(true);
		}
	}
	expect(existsSync(spare), `only ${spare} is idle`).toBe(false);
});

it.each(["unknown", "failed"])(
	"keeps every candidate when the reading is %s",
	async (kind) => {
		const paths = [await beside("one"), await beside("two")];
		const read = vi.spyOn(machine, "busyAmong");
		if (kind === "failed") read.mockRejectedValue(new Error("unread"));
		else read.mockResolvedValue(undefined);
		for (const action of ["tidy", "reclaim"]) {
			const answer = await work({ action, tree: checkout() });
			expect(answer.text).toContain("Kept 2 trees");
			expect(answer.text).toContain("machine can't say");
			for (const path of paths)
				expect(existsSync(path), `${path} could still be in use`).toBe(true);
		}
	},
);

it("keeps the rest when the final reading fails", async () => {
	const paths = [await beside("one"), await beside("two")];
	vi.spyOn(machine, "busyAmong")
		.mockResolvedValueOnce(new Set())
		.mockResolvedValueOnce(undefined)
		.mockResolvedValue(new Set());
	const answer = await work({ action: "reclaim", tree: checkout() });
	expect(answer.details).toMatchObject({ reclaimed: 0 });
	expect(answer.text).toContain("Kept 2 trees");
	for (const path of paths)
		expect(existsSync(path), `${path} could still be in use`).toBe(true);
});

it("checks again at each removal, including after the first tree goes", async () => {
	const first = await beside("a");
	const next = await beside("b");
	vi.spyOn(machine, "busyAmong").mockImplementation(
		async () => new Set(existsSync(first) ? [] : [next]),
	);
	const answer = await work({ action: "reclaim", tree: checkout() });
	expect(answer.details).toMatchObject({ reclaimed: 1 });
	expect(answer.text).toContain(`${displayPath(next)}: a process or session`);
	expect(existsSync(next), `${next} came into use`).toBe(true);
});
