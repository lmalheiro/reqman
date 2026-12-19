//! The editor of a specification: forms, text and a graph in a window, over
//! the LaTeX sources.
//!
//! The editor is a program that runs on the user's machine: a local server
//! that reads and writes the sources, and a front end, `reqman-ui`, that it
//! shows in the browser. Nothing leaves the machine.

pub mod drawing;
pub mod overview;
pub mod problems;
pub mod server;
pub mod session;
pub mod text;
