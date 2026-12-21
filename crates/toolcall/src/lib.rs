//! The fixed steps every tool call goes through.
//!
//! The thin slice has three of the nine steps of design 2.4: the schema check (2), the policy
//! decision (4) and the run (6). The order is fixed in [`Pipeline::execute`] and no step can be
//! skipped. The other steps come with E10.

#[cfg(all(feature = "test-tool", not(debug_assertions)))]
compile_error!(
    "the `test-tool` feature is for tests only: a release build must not contain the test tool"
);

mod pipeline;
mod schema;
// Unit tests have the test tool without the feature; a release build never has it.
#[cfg(any(test, feature = "test-tool"))]
pub mod test_tool;

pub use pipeline::{Pipeline, Tool};
pub use schema::{Kind, Schema};
