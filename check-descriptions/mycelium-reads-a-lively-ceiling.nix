''
  the locked mycelium reads the ceiling a machine kept lively says as kept_lively, an
  Option<Lively> whose fields, by name and in any order, are cpu a u32, memory_available an
  Option<u64> and, from the lock that first has each, memory_full and io_full an Option<u32>
  and io_full_from a Vec<String>, a field serde skips being none of them, read by a scan that
  fails on what it can't read; no serde attribute stands over Declared or Lively, a
  cfg_attr's included, but Lively's being read whole from a value, and then its PARTS names
  each field it reads; kept_lively and each of Lively's fields take only default,
  skip_serializing_if and their own readers, so none core writes is skipped. Copies of
  today's source, each with Lively or Declared renamed or refusing unknown fields, a field
  skipped, the newest part included, read otherwise, retyped or renamed, or kept_lively retyped or skipped, are each
  refused for that reason alone, and one with its fields reordered isn't. A lock that drops
  a part also passes, since core can't tell which lock is meant to have which part
''
