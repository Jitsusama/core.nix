// The page's own parts, acted on with only what each is given: finding an element the markup
// holds and writing the outline into its place, setting in place what changed where the nodes
// drawn are the same nodes, so a reading takes no selection, no press in flight, no focus and
// no word under the pointer with it. What is drawn no more is taken out before anything is
// put in or moved, so a row going moves no row that stays; only a row whose place among the
// others changed is moved, and then the fewest that makes the order right. What any outline
// does with its rows, and where the cursor is and what is open, are the kit's: its outline.ts
// and its walk.ts.

/** The element `selector` finds, which the page's markup always holds. */
function element<T extends Element>(selector: string, kind: new () => T): T {
  const found = document.querySelector(selector);
  if (!(found instanceof kind)) {
    throw new Error(`the page has no ${selector}, which the machines' page draws into`);
  }
  return found;
}

/** What each place was last written with, so the same markup is never written twice. */
const drawn = new WeakMap<Element, string>();

/** The name a row is drawn under, or the key a way out wears; none for what is neither. */
function nameOf(node: Node): string | null {
  return node instanceof Element
    ? (node.getAttribute("data-id") ?? node.getAttribute("data-way"))
    : null;
}

/**
 * What a node is known again by among those beside it: its kind, its name where it has one
 * and the first of its classes, so a row is itself wherever it stands, a way out is never
 * made into the one beside it, and a note or a line is never taken for the block under it.
 * Those of one kind are known again in the order they stand in.
 */
function kindOf(node: Node): string {
  const first = node instanceof Element ? node.classList[0] : "";
  return JSON.stringify([node.nodeName, nameOf(node), first]);
}

/** Sets the attributes of `have` to those of `want`, touching only what differs. */
function setAttributes(have: Element, want: Element): void {
  for (const name of have.getAttributeNames()) {
    if (!want.hasAttribute(name)) {
      have.removeAttribute(name);
    }
  }
  for (const name of want.getAttributeNames()) {
    const value = want.getAttribute(name) ?? "";
    if (have.getAttribute(name) !== value) {
      have.setAttribute(name, value);
    }
  }
}

/** A node that stays, as the last of a run of them already standing in the order wanted. */
interface Run {
  readonly node: Node;
  /** Where it is wanted among the others, and what the run weighs as far as it. */
  readonly place: number;
  readonly weight: number;
  readonly before: Run | undefined;
}

/**
 * Which of `stood`, the nodes drawn that are drawn again, may stay where they stand, `next`
 * being all that is wanted in its order: the heaviest run of them that already stands in that
 * order. A node with a name weighs more than all without one together, so no row or way out
 * is moved to let a note or a word stay; a reorder then moves the fewest of them, and where
 * none changed its place every one stays.
 */
function staying(stood: Iterable<Node>, next: readonly Node[]): ReadonlySet<Node> {
  const runs: Run[] = [];
  let heaviest: Run | undefined;
  for (const node of stood) {
    const place = next.indexOf(node);
    let before: Run | undefined;
    for (const each of runs) {
      if (each.place < place && each.weight > (before?.weight ?? 0)) {
        before = each;
      }
    }
    const weight = (before?.weight ?? 0) + (nameOf(node) === null ? 1 : next.length);
    const run = { node, place, weight, before };
    runs.push(run);
    if (weight > (heaviest?.weight ?? 0)) {
      heaviest = run;
    }
  }
  const stays = new Set<Node>();
  for (let run = heaviest; run !== undefined; run = run.before) {
    stays.add(run.node);
  }
  return stays;
}

/**
 * Makes what `have` holds what `want` holds, keeping each node that is still drawn (`kindOf`)
 * and setting it to read as the one wanted in its place. What is drawn no more is taken out
 * before anything is put in or moved, so nothing that stays is moved to step past it; then
 * what is new is put in from `want`, and only a node whose place among the others changed is
 * moved (`staying`).
 */
function setChildren(have: Node, want: Node): void {
  const stood = Map.groupBy(have.childNodes, kindOf);
  const next = [...want.childNodes].map((wanted) => {
    const kept = stood.get(kindOf(wanted))?.shift();
    if (kept === undefined) {
      return wanted;
    }
    set(kept, wanted);
    return kept;
  });
  for (const gone of [...stood.values()].flat()) {
    gone.remove();
  }
  const stays = staying(have.childNodes, next);
  let after: Node | null = null;
  for (const node of next.reverse()) {
    if (!stays.has(node)) {
      have.insertBefore(node, after);
    }
    after = node;
  }
}

/** Makes `have` read as `want` does, both of one kind: its words, or its attributes and all it holds. */
function set(have: Node, want: Node): void {
  if (have instanceof Element && want instanceof Element) {
    setAttributes(have, want);
    setChildren(have, want);
  } else if (have.nodeValue !== want.nodeValue) {
    have.nodeValue = want.nodeValue;
  }
}

/**
 * Writes `html` into `outline` only when it differs from what was last written there, so a
 * record that changes nothing drawn leaves the page as it stood. When it does, each node drawn
 * before and again is left standing and only what changed in it is set, so a selection in it,
 * a press begun on it and the words the pointer rests on stay; what is drawn no more is taken
 * out, and what is new put in. What was written is remembered only once it is set whole, so a
 * drawing that fails part-way is made again by the next. Focus inside the outline is given
 * back to what had it, which a row moved to another place would lose, so a drawing never
 * drops the reader back to the top of the page; a way out that is drawn no more takes its
 * focus with it, and no other link is made into it.
 */
function write(outline: HTMLElement, html: string): void {
  if (drawn.get(outline) === html) {
    return;
  }
  const focused = document.activeElement;
  const next = document.createElement("template");
  next.innerHTML = html;
  setChildren(outline, next.content);
  drawn.set(outline, html);
  if (focused instanceof HTMLElement && outline.contains(focused)) {
    focused.focus({ preventScroll: true });
  }
}

export { element, write };
