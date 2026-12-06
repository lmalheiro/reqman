---
title: Three Ways
---

**A WebAssembly front end in a desktop shell.** The client is a web front end written in Rust, with a framework such as Leptos or the web renderer of Dioxus, and compiled once to WebAssembly. On the desktop, a shell such as Tauri hosts it in the operating system's web view (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux), and gives it, through commands written in Rust, what a browser withholds: local files and repositories, menus, notifications. In a browser, the service delivers the same WebAssembly. This is the stakeholder's wording taken literally: one crate, one WebAssembly build, two hosts. The views are drawn with HTML and SVG, or on a canvas with WebGL.

**One code base, two builds, drawn as a web page.** Dioxus compiles the same components to WebAssembly for the browser, and to a native program for the desktop that drives a web view there. The desktop then runs native Rust, with direct access to files, threads and native libraries, and no WebAssembly. A further renderer of Dioxus, built on its Blitz engine, draws the same components on the GPU without a web view; it was still maturing through 2026.

**One code base, two builds, drawn on the GPU.** Toolkits that draw their own widgets, such as egui, Iced, Slint and Makepad, run natively on the desktop and, compiled to WebAssembly, on a browser canvas through WebGL or WebGPU. The viewer of Rerun, a visualisation tool built on egui, ships to both in this way.
