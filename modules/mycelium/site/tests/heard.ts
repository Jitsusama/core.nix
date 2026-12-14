// A small realm of receptors and the cells that listen to them, for the
// tests of a receptor's lines and of its words: two receptors, a cell on
// both their networks, one on one, one on neither, and whatever was fed.

import { webOf } from "../web.ts";
import { AT, reading } from "./reading.ts";

/** A feeding as the node tells one: which receptor fed which cell, and when. */
interface Fed {
  readonly receptor: string;
  readonly cell: string;
  readonly at: string;
}

/** A session's cell as the node prints it, named by its title, on the `networks` it joined. */
const session = (name: string, networks: readonly string[] = []) => ({
  name,
  title: name,
  type: "session",
  standing: "quiet",
  networks,
});

/** A receptor of `source` on kestrel, on the one network every receptor of its source joins. */
const receptor = (source: string) => ({
  name: `${source}@kestrel`,
  type: "receptor",
  title: source,
  state: "quiet",
  networks: [`outside.${source}`],
});

/**
 * A realm of two receptors: one cell on both their networks, one on one,
 * one on neither, with `more` cells beside them and whatever was `fed`.
 */
const realm = (fed: readonly Fed[] = [], more: readonly Record<string, unknown>[] = []) =>
  webOf(
    reading({
      cells: [
        receptor("calls"),
        receptor("mail"),
        session("BOTH01", ["repo.harbour", "outside.calls", "outside.mail"]),
        session("MAIL01", ["outside.mail"]),
        session("NONE01", ["repo.harbour", "quest.outside.calls"]),
        ...more,
      ],
      fed,
    }),
  );

export { AT, realm, receptor, session };
