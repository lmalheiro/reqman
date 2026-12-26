//! A small specification in a repository of its own.

#![allow(dead_code)]

use reqman_editor::server::Server;
use reqman_editor::session::Session;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::thread::JoinHandle;

pub const MAIN: &str = r"\documentclass{report}
\usepackage{reqman}
\title{Fixture Specification}
\begin{document}
\reqmantype{NEED}{stakeholderRequirement}{Need: what someone needs.}
\reqmantype{USE}{useCase}{Use Case: a scenario.}
\reqmantype{DES}{functionalRequirement}{Design: how it works.}
\reqmantype{CHK}{verify}{Test Case: a check.}[terminal]
\reqmantype{IMPL}{requirement}{Implementation: code.}[terminal]

\chapter{Needs}
\input{needs}

\chapter{Designs}
\input{designs}
\end{document}
";

pub const NEEDS: &str = r"% The needs.
\section{Storage}
\label{sec:storage}
Everything starts from \reqref{NEED-STORE.KEEP-01}.

\begin{requirement}{NEED-STORE.KEEP-01}[draft][stakeholderRequirement]{Keep things}
The tool shall keep 100\,\% of the
things it is given.

\reqexpect{refine}{USE-STORE.KEEP-01}{Show someone keeping a thing.}
\reqcover{satisfy}{DES}
\end{requirement}

% ---- what comes next
\section{Search}

\begin{requirement}{NEED-FIND.WORD-01}[draft][stakeholderRequirement]{Find things}
The tool shall find things.

\reqcover{satisfy}{DES}
\end{requirement}

\section{Empty}
Nothing here yet.
";

pub const DESIGNS: &str = r"\section{Store}

\begin{requirement}{DES-STORE.FILE-01}[draft][functionalRequirement]{One file}
The store is a file (\reqref{NEED-STORE.KEEP-01}).

\satisfy{NEED-STORE.KEEP-01}
\reqcover{satisfy}{IMPL}
\reqcover{verify}{CHK}
\end{requirement}

\begin{requirement}{CHK-STORE.FILE-01}[draft][verify]{The file}
Keep a thing, and read the file.

\verify{DES-STORE.FILE-01}
\end{requirement}
";

/// Stands for the toolchain's package where a test is about LaTeX alone, which
/// is done in a moment then.
pub const LIGHT: &str = r"\ProvidesPackage{reqman}
\newcommand\reqmantype[3]{\@ifnextchar[{\reqman@flag}{}}
\def\reqman@flag[#1]{}
\newcommand\reqref[1]{#1}
\newcommand\reqexpect[3]{}
\newcommand\reqcover[2]{}
\newcommand\satisfy[1]{}
\newcommand\verify[1]{}
\NewDocumentEnvironment{requirement}{m O{} O{} m +b}{\par #1 #4: #5}{}
";

pub struct Fixture {
    dir: tempfile::TempDir,
}

impl Fixture {
    pub fn new() -> Fixture {
        let f = Fixture::bare();
        f.git(&["init", "-q", "-b", "main"]);
        f.git(&["add", "-A"]);
        f.git(&["commit", "-q", "-m", "Start"]);
        f
    }

    /// The specification with a package of its own that does next to nothing.
    pub fn light() -> Fixture {
        let f = Fixture::new();
        f.write("doc/reqman.sty", LIGHT);
        f
    }

    /// The same files, in no Git repository.
    pub fn bare() -> Fixture {
        let f = Fixture { dir: tempfile::tempdir().unwrap() };
        f.write("doc/main.tex", MAIN);
        f.write("doc/needs.tex", NEEDS);
        f.write("doc/designs.tex", DESIGNS);
        f.write("src/lib.rs", "// IMPL-STORE-01: satisfy DES-STORE.FILE-01 the file\npub fn keep() {}\n");
        f
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.path().join(path)).unwrap()
    }

    pub fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(self.path())
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.org"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    pub fn open(&self) -> Session {
        Session::open(self.path(), None).unwrap()
    }
}

/// Copies a directory with all that it holds, hidden files included.
pub fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let (path, copied) = (entry.path(), to.join(entry.file_name()));
        if path.is_dir() {
            copy(&path, &copied);
        } else {
            std::fs::copy(&path, copied).unwrap();
        }
    }
}

/// Whether a program is at work in a directory. Only Linux tells.
pub fn at_work_in(dir: &Path) -> bool {
    let dir = dunce::canonicalize(dir).unwrap();
    let programs = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    programs.filter_map(|program| program.path().join("cwd").read_link().ok()).any(|at| at == dir)
}

/// A server at work, which ends with the test.
pub struct Running {
    pub server: Arc<Server>,
    thread: Option<JoinHandle<()>>,
}

impl Running {
    pub fn start(server: Arc<Server>) -> Running {
        let running = server.clone();
        Running { server, thread: Some(std::thread::spawn(move || running.run().unwrap())) }
    }

    pub fn connect(&self) -> TcpStream {
        TcpStream::connect(self.server.local().strip_prefix("http://").unwrap()).unwrap()
    }

    /// Sends a request, whose answer comes back on the connection.
    pub fn send(&self, what: &str, headers: &[(&str, &str)], body: &str) -> TcpStream {
        let mut stream = self.connect();
        let headers: String = headers.iter().map(|(name, value)| format!("{name}: {value}\r\n")).collect();
        let length = body.len();
        let request =
            format!("{what} HTTP/1.1\r\nConnection: close\r\n{headers}Content-Length: {length}\r\n\r\n{body}");
        // In one piece: the server may refuse it before the last one comes.
        stream.write_all(request.as_bytes()).unwrap();
        stream
    }

    /// The status of an answer, and all of it.
    pub fn ask(&self, what: &str, headers: &[(&str, &str)], body: &str) -> (u16, String) {
        answer(self.send(what, headers, body))
    }
}

/// The bytes that come back on a connection.
pub fn bytes(mut stream: TcpStream) -> Vec<u8> {
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    answer
}

/// What comes back on a connection.
pub fn answer(stream: TcpStream) -> (u16, String) {
    let answer = String::from_utf8_lossy(&bytes(stream)).into_owned();
    let status = answer.split(' ').nth(1).and_then(|s| s.parse().ok()).unwrap_or_default();
    (status, answer)
}

/// The value that an answer carries.
pub fn read<T: serde::de::DeserializeOwned>(answer: &str) -> T {
    serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap_or_else(|e| panic!("{e}: {answer}"))
}

impl Drop for Running {
    fn drop(&mut self) {
        self.server.stop();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
