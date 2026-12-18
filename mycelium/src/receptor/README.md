# Receptors, by Subject

Parts of `../receptor.rs` that stand out of it, one file to a
subject, each a module of it:

- `fed.rs`: what a node says it counted of the cells a receptor reads
  for, beside `wanted`: how many cells sense its source, and how often
  a moved unit of it was passed to one. Neither is a receptor's own
  word, so a file saying either is malformed.
- `placed.rs`: a file of the folder written whole, staged under a
  dot-name and renamed into place, with what writers that are gone
  left staged swept first: a receptor's own record without a sync,
  which its next round writes again, and what a feeder told with
  one, which no round makes again. Its cases kept apart lie under
  `placed/tests/`.
