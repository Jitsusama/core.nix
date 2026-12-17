import { describe, expect, it } from "vitest";
import { systemShell } from "../../../../lib/internal/shell/profile-bash.ts";

describe("the shell a program that loads no pi starts a command in", () => {
	it("is the profile's bash where the profile holds one, given the command as pi's is", () => {
		expect(
			systemShell(
				() => "/run/current-system/sw/bin/bash",
				() => true,
			),
		).toEqual({ shell: "/run/current-system/sw/bin/bash", args: ["-c"] });
	});

	it("is /bin/bash where the profile holds none", () => {
		expect(
			systemShell(
				() => undefined,
				(path) => path === "/bin/bash",
			).shell,
		).toBe("/bin/bash");
	});

	it("throws where the machine has neither, so none is taken from PATH", () => {
		expect(() =>
			systemShell(
				() => undefined,
				() => false,
			),
		).toThrow("so no shell is started");
	});

	it("finds one on this machine", () => {
		expect(systemShell().shell).toMatch(/\/bash$/);
	});
});
