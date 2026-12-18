import { homedir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { effectiveCwd, tokenize } from "../../../lib/command/index.ts";

describe("effectiveCwd", () => {
	it("returns the base cwd when the command has no cd", () => {
		const result = effectiveCwd(tokenize("git status"), "/repo");

		expect(result).toEqual({ dir: "/repo" });
	});

	it("ignores a cd that appears after the bounded position", () => {
		const line = tokenize("cd /before && git commit -F m.txt && cd /after");
		const commit = line.commands.find((c) => c.argv[1]?.text === "commit");

		expect(effectiveCwd(line, "/repo", commit?.span.start)).toEqual({
			dir: "/before",
		});
	});

	it("resolves an absolute cd by replacing the running dir", () => {
		expect(effectiveCwd(tokenize("cd /abs && git status"), "/repo")).toEqual({
			dir: "/abs",
		});
	});

	it("resolves a relative cd against the running dir", () => {
		expect(effectiveCwd(tokenize("cd sub && git status"), "/repo")).toEqual({
			dir: "/repo/sub",
		});
	});

	it("composes chained cd segments", () => {
		expect(
			effectiveCwd(tokenize("cd /a && cd b && cd ../c && git status"), "/repo"),
		).toEqual({ dir: "/a/c" });
	});

	it("expands ~ to the home directory", () => {
		expect(effectiveCwd(tokenize("cd ~ && git status"), "/repo")).toEqual({
			dir: homedir(),
		});
		expect(effectiveCwd(tokenize("cd ~/sub && git status"), "/repo")).toEqual({
			dir: join(homedir(), "sub"),
		});
	});

	it("strips quotes from a literal cd target", () => {
		expect(effectiveCwd(tokenize("cd 'a b' && git status"), "/repo")).toEqual({
			dir: "/repo/a b",
		});
	});

	it("joins quoted and bare runs of a cd target as the shell does", () => {
		expect(
			effectiveCwd(tokenize('cd /work/"my tree"/src && git status'), "/repo"),
		).toEqual({ dir: "/work/my tree/src" });
	});

	it("leaves a quoted ~ a folder of that name", () => {
		expect(effectiveCwd(tokenize("cd '~' && git status"), "/repo")).toEqual({
			dir: "/repo/~",
		});
	});

	it("reports unresolvable for a variable expansion target", () => {
		const result = effectiveCwd(tokenize("cd $HOME && git status"), "/repo");

		expect(result).toMatchObject({ unresolvable: true });
	});

	it("follows a variable the line set to plain words before the cd", () => {
		for (const command of [
			"T=/work/tree; cd $T && git status",
			'T=/work/tree && cd "$T" && git status',
			`export T=/work; cd "\${T}/tree" && git status`,
			"T=/work\ncd $T/tree\ngit status",
			"T=tree; cd /work && cd $T && git status",
		]) {
			expect(effectiveCwd(tokenize(command), "/repo"), command).toEqual({
				dir: "/work/tree",
			});
		}
	});

	it("reports unresolvable for a variable set after the cd, or for one command alone", () => {
		for (const command of [
			"cd $T && T=/work/tree && git status",
			"T=/work/tree cd $T && git status",
			"false || T=/work/tree; cd $T && git status",
			"T=$(pwd); cd $T && git status",
			"T='/work/my tree'; cd $T && git status",
		]) {
			expect(effectiveCwd(tokenize(command), "/repo"), command).toMatchObject({
				unresolvable: true,
			});
		}
	});

	it("reports unresolvable for the folder the shell was last in, and for a flag", () => {
		for (const command of ["cd /a && cd - && git status", "cd -P /a; ls"]) {
			expect(effectiveCwd(tokenize(command), "/repo"), command).toMatchObject({
				unresolvable: true,
			});
		}
	});
});
