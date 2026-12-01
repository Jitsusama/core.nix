''
  cargo links an account's Rust builds with mold, as its linker rather than through rustflags,
  and still with mold when rustflags ask for another; the account sets rustflags in neither its
  config nor its environment
''
