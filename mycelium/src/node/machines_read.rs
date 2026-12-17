//! The machines' records as the kinds built at one moment read them.

#[cfg(test)]
thread_local! {
    /// How many times this thread read the machines' records whole,
    /// for the tests that hold the kinds built at one moment to one
    /// reading of them.
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
