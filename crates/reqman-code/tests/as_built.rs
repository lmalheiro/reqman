//! The chapter "As Built" of reqman's specification draws this workspace in
//! UML. These tests compare the two, so that whoever changes the code learns
//! which diagram changes with it: each class with its members, each arrow,
//! each dependency between packages, and each function that a sequence, a
//! state or the text names.
//!
//! `docs/tools/reqman-uml.sty` describes the macros. The machines that the
//! programs run on, and what the sentences say, are for a reader to check.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use syn::{
    Attribute, Fields, FnArg, GenericArgument, Item, Pat, PathArguments, ReturnType, Signature, Type, Visibility,
};

const CHAPTER: &str = "docs/requirements-manager-tool-built.tex";

/// What a diagram writes for what it leaves out.
const DOTS: &str = "…";

fn chapter() -> String {
    read(&root().join(CHAPTER))
}

#[test]
fn classes_are_drawn_as_they_are() {
    none(classes(&chapter(), &Code::read()));
}

#[test]
fn packages_depend_on_each_other_as_drawn() {
    none(packages(&chapter(), &Code::read()));
}

#[test]
fn every_crate_has_its_row() {
    none(table(&chapter(), &Code::read()));
}

#[test]
fn sequences_states_and_text_name_what_there_is() {
    none(names(&chapter(), &Code::read()));
}

#[test]
fn the_chapter_names_the_version() {
    let text = chapter().split_whitespace().collect::<Vec<_>>().join(" ");
    let version = concat!("version ", env!("CARGO_PKG_VERSION"), " of the Rust workspace");
    assert!(text.contains(version), "{CHAPTER} describes another version: look through it, and name this one");
}

/// Each of these changes makes the chapter wrong, and is found.
#[test]
fn a_difference_is_found() {
    let wrong = [
        // A member that the code does not have, has otherwise, or has too.
        (r"\- user: Option<User> \\", r"\- person: Option<User> \\"),
        (r"\- revision: u64 \\", r"\+ revision: u64 \\"),
        (r"\+ dependent: Key \\", r"\+ dependent: Ident \\"),
        ("\\+ position: usize \\\\\n", ""),
        (r"\+ with\_version(version): Ident \\", r"\+ with\_version(number): Ident \\"),
        (r"Deprecated \\", r"Withdrawn \\"),
        ("      \\umlops\n      \\+ artifact(): Option<str> \\\\\n", ""),
        // A class of another kind, or of another module.
        ("{struct}{core::marks}{Mark}", "{enum}{core::marks}{Mark}"),
        ("{struct}{core::marks}{Mark}", "{struct}{core::edits}{Mark}"),
        // An arrow for another field, or for another number of them.
        ("{artifact}{artifacts *}", "{artifact}{records *}"),
        ("{artifact}{artifacts *}", "{artifact}{artifacts}"),
        // Packages.
        ("{mcp}{down=20mm}{ops}", "{mcp}{down=20mm}{core}"),
        (r"\texttt{latex}, \texttt{convert}", r"\texttt{convert}"),
        (r"\reqref{FDS-CODE.SCAN-03}", r"\reqref{FDS-VIEW.DRAW-01}"),
        // Functions.
        ("{admit(head)}", "{admit(body)}"),
        ("{took(saved)}", "{taken(saved)}"),
        (r"{set\_role()}", r"{change\_role()}"),
        (r"\texttt{within()}", r"\texttt{inside()}"),
        (r"\texttt{State::load}", r"\texttt{State::open}"),
    ];
    let (chapter, code) = (chapter(), Code::read());
    for (right, changed) in wrong {
        assert!(chapter.contains(right), "{CHAPTER} no longer holds {right}");
        let text = chapter.replacen(right, changed, 1);
        let found = [classes, packages, table, names].iter().any(|check| !check(&text, &code).is_empty());
        assert!(found, "nothing is said of {changed} in the place of {right}");
    }
}

fn none(faults: Vec<String>) {
    assert!(faults.is_empty(), "{CHAPTER} does not describe the code any more:\n{}\n", faults.join("\n"));
}

// What the code says.

/// A type with its members and its functions, or the functions of a module
/// that belong to no type.
#[derive(Default)]
struct Class {
    kind: &'static str,
    members: Vec<Member>,
    functions: Vec<Function>,
}

/// A field of a struct, or a variant of an enum.
struct Member {
    name: String,
    /// As a diagram writes it, without spaces: `-root:PathBuf`.
    shown: String,
    types: Vec<Type>,
}

struct Function {
    sign: char,
    name: String,
    takes: Vec<(String, Type)>,
    gives: Option<Type>,
}

/// The workspace, by modules such as `core::state`: the path of the file,
/// after the name of its crate without `reqman-`.
#[derive(Default)]
struct Code {
    /// By the module and the name. The functions of a module have no name.
    classes: BTreeMap<(String, String), Class>,
    aliases: HashMap<(String, String), Type>,
    /// The code of each module, without its tests.
    tokens: BTreeMap<String, TokenStream>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // As Git writes them, whatever it did on Windows.
    text.replace("\r\n", "\n")
}

/// The names of the crates, without `reqman-`.
fn crates() -> BTreeSet<String> {
    let dirs = std::fs::read_dir(root().join("crates")).unwrap().map(|d| d.unwrap());
    let dirs = dirs.filter(|d| d.path().join("Cargo.toml").is_file());
    dirs.map(|d| d.file_name().into_string().unwrap().replace("reqman-", "")).collect()
}

/// The Rust files below a directory.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

fn source(name: &str) -> PathBuf {
    root().join("crates").join(format!("reqman-{name}")).join("src")
}

fn is_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|a| a.path().is_ident("cfg") && a.to_token_stream().to_string().contains("test"))
}

fn sign(v: &Visibility) -> char {
    match v {
        Visibility::Public(_) => '+',
        Visibility::Restricted(_) => '~',
        Visibility::Inherited => '-',
    }
}

impl Code {
    fn read() -> Code {
        let mut code = Code::default();
        for name in crates() {
            let src = source(&name);
            for file in files(&src) {
                let inner = file.strip_prefix(&src).unwrap().with_extension("");
                let mut path = vec![name.clone()];
                path.extend(inner.iter().map(|p| p.to_str().unwrap().to_string()));
                if ["lib", "main", "mod"].contains(&path[path.len() - 1].as_str()) {
                    path.pop();
                }
                let parsed = syn::parse_file(&read(&file)).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
                code.add(&path.join("::"), &parsed.items);
            }
        }
        code.gather();
        code
    }

    /// A module may hold functions of a type of the module around it. They
    /// are that type's.
    fn gather(&mut self) {
        let strays: Vec<_> = self.classes.iter().filter(|(_, c)| c.kind.is_empty()).map(|(at, _)| at.clone()).collect();
        for at in strays {
            let Some((around, _)) = at.0.rsplit_once("::") else { continue };
            let home = (around.to_string(), at.1.clone());
            if self.classes.contains_key(&home) {
                let functions = self.classes.remove(&at).unwrap().functions;
                self.classes.get_mut(&home).unwrap().functions.extend(functions);
            }
        }
    }

    fn add(&mut self, module: &str, items: &[Item]) {
        let at = |name: String| (module.to_string(), name);
        for item in items {
            let (attributes, class) = match item {
                Item::Struct(s) => (&s.attrs, Some((s.ident.to_string(), "struct", fields(&s.fields)))),
                Item::Enum(e) => {
                    (&e.attrs, Some((e.ident.to_string(), "enum", e.variants.iter().map(variant).collect())))
                }
                Item::Mod(m) => (&m.attrs, None),
                Item::Type(t) => {
                    self.aliases.insert(at(t.ident.to_string()), (*t.ty).clone());
                    (&t.attrs, None)
                }
                Item::Fn(f) if !is_test(&f.attrs) => {
                    let own = self.classes.entry(at(String::new())).or_default();
                    own.kind = "module";
                    own.functions.push(function(&f.vis, &f.sig));
                    (&f.attrs, None)
                }
                _ => (&Vec::new(), None),
            };
            if is_test(attributes) {
                continue;
            }
            if let Some((name, kind, members)) = class {
                let held = self.classes.entry(at(name)).or_default();
                (held.kind, held.members) = (kind, members);
            }
            if let Item::Impl(i) = item
                && i.trait_.is_none()
                && let Type::Path(p) = &*i.self_ty
            {
                let name = p.path.segments.last().unwrap().ident.to_string();
                let methods = i.items.iter().filter_map(|m| match m {
                    syn::ImplItem::Fn(f) => Some(function(&f.vis, &f.sig)),
                    _ => None,
                });
                self.classes.entry(at(name)).or_default().functions.extend(methods);
            }
            self.tokens.entry(module.to_string()).or_default().extend(item.to_token_stream());
        }
    }

    /// The modules at the top of a crate.
    fn modules(&self, name: &str) -> BTreeSet<String> {
        let inner = self.tokens.keys().filter_map(|m| m.strip_prefix(name)?.strip_prefix("::"));
        inner.map(|m| m.split("::").next().unwrap().to_string()).collect()
    }

    /// Whether a module's code has a word in it.
    fn names(&self, module: &str, word: &str) -> bool {
        self.tokens.get(module).is_some_and(|t| words(t.clone()).iter().any(|w| w == word))
    }

    fn type_named(&self, name: &str) -> bool {
        self.classes.keys().any(|(_, n)| n == name) || self.aliases.keys().any(|(_, n)| n == name)
    }

    fn functions_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Function> {
        self.classes.values().flat_map(|c| &c.functions).filter(move |f| f.name == name)
    }

    /// How many of a class something of a type holds, as an arrow says it, or
    /// none if the type does not name the class.
    fn holds(&self, module: &str, t: &Type, class: &str) -> Option<&'static str> {
        let path = match t {
            Type::Path(p) => p.path.segments.last()?,
            Type::Reference(r) => return self.holds(module, &r.elem, class),
            Type::Slice(s) => return self.holds(module, &s.elem, class).map(|_| "*"),
            Type::Tuple(t) => return t.elems.iter().find_map(|t| self.holds(module, t, class)),
            _ => return None,
        };
        if path.ident == class {
            return Some("");
        }
        if let Some(alias) = self.aliases.get(&(module.to_string(), path.ident.to_string())) {
            return self.holds(module, alias, class);
        }
        let PathArguments::AngleBracketed(inner) = &path.arguments else { return None };
        let held = inner.args.iter().find_map(|a| match a {
            GenericArgument::Type(t) => self.holds(module, t, class),
            _ => None,
        })?;
        Some(match path.ident.to_string().as_str() {
            "Vec" | "VecDeque" | "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet" => "*",
            "Option" if held.is_empty() => "0..1",
            _ => held,
        })
    }
}

fn fields(fields: &Fields) -> Vec<Member> {
    let one = |(i, f): (usize, &syn::Field)| {
        let name = f.ident.as_ref().map_or_else(|| i.to_string(), |n| n.to_string());
        Member { shown: format!("{}{name}:{}", sign(&f.vis), plain(&f.ty)), name, types: vec![f.ty.clone()] }
    };
    fields.iter().enumerate().map(one).collect()
}

fn variant(v: &syn::Variant) -> Member {
    let data = |f: &syn::Field| match &f.ident {
        Some(name) => format!("{name}:{}", plain(&f.ty)),
        None => plain(&f.ty),
    };
    let data = v.fields.iter().map(data).collect::<Vec<_>>().join(",");
    let shown = match &v.fields {
        Fields::Named(_) => format!("{}{{{data}}}", v.ident),
        Fields::Unnamed(_) => format!("{}({data})", v.ident),
        Fields::Unit => v.ident.to_string(),
    };
    Member { name: v.ident.to_string(), shown, types: v.fields.iter().map(|f| f.ty.clone()).collect() }
}

fn function(visibility: &Visibility, s: &Signature) -> Function {
    let takes = s.inputs.iter().filter_map(|a| match a {
        FnArg::Receiver(_) => None,
        FnArg::Typed(t) => {
            let name = if let Pat::Ident(p) = &*t.pat { p.ident.to_string() } else { plain(&t.pat) };
            Some((name, (*t.ty).clone()))
        }
    });
    let gives = match &s.output {
        ReturnType::Type(_, t) => Some((**t).clone()),
        ReturnType::Default => None,
    };
    Function { sign: sign(visibility), name: s.ident.to_string(), takes: takes.collect(), gives }
}

impl Function {
    /// Whether a diagram that writes these arguments means this function. It
    /// may leave out the last ones.
    fn takes(&self, arguments: &str) -> bool {
        let given: Vec<&str> = arguments.split(',').map(str::trim).filter(|a| !a.is_empty()).collect();
        let names = self.takes.iter().map(|(name, _)| name);
        match given.split_last() {
            Some((last, given)) if *last == DOTS => given.iter().zip(names).all(|(a, b)| a == b),
            _ => given.len() == self.takes.len() && given.iter().zip(names).all(|(a, b)| a == b),
        }
    }

    /// Whether a diagram's line is this function, with its result or without.
    fn is(&self, row: &str) -> bool {
        let Some((head, rest)) = row.split_once('(') else { return false };
        let Some((arguments, result)) = rest.split_once(')') else { return false };
        let result = result.strip_prefix(':');
        head == format!("{}{}", self.sign, self.name)
            && self.takes(arguments)
            && result.is_none_or(|r| self.gives.as_ref().is_some_and(|t| plain(t) == r))
    }
}

/// Code as a diagram writes it: without spaces, references, lifetimes,
/// `mut`, `dyn` and the path before a name.
fn plain(code: &impl ToTokens) -> String {
    fn walk(tokens: TokenStream, out: &mut Vec<String>) {
        let mut tokens = tokens.into_iter();
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Group(g) => {
                    let (open, close) = match g.delimiter() {
                        Delimiter::Parenthesis => ("(", ")"),
                        Delimiter::Bracket => ("[", "]"),
                        Delimiter::Brace => ("{", "}"),
                        Delimiter::None => ("", ""),
                    };
                    out.push(open.to_string());
                    walk(g.stream(), out);
                    if out.last().is_some_and(|last| last == ",") {
                        out.pop();
                    }
                    out.push(close.to_string());
                }
                TokenTree::Punct(p) if p.as_char() == '&' => {}
                TokenTree::Punct(p) if p.as_char() == '\'' => drop(tokens.next()),
                TokenTree::Punct(p) if p.as_char() == ':' && p.spacing() == Spacing::Joint => {
                    tokens.next();
                    out.pop();
                }
                TokenTree::Ident(i) if i == "mut" || i == "dyn" => {}
                other => out.push(other.to_string()),
            }
        }
    }
    let mut out = Vec::new();
    walk(code.to_token_stream(), &mut out);
    out.concat().replace("<>", "").replace("<,", "<")
}

/// The names in code, and its signs, in their order.
fn words(tokens: TokenStream) -> Vec<String> {
    let mut out = Vec::new();
    for token in tokens {
        match token {
            TokenTree::Group(g) => {
                out.push("(".to_string());
                out.extend(words(g.stream()));
                out.push(")".to_string());
            }
            other => out.push(other.to_string()),
        }
    }
    out
}

// What the chapter says.

/// A macro at the start of a line, or the start of an environment.
struct Macro<'a> {
    name: &'a str,
    arguments: Vec<&'a str>,
}

impl<'a> Macro<'a> {
    fn parse(line: &'a str) -> Option<Macro<'a>> {
        let rest = line.trim_start().strip_prefix('\\')?;
        let (name, mut rest) = rest.split_at(rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len()));
        let mut arguments = Vec::new();
        while rest.starts_with(['{', '[']) {
            let (mut depth, mut escaped) = (0, false);
            let end = rest.find(|c: char| {
                match c {
                    _ if escaped => {}
                    '{' | '[' => depth += 1,
                    '}' | ']' => depth -= 1,
                    _ => {}
                }
                escaped = c == '\\' && !escaped;
                depth == 0
            })?;
            if rest.starts_with('{') {
                arguments.push(&rest[1..end]);
            }
            rest = &rest[end + 1..];
        }
        let name = if name == "begin" && !arguments.is_empty() { arguments.remove(0) } else { name };
        Some(Macro { name, arguments })
    }
}

#[derive(Default)]
struct Picture<'a> {
    classes: Vec<Drawn<'a>>,
    /// The packages, by their nodes: the name of each, and its words.
    packages: HashMap<&'a str, (&'a str, &'a str)>,
    arrows: Vec<Arrow<'a>>,
    label: &'a str,
}

/// A class in a diagram.
struct Drawn<'a> {
    line: usize,
    node: &'a str,
    kind: &'a str,
    module: &'a str,
    name: String,
    /// The lines of its members, and those of its functions, without spaces.
    rows: [Vec<String>; 2],
}

struct Arrow<'a> {
    line: usize,
    /// For a field or a variant. Any other arrow is for a use.
    field: bool,
    from: &'a str,
    to: &'a str,
    words: String,
}

/// LaTeX as it shows.
fn unescape(text: &str) -> String {
    text.replace(r"\dots", DOTS).replace(r"\\", " ").replace('\\', "")
}

/// The box at the end of an arrow, such as `page` in
/// `[xshift=8mm]page.south west |- plain.north`.
fn boxes(place: &str) -> Vec<&str> {
    let mut places = vec![place];
    for way in ["|-", "-|", "--"] {
        places = places.iter().flat_map(|p| p.split(way)).collect();
    }
    let one = |p: &&str| p.rsplit(']').next().unwrap().trim().len();
    places.iter().map(|p| &p[p.len() - one(p)..]).map(|p| p.split('.').next().unwrap()).collect()
}

fn pictures(text: &str) -> Vec<Picture<'_>> {
    let (mut out, mut picture) = (Vec::new(), None::<Picture>);
    let mut open: Option<(Drawn, bool)> = None;
    for (i, line) in text.lines().enumerate() {
        let row = line.trim();
        if let Some((mut class, mut functions)) = open.take() {
            if row == r"\end{umlclass}" {
                picture.as_mut().unwrap().classes.push(class);
                continue;
            }
            if row == r"\umlops" {
                functions = true;
            } else {
                let row = unescape(&row.replace(r"\\", "").replace(r"\~", "~"));
                class.rows[usize::from(functions || class.kind == "module")].push(row.split_whitespace().collect());
            }
            open = Some((class, functions));
            continue;
        }
        let Some(m) = Macro::parse(line) else { continue };
        match (m.name, m.arguments.as_slice()) {
            ("tikzpicture", _) => picture = Some(Picture::default()),
            ("label", [label]) => {
                if let Some(p) = picture.take() {
                    out.push(Picture { label, ..p });
                }
            }
            ("umlclass", [node, _, kind, module, name]) => {
                let class = Drawn { line: i + 1, node, kind, module, name: unescape(name), rows: Default::default() };
                open = Some((class, false));
            }
            ("umlpackage", [node, _, name, words]) => {
                picture.as_mut().unwrap().packages.insert(node, (name, words));
            }
            ("umlhas" | "umluses", [from, _, to, words]) => picture.as_mut().unwrap().arrows.push(Arrow {
                line: i + 1,
                field: m.name == "umlhas",
                from: boxes(from)[0],
                to: boxes(to).pop().unwrap(),
                words: unescape(words),
            }),
            _ => {}
        }
    }
    out
}

impl Drawn<'_> {
    fn find<'a>(&self, code: &'a Code) -> Option<&'a Class> {
        code.classes.get(&self.key()).filter(|c| c.kind == self.kind)
    }

    /// The module and the name. A module stands under the one that holds it,
    /// or under itself at the root of its crate.
    fn key(&self) -> (String, String) {
        match self.kind {
            "module" if self.module == self.name => (self.name.clone(), String::new()),
            "module" => (format!("{}::{}", self.module, self.name), String::new()),
            _ => (self.module.to_string(), self.name.clone()),
        }
    }
}

// The comparison.

fn classes(text: &str, code: &Code) -> Vec<String> {
    let mut faults = Vec::new();
    for picture in pictures(text) {
        for class in &picture.classes {
            let mut fault = |what: String| faults.push(format!("line {}: {}: {what}", class.line, class.name));
            let Some(real) = class.find(code) else {
                fault(format!("there is no such {} in {}", class.kind, class.module));
                continue;
            };
            let arrows = picture.arrows.iter().filter(|a| a.field && a.from == class.node);
            let arrows: BTreeSet<&str> = arrows.map(|a| a.words.split(' ').next().unwrap()).collect();
            let [members, functions] = &class.rows;

            let is = |row: &str, m: &Member| {
                let part = row.strip_suffix("{…}").map(|name| format!("{name}{{"));
                row == m.shown
                    || part.is_some_and(|p| m.shown.starts_with(&p))
                    || (row == m.name && arrows.contains(row))
            };
            for row in members.iter().filter(|r| *r != DOTS) {
                if !real.members.iter().any(|m| is(row, m)) {
                    fault(format!("it has no {row}"));
                }
            }
            let drawn = |m: &&Member| arrows.contains(m.name.as_str()) || members.iter().any(|r| is(r, m));
            let left: Vec<&str> = real.members.iter().filter(|m| !drawn(m)).map(|m| m.name.as_str()).collect();
            let dots = members.iter().any(|r| r == DOTS);
            if dots == left.is_empty() {
                fault(format!("it has dots: {dots}, and leaves out {left:?}"));
            }

            for row in functions.iter().filter(|r| *r != DOTS) {
                if !real.functions.iter().any(|f| f.is(row)) {
                    fault(format!("it has no {row}"));
                }
            }
            // A function may have a variant for each system.
            let drawn = real.functions.iter().filter(|f| functions.iter().any(|r| f.is(r)));
            let drawn: BTreeSet<&str> = drawn.map(|f| f.name.as_str()).collect();
            let left = real.functions.iter().filter(|f| f.sign == '+').map(|f| f.name.as_str());
            let left: Vec<&str> = left.filter(|name| !drawn.contains(name)).collect();
            let dots = functions.iter().any(|r| r == DOTS);
            // The dots of a class without functions stand for those too.
            let hidden = functions.is_empty() && members.iter().any(|r| r == DOTS);
            if !hidden && dots == left.is_empty() {
                fault(format!("its functions have dots: {dots}, and leave out {left:?}"));
            }
        }
        for arrow in &picture.arrows {
            let end = |node: &str| picture.classes.iter().find(|c| c.node == node);
            let (Some(from), Some(to)) = (end(arrow.from), end(arrow.to)) else { continue };
            let (Some(one), Some(other)) = (from.find(code), to.find(code)) else { continue };
            let mut fault = |what: &str| {
                faults.push(format!("line {}: from {} to {}: {what} {}", arrow.line, from.name, to.name, arrow.words));
            };
            let module = from.key().0;
            if arrow.field {
                let (name, number) = arrow.words.split_once(' ').unwrap_or((&arrow.words, ""));
                let member = one.members.iter().find(|m| m.name == name);
                let held = member.and_then(|m| m.types.iter().find_map(|t| code.holds(&module, t, &to.name)));
                if held != Some(number) {
                    fault(&format!("the code has {held:?}, and not"));
                }
                continue;
            }
            let named = |t: &Type| words(t.to_token_stream()).contains(&to.name);
            let holds = match arrow.words.strip_suffix("()") {
                Some(name) => one.functions.iter().chain(&other.functions).any(|f| f.name == name),
                None if arrow.words == "takes" => one.functions.iter().any(|f| f.takes.iter().any(|(_, t)| named(t))),
                None if arrow.words == "gives" => one.functions.iter().any(|f| f.gives.as_ref().is_some_and(named)),
                None => true,
            };
            if !holds || !code.names(&module, &to.name) {
                fault("the code does not have it:");
            }
        }
    }
    faults
}

fn packages(text: &str, code: &Code) -> Vec<String> {
    let mut faults = Vec::new();
    let pictures = pictures(text);
    let mut compare = |label: &str, real: BTreeSet<(String, String)>| {
        let picture = pictures.iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no picture {label}"));
        let name = |node: &str| picture.packages.get(node).map(|(name, _)| name.replace("reqman-", ""));
        let drawn = picture.arrows.iter().filter_map(|a| Some((name(a.from)?, name(a.to)?)));
        let drawn: BTreeSet<(String, String)> = drawn.collect();
        for (a, b) in real.symmetric_difference(&drawn) {
            let which = if drawn.contains(&(a.clone(), b.clone())) { "only drawn" } else { "not drawn" };
            faults.push(format!("{label}: that {a} uses {b} is {which}"));
        }
    };

    let mut real = BTreeSet::new();
    for name in crates() {
        let manifest = read(&root().join("crates").join(format!("reqman-{name}")).join("Cargo.toml"));
        let mut counts = false;
        for line in manifest.lines() {
            if line.starts_with('[') {
                counts = line.ends_with("dependencies]") && !line.contains("dev-") && !line.contains("build-");
            } else if let Some(other) = line.strip_prefix("reqman-").filter(|_| counts) {
                real.insert((name.clone(), other.split([' ', '.', '=']).next().unwrap().to_string()));
            }
        }
        // The page is built into the program that serves it.
        let build = root().join("crates").join(format!("reqman-{name}")).join("build.rs");
        if build.is_file() {
            let build = read(&build);
            let built =
                crates().into_iter().filter(|other| build.contains(&format!("\"--package\", \"reqman-{other}\"")));
            real.extend(built.map(|other| (name.clone(), other)));
        }
    }
    compare("fig:built-crates", real);

    // The modules of the page that need no browser, and what the others use
    // of the crates beside them.
    let mut real = BTreeSet::new();
    let plain: BTreeSet<String> = code.modules("ui").into_iter().filter(|m| m != "page").collect();
    for (module, tokens) in &code.tokens {
        let Some(module) = module.strip_prefix("ui::") else { continue };
        let words = words(tokens.clone());
        for other in ["api", "layout"] {
            if words.contains(&format!("reqman_{other}")) {
                let from = if plain.contains(module) { module } else { "ui::page" };
                real.insert((from.to_string(), other.to_string()));
            }
        }
        if plain.contains(module) {
            let uses = used(&words).into_iter().filter(|m| plain.contains(m));
            real.extend(uses.map(|other| (module.to_string(), other)));
        }
    }
    compare("fig:built-page-modules", real);

    let page = pictures.iter().find(|p| p.label == "fig:built-page-modules").and_then(|p| p.packages.get("page"));
    let drawn: BTreeSet<String> = page.map(|(_, words)| typewriter(words)).into_iter().flatten().collect();
    let mut real = code.modules("ui::page");
    real.insert("page".to_string());
    if drawn != real {
        faults.push(format!("the modules under page are {real:?}, and not {drawn:?}"));
    }
    faults
}

/// The modules that code names after `crate::`, one by one or in a group.
fn used(words: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (i, _) in words.iter().enumerate().filter(|(_, w)| *w == "crate") {
        let rest = words[i + 1..].iter().skip_while(|w| *w == ":");
        let (mut depth, mut first) = (0, true);
        for word in rest {
            match word.as_str() {
                "(" => depth += 1,
                ")" => depth -= 1,
                "," if depth == 1 => first = true,
                name if first && depth <= 1 => {
                    out.insert(name.to_string());
                    first = false;
                }
                _ => {}
            }
            if depth <= 0 && !first {
                break;
            }
        }
    }
    out
}

/// What stands in the type of a typewriter.
fn typewriter(text: &str) -> Vec<String> {
    text.split(r"\texttt{").skip(1).filter_map(|t| t.split_once('}')).map(|(t, _)| unescape(t)).collect()
}

/// The table of the crates: each with its modules, and with designs that the
/// markers in its code name.
fn table(text: &str, code: &Code) -> Vec<String> {
    let (mut faults, mut rows) = (Vec::new(), BTreeSet::new());
    for (i, line) in text.lines().enumerate() {
        let cells: Vec<&str> = line.split(" &").collect();
        let [name, modules, what] = cells[..] else { continue };
        let Some(name) = name.strip_prefix(r"\texttt{reqman-").and_then(|n| n.strip_suffix('}')) else { continue };
        rows.insert(name.to_string());
        let drawn: BTreeSet<String> = typewriter(modules).into_iter().collect();
        if drawn != code.modules(name) {
            faults.push(format!("line {}: the modules of {name} are {:?}", i + 1, code.modules(name)));
        }
        let code: String = files(&source(name)).iter().map(|f| read(f)).collect();
        for design in what.split(r"\reqref{").skip(1).filter_map(|t| t.split_once('}')).map(|(id, _)| id) {
            if !code.contains(&format!(": satisfy {design}")) {
                faults.push(format!("line {}: no marker of {name} names {design}", i + 1));
            }
        }
    }
    if rows != crates() {
        faults.push(format!("the table of the crates has {rows:?}"));
    }
    faults
}

/// The functions and the types that sequences, states and sentences name.
fn names(text: &str, code: &Code) -> Vec<String> {
    let mut faults = Vec::new();
    let mut instances: HashMap<&str, &str> = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let mut fault = |what: String| faults.push(format!("line {}: {what}", i + 1));
        let m = Macro::parse(line);
        match m.as_ref().map(|m| (m.name, m.arguments.as_slice())) {
            Some(("newinst", [node, name])) => {
                instances.insert(node, name);
                if camel(name) && !code.type_named(name) {
                    fault(format!("there is no {name}"));
                }
            }
            Some(("call" | "umlmess", [from, words, to, rest @ ..])) => {
                let (words, ends) = (unescape(words), [instances[from], instances[to]]);
                for (name, arguments) in called(&words) {
                    let there = |((module, class), c): (&(String, String), &Class)| {
                        let here =
                            |end: &&str| class == *end || format!("::{module}::").contains(&format!("::{end}::"));
                        ends.iter().any(here) && c.functions.iter().any(|f| f.name == name && f.takes(arguments))
                    };
                    if !code.classes.iter().any(there) {
                        fault(format!("neither {} nor {} has {name}({arguments})", ends[0], ends[1]));
                    }
                }
                let given = rest.iter().flat_map(|r| r.split([' ', ',']));
                given.filter(|w| camel(w) && !code.type_named(w)).for_each(|w| fault(format!("there is no {w}")));
            }
            Some(("umlgoes" | "umlstate" | "node", _)) => {
                for (name, _) in called(&unescape(line)) {
                    if code.functions_named(name).next().is_none() {
                        fault(format!("there is no function {name}()"));
                    }
                }
            }
            _ => {}
        }
    }
    // A sentence may go over the end of a line.
    for name in typewriter(&text.split_whitespace().collect::<Vec<_>>().join(" ")) {
        let there = if let Some(function) = name.strip_suffix("()") {
            code.functions_named(function).next().is_some()
        } else if let Some((class, function)) = name.split_once("::").filter(|(class, _)| camel(class)) {
            code.classes.iter().any(|((_, n), c)| n == class && c.functions.iter().any(|f| f.name == function))
        } else if name.contains("::") {
            code.tokens.contains_key(&name)
        } else if let Some(name) = name.strip_prefix("reqman-") {
            crates().contains(name)
        } else {
            !camel(&name) || name == "Option" || code.type_named(&name)
        };
        if !there {
            faults.push(format!("the text names {name}, which is not there"));
        }
    }
    faults
}

/// Whether a word is the name of a type.
fn camel(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase())
        && word.contains(|c: char| c.is_ascii_lowercase())
        && word.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Each `name(arguments)` in a text.
fn called(text: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    for (at, _) in text.match_indices('(') {
        let before = text[..at].rfind(|c: char| !c.is_ascii_alphanumeric() && c != '_').map_or(0, |i| i + 1);
        if before < at
            && let Some((arguments, _)) = text[at + 1..].split_once(')')
        {
            out.push((&text[before..at], arguments));
        }
    }
    out
}
