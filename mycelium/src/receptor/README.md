# Receptors, by Subject

Parts of `../receptor.rs` that stand out of it, one file to a
subject, each a module of it:

- `fed.rs`: what a node says it counted of the cells a receptor reads
  for, beside `wanted`: how many cells sense its source, and how often
  a moved unit of it was passed to one. Neither is a receptor's own
  word, so a file saying either is malformed.
