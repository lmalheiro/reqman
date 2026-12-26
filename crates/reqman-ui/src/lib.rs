//! The front end of reqman's editor: the specification as a graph to move
//! through, beside the artifact that the user reads or edits.
//!
//! What it shows and where is worked out by modules that know of no browser,
//! so that the tests run natively. The modules of the page draw it, listen
//! to the user and talk to the editor's server.

pub mod builds;
pub mod drawing;
pub mod index;
pub mod keys;
pub mod marks;
pub mod places;
pub mod route;
pub mod scene;
pub mod skills;
pub mod snippets;
pub mod starts;
pub mod view;

#[cfg(target_arch = "wasm32")]
mod page;
