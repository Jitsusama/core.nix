//! A lane a worker's session sprouts below the hold it runs in: asked on
//! the worker socket with words alone, started as any strict lane on this
//! machine, counted toward the cell that asked, and ended once the hold
//! above it is gone.

#[cfg(test)]
mod tests;
