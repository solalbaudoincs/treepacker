// src/profiling.rs

#[cfg(feature = "profiling")]
#[macro_export]
macro_rules! profile {
    ($name:expr) => {
        coarse_prof::profile!($name)
    };
}

#[cfg(not(feature = "profiling"))]
#[macro_export]
macro_rules! profile {
    ($name:expr) => {};
}
