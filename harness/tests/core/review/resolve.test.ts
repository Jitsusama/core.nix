import { afterEach, describe, expect, it } from "vitest";
import {
	clearReviewProviders,
	type ReviewConfig,
	registerReviewProvider,
	resolveReference,
} from "../../../lib/core/review/index.ts";
import { claimingProvider, stubProvider } from "../../support/stub-provider.ts";

const wharf = { key: "longshore:quay/wharf" };
const mirror = { key: "github:Harbour/wharf" };

/** A checkout of quay/wharf, as the resolver would probe it. */
const inWharf = {
	repoRoot: "/Users/j/quay/trees/root/src",
	remoteUrls: ["https://github.com/Harbour/wharf.git"],
};

afterEach(() => clearReviewProviders());

describe("resolveReference", () => {
	it("refuses when nothing is registered, and says so", () => {
		const result = resolveReference("2000970");
		expect(result).toMatchObject({ resolved: false });
		expect(!result.resolved && result.reason).toBe("no-providers");
		expect(!result.resolved && result.message).toMatch(/no review provider/i);
	});

	it("resolves through the only provider that claims", () => {
		registerReviewProvider(claimingProvider("github", 100, mirror));
		const result = resolveReference("Harbour/wharf#12");
		expect(result.resolved && result.provider.id).toBe("github");
		expect(result.resolved && result.via).toBe("claim");
		expect(result.resolved && result.change.repo.key).toBe(
			"github:Harbour/wharf",
		);
	});

	it("prefers the lower priority when two providers claim", () => {
		registerReviewProvider(claimingProvider("github", 100, mirror));
		registerReviewProvider(claimingProvider("tideline", 50, wharf));
		const result = resolveReference("2000970");
		expect(result.resolved && result.provider.id).toBe("tideline");
	});

	it("tells each provider what it makes of the checkout", () => {
		// A bare number means "in this repo", so a provider needs
		// its own reading of the checkout to interpret one.
		const seen: (string | undefined)[] = [];
		registerReviewProvider(
			stubProvider({
				id: "forge",
				priority: 100,
				claimRepo: () => mirror,
				claimReference: (input, repo) => {
					seen.push(repo?.key);
					return repo
						? { provider: "forge", repo, id: input, label: input }
						: null;
				},
			}),
		);
		const result = resolveReference("123", { probe: inWharf });
		expect(seen).toEqual(["github:Harbour/wharf"]);
		expect(result.resolved && result.change.repo.key).toBe(
			"github:Harbour/wharf",
		);
	});

	it("passes no repo when the question came from nowhere", () => {
		const seen: (string | undefined)[] = [];
		registerReviewProvider(
			stubProvider({
				id: "forge",
				priority: 100,
				claimRepo: () => mirror,
				claimReference: (_input, repo) => {
					seen.push(repo?.key);
					return null;
				},
			}),
		);
		resolveReference("123");
		expect(seen).toEqual([undefined]);
	});

	it("skips a provider that does not recognize the reference", () => {
		registerReviewProvider(stubProvider({ id: "blind", priority: 10 }));
		registerReviewProvider(claimingProvider("github", 100, mirror));
		const result = resolveReference("Harbour/wharf#12");
		expect(result.resolved && result.provider.id).toBe("github");
	});

	describe("with a repo mapped in config", () => {
		const config: ReviewConfig = {
			repos: [{ match: "Harbour/wharf", providers: ["tideline", "github"] }],
		};

		it("hands the repo to the mapped provider over priority order", () => {
			registerReviewProvider(claimingProvider("github", 10, mirror));
			registerReviewProvider(claimingProvider("tideline", 900, wharf));
			const result = resolveReference("2000970", {
				config,
				probe: inWharf,
			});
			expect(result.resolved && result.provider.id).toBe("tideline");
			expect(result.resolved && result.via).toBe("config-repo");
		});

		it("falls to the next mapped provider when the first is absent", () => {
			registerReviewProvider(claimingProvider("github", 900, mirror));
			const result = resolveReference("2000970", {
				config,
				probe: inWharf,
			});
			expect(result.resolved && result.provider.id).toBe("github");
			expect(result.resolved && result.via).toBe("config-repo");
		});

		it("ignores the mapping when the probe is a different repo", () => {
			registerReviewProvider(claimingProvider("github", 100, mirror));
			registerReviewProvider(claimingProvider("tideline", 900, wharf));
			const result = resolveReference("12", {
				config,
				probe: { repoRoot: "/src/other", remoteUrls: ["git@x:me/other"] },
			});
			expect(result.resolved && result.provider.id).toBe("github");
			expect(result.resolved && result.via).toBe("claim");
		});

		it("tries a later mapped provider when an earlier one is blind", () => {
			// Present but unable to read this reference: the
			// mapping should move on rather than be consumed.
			registerReviewProvider(stubProvider({ id: "tideline", priority: 5 }));
			registerReviewProvider(claimingProvider("github", 900, mirror));
			const result = resolveReference("2000970", {
				config,
				probe: inWharf,
			});
			expect(result.resolved && result.provider.id).toBe("github");
			expect(result.resolved && result.via).toBe("config-repo");
		});

		it("falls through to claim order when no mapped provider claims", () => {
			const onlyTideline: ReviewConfig = {
				repos: [{ match: "Harbour/wharf", providers: ["tideline"] }],
			};
			registerReviewProvider(stubProvider({ id: "tideline", priority: 5 }));
			registerReviewProvider(claimingProvider("github", 900, mirror));
			const result = resolveReference("2000970", {
				config: onlyTideline,
				probe: inWharf,
			});
			expect(result.resolved && result.provider.id).toBe("github");
			expect(result.resolved && result.via).toBe("claim");
		});
	});

	describe("with a reference shape mapped in config", () => {
		it("catches a shape no provider recognizes", () => {
			registerReviewProvider(claimingProvider("tideline", 50, wharf));
			const blind = stubProvider({ id: "tideline", priority: 50 });
			clearReviewProviders();
			registerReviewProvider(blind);
			const config: ReviewConfig = {
				references: [
					{
						pattern: "^cr/(?<repo>[^/]+)/(?<id>\\d+)$",
						provider: "tideline",
					},
				],
			};
			const result = resolveReference("cr/wharf/2000970", { config });
			expect(result.resolved && result.via).toBe("config-reference");
			expect(result.resolved && result.change).toEqual({
				provider: "tideline",
				repo: { key: "wharf" },
				id: "2000970",
				// A user-supplied mapping has no provider to ask for a
				// label, so the reference keeps what was typed.
				label: "cr/wharf/2000970",
			});
		});

		it("uses the configured repo when the pattern names no repo", () => {
			registerReviewProvider(stubProvider({ id: "tideline", priority: 50 }));
			const config: ReviewConfig = {
				references: [
					{
						pattern: "^pull-(?<id>\\d+)$",
						provider: "tideline",
						repo: "longshore:quay/wharf",
					},
				],
			};
			const result = resolveReference("pull-42", { config });
			expect(result.resolved && result.change).toEqual({
				provider: "tideline",
				repo: { key: "longshore:quay/wharf" },
				id: "42",
				label: "pull-42",
			});
		});

		it("ignores a mapping whose provider is not registered", () => {
			registerReviewProvider(claimingProvider("github", 100, mirror));
			const config: ReviewConfig = {
				references: [
					{ pattern: "^x(?<id>\\d+)$", provider: "absent", repo: "r" },
				],
			};
			const result = resolveReference("x1", { config });
			expect(result.resolved && result.provider.id).toBe("github");
		});

		it("does not let a mapping override a provider that claims", () => {
			registerReviewProvider(claimingProvider("github", 100, mirror));
			registerReviewProvider(stubProvider({ id: "tideline", priority: 5 }));
			const config: ReviewConfig = {
				references: [{ pattern: "^\\d+$", provider: "tideline", repo: "r" }],
			};
			const result = resolveReference("12", { config });
			expect(result.resolved && result.provider.id).toBe("github");
			expect(result.resolved && result.via).toBe("claim");
		});
	});

	it("refuses an unrecognized reference, naming what was asked", () => {
		registerReviewProvider(stubProvider({ id: "github", priority: 100 }));
		registerReviewProvider(stubProvider({ id: "git", priority: 900 }));
		const result = resolveReference("what is this");
		expect(!result.resolved && result.reason).toBe("unclaimed");
		expect(!result.resolved && result.tried).toEqual(["github", "git"]);
		expect(!result.resolved && result.message).toMatch(/review\.references/);
	});

	describe("a number alone that nobody claims", () => {
		/** A host that takes a number only from a checkout of its own. */
		const forge = () =>
			registerReviewProvider(
				stubProvider({
					id: "forge",
					priority: 100,
					claimRepo: (probe) =>
						probe.remoteUrls?.some((url) => url.includes("forge.example"))
							? mirror
							: null,
					claimReference: (input, repo) =>
						repo ? { provider: "forge", repo, id: input, label: input } : null,
				}),
			);

		it("is told what names its change where it was asked from no checkout", () => {
			forge();
			for (const context of [undefined, { probe: {} }]) {
				const result = resolveReference("2000970", context);
				expect(!result.resolved && result.reason).toBe("unclaimed");
				const message = result.resolved ? "" : result.message;
				expect(message).toContain("2000970 is a number alone");
				expect(message).toContain("it was asked from none");
				expect(message).toContain("its URL or as owner/repo#2000970");
				expect(message).toContain("name its checkout in the call (repo)");
			}
		});

		it("is never told to map a shape or pin a repo, which give it no checkout", () => {
			forge();
			for (const input of ["2000970", "#2000970", " 12 "]) {
				const result = resolveReference(input, { probe: {} });
				const message = result.resolved ? "" : result.message;
				expect(message).toMatch(/No review provider recognized/);
				expect(message).not.toMatch(/review\.(references|repos)/);
			}
		});

		it("names the checkout no provider knows as its host's", () => {
			forge();
			const result = resolveReference("12", { probe: inWorld });
			expect(!result.resolved && result.message).toContain(
				"no provider knows the one at /Users/j/quay/trees/root/src as its host's",
			);
		});

		it("says the guard's reason where git wouldn't run in the folder", () => {
			forge();
			const result = resolveReference("12", {
				probe: { refused: "the sandbox doesn't keep it read-only" },
			});
			const message = result.resolved ? "" : result.message;
			expect(message).toContain(
				"the folder it was asked from can't be read as one",
			);
			expect(message).toContain(
				"because git wouldn't run there: the sandbox doesn't keep it read-only",
			);
		});

		it("leaves a shape of the person's own its advice to map it", () => {
			forge();
			const result = resolveReference("CHG-12", { probe: {} });
			expect(!result.resolved && result.message).toMatch(/review\.references/);
			expect(!result.resolved && result.message).not.toMatch(/number alone/);
		});
	});

	it("names a mapped provider that never registered", () => {
		registerReviewProvider(stubProvider({ id: "github", priority: 100 }));
		const config: ReviewConfig = {
			repos: [{ match: "Harbour/wharf", providers: ["tideline"] }],
		};
		const result = resolveReference("2000970", { config, probe: inWharf });
		expect(!result.resolved && result.message).toMatch(/tideline/);
	});
});
