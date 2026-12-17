/**
 * What keeps a module's code alive in a heap snapshot: the scripts whose
 * name holds a mark, such as an install version's folder, which of them
 * the program holds, and for each of those the shortest chain of strong
 * references from the heap's roots to it, so a case whose old code
 * outlives a reload counts what is held and names what holds it.
 *
 * A script V8's own caches hold is held by nobody. One only node's cache
 * of loaded modules holds is told apart: node keeps every module it
 * loaded itself, by its address, for the life of the process, so a
 * version's `.mjs` files stay whatever its copy of the harness lets go.
 * Only a script node could have loaded itself is told apart so: the
 * harness's own code is TypeScript, which pi's transpiler loads, so one
 * of those held through a module node loaded is a copy that module
 * keeps, and is counted with the kept.
 *
 * Reads the snapshot format V8's HeapProfiler writes, whose meta says
 * the fields of each node and edge.
 */

/** A heap snapshot as V8 writes it, as far as this reads one. */
interface Snapshot {
	snapshot: {
		meta: {
			node_fields: string[];
			edge_fields: string[];
			node_types: [string[], ...unknown[]];
			edge_types: [string[], ...unknown[]];
		};
	};
	nodes: number[];
	edges: number[];
	strings: string[];
}

/** Roots whose holding a script is V8's own caching, not the program's. */
const CACHES = ["(Compilation cache", "(Internalized strings"];

/** Node's cache of the modules it loaded itself, as its class is named. */
const LOADED_MODULES = "LoadCache";

/** A script's name where node loads it itself, with no transpiler between. */
const NODE_LOADS = /\.[cm]?js(?:[?#].*)?$/;

/** How many of a chain's last steps belong to the one script it holds. */
const TAIL_STEPS = 3;

/** How long a node's name may run in a chain before it is cut. */
const NAME_CHARS = 80;

/** A script something other than a cache holds, and the chain holding it. */
interface Kept {
	/** The script's name from its mark on. */
	readonly name: string;
	/** The chain from the heap's roots, above the script's own steps. */
	readonly chain: string;
	/** The chain's last steps, which name the script. */
	readonly tail: string;
}

/** The scripts named with a mark, by what holds them. */
export interface Scripts {
	/** How many scripts the snapshot names with the mark. */
	readonly named: number;
	/**
	 * Those node loaded itself that only its cache of loaded modules
	 * holds, each from its mark on.
	 */
	readonly loaded: readonly string[];
	/** Those something else holds, or that cache holds and node never loaded. */
	readonly kept: readonly Kept[];
}

/** A snapshot read once, asked of as many marks as a case has. */
export interface Heap {
	/** The scripts whose name holds `mark`, by what holds them. */
	scriptsNamed(mark: string): Scripts;
}

/** What a walk from the heap's roots reached, and by which edge. */
interface Reached {
	readonly seen: Uint8Array;
	readonly parent: Int32Array;
	readonly parentEdge: Int32Array;
}

/** Read the snapshot `json` holds, as V8's HeapProfiler wrote it. */
export function heapOf(json: string): Heap {
	const parsed: Snapshot = JSON.parse(json);
	const { meta } = parsed.snapshot;
	const nodeWidth = meta.node_fields.length;
	const edgeWidth = meta.edge_fields.length;
	const typeAt = meta.node_fields.indexOf("type");
	const nameAt = meta.node_fields.indexOf("name");
	const edgesAt = meta.node_fields.indexOf("edge_count");
	const edgeTypeAt = meta.edge_fields.indexOf("type");
	const edgeNameAt = meta.edge_fields.indexOf("name_or_index");
	const toAt = meta.edge_fields.indexOf("to_node");
	const nodeTypes = meta.node_types[0];
	const edgeTypes = meta.edge_types[0];
	const { nodes, edges, strings } = parsed;
	const count = nodes.length / nodeWidth;
	const firstEdge = new Uint32Array(count + 1);
	for (let n = 0; n < count; n++) {
		firstEdge[n + 1] =
			(firstEdge[n] ?? 0) + (nodes[n * nodeWidth + edgesAt] ?? 0) * edgeWidth;
	}
	const type = (n: number) => nodeTypes[nodes[n * nodeWidth + typeAt] ?? 0];
	const name = (n: number) => strings[nodes[n * nodeWidth + nameAt] ?? 0] ?? "";
	const edgeType = (e: number) => edgeTypes[edges[e + edgeTypeAt] ?? 0];
	const edgeName = (e: number) => {
		const raw = edges[e + edgeNameAt] ?? 0;
		const kind = edgeType(e);
		return kind === "element" || kind === "hidden"
			? `[${raw}]`
			: (strings[raw] ?? "");
	};
	const target = (e: number) => (edges[e + toAt] ?? 0) / nodeWidth;
	const v8Cache = (n: number) =>
		CACHES.some((cache) => name(n).startsWith(cache));
	const anyCache = (n: number) =>
		v8Cache(n) || (type(n) === "object" && name(n) === LOADED_MODULES);

	/** Walk strong references from the roots, going no further than a node `stops` names. */
	const reach = (stops: (n: number) => boolean): Reached => {
		const parentEdge = new Int32Array(count).fill(-1);
		const parent = new Int32Array(count).fill(-1);
		const seen = new Uint8Array(count);
		seen[0] = 1;
		let queue = [0];
		while (queue.length > 0) {
			const next: number[] = [];
			for (const n of queue) {
				if (stops(n)) continue;
				for (
					let e = firstEdge[n] ?? 0;
					e < (firstEdge[n + 1] ?? 0);
					e += edgeWidth
				) {
					if (edgeType(e) === "weak") continue;
					const to = target(e);
					if (seen[to]) continue;
					seen[to] = 1;
					parent[to] = n;
					parentEdge[to] = e;
					next.push(to);
				}
			}
			queue = next;
		}
		return { seen, parent, parentEdge };
	};
	const pastV8 = reach(v8Cache);
	const pastNode = reach(anyCache);

	/** The chain that reached `script` in `by`, split above its own steps. */
	const chainTo = (script: number, by: Reached) => {
		const steps: string[] = [];
		for (
			let n = script;
			n > 0 && (by.parent[n] ?? -1) >= 0;
			n = by.parent[n] ?? -1
		) {
			const via = edgeName(by.parentEdge[n] ?? 0);
			const own = name(n).slice(0, NAME_CHARS).replaceAll("\n", " ");
			steps.unshift(`-${via}-> ${type(n)} ${own}`);
		}
		// The last steps name the script and its own functions, which differ
		// between scripts one holder keeps, so chains are told apart above them.
		const tail = steps.splice(-TAIL_STEPS).join("\n    ");
		return { chain: steps.join("\n  "), tail };
	};

	return {
		scriptsNamed: (mark) => {
			const loaded: string[] = [];
			const kept: Kept[] = [];
			let named = 0;
			for (let n = 0; n < count; n++) {
				const kind = type(n);
				if (kind === "string" || kind === "concatenated string") continue;
				let called: string | undefined;
				for (
					let e = firstEdge[n] ?? 0;
					e < (firstEdge[n + 1] ?? 0) && called === undefined;
					e += edgeWidth
				) {
					if (edgeName(e) !== "name") continue;
					const to = target(e);
					if (type(to) === "string" && name(to).includes(mark)) {
						called = name(to);
					}
				}
				if (called === undefined) continue;
				named++;
				const from = called.slice(called.indexOf(mark) + mark.length);
				if (pastNode.seen[n])
					kept.push({ name: from, ...chainTo(n, pastNode) });
				else if (!pastV8.seen[n]) continue;
				else if (NODE_LOADS.test(from)) loaded.push(from);
				// Reached only through a module node loaded, and not node's to
				// load: that module keeps it, and its chain says which.
				else kept.push({ name: from, ...chainTo(n, pastV8) });
			}
			return { named, loaded, kept };
		},
	};
}

/**
 * How many of the scripts named the walk from the heap's roots reached,
 * past node's cache or past V8's. A snapshot names a script whether or
 * not that walk got to it, so a walk that reached nothing counts none
 * here where `named` would count them all.
 */
export function reached(scripts: Scripts): number {
	return scripts.loaded.length + scripts.kept.length;
}

/**
 * What holds the scripts `scripts` says are kept, as lines: how many
 * scripts were named and how many each cache or the program holds, then
 * the commonest chains holding the kept ones, up to `most`, each with
 * how many scripts it holds.
 */
export function retainersOf(
	mark: string,
	scripts: Scripts,
	most = 5,
): string[] {
	const chains = new Map<string, { times: number; tail: string }>();
	for (const { chain, tail } of scripts.kept) {
		const was = chains.get(chain);
		chains.set(chain, {
			times: (was?.times ?? 0) + 1,
			tail: was?.tail ?? tail,
		});
	}
	const commonest = [...chains.entries()]
		.sort((a, b) => b[1].times - a[1].times)
		.slice(0, most)
		.map(
			([chain, { times, tail }]) =>
				`${times} script(s) held by:\n  ${chain}\n  as one:\n    ${tail}`,
		);
	return [
		`${scripts.named} script(s) named with ${mark}, ${scripts.loaded.length} node loaded and alone holds, ${scripts.kept.length} held otherwise`,
		...commonest,
	];
}
