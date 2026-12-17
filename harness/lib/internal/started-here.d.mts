/**
 * Types for started-here.mjs, which programs node runs directly ask
 * whether they were started or only loaded.
 */

/**
 * Whether node was started on the module whose `import.meta` is
 * `meta`, given the path it was started on (`process.argv[1]`).
 */
export function startedHere(
	meta: { readonly url: string; readonly main?: unknown },
	started: string | undefined,
): boolean;
