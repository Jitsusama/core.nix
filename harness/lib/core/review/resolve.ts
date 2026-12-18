/**
 * Which provider handles this reference.
 *
 * The order is declared rather than emergent, because the
 * failure mode this replaces is a tool quietly reaching for
 * the wrong backend. Config comes first, since only the user
 * knows which of two backends mirroring the same repo is the
 * real one this week. Then the providers themselves, in claim
 * priority order, so adding a backend never means editing
 * this file. Then the user's own reference shapes, which
 * catch what no provider recognizes. Then a refusal that
 * names the knob to turn: never a default.
 */

import type { ChangeRef } from "./change.ts";
import type { ReferenceMapping, RepoMapping, ReviewConfig } from "./config.ts";
import type { RepoProbe, ReviewProvider } from "./provider.ts";
import { getReviewProvider, listReviewProviders } from "./register.ts";

/** How a reference came to be resolved. */
export type ResolvedVia = "config-repo" | "claim" | "config-reference";

/** Why a reference could not be resolved. */
export type ResolutionRefusal = "no-providers" | "unclaimed";

/** What the caller knows when asking. */
export interface ResolveContext {
	config?: ReviewConfig;
	/** The checkout the question was asked from, when there is one. */
	probe?: RepoProbe;
}

/** The answer, resolved or refused with guidance. */
export type Resolution =
	| {
			resolved: true;
			change: ChangeRef;
			provider: ReviewProvider;
			via: ResolvedVia;
	  }
	| {
			resolved: false;
			reason: ResolutionRefusal;
			/** Provider ids that were asked, in order. */
			tried: string[];
			/** What the user can do about it. */
			message: string;
	  };

/** Whether a mapping's match names this checkout. */
function mappingMatches(mapping: RepoMapping, probe: RepoProbe): boolean {
	const haystacks = [probe.repoRoot ?? "", ...(probe.remoteUrls ?? [])];
	return haystacks.some((value) => value.includes(mapping.match));
}

/**
 * Where the config says a repo is checked out, if it says.
 *
 * Matched against the repo's key rather than against a probe, because
 * the caller asking this has a repo and no directory: that is the
 * whole situation it is for. The same substring rule as everywhere
 * else, so one mapping serves both questions.
 */
export function checkoutFor(
	repoKey: string,
	config: ReviewConfig | undefined,
): string | undefined {
	for (const mapping of config?.repos ?? []) {
		if (mapping.path === undefined) continue;
		if (repoKey.includes(mapping.match)) return mapping.path;
	}
	return undefined;
}

/** Providers a repo mapping names, in the order it names them. */
function mappedProviders(context: ResolveContext | undefined): {
	ids: string[];
	present: ReviewProvider[];
} {
	const probe = context?.probe;
	const mappings = context?.config?.repos;
	if (!probe || !mappings) return { ids: [], present: [] };
	const mapping = mappings.find((entry) => mappingMatches(entry, probe));
	if (!mapping) return { ids: [], present: [] };
	const present: ReviewProvider[] = [];
	for (const id of mapping.providers) {
		const provider = getReviewProvider(id);
		if (provider) present.push(provider);
	}
	return { ids: mapping.providers, present };
}

/** Build a change from a reference mapping that matched. */
function changeFromMapping(
	mapping: ReferenceMapping,
	input: string,
): ChangeRef | undefined {
	const match = new RegExp(mapping.pattern).exec(input);
	if (!match) return undefined;
	const repoKey = match.groups?.repo ?? mapping.repo;
	const id = match.groups?.id ?? match[1];
	if (!repoKey || !id) return undefined;
	// A user-supplied mapping has no provider to ask for a
	// label, and what the person typed is what they will
	// recognize back.
	return {
		provider: mapping.provider,
		repo: { key: repoKey },
		id,
		label: input,
	};
}

/**
 * Ask a list of providers, in order, to claim the reference.
 *
 * Each provider is first asked what it makes of the checkout,
 * and that answer is handed to it along with the reference. A
 * bare number means "in this repo", and only the provider can
 * say whether this repo is one of its own, so a number typed in
 * another host's checkout does not become a GitHub pull request.
 */
function firstClaim(
	providers: ReviewProvider[],
	input: string,
	via: ResolvedVia,
	tried: string[],
	probe: RepoProbe | undefined,
): Resolution | undefined {
	for (const provider of providers) {
		tried.push(provider.id);
		const repo = probe ? (provider.claimRepo(probe) ?? undefined) : undefined;
		const change = provider.claimReference(input, repo);
		if (change) return { resolved: true, change, provider, via };
	}
	return undefined;
}

/** A number alone, with or without its `#`: a change in "this repo". */
const BARE_NUMBER = /^#?(\d+)$/;

/**
 * Why a number alone named no change, and what does name it.
 *
 * A number needs a checkout a provider knows as its host's, and no
 * mapping or pin gives it one. Until 18 December 2026 it was refused
 * with the advice a shape of the person's own gets, to map it or pin
 * the repo: six calls in five sessions met that in a day, each from a
 * session standing in a folder of its own, and none could act on it.
 */
function bareNumberRefusal(number: string, probe?: RepoProbe): string {
	const refused = probe?.refused;
	const why =
		refused !== undefined
			? "the folder it was asked from can't be read as one"
			: probe?.repoRoot === undefined
				? "it was asked from none"
				: `no provider knows the one at ${probe.repoRoot} as its host's`;
	const parts = [
		"No review provider recognized that reference.",
		`${number} is a number alone, which names a change only in a`,
		`checkout of its repository, and ${why}.`,
		`Name the change by its URL or as owner/repo#${number}, or name`,
		"its checkout in the call (repo) where the tool takes one.",
	];
	if (refused !== undefined) {
		parts.push(
			`That folder can't be read because git wouldn't run there: ${refused}`,
		);
	}
	return parts.join(" ");
}

/**
 * The guidance a refusal carries. A shape of the person's own needs
 * its mapping, or its repo pinned; a number alone needs a checkout,
 * which neither gives it, so it is told what does name its change.
 * Either is told of a provider the config names that never registered,
 * and a shape, of the guard's reason where git was refused in the
 * folder: a number asked there next would be refused for it.
 */
function refusalMessage(
	input: string,
	absentMapped: string[],
	probe?: RepoProbe,
): string {
	const [, number] = BARE_NUMBER.exec(input.trim()) ?? [];
	const parts =
		number === undefined
			? [
					"No review provider recognized that reference.",
					"Map its shape under review.references, or pin the repo",
					"under review.repos.",
				]
			: [bareNumberRefusal(number, probe)];
	if (absentMapped.length > 0) {
		parts.push(
			`Config names ${absentMapped.join(", ")} for this repo, but`,
			"no provider registered under that id.",
		);
	}
	if (probe?.refused !== undefined && number === undefined) {
		parts.push(
			`A number in this checkout can't be read either, because git wouldn't run there: ${probe.refused}`,
		);
	}
	return parts.join(" ");
}

/**
 * Resolve a reference to a change and the provider owning it.
 *
 * A mapped repo gets first refusal, then every provider in
 * claim order, then the user's own reference shapes. Nothing
 * defaults: an unrecognized reference comes back as a refusal
 * naming the knob that would fix it.
 */
export function resolveReference(
	input: string,
	context?: ResolveContext,
): Resolution {
	const providers = listReviewProviders();
	if (providers.length === 0) {
		return {
			resolved: false,
			reason: "no-providers",
			tried: [],
			message:
				"No review provider is registered, so nothing can be " +
				"resolved. Load the review integration, or register a " +
				"provider over the bus.",
		};
	}

	const tried: string[] = [];
	const probe = context?.probe;
	const mapped = mappedProviders(context);
	const byConfig = firstClaim(
		mapped.present,
		input,
		"config-repo",
		tried,
		probe,
	);
	if (byConfig) return byConfig;

	const remaining = providers.filter((p) => !tried.includes(p.id));
	const byClaim = firstClaim(remaining, input, "claim", tried, probe);
	if (byClaim) return byClaim;

	for (const mapping of context?.config?.references ?? []) {
		const provider = getReviewProvider(mapping.provider);
		if (!provider) continue;
		const change = changeFromMapping(mapping, input);
		if (change) {
			return { resolved: true, change, provider, via: "config-reference" };
		}
	}

	const absentMapped = mapped.ids.filter((id) => !getReviewProvider(id));
	return {
		resolved: false,
		reason: "unclaimed",
		tried,
		message: refusalMessage(input, absentMapped, probe),
	};
}
