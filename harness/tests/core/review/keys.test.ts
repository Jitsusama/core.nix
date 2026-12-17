import { describe, expect, it } from "vitest";
import {
	type ChangeRef,
	changeKey,
	type RepoLocator,
	type ReviewTarget,
	repoKey,
	targetKey,
} from "../../../lib/core/review/index.ts";

const world: RepoLocator = {
	key: "longshore:quay/wharf",
	remoteUrl: "https://longshore.example/quay/wharf.git",
};

const proposal: ReviewTarget = {
	kind: "change",
	change: {
		provider: "elsewhere",
		repo: world,
		id: "2000970",
		label: "quay/wharf#2000970",
	},
};

describe("repoKey", () => {
	it("uses the locator's own key", () => {
		expect(repoKey(world)).toBe("longshore:quay/wharf");
	});
});

describe("changeKey", () => {
	it("scopes the change to its provider and repo", () => {
		const ref: ChangeRef = {
			provider: "elsewhere",
			repo: world,
			id: "2000970",
			label: "quay/wharf#2000970",
		};
		expect(changeKey(ref)).toBe("elsewhere/longshore:quay~wharf/2000970");
	});

	it("distinguishes the same id under different providers", () => {
		const github: ChangeRef = {
			provider: "github",
			repo: { key: "github:Harbour/wharf" },
			id: "2000970",
			label: "Harbour/wharf#2000970",
		};
		const elsewhere: ChangeRef = {
			provider: "elsewhere",
			repo: world,
			id: "2000970",
			label: "quay/wharf#2000970",
		};
		expect(changeKey(github)).not.toBe(changeKey(elsewhere));
	});
});

describe("targetKey", () => {
	it("keys a hosted proposal by its change", () => {
		expect(targetKey(proposal)).toBe(
			"proposal/elsewhere/longshore:quay~wharf/2000970",
		);
	});

	it("keys a local range by its endpoints", () => {
		const range: ReviewTarget = {
			kind: "range",
			repo: { key: "local:/Users/j/src/app" },
			base: "main",
			head: "feature/thing",
		};
		expect(targetKey(range)).toBe(
			"range/local:~Users~j~src~app/main..feature~thing",
		);
	});

	it("keys a local stack by its ordered refs", () => {
		const stack: ReviewTarget = {
			kind: "stack",
			repo: { key: "local:/repo" },
			refs: ["refs/heads/one", "refs/heads/two"],
		};
		expect(targetKey(stack)).toBe(
			"stack/local:~repo/refs~heads~one+refs~heads~two",
		);
	});

	it("never collides across target kinds over the same repo", () => {
		const repo: RepoLocator = { key: "local:/repo" };
		const asRange: ReviewTarget = {
			kind: "range",
			repo,
			base: "main",
			head: "topic",
		};
		const asStack: ReviewTarget = {
			kind: "stack",
			repo,
			refs: ["topic"],
		};
		expect(targetKey(asRange)).not.toBe(targetKey(asStack));
	});

	it("keys each path segment without stray separators", () => {
		const key = targetKey({
			kind: "range",
			repo: { key: "local:/a/b" },
			base: "refs/heads/main",
			head: "refs/heads/x",
		});
		expect(key).toBe("range/local:~a~b/refs~heads~main..refs~heads~x");
		expect(key.split("/")).toHaveLength(3);
	});
});
