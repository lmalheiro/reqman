//! Formulas, written in the notation of LaTeX's mathematics, set as MathML
//! Core: the mathematics of HTML, which browsers lay out themselves
//! (FDS-VIEW.FORMULA-01).
//!
//! The reading is TeX's: a power or an index takes one character or one
//! group, a letter is a variable, set in italics, a digit belongs to a number,
//! and a macro takes its arguments. So `10^38` comes out as TeX sets it, a
//! power of 3 followed by an 8. A formula that holds anything this module does
//! not know, such as a macro of the project's own, is not set: it stays as
//! written, and the reason names what it holds.

// IMP-CORE.MATH-01: satisfy FDS-VIEW.FORMULA-01 partial: steps 2 and 3, the failures and the invariants; render.rs puts the formulas into the HTML and the plain text, and the style sheets of the clients choose the font

use crate::render::escape_html;
use std::fmt::Write;

/// What a formula holds that this module does not know, in words such as
/// “`\foo`” or “a brace that does not close”.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unknown(pub String);

fn unknown(what: impl Into<String>) -> Unknown {
    Unknown(what.into())
}

/// How deep groups, arguments and environments may nest. A formula needs a
/// few levels; a text sent to a shared editor may hold any number of them.
const DEEPEST: usize = 40;

/// A formula as MathML, or what it holds that this module does not know.
/// Nothing of the formula goes into an attribute: its text is escaped
/// character data, and every attribute is one of this module's own.
pub fn mathml(source: &str, display: bool) -> Result<String, Unknown> {
    let node = Reader::new(source).formula(display)?;
    let mut out = String::from(if display { "<math display=\"block\">" } else { "<math>" });
    node.write(&mut out);
    out.push_str("</math>");
    Ok(out)
}

/// A formula in a page: set, or else as written, in the font of code, with
/// what reqman does not know in its tip.
pub fn html(source: &str, display: bool) -> String {
    match mathml(source, display) {
        Ok(set) if display => format!("<span class=\"formula\">{set}</span>"),
        Ok(set) => set,
        Err(Unknown(what)) => {
            let fence = if display { "$$" } else { "$" };
            format!(
                "<code class=\"formula unknown{}\" title=\"{}\">{}</code>",
                if display { " display" } else { "" },
                escape_html(&format!("Shown as written: reqman does not know {what}.")),
                escape_html(&format!("{fence}{}{fence}", source.trim())),
            )
        }
    }
}

/// A formula as a line of plain text, such as `1.7 × 10^38`, for search and
/// for the places that take no MathML. One that cannot be read stays as
/// written.
pub fn text(source: &str) -> String {
    match Reader::new(source).formula(true) {
        Ok(node) => {
            let mut out = String::new();
            node.line(&mut out);
            squeeze(&out)
        }
        Err(_) => squeeze(source),
    }
}

/// Whether plain text marks a superscript or a subscript of text that
/// follows `before` by `^` or `_`, as in `10^38` and `H_2O`. A symbol, such as
/// `®`, and the ending of an ordinal number, as in `1st`, read as well on the
/// line.
pub fn marks_script(before: Option<char>, script: &str, superscript: bool) -> bool {
    const ORDINALS: [&str; 10] = ["st", "nd", "rd", "th", "o", "a", "os", "as", "er", "e"];
    let symbol = !script.chars().any(char::is_alphanumeric);
    let ordinal = superscript && before.is_some_and(|c| c.is_ascii_digit()) && ORDINALS.contains(&script);
    !(symbol || ordinal)
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    Row(Vec<Node>),
    Number(String),
    /// A variable, or a word of a name. `upright` where TeX sets a single
    /// letter so, as `\Gamma` or `\mathrm{d}`.
    Ident { text: String, upright: bool },
    Op(Op),
    /// A function's name, such as `log`, and where its scripts go.
    Function { name: String, limits: Limits },
    Text { text: String, style: TextStyle },
    Space(&'static str),
    Scripts { base: Box<Node>, sub: Option<Box<Node>>, sup: Option<Box<Node>> },
    Frac { num: Box<Node>, den: Box<Node>, line: bool, display: Option<bool> },
    Root { body: Box<Node>, index: Option<Box<Node>> },
    /// A mark or a part above a base. `limits` where scripts go above and
    /// below it, as for `\overbrace`.
    Over { base: Box<Node>, over: Box<Node>, accent: bool, limits: Option<Limits> },
    Under { base: Box<Node>, under: Box<Node>, accent: bool, limits: Option<Limits> },
    /// What `\left` and `\right` enclose, and the delimiters of a matrix.
    Fenced { open: Option<Op>, body: Box<Node>, close: Option<Op> },
    Table { rows: Vec<Vec<Node>>, columns: Columns, display: bool },
    /// What `\displaystyle` and its kin set, from where they stand.
    Style { display: bool, level: u8, body: Box<Node> },
    Phantom { body: Box<Node>, keeps: Keeps },
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Op {
    text: String,
    /// Whether it grows with what it encloses; `None` leaves that to the
    /// browser's dictionary of operators.
    stretchy: Option<bool>,
    /// The height that `\big` and its kin give a delimiter.
    size: Option<&'static str>,
    /// No space on either side, as TeX gives an ordinary symbol such as `/`.
    tight: bool,
    /// Where the scripts of a large operator go. `None` for an operator that
    /// takes no limits.
    limits: Option<Limits>,
}

/// Where the scripts of an operator go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Limits {
    /// Beside it, as for an integral.
    Beside,
    /// Above and below it in a display, and beside it in a line, as for `\sum`.
    Display,
    /// Above and below it everywhere, as after `\limits`.
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextStyle {
    Normal,
    Italic,
    Bold,
    Mono,
    Sans,
}

/// How the columns of a table are aligned.
#[derive(Clone, Debug, PartialEq)]
enum Columns {
    Center,
    Left,
    /// Right and left in turn, as `align` has them about each `&`.
    Pairs,
    Given(Vec<&'static str>),
}

/// What of its body a phantom keeps: its size, or its height or its width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keeps {
    Both,
    Height,
    Width,
}

/// The alphabets of `\mathbf` and its kin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Font {
    Roman,
    Bold,
    Italic,
    BoldItalic,
    Script,
    Fraktur,
    DoubleStruck,
    Sans,
    Mono,
}

impl Node {
    fn row(mut nodes: Vec<Node>) -> Node {
        if nodes.len() == 1 {
            nodes.remove(0)
        } else {
            Node::Row(nodes)
        }
    }

    fn op(text: &str) -> Node {
        Node::Op(Op { text: text.to_string(), ..Op::default() })
    }

    fn ident(text: impl Into<String>, upright: bool) -> Node {
        Node::Ident { text: text.into(), upright }
    }

    fn is_empty(&self) -> bool {
        matches!(self, Node::Row(nodes) if nodes.is_empty())
    }

    /// Where the scripts of this node go.
    fn limits(&self) -> Limits {
        match self {
            Node::Op(op) => op.limits.unwrap_or(Limits::Beside),
            Node::Function { limits, .. } => *limits,
            Node::Over { limits, .. } | Node::Under { limits, .. } => limits.unwrap_or(Limits::Beside),
            _ => Limits::Beside,
        }
    }

    /// Takes `\limits` or `\nolimits`, if this is what TeX lets take them.
    fn set_limits(&mut self, to: Limits) -> bool {
        match self {
            Node::Op(Op { limits: limits @ Some(_), .. }) => *limits = Some(to),
            Node::Function { limits, .. } => *limits = to,
            Node::Over { limits: limits @ Some(_), .. } | Node::Under { limits: limits @ Some(_), .. } => {
                *limits = Some(to)
            }
            _ => return false,
        }
        true
    }

    fn is_function(&self) -> bool {
        match self {
            Node::Function { .. } => true,
            Node::Scripts { base, .. } => base.is_function(),
            _ => false,
        }
    }

    /// Whether this opens a parenthesis, after which a function's name takes
    /// no space.
    fn opens(&self) -> bool {
        match self {
            Node::Op(op) => ["(", "[", "{", "⟨", "⌊", "⌈", "|", "‖"].contains(&op.text.as_str()),
            Node::Fenced { open, .. } => open.is_some(),
            Node::Scripts { base, .. } => base.opens(),
            _ => false,
        }
    }

    fn write(&self, out: &mut String) {
        match self {
            Node::Row(nodes) if nodes.len() == 1 => nodes[0].write(out),
            Node::Row(nodes) => {
                out.push_str("<mrow>");
                write_row(nodes, out);
                out.push_str("</mrow>");
            }
            Node::Number(number) => element(out, "mn", "", number),
            Node::Ident { text, upright } => {
                let normal = *upright && text.chars().count() == 1;
                element(out, "mi", if normal { " mathvariant=\"normal\"" } else { "" }, text);
            }
            Node::Op(op) => op.write(out, None),
            Node::Function { name, .. } => element(out, "mi", "", name),
            Node::Text { text, style } => {
                // Spaces at the edges of a text would be dropped.
                let edges = |c: char| if c == ' ' { '\u{a0}' } else { c };
                let mut text: Vec<char> = text.chars().collect();
                if let Some(c) = text.first_mut() {
                    *c = edges(*c);
                }
                if let Some(c) = text.last_mut() {
                    *c = edges(*c);
                }
                element(out, "mtext", style.attribute(), &text.into_iter().collect::<String>());
            }
            Node::Space(width) => {
                let _ = write!(out, "<mspace width=\"{width}\"/>");
            }
            Node::Scripts { base, sub, sup } => {
                let limits = base.limits();
                let tag = match (limits == Limits::Beside, sub.is_some(), sup.is_some()) {
                    (true, true, true) => "msubsup",
                    (true, true, false) => "msub",
                    (true, false, _) => "msup",
                    (false, true, true) => "munderover",
                    (false, true, false) => "munder",
                    (false, false, _) => "mover",
                };
                let _ = write!(out, "<{tag}>");
                match base.as_ref() {
                    Node::Op(op) if limits != Limits::Beside => op.write(out, Some(limits == Limits::Display)),
                    Node::Function { name, .. } if limits != Limits::Beside => {
                        let op = Op { text: name.clone(), tight: true, ..Op::default() };
                        op.write(out, Some(limits == Limits::Display));
                    }
                    base => base.write(out),
                }
                for script in [sub, sup].into_iter().flatten() {
                    script.write(out);
                }
                let _ = write!(out, "</{tag}>");
            }
            Node::Frac { num, den, line, display } => {
                let mut attributes = String::new();
                if !line {
                    attributes.push_str(" linethickness=\"0\"");
                }
                if let Some(display) = display {
                    let _ = write!(attributes, " displaystyle=\"{display}\"");
                }
                let _ = write!(out, "<mfrac{attributes}>");
                num.write(out);
                den.write(out);
                out.push_str("</mfrac>");
            }
            Node::Root { body, index: None } => {
                out.push_str("<msqrt>");
                body.write(out);
                out.push_str("</msqrt>");
            }
            Node::Root { body, index: Some(index) } => {
                out.push_str("<mroot>");
                body.write(out);
                index.write(out);
                out.push_str("</mroot>");
            }
            Node::Over { base, over, accent, .. } => {
                out.push_str(if *accent { "<mover accent=\"true\">" } else { "<mover>" });
                base.write(out);
                over.write(out);
                out.push_str("</mover>");
            }
            Node::Under { base, under, accent, .. } => {
                out.push_str(if *accent { "<munder accentunder=\"true\">" } else { "<munder>" });
                base.write(out);
                under.write(out);
                out.push_str("</munder>");
            }
            Node::Fenced { open, body, close } => {
                out.push_str("<mrow>");
                if let Some(open) = open {
                    open.write(out, None);
                }
                body.write(out);
                if let Some(close) = close {
                    close.write(out, None);
                }
                out.push_str("</mrow>");
            }
            Node::Table { rows, columns, display } => {
                let width = rows.iter().map(Vec::len).max().unwrap_or(0);
                let mut attributes = String::new();
                if *display {
                    attributes.push_str(" displaystyle=\"true\"");
                }
                match columns {
                    Columns::Center => {}
                    Columns::Left => attributes.push_str(" columnalign=\"left\""),
                    Columns::Pairs => {
                        let align: Vec<&str> = (0..width).map(|i| ["right", "left"][i % 2]).collect();
                        let space: Vec<&str> = (1..width).map(|i| ["2em", "0em"][i % 2]).collect();
                        let _ = write!(attributes, " columnalign=\"{}\"", align.join(" "));
                        if !space.is_empty() {
                            let _ = write!(attributes, " columnspacing=\"{}\"", space.join(" "));
                        }
                    }
                    Columns::Given(align) => {
                        let _ = write!(attributes, " columnalign=\"{}\"", align.join(" "));
                    }
                }
                let _ = write!(out, "<mtable{attributes}>");
                for row in rows {
                    out.push_str("<mtr>");
                    for cell in row {
                        out.push_str("<mtd>");
                        cell.write(out);
                        out.push_str("</mtd>");
                    }
                    out.push_str("</mtr>");
                }
                out.push_str("</mtable>");
            }
            Node::Style { display, level, body } => {
                let _ = write!(out, "<mstyle displaystyle=\"{display}\" scriptlevel=\"{level}\">");
                body.write(out);
                out.push_str("</mstyle>");
            }
            Node::Phantom { body, keeps } => {
                let (open, close) = match keeps {
                    Keeps::Both => ("<mphantom>", "</mphantom>"),
                    Keeps::Height => ("<mpadded width=\"0\"><mphantom>", "</mphantom></mpadded>"),
                    Keeps::Width => ("<mpadded height=\"0\" depth=\"0\"><mphantom>", "</mphantom></mpadded>"),
                };
                out.push_str(open);
                body.write(out);
                out.push_str(close);
            }
        }
    }

    /// Whether a sign that follows this node joins two operands, as TeX
    /// reads it: after an operator, a minus is the sign of what follows.
    fn operand(&self) -> bool {
        match self {
            Node::Op(op) => op.tight || CLOSING.contains(&op.text.as_str()),
            Node::Function { .. } | Node::Space(_) => false,
            Node::Scripts { base, .. } => base.operand(),
            _ => true,
        }
    }

    /// The node as plain text.
    fn line(&self, out: &mut String) {
        match self {
            Node::Row(nodes) => {
                for (i, node) in nodes.iter().enumerate() {
                    match node {
                        Node::Op(op) if SPACED.contains(op.text.as_str()) && i > 0 && nodes[i - 1].operand() => {
                            out.push(' ');
                            out.push_str(&op.text);
                            out.push(' ');
                        }
                        Node::Op(op) if [",", ";"].contains(&op.text.as_str()) && !op.tight => {
                            out.push_str(&op.text);
                            out.push(' ');
                        }
                        node => node.line(out),
                    }
                    // A space keeps a script or a function's name from what
                    // follows it: `10^3 8`, `sin x`.
                    let ends = node.is_function()
                        || matches!(node, Node::Scripts { .. } | Node::Frac { .. } | Node::Root { .. });
                    let next = nodes.get(i + 1);
                    if ends && next.is_some_and(|n| !n.opens() && !matches!(n, Node::Op(_) | Node::Space(_))) {
                        out.push(' ');
                    }
                }
            }
            Node::Number(text) | Node::Ident { text, .. } | Node::Text { text, .. } => out.push_str(text),
            Node::Function { name, .. } => out.push_str(name),
            Node::Op(op) => out.push_str(&op.text),
            Node::Space(_) => out.push(' '),
            Node::Scripts { base, sub, sup } => {
                base.line(out);
                if let Some(sub) = sub {
                    out.push('_');
                    sub.argument_line(out);
                }
                if let Some(sup) = sup {
                    out.push('^');
                    sup.argument_line(out);
                }
            }
            Node::Frac { num, den, .. } => {
                num.argument_line(out);
                out.push('/');
                den.argument_line(out);
            }
            Node::Root { body, index } => {
                if let Some(index) = index {
                    out.push('[');
                    index.line(out);
                    out.push(']');
                }
                out.push('√');
                body.argument_line(out);
            }
            Node::Over { base, over, accent: true, .. } => {
                let mut marked = String::new();
                base.line(&mut marked);
                let mark = match over.as_ref() {
                    Node::Op(op) => ACCENTS.iter().find(|a| a.mark == op.text).map(|a| a.combining),
                    _ => None,
                };
                out.push_str(&marked);
                if let Some(mark) = mark.filter(|_| marked.chars().count() == 1) {
                    out.push(mark);
                }
            }
            Node::Over { base, over, .. } => {
                base.line(out);
                if !matches!(over.as_ref(), Node::Op(_)) {
                    out.push('^');
                    over.argument_line(out);
                }
            }
            Node::Under { base, under, .. } => {
                base.line(out);
                if !matches!(under.as_ref(), Node::Op(_)) {
                    out.push('_');
                    under.argument_line(out);
                }
            }
            Node::Fenced { open, body, close } => {
                out.push_str(open.as_ref().map_or("", |o| &o.text));
                body.line(out);
                out.push_str(close.as_ref().map_or("", |c| &c.text));
            }
            Node::Table { rows, .. } => {
                let rows: Vec<String> = rows
                    .iter()
                    .map(|row| {
                        let cells = row.iter().map(|cell| {
                            let mut text = String::new();
                            cell.line(&mut text);
                            squeeze(&text)
                        });
                        cells.filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ")
                    })
                    .collect();
                out.push_str(&rows.join("; "));
            }
            Node::Style { body, .. } => body.line(out),
            Node::Phantom { .. } => {}
        }
    }

    /// The node after `^`, `_` or `/`, in parentheses unless it is a single
    /// number, letter or word.
    fn argument_line(&self, out: &mut String) {
        let mut inner = String::new();
        self.line(&mut inner);
        let inner = squeeze(&inner);
        if self.simple() {
            out.push_str(&inner);
        } else {
            out.push('(');
            out.push_str(&inner);
            out.push(')');
        }
    }

    fn simple(&self) -> bool {
        match self {
            Node::Row(nodes) if nodes.len() == 1 => nodes[0].simple(),
            Node::Number(_) | Node::Ident { .. } | Node::Function { .. } | Node::Fenced { .. } => true,
            Node::Op(op) => op.text.chars().count() == 1,
            Node::Row(nodes) => !nodes.is_empty() && nodes.iter().all(|n| matches!(n, Node::Ident { .. })),
            _ => false,
        }
    }
}

fn write_row(nodes: &[Node], out: &mut String) {
    for (i, node) in nodes.iter().enumerate() {
        node.write(out);
        if let Some(next) = nodes.get(i + 1).filter(|_| node.is_function()) {
            // The function applies to what follows, with a thin space before
            // what is not in parentheses, as TeX sets it.
            out.push_str("<mo>\u{2061}</mo>");
            if !next.opens() {
                out.push_str("<mspace width=\"0.1667em\"/>");
            }
        }
    }
}

fn element(out: &mut String, tag: &str, attributes: &str, text: &str) {
    let _ = write!(out, "<{tag}{attributes}>{}</{tag}>", escape_html(text));
}

impl Op {
    fn fence(text: &str, stretchy: bool) -> Op {
        Op { text: text.to_string(), stretchy: Some(stretchy), ..Op::default() }
    }

    /// `movable` where the operator takes limits: whether they move beside it
    /// outside a display.
    fn write(&self, out: &mut String, movable: Option<bool>) {
        out.push_str("<mo");
        if let Some(stretchy) = self.stretchy {
            let _ = write!(out, " stretchy=\"{stretchy}\"");
        }
        if let Some(size) = self.size {
            let _ = write!(out, " minsize=\"{size}\" maxsize=\"{size}\"");
        }
        if self.tight {
            out.push_str(" lspace=\"0\" rspace=\"0\"");
        }
        if let Some(movable) = movable {
            let _ = write!(out, " movablelimits=\"{movable}\"");
        }
        let _ = write!(out, ">{}</mo>", escape_html(&self.text));
    }
}

impl TextStyle {
    fn attribute(self) -> &'static str {
        match self {
            TextStyle::Normal => "",
            TextStyle::Italic => " style=\"font-style: italic\"",
            TextStyle::Bold => " style=\"font-weight: bold\"",
            TextStyle::Mono => " style=\"font-family: monospace\"",
            TextStyle::Sans => " style=\"font-family: sans-serif\"",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token<'a> {
    /// A macro by its name: `alpha` for `\alpha`, `,` for `\,`, and nothing
    /// for a backslash at the end.
    Macro(&'a str),
    Char(char),
    Open,
    Close,
    Sup,
    Sub,
    Prime,
    /// `&`, between the cells of a table.
    Cell,
    End,
}

/// Where a row of a formula ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// At the end of the formula.
    End,
    /// At the brace that closes a group, which the row takes.
    Group,
    /// At `\right`.
    Right,
    /// At the end of a table's cell: `&`, `\\`, `\end`, or the end of the
    /// formula if the table is all of it.
    Cell,
}

#[derive(Clone, Copy)]
struct Reader<'a> {
    src: &'a str,
    at: usize,
    depth: usize,
    /// The alphabet of `\mathbf` and its kin, within their argument.
    font: Option<Font>,
    /// How many `\left` are open: `\middle` stands within one.
    lefts: usize,
}

impl<'a> Reader<'a> {
    fn new(src: &'a str) -> Self {
        Reader { src, at: 0, depth: 0, font: None, lefts: 0 }
    }

    fn token(&mut self) -> Token<'a> {
        let src = self.src;
        loop {
            let rest = &src[self.at..];
            let Some(c) = rest.chars().next() else { return Token::End };
            if c.is_whitespace() {
                self.at += c.len_utf8();
                continue;
            }
            if c == '%' {
                self.at += rest.find('\n').unwrap_or(rest.len());
                continue;
            }
            self.at += c.len_utf8();
            return match c {
                '\\' => {
                    let rest = &src[self.at..];
                    let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
                    let len = if letters > 0 { letters } else { rest.chars().next().map_or(0, char::len_utf8) };
                    self.at += len;
                    match &rest[..len] {
                        // A backslash before the end of a line is a space too.
                        name if name.chars().all(char::is_whitespace) && !name.is_empty() => Token::Macro(" "),
                        name => Token::Macro(name),
                    }
                }
                '{' => Token::Open,
                '}' => Token::Close,
                '^' => Token::Sup,
                '_' => Token::Sub,
                '\'' => Token::Prime,
                '&' => Token::Cell,
                c => Token::Char(c),
            };
        }
    }

    fn peek(&self) -> Token<'a> {
        let mut ahead = *self;
        ahead.token()
    }

    /// Runs `read` one level deeper, unless that is too deep.
    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, Unknown>) -> Result<T, Unknown> {
        if self.depth >= DEEPEST {
            return Err(unknown(format!("groups nested more than {DEEPEST} deep")));
        }
        self.depth += 1;
        let read = read(self);
        self.depth -= 1;
        read
    }

    /// The whole formula. A display may be rows of cells, as `align` has it.
    fn formula(mut self, display: bool) -> Result<Node, Unknown> {
        if !display {
            return Ok(Node::row(self.row(Stop::End)?));
        }
        let mut rows = self.cells(true)?;
        if rows.len() == 1 && rows[0].len() == 1 {
            return Ok(rows.remove(0).remove(0));
        }
        let columns = if rows.iter().all(|r| r.len() == 1) { Columns::Center } else { Columns::Pairs };
        Ok(table(rows, columns, true))
    }

    /// The atoms up to where `stop` says, each with its scripts.
    fn row(&mut self, stop: Stop) -> Result<Vec<Node>, Unknown> {
        let mut nodes = Vec::new();
        loop {
            match self.peek() {
                Token::End => {
                    return match stop {
                        Stop::End | Stop::Cell => Ok(nodes),
                        Stop::Group => Err(unknown("a brace that does not close")),
                        Stop::Right => Err(unknown("`\\left` without its `\\right`")),
                    };
                }
                Token::Close if stop == Stop::Group => {
                    self.token();
                    return Ok(nodes);
                }
                Token::Close => return Err(unknown("a brace that closes nothing")),
                Token::Cell | Token::Macro("\\" | "cr" | "end") if stop == Stop::Cell => return Ok(nodes),
                Token::Cell => return Err(unknown("`&` outside a table")),
                Token::Macro("\\" | "cr") => return Err(unknown("a line break outside a table")),
                Token::Macro("end") => return Err(unknown("`\\end` without its `\\begin`")),
                Token::Macro("right") if stop == Stop::Right => return Ok(nodes),
                Token::Macro("right") => return Err(unknown("`\\right` without its `\\left`")),
                Token::Macro(style @ ("displaystyle" | "textstyle" | "scriptstyle" | "scriptscriptstyle")) => {
                    self.token();
                    let level = match style {
                        "scriptstyle" => 1,
                        "scriptscriptstyle" => 2,
                        _ => 0,
                    };
                    let rest = self.nested(|r| r.row(stop))?;
                    let body = Box::new(Node::row(rest));
                    nodes.push(Node::Style { display: style == "displaystyle", level, body });
                    return Ok(nodes);
                }
                Token::Sup | Token::Sub | Token::Prime => {
                    // Scripts with nothing before them, as in `{}^{14}C`.
                    let node = self.scripts(Node::Row(Vec::new()))?;
                    nodes.push(node);
                }
                _ => {
                    if let Some(atom) = self.atom(false)? {
                        let node = self.scripts(atom)?;
                        nodes.push(node);
                    }
                }
            }
        }
    }

    /// The powers, indices and primes that follow `base`.
    fn scripts(&mut self, mut base: Node) -> Result<Node, Unknown> {
        let (mut sub, mut sup, mut primes) = (None, None, 0usize);
        loop {
            match self.peek() {
                Token::Sup => {
                    self.token();
                    if sup.is_some() {
                        return Err(unknown("a second power of one base"));
                    }
                    sup = Some(self.argument()?);
                }
                Token::Sub => {
                    self.token();
                    if sub.is_some() {
                        return Err(unknown("a second index of one base"));
                    }
                    sub = Some(self.argument()?);
                }
                Token::Prime => {
                    if sup.is_some() {
                        return Err(unknown("a prime after a power"));
                    }
                    self.token();
                    primes += 1;
                }
                Token::Macro(name @ ("limits" | "nolimits" | "displaylimits")) => {
                    self.token();
                    let limits = match name {
                        "limits" => Limits::Always,
                        "nolimits" => Limits::Beside,
                        _ => Limits::Display,
                    };
                    if !base.set_limits(limits) {
                        return Err(unknown(format!("`\\{name}` after what takes no limits")));
                    }
                }
                _ => break,
            }
        }
        if primes > 0 {
            let mut marks = vec![Node::op(["′", "″", "‴", "⁗"][primes.min(4) - 1])];
            marks.extend(sup.take());
            sup = Some(Node::row(marks));
        }
        if sub.is_none() && sup.is_none() {
            return Ok(base);
        }
        Ok(Node::Scripts { base: Box::new(base), sub: sub.map(Box::new), sup: sup.map(Box::new) })
    }

    /// What a power, an index or a macro takes: a group, or one token.
    fn argument(&mut self) -> Result<Node, Unknown> {
        match self.peek() {
            Token::Open | Token::Char(_) | Token::Macro(_) => self
                .nested(|r| r.atom(true))?
                .ok_or_else(|| unknown("an argument that sets nothing")),
            _ => Err(unknown("a power, an index or a macro without its argument")),
        }
    }

    /// One atom, which the next token starts. `single` takes one digit of a
    /// number, as TeX does for the argument of a power.
    fn atom(&mut self, single: bool) -> Result<Option<Node>, Unknown> {
        match self.token() {
            Token::Open => {
                let mut nodes = self.nested(|r| r.row(Stop::Group))?;
                // A group is an ordinary symbol to TeX: `1{,}000` takes no
                // space after its comma.
                if let [Node::Op(op)] = nodes.as_mut_slice() {
                    op.tight |= op.limits.is_none();
                }
                Ok(Some(Node::Row(nodes)))
            }
            Token::Char(c) => self.character(c, single).map(Some),
            Token::Macro(name) => self.macro_(name),
            _ => Err(unknown("a script where a formula has none")),
        }
    }

    fn next_char(&self) -> Option<char> {
        match self.peek() {
            Token::Char(c) => Some(c),
            _ => None,
        }
    }

    fn character(&mut self, c: char, single: bool) -> Result<Node, Unknown> {
        let style = |font: Option<Font>, c: char| font.map_or(c, |f| styled(f, c));
        if c.is_ascii_digit() {
            let mut number = String::from(style(self.font, c));
            // A script takes one digit: `10^38` raises the 3 alone.
            if single {
                return Ok(Node::Number(number));
            }
            loop {
                let mut after = *self;
                match after.token() {
                    Token::Char(d) if d.is_ascii_digit() => number.push(style(self.font, d)),
                    Token::Char('.') if matches!(after.token(), Token::Char(d) if d.is_ascii_digit()) => {
                        number.push('.');
                    }
                    _ => break,
                }
                self.token();
            }
            return Ok(Node::Number(number));
        }
        if c.is_ascii_alphabetic() {
            return Ok(match self.font {
                None => Node::ident(c, false),
                Some(Font::Roman) => {
                    // A word, as `\mathrm{max}` sets it.
                    let mut word = String::from(c);
                    while let Some(d) = self.next_char().filter(char::is_ascii_alphabetic) {
                        self.token();
                        word.push(d);
                    }
                    Node::ident(word, true)
                }
                Some(font) => Node::ident(style(Some(font), c), false),
            });
        }
        Ok(match c {
            '+' => Node::op("+"),
            '-' => Node::op("−"),
            '*' => Node::op("∗"),
            '(' | ')' | '[' | ']' => Node::Op(Op::fence(&c.to_string(), false)),
            '|' | '/' | '.' => Node::Op(Op { tight: true, ..Op::fence(&c.to_string(), false) }),
            '~' => Node::Space("0.333em"),
            '#' | '$' => return Err(unknown(format!("`{c}`"))),
            c if c.is_alphabetic() => Node::ident(c, false),
            c if c.is_numeric() => Node::Number(c.to_string()),
            c => Node::op(&c.to_string()),
        })
    }

    fn macro_(&mut self, name: &'a str) -> Result<Option<Node>, Unknown> {
        if let Some(node) = symbol(name) {
            return Ok(Some(node));
        }
        if let Some(accent) = ACCENTS.iter().find(|a| a.name == name) {
            let base = self.argument()?;
            let mark = Box::new(Node::Op(Op::fence(accent.mark, accent.stretchy)));
            return Ok(Some(match accent.under {
                false => Node::Over { base: Box::new(base), over: mark, accent: true, limits: None },
                true => Node::Under { base: Box::new(base), under: mark, accent: true, limits: None },
            }));
        }
        if let Some(&(_, font)) = FONTS.iter().find(|(n, _)| *n == name) {
            let outer = self.font;
            self.font = font;
            let node = self.argument();
            self.font = outer;
            return node.map(Some);
        }
        if let Some(&(_, size)) = SIZES.iter().find(|(n, _)| *n == name) {
            let op = self.delimiter()?.ok_or_else(|| unknown(format!("`\\{name}.`")))?;
            return Ok(Some(Node::Op(Op { size: Some(size), ..op })));
        }
        let node = match name {
            "" => return Err(unknown("a backslash at the end")),
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let (num, den) = (self.argument()?, self.argument()?);
                let display = match name {
                    "frac" => None,
                    "tfrac" => Some(false),
                    _ => Some(true),
                };
                Node::Frac { num: Box::new(num), den: Box::new(den), line: true, display }
            }
            "binom" | "dbinom" | "tbinom" => {
                let (num, den) = (self.argument()?, self.argument()?);
                let display = match name {
                    "binom" => None,
                    "tbinom" => Some(false),
                    _ => Some(true),
                };
                let frac = Node::Frac { num: Box::new(num), den: Box::new(den), line: false, display };
                let (open, close) = (Some(Op::fence("(", true)), Some(Op::fence(")", true)));
                Node::Fenced { open, body: Box::new(frac), close }
            }
            "sqrt" => {
                let index = self.optional()?;
                let body = self.argument()?;
                Node::Root { body: Box::new(body), index: index.map(Box::new) }
            }
            "left" => self.left()?,
            "middle" if self.lefts > 0 => {
                let op = self.delimiter()?.ok_or_else(|| unknown("`\\middle.`"))?;
                Node::Op(op)
            }
            "middle" => return Err(unknown("`\\middle` outside `\\left` and `\\right`")),
            "not" => self.negated()?,
            "begin" => self.nested(|r| r.environment())?,
            "operatorname" => {
                let limits = if self.next_char() == Some('*') {
                    self.token();
                    Limits::Display
                } else {
                    Limits::Beside
                };
                let raw = self.raw_group()?;
                let name: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
                if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || "-'".contains(c)) {
                    return Err(unknown(format!("the name `{}` of an operator", raw.trim())));
                }
                Node::Function { name, limits }
            }
            "text" | "textrm" | "textnormal" | "textup" | "mbox" | "hbox" | "textit" | "textbf" | "texttt"
            | "textsf" => {
                let style = match name {
                    "textit" => TextStyle::Italic,
                    "textbf" => TextStyle::Bold,
                    "texttt" => TextStyle::Mono,
                    "textsf" => TextStyle::Sans,
                    _ => TextStyle::Normal,
                };
                let raw = self.raw_group()?;
                Node::Text { text: plain(raw)?, style }
            }
            "overbrace" | "underbrace" => {
                let base = Box::new(self.argument()?);
                let limits = Some(Limits::Always);
                let brace = |c: &str| Box::new(Node::Op(Op::fence(c, true)));
                match name {
                    "overbrace" => Node::Over { base, over: brace("⏞"), accent: false, limits },
                    _ => Node::Under { base, under: brace("⏟"), accent: false, limits },
                }
            }
            "overset" | "stackrel" | "underset" => {
                let (mark, base) = (Box::new(self.argument()?), Box::new(self.argument()?));
                match name {
                    "underset" => Node::Under { base, under: mark, accent: false, limits: None },
                    _ => Node::Over { base, over: mark, accent: false, limits: None },
                }
            }
            "phantom" | "vphantom" | "hphantom" => {
                let keeps = match name {
                    "vphantom" => Keeps::Height,
                    "hphantom" => Keeps::Width,
                    _ => Keeps::Both,
                };
                Node::Phantom { body: Box::new(self.argument()?), keeps }
            }
            "pmod" | "mod" => {
                let n = self.argument()?;
                let mut nodes = vec![Node::Space("1em")];
                if name == "pmod" {
                    nodes.push(Node::Op(Op::fence("(", false)));
                }
                nodes.extend([Node::ident("mod", true), Node::Space("0.333em"), n]);
                if name == "pmod" {
                    nodes.push(Node::Op(Op::fence(")", false)));
                }
                Node::Row(nodes)
            }
            "bmod" => Node::op("mod"),
            "substack" => {
                let raw = self.raw_group()?;
                let depth = self.depth;
                let mut inner = Reader { depth, ..Reader::new(raw) };
                let rows = inner.nested(|r| r.cells(true))?;
                table(rows, Columns::Center, false)
            }
            "label" | "tag" => {
                if self.next_char() == Some('*') {
                    self.token();
                }
                self.raw_group()?;
                return Ok(None);
            }
            "nonumber" | "notag" | "allowbreak" | "nobreak" | "relax" | "protect" | "strut" | "mathstrut" => {
                return Ok(None);
            }
            _ => return Err(unknown(format!("`\\{name}`"))),
        };
        Ok(Some(node))
    }

    /// What `\left` and `\right` enclose.
    fn left(&mut self) -> Result<Node, Unknown> {
        let open = self.delimiter()?;
        self.lefts += 1;
        let body = self.nested(|r| r.row(Stop::Right));
        self.lefts -= 1;
        let body = body?;
        self.token();
        let close = self.delimiter()?;
        Ok(Node::Fenced { open, body: Box::new(Node::row(body)), close })
    }

    /// The delimiter after `\left`, `\right`, `\middle` or `\big`, which
    /// grows; none for `.`.
    fn delimiter(&mut self) -> Result<Option<Op>, Unknown> {
        let text = match self.token() {
            Token::Char('.') => return Ok(None),
            Token::Char(c @ ('(' | ')' | '[' | ']' | '|' | '/')) => c.to_string(),
            Token::Char('<') => "⟨".to_string(),
            Token::Char('>') => "⟩".to_string(),
            Token::Macro(name) => match DELIMITERS.iter().find(|(n, _)| *n == name) {
                Some((_, d)) => d.to_string(),
                None => return Err(unknown(format!("`\\{name}` as a delimiter"))),
            },
            _ => return Err(unknown("a delimiter that is missing")),
        };
        Ok(Some(Op::fence(&text, true)))
    }

    /// `\not` and the relation that it crosses out.
    fn negated(&mut self) -> Result<Node, Unknown> {
        match self.nested(|r| r.atom(true))? {
            Some(Node::Op(op)) => {
                let text = match NEGATED.iter().find(|(from, _)| *from == op.text) {
                    Some((_, to)) => to.to_string(),
                    None => format!("{}\u{338}", op.text),
                };
                Ok(Node::Op(Op { text, ..op }))
            }
            _ => Err(unknown("`\\not` before what is not a relation")),
        }
    }

    /// An environment, from after its `\begin`.
    fn environment(&mut self) -> Result<Node, Unknown> {
        let name = self.raw_group()?.trim();
        let (open, close, columns, display) = match name {
            "matrix" => (None, None, Columns::Center, false),
            "pmatrix" => (Some("("), Some(")"), Columns::Center, false),
            "bmatrix" => (Some("["), Some("]"), Columns::Center, false),
            "Bmatrix" => (Some("{"), Some("}"), Columns::Center, false),
            "vmatrix" => (Some("|"), Some("|"), Columns::Center, false),
            "Vmatrix" => (Some("‖"), Some("‖"), Columns::Center, false),
            "cases" => (Some("{"), None, Columns::Left, false),
            "array" => {
                self.bracket()?;
                let spec = self.raw_group()?;
                let mut align = Vec::new();
                for c in spec.chars().filter(|c| !c.is_whitespace() && *c != '|') {
                    align.push(match c {
                        'l' => "left",
                        'c' => "center",
                        'r' => "right",
                        _ => return Err(unknown(format!("the columns `{}` of an array", spec.trim()))),
                    });
                }
                (None, None, Columns::Given(align), false)
            }
            "aligned" | "split" | "align" | "align*" | "flalign" | "flalign*" => {
                self.bracket()?;
                (None, None, Columns::Pairs, true)
            }
            "alignat" | "alignat*" | "alignedat" => {
                self.bracket()?;
                self.raw_group()?;
                (None, None, Columns::Pairs, true)
            }
            "eqnarray" | "eqnarray*" => (None, None, Columns::Given(vec!["right", "center", "left"]), true),
            "gathered" | "gather" | "gather*" | "multline" | "multline*" | "equation" | "equation*" => {
                self.bracket()?;
                (None, None, Columns::Center, true)
            }
            _ => return Err(unknown(format!("the environment `{name}`"))),
        };
        let rows = self.cells(false)?;
        self.token();
        let end = self.raw_group()?.trim();
        if end != name {
            return Err(unknown(format!("`\\end{{{end}}}` where `{name}` is open")));
        }
        let table = table(rows, columns, display);
        Ok(match (open, close) {
            (None, None) => table,
            _ => Node::Fenced {
                open: open.map(|o| Op::fence(o, true)),
                body: Box::new(table),
                close: close.map(|c| Op::fence(c, true)),
            },
        })
    }

    /// The rows of a table, each of cells, up to its `\end` or, where `top`,
    /// to the end of the formula.
    fn cells(&mut self, top: bool) -> Result<Vec<Vec<Node>>, Unknown> {
        let mut rows = Vec::new();
        let mut row = Vec::new();
        loop {
            while matches!(self.peek(), Token::Macro("hline" | "hdashline")) {
                self.token();
            }
            row.push(Node::row(self.row(Stop::Cell)?));
            match self.peek() {
                Token::Cell => {
                    self.token();
                }
                Token::Macro("\\" | "cr") => {
                    self.token();
                    // The space that `\\[2pt]` adds below a row.
                    self.bracket()?;
                    rows.push(std::mem::take(&mut row));
                }
                Token::Macro("end") if !top => break,
                Token::End if top => break,
                Token::End => return Err(unknown("an environment that does not end")),
                _ => return Err(unknown("`\\end` without its `\\begin`")),
            }
        }
        // A last `\\` opens no row.
        if rows.is_empty() || row.len() > 1 || row.first().is_some_and(|c| !c.is_empty()) {
            rows.push(row);
        }
        Ok(rows)
    }

    /// What stands between brackets, as after `\sqrt`, if anything does.
    fn optional(&mut self) -> Result<Option<Node>, Unknown> {
        let Some(raw) = self.bracket()? else { return Ok(None) };
        let mut inner = Reader { depth: self.depth, font: self.font, ..Reader::new(raw) };
        let nodes = inner.nested(|r| r.row(Stop::End))?;
        Ok(Some(Node::row(nodes)))
    }

    /// The text between brackets as it is written, if brackets follow.
    fn bracket(&mut self) -> Result<Option<&'a str>, Unknown> {
        if self.next_char() != Some('[') {
            return Ok(None);
        }
        self.token();
        let src = self.src;
        let rest = &src[self.at..];
        let mut depth = 0usize;
        let mut escaped = false;
        for (i, c) in rest.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                ']' if depth == 0 => {
                    self.at += i + 1;
                    return Ok(Some(&rest[..i]));
                }
                _ => {}
            }
        }
        Err(unknown("a bracket that does not close"))
    }

    /// The text of a group as it is written, as for `\text` or the name of an
    /// environment.
    fn raw_group(&mut self) -> Result<&'a str, Unknown> {
        if self.token() != Token::Open {
            return Err(unknown("a macro without the braces of its argument"));
        }
        let src = self.src;
        let rest = &src[self.at..];
        let mut depth = 0usize;
        let mut escaped = false;
        for (i, c) in rest.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '{' => depth += 1,
                '}' if depth == 0 => {
                    self.at += i + 1;
                    return Ok(&rest[..i]);
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        Err(unknown("a brace that does not close"))
    }
}

fn table(mut rows: Vec<Vec<Node>>, columns: Columns, display: bool) -> Node {
    if columns == Columns::Pairs {
        // A cell that a relation starts, as `&= 1`, keeps the space before it.
        for row in &mut rows {
            for cell in row.iter_mut().skip(1).step_by(2) {
                let nodes = match std::mem::replace(cell, Node::Row(Vec::new())) {
                    Node::Row(nodes) => nodes,
                    node => vec![node],
                };
                *cell = Node::Row(std::iter::once(Node::ident("", false)).chain(nodes).collect());
            }
        }
    }
    Node::Table { rows, columns, display }
}

/// The text of `\text` and its kin, with the escapes that it may hold.
fn plain(raw: &str) -> Result<String, Unknown> {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        match c {
            '\\' => {
                let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
                let len = if letters > 0 { letters } else { rest.chars().next().map_or(0, char::len_utf8) };
                let name = &rest[..len];
                rest = &rest[len..];
                match name {
                    "%" | "&" | "#" | "$" | "_" | "{" | "}" => out.push_str(name),
                    " " | "\n" => out.push(' '),
                    "," => out.push('\u{2009}'),
                    _ => return Err(unknown(format!("`\\{name}` in a text"))),
                }
            }
            '{' | '}' => {}
            '~' => out.push('\u{a0}'),
            '$' => return Err(unknown("mathematics within a text")),
            '-' if rest.starts_with("--") => {
                out.push('—');
                rest = &rest[2..];
            }
            '-' if rest.starts_with('-') => {
                out.push('–');
                rest = &rest[1..];
            }
            c if c.is_whitespace() => {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            }
            c => out.push(c),
        }
    }
    Ok(out)
}

/// A letter or a digit of the alphabet of `font`, as Unicode's mathematical
/// alphanumeric symbols hold it.
fn styled(font: Font, c: char) -> char {
    let (upper, lower, digit) = match font {
        Font::Roman => return c,
        Font::Bold => (0x1D400, 0x1D41A, Some(0x1D7CE)),
        Font::Italic => (0x1D434, 0x1D44E, None),
        Font::BoldItalic => (0x1D468, 0x1D482, Some(0x1D7CE)),
        Font::Script => (0x1D49C, 0x1D4B6, None),
        Font::Fraktur => (0x1D504, 0x1D51E, None),
        Font::DoubleStruck => (0x1D538, 0x1D552, Some(0x1D7D8)),
        Font::Sans => (0x1D5A0, 0x1D5BA, Some(0x1D7E2)),
        Font::Mono => (0x1D670, 0x1D68A, Some(0x1D7F6)),
    };
    // The letters that Unicode held before that block, which leaves their
    // places in it empty.
    const EARLIER: [(Font, char, char); 24] = [
        (Font::Italic, 'h', 'ℎ'),
        (Font::Script, 'B', 'ℬ'),
        (Font::Script, 'E', 'ℰ'),
        (Font::Script, 'F', 'ℱ'),
        (Font::Script, 'H', 'ℋ'),
        (Font::Script, 'I', 'ℐ'),
        (Font::Script, 'L', 'ℒ'),
        (Font::Script, 'M', 'ℳ'),
        (Font::Script, 'R', 'ℛ'),
        (Font::Script, 'e', 'ℯ'),
        (Font::Script, 'g', 'ℊ'),
        (Font::Script, 'o', 'ℴ'),
        (Font::Fraktur, 'C', 'ℭ'),
        (Font::Fraktur, 'H', 'ℌ'),
        (Font::Fraktur, 'I', 'ℑ'),
        (Font::Fraktur, 'R', 'ℜ'),
        (Font::Fraktur, 'Z', 'ℨ'),
        (Font::DoubleStruck, 'C', 'ℂ'),
        (Font::DoubleStruck, 'H', 'ℍ'),
        (Font::DoubleStruck, 'N', 'ℕ'),
        (Font::DoubleStruck, 'P', 'ℙ'),
        (Font::DoubleStruck, 'Q', 'ℚ'),
        (Font::DoubleStruck, 'R', 'ℝ'),
        (Font::DoubleStruck, 'Z', 'ℤ'),
    ];
    if let Some((_, _, earlier)) = EARLIER.iter().find(|(f, from, _)| *f == font && *from == c) {
        return *earlier;
    }
    let at = |start: u32, from: char| char::from_u32(start + (c as u32 - from as u32)).unwrap_or(c);
    match c {
        'A'..='Z' => at(upper, 'A'),
        'a'..='z' => at(lower, 'a'),
        '0'..='9' => digit.map_or(c, |d| at(d, '0')),
        _ => c,
    }
}

/// A macro that stands for a symbol.
fn symbol(name: &str) -> Option<Node> {
    let find = |table: &[(&str, &'static str)]| table.iter().find(|(n, _)| *n == name).map(|(_, s)| *s);
    if let Some(s) = find(&LOWER_GREEK) {
        return Some(Node::ident(s, false));
    }
    if let Some(s) = find(&UPPER_GREEK).or_else(|| find(&ORDINARY)) {
        return Some(Node::ident(s, true));
    }
    if let Some(s) = find(&OPERATORS) {
        return Some(Node::op(s));
    }
    if let Some(s) = find(&DELIMITERS) {
        return Some(Node::Op(Op::fence(s, false)));
    }
    if let Some(s) = find(&SPACES) {
        return Some(Node::Space(s));
    }
    if let Some(&(_, s, limits)) = LARGE.iter().find(|(n, ..)| *n == name) {
        return Some(Node::Op(Op { text: s.to_string(), limits: Some(limits), ..Op::default() }));
    }
    if let Some(&(_, s, limits)) = FUNCTIONS.iter().find(|(n, ..)| *n == name) {
        return Some(Node::Function { name: s.to_string(), limits });
    }
    match name {
        "%" | "#" | "&" | "$" | "_" => Some(Node::ident(name, true)),
        _ => None,
    }
}

/// Operators and relations that a line of plain text sets apart by spaces.
const SPACED: &str = "+−×÷±∓⋅∗∘∙∩∪∧∨⊕⊗⊙∖=<>≤≥≠≈≡∼≃≅∝≪≫≺≻⊂⊃⊆⊇∈∉∋→←↔⇒⇐⇔⟹⟸⟺↦⊢⊨∣∥⊥⩽⩾";

/// What closes an operand, after which a sign joins two of them.
const CLOSING: [&str; 11] = [")", "]", "}", "⟩", "⌋", "⌉", "|", "‖", "!", "′", "″"];

const LOWER_GREEK: [(&str, &str); 35] = [
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ϵ"),
    ("varepsilon", "ε"),
    ("zeta", "ζ"),
    ("eta", "η"),
    ("theta", "θ"),
    ("vartheta", "ϑ"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("varkappa", "ϰ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("nu", "ν"),
    ("xi", "ξ"),
    ("omicron", "ο"),
    ("pi", "π"),
    ("varpi", "ϖ"),
    ("rho", "ρ"),
    ("varrho", "ϱ"),
    ("sigma", "σ"),
    ("varsigma", "ς"),
    ("tau", "τ"),
    ("upsilon", "υ"),
    ("phi", "ϕ"),
    ("varphi", "φ"),
    ("chi", "χ"),
    ("psi", "ψ"),
    ("omega", "ω"),
    ("digamma", "ϝ"),
    ("ell", "ℓ"),
    ("imath", "ı"),
    ("jmath", "ȷ"),
];

const UPPER_GREEK: [(&str, &str); 11] = [
    ("Gamma", "Γ"),
    ("Delta", "Δ"),
    ("Theta", "Θ"),
    ("Lambda", "Λ"),
    ("Xi", "Ξ"),
    ("Pi", "Π"),
    ("Sigma", "Σ"),
    ("Upsilon", "Υ"),
    ("Phi", "Φ"),
    ("Psi", "Ψ"),
    ("Omega", "Ω"),
];

/// Symbols that TeX sets as ordinary ones, without space beside them.
const ORDINARY: [(&str, &str); 32] = [
    ("infty", "∞"),
    ("partial", "∂"),
    ("nabla", "∇"),
    ("emptyset", "∅"),
    ("varnothing", "∅"),
    ("forall", "∀"),
    ("exists", "∃"),
    ("nexists", "∄"),
    ("hbar", "ℏ"),
    ("hslash", "ℏ"),
    ("aleph", "ℵ"),
    ("beth", "ℶ"),
    ("Re", "ℜ"),
    ("Im", "ℑ"),
    ("wp", "℘"),
    ("angle", "∠"),
    ("measuredangle", "∡"),
    ("top", "⊤"),
    ("bot", "⊥"),
    ("triangle", "△"),
    ("square", "□"),
    ("Box", "□"),
    ("blacksquare", "■"),
    ("checkmark", "✓"),
    ("prime", "′"),
    ("surd", "√"),
    ("flat", "♭"),
    ("natural", "♮"),
    ("sharp", "♯"),
    ("degree", "°"),
    ("S", "§"),
    ("P", "¶"),
];

/// Binary operators, relations, arrows and punctuation.
const OPERATORS: [(&str, &str); 128] = [
    ("times", "×"),
    ("cdot", "⋅"),
    ("div", "÷"),
    ("pm", "±"),
    ("mp", "∓"),
    ("ast", "∗"),
    ("star", "⋆"),
    ("circ", "∘"),
    ("bullet", "∙"),
    ("setminus", "∖"),
    ("cap", "∩"),
    ("cup", "∪"),
    ("sqcap", "⊓"),
    ("sqcup", "⊔"),
    ("uplus", "⊎"),
    ("wedge", "∧"),
    ("land", "∧"),
    ("vee", "∨"),
    ("lor", "∨"),
    ("oplus", "⊕"),
    ("ominus", "⊖"),
    ("otimes", "⊗"),
    ("oslash", "⊘"),
    ("odot", "⊙"),
    ("amalg", "⨿"),
    ("wr", "≀"),
    ("diamond", "⋄"),
    ("triangleleft", "◁"),
    ("triangleright", "▷"),
    ("dagger", "†"),
    ("ddagger", "‡"),
    ("neg", "¬"),
    ("lnot", "¬"),
    ("le", "≤"),
    ("leq", "≤"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("ne", "≠"),
    ("neq", "≠"),
    ("lt", "<"),
    ("gt", ">"),
    ("leqslant", "⩽"),
    ("geqslant", "⩾"),
    ("nleq", "≰"),
    ("ngeq", "≱"),
    ("ll", "≪"),
    ("gg", "≫"),
    ("equiv", "≡"),
    ("approx", "≈"),
    ("sim", "∼"),
    ("simeq", "≃"),
    ("cong", "≅"),
    ("propto", "∝"),
    ("asymp", "≍"),
    ("doteq", "≐"),
    ("triangleq", "≜"),
    ("coloneqq", "≔"),
    ("eqqcolon", "≕"),
    ("lesssim", "≲"),
    ("gtrsim", "≳"),
    ("prec", "≺"),
    ("succ", "≻"),
    ("preceq", "⪯"),
    ("succeq", "⪰"),
    ("subset", "⊂"),
    ("supset", "⊃"),
    ("subseteq", "⊆"),
    ("supseteq", "⊇"),
    ("subsetneq", "⊊"),
    ("supsetneq", "⊋"),
    ("nsubseteq", "⊈"),
    ("sqsubseteq", "⊑"),
    ("sqsupseteq", "⊒"),
    ("in", "∈"),
    ("ni", "∋"),
    ("notin", "∉"),
    ("vdash", "⊢"),
    ("dashv", "⊣"),
    ("models", "⊨"),
    ("vDash", "⊨"),
    ("perp", "⊥"),
    ("mid", "∣"),
    ("nmid", "∤"),
    ("parallel", "∥"),
    ("nparallel", "∦"),
    ("bowtie", "⋈"),
    ("smile", "⌣"),
    ("frown", "⌢"),
    ("to", "→"),
    ("rightarrow", "→"),
    ("gets", "←"),
    ("leftarrow", "←"),
    ("leftrightarrow", "↔"),
    ("Rightarrow", "⇒"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("implies", "⟹"),
    ("impliedby", "⟸"),
    ("iff", "⟺"),
    ("mapsto", "↦"),
    ("longmapsto", "⟼"),
    ("longrightarrow", "⟶"),
    ("longleftarrow", "⟵"),
    ("longleftrightarrow", "⟷"),
    ("Longrightarrow", "⟹"),
    ("Longleftarrow", "⟸"),
    ("Longleftrightarrow", "⟺"),
    ("hookrightarrow", "↪"),
    ("hookleftarrow", "↩"),
    ("rightharpoonup", "⇀"),
    ("leftharpoonup", "↼"),
    ("rightleftharpoons", "⇌"),
    ("nearrow", "↗"),
    ("searrow", "↘"),
    ("swarrow", "↙"),
    ("nwarrow", "↖"),
    ("leadsto", "⇝"),
    ("colon", ":"),
    ("ldots", "…"),
    ("dots", "…"),
    ("dotsc", "…"),
    ("dotso", "…"),
    ("cdots", "⋯"),
    ("dotsb", "⋯"),
    ("dotsm", "⋯"),
    ("dotsi", "⋯"),
    ("vdots", "⋮"),
    ("ddots", "⋱"),
];

/// Delimiters, which grow after `\left`, `\right`, `\middle` and `\big`.
const DELIMITERS: [(&str, &str); 28] = [
    ("{", "{"),
    ("}", "}"),
    ("lbrace", "{"),
    ("rbrace", "}"),
    ("lbrack", "["),
    ("rbrack", "]"),
    ("|", "‖"),
    ("vert", "|"),
    ("Vert", "‖"),
    ("lvert", "|"),
    ("rvert", "|"),
    ("lVert", "‖"),
    ("rVert", "‖"),
    ("langle", "⟨"),
    ("rangle", "⟩"),
    ("lfloor", "⌊"),
    ("rfloor", "⌋"),
    ("lceil", "⌈"),
    ("rceil", "⌉"),
    ("backslash", "\\"),
    ("uparrow", "↑"),
    ("downarrow", "↓"),
    ("updownarrow", "↕"),
    ("Uparrow", "⇑"),
    ("Downarrow", "⇓"),
    ("Updownarrow", "⇕"),
    ("ulcorner", "⌜"),
    ("urcorner", "⌝"),
];

/// The heights that `\big` and its kin give a delimiter.
const SIZES: [(&str, &str); 16] = [
    ("big", "1.2em"),
    ("bigl", "1.2em"),
    ("bigr", "1.2em"),
    ("bigm", "1.2em"),
    ("Big", "1.623em"),
    ("Bigl", "1.623em"),
    ("Bigr", "1.623em"),
    ("Bigm", "1.623em"),
    ("bigg", "2.047em"),
    ("biggl", "2.047em"),
    ("biggr", "2.047em"),
    ("biggm", "2.047em"),
    ("Bigg", "2.470em"),
    ("Biggl", "2.470em"),
    ("Biggr", "2.470em"),
    ("Biggm", "2.470em"),
];

const SPACES: [(&str, &str); 14] = [
    (",", "0.1667em"),
    ("thinspace", "0.1667em"),
    (":", "0.2222em"),
    (">", "0.2222em"),
    ("medspace", "0.2222em"),
    (";", "0.2778em"),
    ("thickspace", "0.2778em"),
    (" ", "0.333em"),
    ("enspace", "0.5em"),
    ("quad", "1em"),
    ("qquad", "2em"),
    // TeX takes space away; MathML has no width below nothing.
    ("!", "0em"),
    ("negthinspace", "0em"),
    ("negmedspace", "0em"),
];

/// Large operators, and where their scripts go.
const LARGE: [(&str, &str, Limits); 17] = [
    ("sum", "∑", Limits::Display),
    ("prod", "∏", Limits::Display),
    ("coprod", "∐", Limits::Display),
    ("bigcup", "⋃", Limits::Display),
    ("bigcap", "⋂", Limits::Display),
    ("bigvee", "⋁", Limits::Display),
    ("bigwedge", "⋀", Limits::Display),
    ("bigoplus", "⨁", Limits::Display),
    ("bigotimes", "⨂", Limits::Display),
    ("bigodot", "⨀", Limits::Display),
    ("biguplus", "⨄", Limits::Display),
    ("bigsqcup", "⨆", Limits::Display),
    ("int", "∫", Limits::Beside),
    ("iint", "∬", Limits::Beside),
    ("iiint", "∭", Limits::Beside),
    ("oint", "∮", Limits::Beside),
    ("oiint", "∯", Limits::Beside),
];

/// The names of functions, upright, and where their scripts go.
const FUNCTIONS: [(&str, &str, Limits); 32] = [
    ("arccos", "arccos", Limits::Beside),
    ("arcsin", "arcsin", Limits::Beside),
    ("arctan", "arctan", Limits::Beside),
    ("arg", "arg", Limits::Beside),
    ("cos", "cos", Limits::Beside),
    ("cosh", "cosh", Limits::Beside),
    ("cot", "cot", Limits::Beside),
    ("coth", "coth", Limits::Beside),
    ("csc", "csc", Limits::Beside),
    ("deg", "deg", Limits::Beside),
    ("det", "det", Limits::Display),
    ("dim", "dim", Limits::Beside),
    ("exp", "exp", Limits::Beside),
    ("gcd", "gcd", Limits::Display),
    ("hom", "hom", Limits::Beside),
    ("inf", "inf", Limits::Display),
    ("ker", "ker", Limits::Beside),
    ("lg", "lg", Limits::Beside),
    ("lim", "lim", Limits::Display),
    ("liminf", "lim inf", Limits::Display),
    ("limsup", "lim sup", Limits::Display),
    ("ln", "ln", Limits::Beside),
    ("log", "log", Limits::Beside),
    ("max", "max", Limits::Display),
    ("min", "min", Limits::Display),
    ("Pr", "Pr", Limits::Display),
    ("sec", "sec", Limits::Beside),
    ("sin", "sin", Limits::Beside),
    ("sinh", "sinh", Limits::Beside),
    ("sup", "sup", Limits::Display),
    ("tan", "tan", Limits::Beside),
    ("tanh", "tanh", Limits::Beside),
];

/// Relations that `\not` crosses out, as Unicode holds them crossed out.
const NEGATED: [(&str, &str); 20] = [
    ("=", "≠"),
    ("<", "≮"),
    (">", "≯"),
    ("≤", "≰"),
    ("≥", "≱"),
    ("∈", "∉"),
    ("∋", "∌"),
    ("≡", "≢"),
    ("∼", "≁"),
    ("≃", "≄"),
    ("≈", "≉"),
    ("≅", "≇"),
    ("⊂", "⊄"),
    ("⊃", "⊅"),
    ("⊆", "⊈"),
    ("⊇", "⊉"),
    ("∣", "∤"),
    ("∥", "∦"),
    ("≺", "⊀"),
    ("≻", "⊁"),
];

struct Accent {
    name: &'static str,
    /// The mark that MathML sets over or under the base.
    mark: &'static str,
    /// The combining character that marks a single letter in plain text.
    combining: char,
    stretchy: bool,
    under: bool,
}

const fn accent(name: &'static str, mark: &'static str, combining: char, stretchy: bool, under: bool) -> Accent {
    Accent { name, mark, combining, stretchy, under }
}

const ACCENTS: [Accent; 20] = [
    accent("hat", "\u{2c6}", '\u{302}', false, false),
    accent("widehat", "\u{2c6}", '\u{302}', true, false),
    accent("check", "\u{2c7}", '\u{30c}', false, false),
    accent("tilde", "\u{2dc}", '\u{303}', false, false),
    accent("widetilde", "\u{2dc}", '\u{303}', true, false),
    accent("acute", "\u{b4}", '\u{301}', false, false),
    accent("grave", "`", '\u{300}', false, false),
    accent("dot", "\u{2d9}", '\u{307}', false, false),
    accent("ddot", "\u{a8}", '\u{308}', false, false),
    accent("breve", "\u{2d8}", '\u{306}', false, false),
    accent("bar", "\u{af}", '\u{304}', false, false),
    accent("mathring", "\u{2da}", '\u{30a}', false, false),
    accent("vec", "→", '\u{20d7}', false, false),
    accent("overrightarrow", "→", '\u{20d7}', true, false),
    accent("overleftarrow", "←", '\u{20d6}', true, false),
    accent("overleftrightarrow", "↔", '\u{20e1}', true, false),
    accent("overline", "\u{203e}", '\u{305}', true, false),
    accent("widebar", "\u{203e}", '\u{305}', true, false),
    accent("underline", "_", '\u{332}', true, true),
    accent("underrightarrow", "→", '\u{20ef}', true, true),
];

/// The alphabets that macros set their argument in; `None` for the default.
const FONTS: [(&str, Option<Font>); 13] = [
    ("mathrm", Some(Font::Roman)),
    ("mathup", Some(Font::Roman)),
    ("mathbf", Some(Font::Bold)),
    ("mathit", Some(Font::Italic)),
    ("boldsymbol", Some(Font::BoldItalic)),
    ("bm", Some(Font::BoldItalic)),
    ("mathcal", Some(Font::Script)),
    ("mathscr", Some(Font::Script)),
    ("mathfrak", Some(Font::Fraktur)),
    ("mathbb", Some(Font::DoubleStruck)),
    ("mathsf", Some(Font::Sans)),
    ("mathtt", Some(Font::Mono)),
    ("mathnormal", None),
];

#[cfg(test)]
mod tests {
    use super::*;

    // IMP-TEST.FORMULA-01: satisfy TC-VIEW.FORMULA-01 partial: steps 1 to 4, and the line of plain text that step 5 searches; render.rs puts the formulas in the HTML, source.rs gives the notes of steps 1 and 6, and step 7, in the browser, has no automatic test yet

    /// Every tag of `html` is one that this module writes, each attribute is
    /// one of its own, and no text or value holds markup.
    fn well_formed(html: &str) -> Result<(), String> {
        const TAGS: [&str; 24] = [
            "math", "mrow", "mi", "mn", "mo", "mtext", "mspace", "msub", "msup", "msubsup", "munder", "mover",
            "munderover", "mfrac", "msqrt", "mroot", "mtable", "mtr", "mtd", "mstyle", "mphantom", "mpadded", "span",
            "code",
        ];
        const ATTRIBUTES: [&str; 21] = [
            "display", "mathvariant", "stretchy", "minsize", "maxsize", "lspace", "rspace", "movablelimits",
            "linethickness", "displaystyle", "accent", "accentunder", "columnalign", "columnspacing", "scriptlevel",
            "width", "height", "depth", "style", "class", "title",
        ];
        let mut rest = html;
        while let Some(at) = rest.find('<') {
            if rest[..at].contains('>') {
                return Err(format!("a bare `>` before {}", &rest[at..]));
            }
            let end = at + rest[at..].find('>').ok_or("a tag that does not end")?;
            let tag = rest[at + 1..end].trim_end_matches('/');
            let tag = tag.strip_prefix('/').unwrap_or(tag);
            let (name, mut attributes) = tag.split_once(' ').unwrap_or((tag, ""));
            if !TAGS.contains(&name) {
                return Err(format!("the tag `{name}`"));
            }
            while !attributes.is_empty() {
                let (key, value) = attributes.split_once("=\"").ok_or(format!("the attributes `{attributes}`"))?;
                if !ATTRIBUTES.contains(&key) {
                    return Err(format!("the attribute `{key}`"));
                }
                let (value, after) = value.split_once('"').ok_or("a value that does not end")?;
                if value.contains(['<', '>']) {
                    return Err(format!("the value `{value}`"));
                }
                attributes = after.strip_prefix(' ').unwrap_or(after);
            }
            rest = &rest[end + 1..];
        }
        if rest.contains('>') {
            return Err(format!("a bare `>` in {rest}"));
        }
        Ok(())
    }

    /// The MathML within `<math>`.
    fn set(source: &str) -> String {
        let all = mathml(source, false).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        well_formed(&all).unwrap_or_else(|e| panic!("{source}: {e} in {all}"));
        all.strip_prefix("<math>").and_then(|s| s.strip_suffix("</math>")).unwrap().to_string()
    }

    fn display(source: &str) -> String {
        let all = mathml(source, true).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        well_formed(&all).unwrap_or_else(|e| panic!("{source}: {e} in {all}"));
        all.strip_prefix("<math display=\"block\">").and_then(|s| s.strip_suffix("</math>")).unwrap().to_string()
    }

    fn not_set(source: &str) -> String {
        match mathml(source, false) {
            Ok(m) => panic!("{source} was set: {m}"),
            Err(Unknown(what)) => what,
        }
    }

    #[test]
    fn a_power_of_ten_is_set_as_tex_sets_it() {
        assert_eq!(set("1.7 \\times 10^{38}"), "<mrow><mn>1.7</mn><mo>×</mo><msup><mn>10</mn><mn>38</mn></msup></mrow>");
        // TeX's power takes one character: the 8 follows it.
        assert_eq!(set("10^38"), "<mrow><msup><mn>10</mn><mn>3</mn></msup><mn>8</mn></mrow>");
        assert_eq!(set("x^2_i"), "<msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup>");
        assert_eq!(set("e^{-x}"), "<msup><mi>e</mi><mrow><mo>−</mo><mi>x</mi></mrow></msup>");
        assert_eq!(set("{}^{14}C"), "<mrow><msup><mrow></mrow><mn>14</mn></msup><mi>C</mi></mrow>");
        assert_eq!(set("f'"), "<msup><mi>f</mi><mo>′</mo></msup>");
        assert_eq!(set("g''^2"), "<msup><mi>g</mi><mrow><mo>″</mo><mn>2</mn></mrow></msup>");
        assert_eq!(not_set("x^2'"), "a prime after a power");
        assert_eq!(text("1.7 \\times 10^{38}"), "1.7 × 10^38");
        assert_eq!(text("10^38"), "10^3 8");
        assert_eq!(text("x^{n+1} \\le \\frac{a+b}{2}"), "x^(n + 1) ≤ (a + b)/2");
        assert_eq!(text("-x + (a+b) - c"), "−x + (a + b) − c");
    }

    #[test]
    fn letters_digits_and_operators_take_their_elements() {
        assert_eq!(
            set("\\alpha + \\Gamma - 3.14 * x"),
            "<mrow><mi>α</mi><mo>+</mo><mi mathvariant=\"normal\">Γ</mi><mo>−</mo><mn>3.14</mn><mo>∗</mo><mi>x</mi></mrow>"
        );
        assert_eq!(set("1,000"), "<mrow><mn>1</mn><mo>,</mo><mn>000</mn></mrow>");
        assert_eq!(set("1{,}000"), "<mrow><mn>1</mn><mo lspace=\"0\" rspace=\"0\">,</mo><mn>000</mn></mrow>");
        assert_eq!(text("1{,}000"), "1,000");
        assert_eq!(set("a/b"), "<mrow><mi>a</mi><mo stretchy=\"false\" lspace=\"0\" rspace=\"0\">/</mo><mi>b</mi></mrow>");
        assert_eq!(set("x < y \\land z"), "<mrow><mi>x</mi><mo>&lt;</mo><mi>y</mi><mo>∧</mo><mi>z</mi></mrow>");
        assert_eq!(set("a \\not= b \\not\\in C"), "<mrow><mi>a</mi><mo>≠</mo><mi>b</mi><mo>∉</mo><mi>C</mi></mrow>");
        assert_eq!(set("\\infty"), "<mi mathvariant=\"normal\">∞</mi>");
        assert_eq!(set("\\not\\not="), set("\\not≠"));
        assert_eq!(set("x\\ y"), set("x\\\ny"));
        assert_eq!(set("5\\%"), "<mrow><mn>5</mn><mi mathvariant=\"normal\">%</mi></mrow>");
    }

    #[test]
    fn fractions_roots_and_large_operators() {
        assert_eq!(set("\\frac{a+b}{2}"), "<mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mn>2</mn></mfrac>");
        assert_eq!(set("\\frac12"), "<mfrac><mn>1</mn><mn>2</mn></mfrac>");
        assert_eq!(set("\\dfrac{1}{x}"), "<mfrac displaystyle=\"true\"><mn>1</mn><mi>x</mi></mfrac>");
        assert!(set("\\binom{n}{k}").contains("<mfrac linethickness=\"0\"><mi>n</mi><mi>k</mi></mfrac>"));
        assert_eq!(set("\\sqrt[3]{x}"), "<mroot><mi>x</mi><mn>3</mn></mroot>");
        assert_eq!(set("\\sqrt{2}"), "<msqrt><mn>2</mn></msqrt>");
        assert_eq!(
            set("\\sum_{i=1}^{n} i"),
            "<mrow><munderover><mo movablelimits=\"true\">∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>i</mi></mrow>"
        );
        assert_eq!(set("\\int_0^1"), "<msubsup><mo>∫</mo><mn>0</mn><mn>1</mn></msubsup>");
        assert_eq!(set("\\int\\limits_0^1"), "<munderover><mo movablelimits=\"false\">∫</mo><mn>0</mn><mn>1</mn></munderover>");
        assert_eq!(set("\\sum\\nolimits_i"), "<msub><mo>∑</mo><mi>i</mi></msub>");
        assert_eq!(not_set("x\\limits"), "`\\limits` after what takes no limits");
    }

    #[test]
    fn functions_take_their_space() {
        assert_eq!(set("\\sin x"), "<mrow><mi>sin</mi><mo>\u{2061}</mo><mspace width=\"0.1667em\"/><mi>x</mi></mrow>");
        assert_eq!(set("\\log(x)"), "<mrow><mi>log</mi><mo>\u{2061}</mo><mo stretchy=\"false\">(</mo><mi>x</mi><mo stretchy=\"false\">)</mo></mrow>");
        assert!(set("\\lim_{x \\to 0} f").starts_with("<mrow><munder><mo lspace=\"0\" rspace=\"0\" movablelimits=\"true\">lim</mo>"));
        assert!(set("\\log_2 n").starts_with("<mrow><msub><mi>log</mi><mn>2</mn></msub><mo>\u{2061}</mo>"));
        assert_eq!(set("\\operatorname{lcm}(a)").matches("<mi>lcm</mi>").count(), 1);
        assert!(set("\\operatorname*{argmax}_x f").contains("<munder><mo lspace=\"0\" rspace=\"0\" movablelimits=\"true\">argmax</mo>"));
        assert_eq!(text("\\sin x + \\log(y)"), "sin x + log(y)");
    }

    #[test]
    fn delimiters_grow_where_tex_has_them_grow() {
        assert_eq!(
            set("\\left( \\frac{1}{2} \\right]"),
            "<mrow><mo stretchy=\"true\">(</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo stretchy=\"true\">]</mo></mrow>"
        );
        assert_eq!(set("\\left. x \\middle| y \\right."), "<mrow><mrow><mi>x</mi><mo stretchy=\"true\">|</mo><mi>y</mi></mrow></mrow>");
        assert_eq!(set("\\left\\{ x \\right\\}"), "<mrow><mo stretchy=\"true\">{</mo><mi>x</mi><mo stretchy=\"true\">}</mo></mrow>");
        assert_eq!(set("\\big("), "<mo stretchy=\"true\" minsize=\"1.2em\" maxsize=\"1.2em\">(</mo>");
        assert_eq!(set("\\{a\\}"), "<mrow><mo stretchy=\"false\">{</mo><mi>a</mi><mo stretchy=\"false\">}</mo></mrow>");
        assert_eq!(set("\\langle x \\rangle").matches("stretchy=\"false\"").count(), 2);
        assert_eq!(not_set("\\left( x"), "`\\left` without its `\\right`");
        assert_eq!(not_set("x \\right)"), "`\\right` without its `\\left`");
        assert_eq!(not_set("x \\middle|"), "`\\middle` outside `\\left` and `\\right`");
    }

    #[test]
    fn texts_alphabets_accents_and_spaces() {
        assert_eq!(set("\\text{if } x"), "<mrow><mtext>if\u{a0}</mtext><mi>x</mi></mrow>");
        assert_eq!(set("\\textbf{all}"), "<mtext style=\"font-weight: bold\">all</mtext>");
        assert_eq!(set("\\text{5\\% \\& more}"), "<mtext>5% &amp; more</mtext>");
        assert_eq!(set("\\mathbb{R}^n"), "<msup><mi>ℝ</mi><mi>n</mi></msup>");
        assert_eq!(set("\\mathbf{x1}"), "<mrow><mi>𝐱</mi><mn>𝟏</mn></mrow>");
        assert_eq!(set("\\mathcal{L}"), "<mi>ℒ</mi>");
        assert_eq!(set("\\mathrm{d}x"), "<mrow><mi mathvariant=\"normal\">d</mi><mi>x</mi></mrow>");
        assert_eq!(set("\\mathrm{max}"), "<mi>max</mi>");
        assert_eq!(set("\\hat{x}"), "<mover accent=\"true\"><mi>x</mi><mo stretchy=\"false\">\u{2c6}</mo></mover>");
        assert_eq!(set("\\overline{AB}"), "<mover accent=\"true\"><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy=\"true\">\u{203e}</mo></mover>");
        assert!(set("\\overbrace{a+b}^{n}").starts_with("<mover><mover><mrow>"));
        assert_eq!(set("a\\,b\\quad c"), "<mrow><mi>a</mi><mspace width=\"0.1667em\"/><mi>b</mi><mspace width=\"1em\"/><mi>c</mi></mrow>");
        assert_eq!(text("\\hat{x} = \\vec{v}"), "x\u{302} = v\u{20d7}");
        assert_eq!(not_set("\\text{\\foo}"), "`\\foo` in a text");
        assert_eq!(not_set("\\text{$x$}"), "mathematics within a text");
    }

    #[test]
    fn matrices_cases_and_aligned_equations() {
        assert_eq!(
            set("\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"),
            "<mrow><mo stretchy=\"true\">(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>\
             <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo stretchy=\"true\">)</mo></mrow>"
        );
        let cases = set("|x| = \\begin{cases} x & \\text{if } x \\ge 0 \\\\ -x & \\text{otherwise} \\end{cases}");
        assert!(cases.contains("<mo stretchy=\"true\">{</mo><mtable columnalign=\"left\">"), "{cases}");
        assert_eq!(cases.matches("<mtr>").count(), 2);
        // What `align` holds, which a display sets as rows aligned at `&`.
        let aligned = display("x &= 1 \\\\\n y &= 2 \\\\");
        assert!(aligned.starts_with("<mtable displaystyle=\"true\" columnalign=\"right left\" columnspacing=\"0em\">"), "{aligned}");
        assert_eq!(aligned.matches("<mtr>").count(), 2);
        assert!(aligned.contains("<mtd><mrow><mi></mi><mo>=</mo><mn>1</mn></mrow></mtd>"), "{aligned}");
        assert!(display("a \\\\ b").contains("<mtable displaystyle=\"true\"><mtr>"));
        assert_eq!(display("\\sum_i x_i"), set("\\sum_i x_i"));
        let array = set("\\begin{array}{l|r} 1 & 2 \\end{array}");
        assert!(array.starts_with("<mtable columnalign=\"left right\">"), "{array}");
        assert!(set("\\sum_{\\substack{i < n \\\\ j}} x").contains("<mtable><mtr><mtd><mrow><mi>i</mi>"));
        assert_eq!(not_set("a & b"), "`&` outside a table");
        assert_eq!(not_set("a \\\\ b"), "a line break outside a table");
        assert_eq!(not_set("\\begin{tikzpicture}\\end{tikzpicture}"), "the environment `tikzpicture`");
        assert_eq!(not_set("\\begin{matrix} a \\end{pmatrix}"), "`\\end{pmatrix}` where `matrix` is open");
        assert_eq!(text("\\begin{cases} 1 & x > 0 \\\\ 0 & x \\le 0 \\end{cases}"), "{1 x > 0; 0 x ≤ 0");
    }

    #[test]
    fn a_script_of_text_is_marked_where_it_would_read_otherwise() {
        assert!(marks_script(Some('0'), "38", true));
        assert!(marks_script(Some('H'), "2", false));
        assert!(marks_script(Some('0'), "n", true));
        assert!(!marks_script(Some('1'), "st", true));
        assert!(!marks_script(Some('e'), "®", true));
        assert!(!marks_script(None, "*", true));
    }

    #[test]
    fn what_reqman_does_not_know_is_named() {
        assert_eq!(not_set("\\foo{x}"), "`\\foo`");
        assert_eq!(not_set("\\color{red}{x}"), "`\\color`");
        assert_eq!(not_set("{x"), "a brace that does not close");
        assert_eq!(not_set("x}"), "a brace that closes nothing");
        assert_eq!(not_set("x^a^b"), "a second power of one base");
        assert_eq!(not_set("x^"), "a power, an index or a macro without its argument");
        assert_eq!(not_set("\\frac{1}"), "a power, an index or a macro without its argument");
        assert_eq!(not_set("x \\"), "a backslash at the end");
        assert_eq!(not_set("\\operatorname{a\"b}"), "the name `a\"b` of an operator");
        assert_eq!(text("\\foo{x} + 1"), "\\foo{x} + 1");
        let shown = html("\\foo{x}", false);
        assert_eq!(
            shown,
            "<code class=\"formula unknown\" title=\"Shown as written: reqman does not know `\\foo`.\">$\\foo{x}$</code>"
        );
        assert!(html("x", true).starts_with("<span class=\"formula\"><math display=\"block\">"));
    }

    #[test]
    fn nothing_of_a_formula_becomes_markup() {
        for hostile in [
            "\\text{</math><script>alert(1)</script>}",
            "x < y > z & w",
            "\\text{\" onclick=\"alert(1)}",
            "\\operatorname{<b>}",
            "\\begin{<b>}",
            "\\mathbb{<}",
            "\\foo{\"><img src=x onerror=alert(1)>}",
            "a\\\\ b & </code>",
        ] {
            for display in [false, true] {
                let out = html(hostile, display);
                well_formed(&out).unwrap_or_else(|e| panic!("{hostile}: {e} in {out}"));
            }
        }
        let deep = format!("{}x{}", "{".repeat(1000), "}".repeat(1000));
        assert_eq!(not_set(&deep), format!("groups nested more than {DEEPEST} deep"));
        let deep = format!("{}x{}", "\\frac{".repeat(100), "}{1}".repeat(100));
        assert_eq!(not_set(&deep), format!("groups nested more than {DEEPEST} deep"));
        for repeated in ["\\not", "\\displaystyle", "\\sqrt", "\\left(", "\\begin{matrix}", "x^", "\\hat"] {
            let deep = repeated.repeat(100_000);
            assert!(mathml(&deep, false).is_err(), "{repeated}");
        }
        assert!(mathml(&"{x}".repeat(DEEPEST), false).is_ok());
    }
}
