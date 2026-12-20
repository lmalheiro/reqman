---
title: Reading the Diagrams
---

The diagrams draw Rust as the design has reqman draw it one day ([SDS-CODE.RUSTMAP-01](../artifacts/SDS/CODE.RUSTMAP.md), [SDS-CODE.VIEWKINDS-01](../artifacts/SDS/CODE.VIEWKINDS.md)). [The table of the notation](as-built.reading-the-diagrams.md) says what each sign stands for. The main types are drawn, not all of them.

| In a diagram | In the code |
| --- | --- |
| Package | A crate. In the diagram of the page's modules, a module of one. |
| Class of the kind *struct* | A struct, with its fields and then its methods. |
| Class of the kind *enum* | An enum, with its variants and then its methods. |
| Class of the kind *module* | The functions of a module that belong to no type. |
| Name above a class | The module that holds it, with its crate's name shortened: `core::model` is the file `model.rs` of `reqman-core`. |
| `+`, `~` and `-` before a member | What every crate sees (`pub`), what its own crate sees (`pub(crate)`, `pub(super)`), and what its module alone sees. |
| Arrow with the name of a member | That field, or that variant, holds the class at the arrow's end. With `0..1` it may be missing (`Option`); with `*` it holds many, in a list, a map or a set. |
| Dashed arrow | Any other use, with a word that says which, or the function in which it happens. |
| Three dots | Members that the diagram leaves out. |

*Table: The notation of the diagrams.*

Types stand as in the code, without references, lifetimes, `mut`, `dyn` and the path before a name. A method stands without its result where that is long. A class that appears in several diagrams shows its members in the one of its own part, and three dots in the others.
