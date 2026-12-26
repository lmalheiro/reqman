//! The texts of a specification as the editor's readers see them.
//!
//! The Markdown that the session works on names a figure, a table or a
//! section by its label, as the sources do: a new caption then alters no text
//! but its own. What a reader sees says what the label stands at, and leads
//! there.

use reqman_core::format;
use reqman_core::model::ArtifactType;
pub use reqman_core::render::escape_html;
use reqman_core::render::{markdown_to_html, markdown_to_text};
use reqman_import::label::{self, Home, Labels};
use reqman_import::{Imported, convert};
use std::collections::BTreeMap;
use std::ops::Range;

/// How much of a caption the tip of a reference says.
const TIP: usize = 160;

/// The blocks of a text in Markdown. One with a fence around it may hold
/// empty lines.
pub fn blocks(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    let (mut start, mut at, mut fenced) = (0, 0, false);
    for part in text.split("\n\n") {
        let fences = part.lines().filter(|l| l.trim_start().starts_with("```")).count();
        fenced ^= fences % 2 == 1;
        at += part.len();
        if !fenced {
            out.push(&text[start..at]);
            start = at + 2;
        }
        at += 2;
    }
    out.extend(text.get(start..).filter(|rest| fenced && !rest.is_empty()));
    out
}

/// The text of an artifact or of a section as HTML.
pub fn html(md: &str, home: &Home, imported: &Imported) -> String {
    dress(&markdown_to_html(md, &home.path(), &imported.state), home, imported)
}

/// Marks in the HTML of a whole text what the page has a use for: its
/// drawings, its captions with their labels, and its references to labels,
/// which take the names of what they refer to. Puts the table of the types
/// where the toolchain does.
pub fn dress(html: &str, home: &Home, imported: &Imported) -> String {
    const KEPT: &str = "<pre><code class=\"language-latex\">";
    const ENDS: &str = "</code></pre>";
    const LINK: &str = "<a href=\"";
    let labels = &imported.labels;
    let mut captions: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for (label, n) in labels.at_captions(home) {
        captions.entry(n).or_default().push(named(label));
    }
    let mut shown = 0;
    let mut out = String::with_capacity(html.len());
    let mut from = 0;
    for (at, _) in html.match_indices('<') {
        let rest = &html[at..];
        if let Some((source, after)) = rest.strip_prefix(KEPT).and_then(|r| r.split_once(ENDS)) {
            if convert::drawable(source) {
                out.push_str(&html[from..at]);
                out.push_str("<pre class=\"drawing\"><code>");
                from = at + KEPT.len();
            } else if source.trim().strip_prefix('\\') == Some(label::TYPES.0) {
                out.push_str(&html[from..at]);
                out.push_str(&all_types(imported));
                from = html.len() - after.len();
            }
            continue;
        }
        let link = rest.strip_prefix(LINK).and_then(|r| r.split_once("\">"));
        let Some((target, (words, after))) = link.and_then(|(t, r)| Some((t, r.split_once("</a>")?))) else { continue };
        if target == convert::CAPTION {
            out.push_str(&html[from..at]);
            let at_it = captions.get(&shown).map(|l| attribute("data-labels", &l.join(" "))).unwrap_or_default();
            shown += 1;
            // It has a paragraph of its own, but for one that is all of an
            // item.
            for (opens, element, rest) in [("<p><em>", "p", "<em>"), ("<em>", "em", "")] {
                if let Some(before) = out.strip_suffix(opens).map(str::len) {
                    out.truncate(before);
                    out.push_str(&format!("<{element} class=\"caption\"{at_it}>{rest}"));
                    break;
                }
            }
            out.push_str(words);
        } else if let Some(label) = label::addressed(target) {
            out.push_str(&html[from..at]);
            out.push_str(&reference(&label, words, home, labels));
        } else {
            continue;
        }
        from = html.len() - after.len();
    }
    out.push_str(&html[from..]);
    out
}

/// A part of a dressed text, to show alone. Its references name a drawing by
/// its place in the whole text, and `drawings` are the places that the part
/// holds: these count from the start of the part, and the others go.
pub fn part(html: &str, drawings: Range<usize>) -> String {
    const AT: &str = " data-at=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some((before, after)) = rest.split_once(AT) {
        out.push_str(before);
        let (n, next) = after.split_once('"').unwrap_or((after, ""));
        // One that comes with its source stands in another text.
        let elsewhere = next.starts_with(" data-source=");
        match n.parse::<usize>() {
            Ok(n) if elsewhere => out.push_str(&format!("{AT}{n}\"")),
            Ok(n) if drawings.contains(&n) => out.push_str(&format!("{AT}{}\"", n - drawings.start)),
            _ => {}
        }
        rest = next;
    }
    out + rest
}

/// What the document calls a stereotype.
pub fn stereotype(imported: &Imported, name: &str) -> String {
    imported.stereotypes.get(name).cloned().unwrap_or_else(|| spaced(name))
}

/// The table of these types.
pub fn types(imported: &Imported, shown: &dyn Fn(&ArtifactType) -> bool) -> String {
    let row = |t: &ArtifactType| {
        let stereotype = stereotype(imported, &t.stereotype);
        let cells = [&t.prefix, &format!("«{stereotype}»"), &t.description].map(|c| escape_html(c));
        format!("<tr><td>{}</td><td><em>{}</em></td><td>{}</td></tr>\n", cells[0], cells[1], cells[2])
    };
    let rows: String = imported.state.project.types.iter().filter(|t| shown(t)).map(row).collect();
    format!(
        "<table><thead><tr><th>Prefix</th><th>Stereotype</th><th>Artifact type</th></tr></thead>\n<tbody>{rows}</tbody>\
         </table>\n"
    )
}

/// The table of the types that the document has artifacts of, and its caption.
fn all_types(imported: &Imported) -> String {
    let (_, label, kind, caption) = label::TYPES;
    let used = |t: &ArtifactType| imported.state.artifacts.keys().any(|k| k.prefix == t.prefix);
    let labels = attribute("data-labels", &named(label));
    format!("{}<p class=\"caption\"{labels}><em>{kind}: {caption}</em></p>", types(imported, &used))
}

/// The words of a name such as `stakeholderRequirement`.
fn spaced(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// A label as an attribute holds it.
fn named(label: &str) -> String {
    label::address(label)[label::ADDRESS.len()..].to_string()
}

fn attribute(name: &str, value: &str) -> String {
    format!(" {name}=\"{}\"", escape_html(value))
}

/// A link to what a label stands at. Where the text says nothing but the
/// label, it says what that is.
fn reference(label: &str, words: &str, home: &Home, labels: &Labels) -> String {
    let Some(at) = labels.get(label) else {
        return format!("<a class=\"missing\" title=\"Nothing has the label {}\">{words}</a>", escape_html(label));
    };
    let own = words != escape_html(label).replace("&quot;", "\"");
    let words = if own { words.to_string() } else { phrase(&at.words()) };
    let to = match &at.home {
        Home::Artifact(key) => key.to_string(),
        Home::Section(name) => format!("section-{name}"),
    };
    let mut out = format!("<a href=\"#{to}\"");
    let mut add = |name: &str, value: &str| out.push_str(&attribute(name, value));
    match (&at.float, &at.home) {
        (Some(f), _) => {
            let here = at.home == *home;
            let caption = format!("{}: {}", f.kind, f.caption);
            add("data-label", &named(label));
            add("title", &cut(&caption.replace('`', "")));
            if let Some((n, source)) = &f.drawing {
                add("data-at", &n.to_string());
                if !here {
                    add("data-source", source);
                }
            }
            if !here {
                add("data-caption", &caption);
            }
        }
        (None, Home::Artifact(_)) => add("class", "artifact"),
        (None, Home::Section(_)) if own => add("title", &at.name.replace('`', "")),
        (None, Home::Section(_)) => {}
    }
    format!("{out}>{words}</a>")
}

/// Plain text with code between grave accents, as HTML.
fn phrase(text: &str) -> String {
    let code = |(i, part): (usize, &str)| match i % 2 {
        0 => escape_html(part),
        _ => format!("<code>{}</code>", escape_html(part)),
    };
    text.split('`').enumerate().map(code).collect()
}

/// A text with no more than a line or two of it.
fn cut(text: &str) -> String {
    match text.char_indices().nth(TIP) {
        Some((most, _)) => format!("{}…", text[..most].rsplit_once(' ').map_or(&text[..most], |(t, _)| t)),
        None => text.to_string(),
    }
}

/// A text in plain words, with its references as its readers see them, and
/// without its local diagrams: what these show, other artifacts say.
pub fn plain(md: &str, labels: &Labels) -> String {
    let local = format!("```latex\n\\{}", convert::LOCAL);
    let md = match md.contains(&local) {
        true => blocks(md).into_iter().filter(|b| !b.trim_start().starts_with(&local)).collect::<Vec<_>>().join("\n\n"),
        false => md.to_string(),
    };
    let mut out = md.clone();
    for l in format::find_links(&md).iter().rev() {
        let label = label::addressed(&l.target).filter(|label| l.text == convert::escape(label));
        if let Some(at) = label.and_then(|label| labels.get(&label)) {
            out.replace_range(l.start..l.end, &convert::escape(&at.words()));
        }
    }
    markdown_to_text(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqman_core::ident::Key;
    use reqman_import::{Options, import};

    const MAIN: &str = r"\reqmantype{ABC}{need}{Need}\reqmantype{DES}{design}{Design}
\begin{document}
\chapter{The \texttt{run}}\label{sec:run}
See Figure~\ref{fig:run} and \hyperref[fig:run]{the \emph{first}} one, Table~\ref{tab:all}, Section~\ref{sec:run},
\hyperref[sec:run]{here}, \ref{fig:no}, \ref{tab:a<b&c}.

\begin{figure}
  \begin{tikzpicture}
    \node {a < b};
  \end{tikzpicture}
  \caption{A \texttt{run} \& more: it ends.}\label{fig:run}\label{fig:same}
\end{figure}

\newpage
\begin{itemize}
  \item \begin{table}\begin{tabular}{l}x\end{tabular}\caption{All of them}\label{tab:all}\end{table}
\end{itemize}

\begin{requirement}{ABC-X.A-01}[draft][need]{First}
  It shall run as Figure~\ref{fig:run} and \ref{req:DES-X.B-01} show.

  \begin{figure}\includegraphics{b}\caption{One}\label{fig:own}\end{figure}
  Figure~\ref{fig:own} shows it.
\end{requirement}
\begin{requirement}{DES-X.B-01}[draft][design]{Second}
  It runs.
\end{requirement}
\end{document}";

    fn specification() -> Imported {
        let options = Options { keep_labels: true, ..Default::default() };
        import("main.tex", &|_| Ok(MAIN.replace("\\begin{figure}", "\\begin{figure}[H]")), &options).unwrap()
    }

    fn section(i: &Imported) -> String {
        html(&i.state.sections["the-run"].body, &Home::Section("the-run".into()), i)
    }

    /// The links of a text, without the LaTeX of the drawings.
    fn links(html: &str) -> Vec<&str> {
        html.split("<a ").skip(1).map(|l| l.split("</a>").next().unwrap()).collect()
    }

    #[test]
    fn a_reference_names_what_it_leads_to() {
        let i = specification();
        let html = section(&i);
        let run = "href=\"#section-the-run\" data-label=\"fig:run\" title=\"Figure: A run &amp; more: it ends.\" data-at=\"0\"";
        assert_eq!(
            links(&html)[..7],
            [
                &format!("{run}>“A <code>run</code> &amp; more”"),
                &format!("{run}>the <em>first</em>"),
                "href=\"#section-the-run\" data-label=\"tab:all\" title=\"Table: All of them\">“All of them”",
                "href=\"#section-the-run\">“The <code>run</code>”",
                "href=\"#section-the-run\" title=\"The run\">here",
                "class=\"missing\" title=\"Nothing has the label fig:no\">fig:no",
                "class=\"missing\" title=\"Nothing has the label tab:a&lt;b&amp;c\">tab:a&lt;b&amp;c",
            ]
        );
        assert_eq!(i.missing.keys().collect::<Vec<_>>(), ["fig:no", "tab:a<b&c"]);
    }

    #[test]
    fn what_stands_elsewhere_comes_with_its_drawing() {
        let i = specification();
        let key = Key::new("ABC", "X.A");
        let html = html(&i.state.get(&key).unwrap().body, &Home::Artifact(key), &i);
        let links = links(&html);
        let source = "\\begin{figure}[H]\n  \\begin{tikzpicture}\n    \\node {a &lt; b};\n";
        assert!(links[0].contains(&format!("data-source=\"{source}")), "{}", links[0]);
        assert!(links[0].contains(" data-caption=\"Figure: A `run` &amp; more: it ends.\""), "{}", links[0]);
        assert_eq!(links[1], "href=\"#DES-X.B\" class=\"artifact\">DES-X.B-01");
        assert_eq!(links[2], "href=\"#ABC-X.A\" data-label=\"fig:own\" title=\"Figure: One\" data-at=\"0\">“One”");
    }

    #[test]
    fn a_caption_has_the_labels_that_lead_to_it() {
        let html = section(&specification());
        assert!(
            html.contains("<p class=\"caption\" data-labels=\"fig:run fig:same\"><em>Figure: A <code>run</code>"),
            "{html}"
        );
        assert!(
            html.contains("<p class=\"caption\" data-labels=\"tab:all\"><em>Table: All of them</em></p>"),
            "{html}"
        );
        assert_eq!(html.matches("<pre class=\"drawing\">").count(), 1);
        // One that is all of an item has no paragraph.
        let alone = "<li><em><a href=\"#caption\">Table</a>: One</em></li>";
        let home = Home::Section("the-run".into());
        let dressed = dress(alone, &home, &specification());
        assert_eq!(dressed, "<li><em class=\"caption\" data-labels=\"fig:run fig:same\">Table: One</em></li>");
    }

    #[test]
    fn the_table_of_the_types_stands_where_the_toolchain_has_it() {
        let main = r"\reqmantype{ABC}{stakeholderNeed}{Need: what someone wants \& needs.}
\reqmantype{USE}{useCase}{Use Case}\reqmantype{DES}{design}{Design}
\begin{document}
\reqmanlabel{design}{the design}
\chapter{Types}
See Table~\ref{tab:sysml-requirement-stereotypes}.

\includereqstereotypes

\begin{requirement}{ABC-X.A-01}[draft][stakeholderNeed]{First}\end{requirement}
\begin{requirement}{DES-X.B-01}[draft][design]{Second}\end{requirement}
\end{document}";
        let options = Options { keep_labels: true, ..Default::default() };
        let i = import("main.tex", &|_| Ok(main.into()), &options).unwrap();
        let html = html(&i.state.sections["types"].body, &Home::Section("types".into()), &i);
        let row = |cells: [&str; 3]| {
            format!("<tr><td>{}</td><td><em>{}</em></td><td>{}</td></tr>\n", cells[0], cells[1], cells[2])
        };
        // Of the use cases there is none.
        let rows = row(["ABC", "«stakeholder need»", "Need: what someone wants &amp; needs."])
            + &row(["DES", "«the design»", "Design"]);
        let caption = "data-labels=\"tab:sysml-requirement-stereotypes\"><em>Table: Artifact types and their stereotypes</em></p>";
        assert!(html.contains(&format!("<tbody>{rows}</tbody></table>\n<p class=\"caption\" {caption}")), "{html}");
        assert!(html.contains("data-label=\"tab:sysml-requirement-stereotypes\"") && !html.contains("<pre"), "{html}");
    }

    #[test]
    fn plain_words_name_it_too() {
        let i = specification();
        let text = plain(&i.state.sections["the-run"].body, &i.labels);
        assert!(
            text.starts_with(
                "See Figure “A run & more” and the first one, Table “All of them”, Section “The run”, here, fig:no,"
            ),
            "{text}"
        );
        assert!(text.contains("Figure: A run & more: it ends."), "{text}");
    }

    #[test]
    fn a_fence_holds_its_empty_lines() {
        assert_eq!(blocks("a\n\n```latex\nb\n\nc\n```\n\nd"), ["a", "```latex\nb\n\nc\n```", "d"]);
        assert_eq!(cut("short"), "short");
        assert_eq!(cut(&"word ".repeat(60)), format!("{}…", "word ".repeat(32).trim_end()));
    }
}
