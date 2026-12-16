//! The plain files of the claims folder that are read by their path.

#[cfg(test)]
thread_local! {
    /// How many files this thread has tried to open to read, for the
    /// tests that hold a reader to few.
    pub(super) static OPENED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    mod kept;
}
