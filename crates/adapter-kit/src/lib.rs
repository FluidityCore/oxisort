//! Helpers every game adapter needs and none of them owns: safe file
//! writes, listing mod folders and reading Steam's Workshop update times.
//! Nothing here knows about a particular game.

pub mod files;
pub mod scan;
pub mod workshop;

#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
