//! The editor of a specification: forms, text and a graph in a window, over
//! the LaTeX sources.
//!
//! The editor is a program that runs on the user's machine: a local server
//! that reads and writes the sources, and a front end, `reqman-ui`, that it
//! shows in the browser. Nothing leaves the machine, unless its user shares
//! the editor: then the people whom that user lists sign in, through a proxy
//! or a tunnel of that user's.

pub mod access;
pub mod bench;
pub mod builds;
pub mod confine;
pub mod consent;
pub mod data;
pub mod drawing;
pub mod help;
pub mod http;
pub mod log;
pub mod overview;
pub mod pdf;
pub mod problems;
pub mod server;
pub mod session;
pub mod skills;
pub mod start;
pub mod text;
