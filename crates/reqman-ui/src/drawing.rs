//! What the page works out about drawings: which text of a picture comes from
//! which line of the source, how the picture lies in its window, and which
//! drawing to ask the server for next.

use crate::scene::Camera;
use reqman_api::{Part, Sketch};
use reqman_layout::Size;
use std::collections::VecDeque;

/// The drawing that holds a line of a body, and which of its lines that is.
pub fn holding(sketches: &[Sketch], line: u32) -> Option<(usize, u32)> {
    sketches.iter().enumerate().find_map(|(i, s)| {
        let lines = s.source.split('\n').count() as u32;
        (s.line..s.line + lines).contains(&line).then(|| (i, line - s.line + 1))
    })
}

/// What a line of a text says, without the spaces around it, in the units of
/// UTF-16 that the text editor counts in.
pub fn passage(text: &str, line: u32) -> Option<(usize, usize)> {
    let units = |s: &str| s.encode_utf16().count();
    let mut lines = text.split('\n');
    let before: usize = lines.by_ref().take(line.checked_sub(1)? as usize).map(|l| units(l) + 1).sum();
    let line = lines.next()?;
    let start = before + units(&line[..line.len() - line.trim_start().len()]);
    Some((start, start + units(line.trim())))
}

/// For each line of a drawing, the line where its statement starts: a path
/// goes on to its semicolon, and a macro to the end of its last argument.
fn statements(source: &str) -> Vec<u32> {
    const PATHS: [&str; 8] =
        ["\\node", "\\draw", "\\path", "\\fill", "\\filldraw", "\\coordinate", "\\matrix", "\\graph"];
    let mut out = Vec::new();
    let (mut first, mut braces, mut path) = (1, 0i32, false);
    for (n, line) in (1..).zip(source.split('\n')) {
        let text = line.trim();
        if braces == 0 && !path && !text.starts_with(['{', '[']) {
            first = n;
        }
        out.push(first);
        path |= PATHS.iter().any(|p| text.starts_with(p));
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => drop(chars.next()),
                '%' => break,
                '{' => braces += 1,
                '}' => braces = (braces - 1).max(0),
                ';' if braces == 0 => path = false,
                _ => {}
            }
        }
        // Nothing goes on past the end of what holds it.
        if text.starts_with("\\end{") {
            (braces, path) = (0, false);
        }
    }
    out
}

/// The texts of a picture that a line of its source writes: those of the
/// line itself, or else those of its statement.
pub fn written<'a>(parts: &'a [Part], source: &str, line: u32) -> Vec<&'a Part> {
    let own: Vec<&Part> = parts.iter().filter(|p| p.line == line).collect();
    if !own.is_empty() {
        return own;
    }
    let starts = statements(source);
    let start = |line: u32| starts.get((line as usize).wrapping_sub(1));
    match start(line) {
        Some(here) => parts.iter().filter(|p| start(p.line) == Some(here)).collect(),
        None => Vec::new(),
    }
}

/// How far from a text a click still means it: an arrow lies that close to
/// its message.
const NEAR: f64 = 14.0;

/// The text at a point of a picture, or the nearest one close to it.
pub fn part_at(parts: &[Part], x: f64, y: f64) -> Option<&Part> {
    let away = |p: &Part| {
        let across = (p.x - x).max(x - p.x - p.width).max(0.0);
        let down = (p.y - y).max(y - p.y - p.height).max(0.0);
        across.hypot(down)
    };
    let (distance, found) = parts.iter().map(|p| (away(p), p)).min_by(|a, b| a.0.total_cmp(&b.0))?;
    (distance <= NEAR).then_some(found)
}

/// The space around a picture in its window.
const MARGIN: f64 = 24.0;

/// Pictures are shown larger than on paper, where there is room.
const LARGEST: f64 = 1.5;

/// How close the user can come.
pub const CLOSEST: f64 = 8.0;

/// Shows a whole picture, at the top of its window.
pub fn whole(picture: Size, window: Size) -> Camera {
    let fits = ((window.w - 2.0 * MARGIN) / picture.w.max(1.0)).min((window.h - 2.0 * MARGIN) / picture.h.max(1.0));
    laid(picture, window, fits.clamp(0.1, LARGEST))
}

fn laid(picture: Size, window: Size, zoom: f64) -> Camera {
    Camera { x: (window.w - picture.w * zoom) / 2.0, y: MARGIN, zoom }
}

/// Shows the next state of a picture that was whole. It keeps its size, so
/// that nothing moves with each letter typed, unless it no longer fits or has
/// become small.
pub fn whole_again(before: Camera, picture: Size, window: Size) -> Camera {
    let most = whole(picture, window);
    if before.zoom <= most.zoom && before.zoom > 0.75 * most.zoom { laid(picture, window, before.zoom) } else { most }
}

/// A drawing to ask the server for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub source: String,
    /// The artifact that holds it.
    pub key: Option<String>,
    /// Names the place in a text whose drawing this is. A new state of it
    /// takes the place of one that still waits.
    pub place: u32,
}

/// The drawings that the page waits for: it asks for a few at a time, and
/// for one after the other of those that are states of the same.
#[derive(Debug, Default)]
pub struct Queue {
    waiting: VecDeque<Wanted>,
    asked: Vec<Wanted>,
}

/// How many drawings the page asks for at a time.
const AT_ONCE: usize = 3;

impl Queue {
    pub fn want(&mut self, wanted: Wanted) {
        self.waiting.retain(|w| w.place != wanted.place);
        let held = |w: &Wanted| w.source == wanted.source;
        if !self.waiting.iter().any(held) && !self.asked.iter().any(held) {
            self.waiting.push_back(wanted);
        }
    }

    /// The next one to ask for now.
    pub fn ask(&mut self) -> Option<Wanted> {
        if self.asked.len() >= AT_ONCE {
            return None;
        }
        let free = |w: &Wanted| !self.asked.iter().any(|a| a.place == w.place);
        let next = self.waiting.iter().position(free)?;
        let next = self.waiting.remove(next)?;
        self.asked.push(next.clone());
        Some(next)
    }

    /// The server answered.
    pub fn done(&mut self, source: &str) {
        self.asked.retain(|w| w.source != source);
    }

    /// Whether an answer is on its way, or will be.
    pub fn holds(&self, source: &str) -> bool {
        self.waiting.iter().chain(&self.asked).any(|w| w.source == source)
    }
}

#[cfg(test)]
mod tests {
    // IMP-TEST.QUEUE-01: satisfy TC-EDIT.PREVIEW-01 partial: step 2, and the statement of step 4

    use super::*;

    const CALLS: &str = "\\begin{sequencediagram}
  \\newinst{a}{A}
  \\begin{call}{a}{x()}
    {b}{%
      y}
  \\end{call}
  \\node[draw]
    (k) {K; \\} k}
    at (0, 0);
  \\draw (a) -- (b);
\\end{sequencediagram}";

    fn part(line: u32, x: f64, y: f64) -> Part {
        Part { line, x, y, width: 40.0, height: 10.0 }
    }

    #[test]
    fn a_line_of_the_body_is_one_of_the_drawing() {
        let sketches =
            [Sketch { source: "a\n\nb".into(), line: 4 }, Sketch { source: "\\includegraphics{c}".into(), line: 9 }];
        assert_eq!(holding(&sketches, 3), None);
        assert_eq!(holding(&sketches, 4), Some((0, 1)));
        assert_eq!(holding(&sketches, 6), Some((0, 3)));
        assert_eq!(holding(&sketches, 7), None);
        assert_eq!(holding(&sketches, 9), Some((1, 1)));
    }

    #[test]
    fn a_line_is_found_in_the_units_of_the_text_editor() {
        let text = "é 𝛼\n  \\node {é};  \n\nlast";
        // The second character of the first line takes two units.
        assert_eq!(passage(text, 1), Some((0, 4)));
        assert_eq!(passage(text, 2), Some((7, 17)));
        assert_eq!(passage(text, 3), Some((20, 20)));
        assert_eq!(passage(text, 4), Some((21, 25)));
        assert_eq!((passage(text, 0), passage(text, 5)), (None, None));
    }

    #[test]
    fn a_statement_goes_on_to_its_end() {
        assert_eq!(statements(CALLS), [1, 2, 3, 3, 3, 6, 7, 7, 7, 10, 11]);
        // What was left open ends with what holds it.
        assert_eq!(statements("\\draw (a) -- {b\n\\end{tikzpicture}\nx"), [1, 1, 3]);
    }

    #[test]
    fn the_cursor_lights_up_what_its_line_writes() {
        let parts = [part(2, 0.0, 0.0), part(4, 0.0, 20.0), part(5, 0.0, 40.0), part(8, 0.0, 60.0)];
        let lines = |line| written(&parts, CALLS, line).iter().map(|p| p.line).collect::<Vec<_>>();
        assert_eq!(lines(2), [2]);
        // A line that writes something stands for itself, and another for
        // its whole statement.
        assert_eq!(lines(4), [4]);
        assert_eq!(lines(3), [4, 5]);
        assert_eq!(lines(9), [8]);
        assert_eq!(lines(10), [0u32; 0]);
        assert_eq!(lines(40), [0u32; 0]);
    }

    #[test]
    fn a_click_means_the_nearest_text() {
        let parts = [part(1, 10.0, 10.0), part(2, 10.0, 30.0), part(3, 30.0, 12.0)];
        let line = |x, y| part_at(&parts, x, y).map(|p| p.line);
        assert_eq!(line(12.0, 15.0), Some(1));
        assert_eq!(line(60.0, 15.0), Some(3));
        // An arrow below its message.
        assert_eq!(line(20.0, 48.0), Some(2));
        assert_eq!(line(20.0, 80.0), None);
        assert_eq!(part_at(&[], 0.0, 0.0), None);
    }

    #[test]
    fn a_picture_that_is_typed_keeps_its_size_while_it_can() {
        let window = Size { w: 648.0, h: 848.0 };
        let first = whole(Size { w: 400.0, h: 700.0 }, window);
        assert_eq!((first.x, first.y, first.zoom), (324.0 - 200.0 * first.zoom, 24.0, 800.0 / 700.0));
        // One that became shorter stays, one that became too long is fitted.
        let shorter = whole_again(first, Size { w: 400.0, h: 640.0 }, window);
        assert_eq!((shorter.zoom, shorter.y), (first.zoom, 24.0));
        assert_eq!(whole_again(first, Size { w: 400.0, h: 1600.0 }, window).zoom, 0.5);
        assert_eq!(whole_again(shorter, Size { w: 100.0, h: 100.0 }, window).zoom, shorter.zoom);
        assert_eq!(whole_again(Camera { zoom: 0.5, ..first }, Size { w: 100.0, h: 100.0 }, window).zoom, LARGEST);
    }

    #[test]
    fn only_the_last_state_of_a_drawing_is_asked_for() {
        let want = |source: &str, place| Wanted { source: source.into(), key: None, place };
        let mut q = Queue::default();
        let asks = |q: &mut Queue| std::iter::from_fn(|| q.ask()).map(|w| w.source).collect::<Vec<_>>();
        q.want(want("a1", 1));
        assert_eq!(asks(&mut q), ["a1"]);
        q.want(want("a2", 1));
        q.want(want("a3", 1));
        q.want(want("b", 2));
        // One state of a drawing at a time, and others beside it.
        assert_eq!(asks(&mut q), ["b"]);
        assert!(q.holds("a1") && q.holds("a3") && !q.holds("a2"));
        q.done("a1");
        assert_eq!(asks(&mut q), ["a3"]);
        // Asked for already, from elsewhere.
        q.want(want("b", 3));
        for (source, place) in [("c", 4), ("d", 5), ("e", 6)] {
            q.want(want(source, place));
        }
        assert_eq!(asks(&mut q), ["c"]);
        q.done("b");
        q.done("a3");
        assert_eq!(asks(&mut q), ["d", "e"]);
    }
}
