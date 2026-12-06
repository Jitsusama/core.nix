// What each network is called where names may read alike: its told name,
// apart from every other's in the tree, in Now and on the map, and its
// label on the map, where a name is clipped to the map's room. Decided from
// the names alone, apart from the drawing (view.js), so each can be tried
// alone.

/** A network as its name is told: its key, its name and what it carries. */
export interface Named {
  readonly key: string;
  readonly name: string;
  readonly carries: string;
}

/** Each network's told name, or label, by its key. */
type Told = ReadonlyMap<string, string>;

/** Networks to tell apart, and the names of the page's own groups they are told from. */
interface Among {
  readonly networks: readonly Named[];
  readonly own: readonly string[];
}
/** Clips a text to the room given, as the map's labels are. */
type Clip = (text: string, room: number) => string;

/**
 * Each network's name, told apart from the others': networks whose titles
 * share their name, as several slices of one project do, are named with
 * what each carries too, so no two read alike on the map, in the tree or in
 * Now; whole titles that repeat are told apart by their ids, the part of
 * the key after its kind, and any still alike, as a title written to read
 * as another's told name is, by their whole keys until none are. A title
 * that reads as one of `own`, the names the page gives its own groups, is
 * told apart from it as from another network's. Those names are counted
 * beside the networks' and given beside them, never among them, so a
 * network keeps its own name whatever it is keyed, and labelsApart tells
 * labels from them as well. The page holds its groups by keys no network
 * takes (#outside, #repository. with a repository, #machine and #machine.
 * with a machine). Keys are unique, and stay so written out, so each pass
 * of the last tell leaves fewer alike, and one pass per network
 * bounds it.
 */
export const toldApart = (networks: readonly Named[], own: readonly string[] = []) => {
  const among = { networks, own: own.map(asDrawn) };
  const names = new Map(networks.map((n) => [n.key, asDrawn(n.name)]));
  tell(among, names, ": ", (n) => {
    const carries = asDrawn(n.carries);
    return carries === asDrawn(n.name) ? "" : carries;
  });
  tell(among, names, " ", idHint);
  for (let pass = 0; pass < networks.length; pass++) {
    if (!tell(among, names, " ", (n) => `[${n.key.replace(WRITTEN_OUT, encodeURIComponent)}]`)) {
      break;
    }
  }
  return Object.assign(names, { own: among.own });
};

/**
 * Each network's label on the map, which clips a name to `room`: a told
 * name clipped alike to another's, its tell cut off, is the network's own
 * name clipped shorter with its id after it, so none read alike there
 * either. A label kept whole that reads like another's id-hinted one, as a
 * title written to does, takes its own id in turn; hinted labels still
 * alike, as two long ids clipped alike are, are numbered in order. `told`
 * is as toldApart gives it, so a label clipped alike to one of the page's
 * own groups' names beside it takes its id too, since those are counted
 * with the rest, though never labelled.
 */
export const labelsApart = (
  networks: readonly Named[],
  told: Told & { readonly own: readonly string[] },
  clip: Clip,
  room: number,
): Told => {
  const labels = new Map([...told].map(([key, name]) => [key, clip(name, room)]));
  const among = { networks, own: told.own.map((name) => clip(name, room)) };
  const hinted = new Set<string>();
  // Each pass hints at least one more network or ends, so one per network
  // bounds it.
  for (let pass = 0; pass < networks.length; pass++) {
    const seen = timesEach([...labels.values(), ...among.own]);
    const alike = networks.filter((n) => !hinted.has(n.key) && seen(labels.get(n.key) ?? "") > 1);
    if (alike.length === 0) {
      break;
    }
    for (const n of alike) {
      labels.set(n.key, hintedLabel(n, clip, room));
      hinted.add(n.key);
    }
  }
  numberAlike(among, labels, clip, room);
  return labels;
};

/**
 * Each label in `labels` still reading like another's clipped short enough
 * to end on a number, the least that leaves it reading like no label
 * already standing, so none read alike. Two sets clipped to one stem share
 * its numbers, and each set is numbered in its networks' key order, so a
 * network keeps its number while the networks alike with it stay the same.
 */
const numberAlike = (
  { networks, own }: Among,
  labels: Map<string, string>,
  clip: Clip,
  room: number,
): void => {
  const seen = timesEach([...labels.values(), ...own]);
  const isAlike = (n: Named): boolean => seen(labels.get(n.key) ?? "") > 1;
  // Keys are unique, so no two sort alike.
  const alike = networks.filter(isAlike).toSorted((a, b) => (a.key < b.key ? -1 : 1));
  const kept = networks.filter((n) => !isAlike(n));
  const taken = new Set(kept.map((n) => asRead(labels.get(n.key))));
  // No number passes the count of networks, so the widest is kept room for.
  const stemRoom = room - ` ${networks.length}`.length;
  for (const n of alike) {
    const stem = clip(labels.get(n.key) ?? "", stemRoom);
    let place = 1;
    while (taken.has(asRead(`${stem} ${place}`))) {
      place++;
    }
    const label = `${stem} ${place}`;
    taken.add(asRead(label));
    labels.set(n.key, label);
  }
};

// The fewest characters of its name a label keeps beside its id, so a
// clip is never asked for less room than its own three dots take.
const LEAST_NAME = 8;

/**
 * A network's name clipped to leave room for its id after it, or, where
 * the id is too long to leave a name any room, the id alone clipped to the
 * room, so a label never runs past it.
 */
const hintedLabel = (n: Named, clip: Clip, room: number): string => {
  const hint = idHint(n);
  const left = room - hint.length - 1;
  const name = asDrawn(n.name);
  // A name that draws as nothing leaves the id alone, so no label starts on a space.
  if (left < LEAST_NAME || asRead(name) === "") {
    return clip(hint, room);
  }
  return `${clip(name, left)} ${hint}`;
};

// Any run of the white space a page runs together: spaces, tabs and line breaks, as CSS has
// it. JavaScript's \s takes in a no-break space too, which a page keeps as it is, so two names
// apart only by one would be counted alike though a page never draws them so.
const SPACES = /[ \t\n\r\f]+/gu;
// The space a page drops at either end, once each run is one; trim() would drop a
// no-break space there too.
const EDGE_SPACES = /^ | $/gu;
// The format characters a page draws as nothing, anywhere; trimEnd drops spaces at the end,
// as an end-anchored run under /g would retry from each space, the square of a run's length.
const UNSEEN = /\p{Cf}/gu;
/**
 * What a key's tell writes out as a link has it, since a page can't run it
 * together or draws it as nothing: the spaces a page runs together, as
 * SPACES has them, the format characters, and the % that opens each
 * escape, so a written-out key stays as unique as the keys as it reads.
 */
const WRITTEN_OUT = /[ \t\n\r\f%\p{Cf}]/gu;

/**
 * A name as a page draws it, each run of spaces as one and none at its
 * ends, so two that read alike there are alike here too.
 */
const asDrawn = (text: string): string => text.replace(SPACES, " ").replace(EDGE_SPACES, "");
/**
 * A name as it reads once drawn, without what draws as nothing, so names
 * are compared as a reader sees them, though each is drawn as it is.
 */
const asRead = (text = ""): string => asDrawn(text.replace(UNSEEN, "").trimEnd());

/**
 * A network's id as a hint: the part of its key after its kind, as drawn,
 * since a key can hold spaces or a line break the map runs together.
 */
const idHint = (n: Named): string =>
  `(${asDrawn(n.key.slice(n.key.indexOf(".") + 1)).toUpperCase()})`;

/** How many times each text comes, as it reads. */
const timesEach = (texts: Iterable<string>): ((text: string) => number) => {
  const seen = new Map<string, number>();
  for (const text of texts) {
    seen.set(asRead(text), (seen.get(asRead(text)) ?? 0) + 1);
  }
  return (text) => seen.get(asRead(text)) ?? 0;
};

/**
 * Adds what `more` tells to each network's name that repeats among
 * `names` and the page's own as it reads, or reads as nothing, after `between`, and
 * says whether any did;
 * a network `more` has nothing for keeps its name, and a blank one is its
 * tell alone.
 */
const tell = (
  { networks, own }: Among,
  names: Map<string, string>,
  between: string,
  more: (n: Named) => string,
): boolean => {
  const seen = timesEach([...names.values(), ...own]);
  let any = false;
  for (const n of networks) {
    const name = names.get(n.key) ?? n.name;
    if (seen(name) > 1 || asRead(name) === "") {
      const told = more(n);
      if (told !== "") {
        names.set(n.key, asRead(name) === "" ? told : `${name}${between}${told}`);
      }
      any = true;
    }
  }
  return any;
};
