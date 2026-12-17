//! What runs beside a model's load while it reads its files, so the
//! load takes no more of the machine's memory than its room was made
//! for (ask.rs): the soft bar its group is held to, lifted where a
//! load outlasts what the bar was measured over (bar.rs), and the
//! cache of the model's own files, let go as the load reads them
//! (cached.rs).

pub mod bar;
pub mod cached;
