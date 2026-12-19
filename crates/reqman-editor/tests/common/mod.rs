//! A small specification in a repository of its own.

#![allow(dead_code)]

use reqman_editor::session::Session;
use std::path::Path;
use std::process::Command;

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

pub struct Fixture {
    dir: tempfile::TempDir,
}

impl Fixture {
    pub fn new() -> Fixture {
        let f = Fixture { dir: tempfile::tempdir().unwrap() };
        f.write("doc/main.tex", MAIN);
        f.write("doc/needs.tex", NEEDS);
        f.write("doc/designs.tex", DESIGNS);
        f.write("src/lib.rs", "// IMPL-STORE-01: satisfy DES-STORE.FILE-01 the file\npub fn keep() {}\n");
        f.git(&["init", "-q", "-b", "main"]);
        f.git(&["add", "-A"]);
        f.git(&["commit", "-q", "-m", "Start"]);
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
