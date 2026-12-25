// The editor of a requirement's body: CodeMirror, with the little that
// reqman-ui needs of it. `npm ci && npm run build`, here, bundles it into
// ../assets/codemirror.js, which the repository holds, so that building
// reqman needs no Node.
//
// Colours and fonts are the page's own, through its CSS variables, so the
// editor follows the page's theme by itself.

import {Decoration, EditorView, MatchDecorator, ViewPlugin, drawSelection, dropCursor, highlightActiveLine, highlightSpecialChars, keymap, placeholder} from "@codemirror/view"
import {Annotation, EditorSelection, EditorState} from "@codemirror/state"
import {defaultKeymap, history, historyKeymap} from "@codemirror/commands"
import {HighlightStyle, StreamLanguage, bracketMatching, indentUnit, syntaxHighlighting} from "@codemirror/language"
import {autocompletion, closeBrackets, closeBracketsKeymap, completionKeymap, startCompletion} from "@codemirror/autocomplete"
import {lintKeymap, setDiagnostics} from "@codemirror/lint"
import {highlightSelectionMatches, search, searchKeymap} from "@codemirror/search"
import {stex} from "@codemirror/legacy-modes/mode/stex"
import {tags} from "@lezer/highlight"

const theme = EditorView.theme({
  "&": {color: "var(--ink)", backgroundColor: "var(--field)", fontSize: "12.5px"},
  "&.cm-focused": {outline: "none"},
  ".cm-scroller": {fontFamily: "var(--mono)", lineHeight: "1.6", overflow: "auto"},
  ".cm-content": {caretColor: "var(--ink)", padding: "10px 0"},
  ".cm-line": {padding: "0 12px"},
  ".cm-cursor, .cm-dropCursor": {borderLeftColor: "var(--ink)"},
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground": {
    backgroundColor: "var(--selection)",
  },
  ".cm-selectionMatch": {backgroundColor: "var(--match)"},
  // The selection lies under it.
  ".cm-activeLine": {backgroundColor: "transparent"},
  "&.cm-focused .cm-activeLine": {backgroundColor: "color-mix(in srgb, var(--ink) 5%, transparent)"},
  ".cm-placeholder": {color: "var(--ink-3)"},
  "&.cm-focused .cm-matchingBracket": {backgroundColor: "var(--match)", outline: "none"},
  ".cm-lintRange-error": {backgroundImage: "none", textDecoration: "underline wavy var(--critical) 1px", textUnderlineOffset: "3px"},
  ".cm-lintRange-warning": {backgroundImage: "none", textDecoration: "underline wavy var(--warning-ink) 1px", textUnderlineOffset: "3px"},
  ".cm-tooltip": {
    backgroundColor: "var(--raised)",
    color: "var(--ink)",
    border: "1px solid var(--line-2)",
    borderRadius: "8px",
    boxShadow: "var(--shadow)",
    overflow: "hidden",
    fontFamily: "var(--sans)",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul": {fontFamily: "var(--sans)", maxHeight: "15em", minWidth: "26em", maxWidth: "min(44em, 80vw)"},
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li": {
    display: "flex",
    gap: "10px",
    alignItems: "baseline",
    padding: "5px 10px",
    lineHeight: "1.35",
  },
  ".cm-tooltip-autocomplete > ul > li[aria-selected]": {backgroundColor: "var(--hover)", color: "var(--ink)"},
  ".cm-completionLabel": {fontWeight: "600", whiteSpace: "nowrap"},
  ".cm-completionDetail": {fontStyle: "normal", marginLeft: "0", color: "var(--ink-2)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap"},
  ".cm-completionMatchedText": {textDecoration: "none"},
  ".cm-diagnostic": {borderLeft: "none", padding: "7px 10px", maxWidth: "36em"},
  ".cm-diagnostic-error": {boxShadow: "inset 3px 0 0 var(--critical)"},
  ".cm-diagnostic-warning": {boxShadow: "inset 3px 0 0 var(--warning)"},
  ".cm-panels": {backgroundColor: "var(--surface-2)", color: "var(--ink)", borderColor: "var(--line)"},
  ".cm-panel.cm-search": {padding: "6px 10px", fontFamily: "var(--sans)"},
  ".cm-textfield": {backgroundColor: "var(--field)", border: "1px solid var(--line-2)", borderRadius: "6px"},
  ".cm-button": {backgroundImage: "none", backgroundColor: "var(--raised)", border: "1px solid var(--line-2)", borderRadius: "6px"},
})

const highlight = HighlightStyle.define([
  {tag: tags.comment, color: "var(--ink-3)", fontStyle: "italic"},
  {tag: [tags.tagName, tags.keyword, tags.atom, tags.standard(tags.name)], color: "var(--code-macro)"},
  {tag: [tags.bracket, tags.punctuation], color: "var(--ink-3)"},
  {tag: [tags.string, tags.number], color: "var(--code-text)"},
])

// Macros, names and identifiers are no words. The browser's spell checker
// leaves them out, so that its marks keep to the prose.
const names = new MatchDecorator({
  regexp: /\\(reqref|ref|texttt|url|begin|end)\{[^{}]*\}|\\[A-Za-z]+|\b[A-Z]{1,8}-[A-Z0-9.-]+|\breqman\b/g,
  decoration: Decoration.mark({attributes: {spellcheck: "false"}}),
})
const unspelled = ViewPlugin.fromClass(
  class {
    constructor(view) {
      this.marks = names.createDeco(view)
    }
    update(u) {
      this.marks = names.updateDeco(u, this.marks)
    }
  },
  {decorations: p => p.marks},
)

const fromOutside = Annotation.define()

/// What to insert for a reference to an artifact, and where the cursor goes.
function reference(view, id, from, to, wrapped) {
  let insert = wrapped ? `\\reqref{${id}}` : id
  let end = from + insert.length
  if (!wrapped) {
    // Within the braces: close them if they are open, and step out.
    if (view.state.sliceDoc(to, to + 1) === "}") end += 1
    else {
      insert += "}"
      end += 1
    }
  }
  view.dispatch({changes: {from, to, insert}, selection: {anchor: end}, userEvent: "input.complete"})
}

/// Offers artifacts: within \reqref{…} for whatever is typed, after the
/// prefix of an identifier, and after an @ for any words of a title.
function references(offer) {
  return context => {
    const {state, pos} = context
    let from, text, wrapped, start
    const inside = context.matchBefore(/\\reqref\{[^{}\n]*/)
    const named = context.matchBefore(/(^|[^A-Za-z0-9\\{-])[A-Z]{1,8}-[A-Z0-9.\-]*/)
    const asked = context.matchBefore(/@[^@\n{}\\]{0,40}/)
    if (inside) {
      from = inside.from + "\\reqref{".length
      wrapped = false
    } else if (named) {
      from = named.from + (/^[A-Z]/.test(named.text) ? 0 : 1)
      wrapped = true
    } else if (asked) {
      from = asked.from
      start = 1
      wrapped = true
    } else if (context.explicit) {
      const word = context.matchBefore(/[A-Za-z0-9.\-]*/)
      from = word ? word.from : pos
      wrapped = true
    } else return null
    text = state.sliceDoc(from + (start || 0), pos)
    const options = offer(text).map(([id, title, detail]) => ({
      label: id,
      detail: detail ? `${title} · ${detail}` : title,
      apply: (view, _completion, at, to) => reference(view, id, at, to, wrapped),
    }))
    return options.length ? {from, options, filter: false} : null
  }
}

/// A message, whose passages in backticks are code.
function phrase(message) {
  const parts = message.split("`")
  const out = document.createElement("span")
  // A backtick without its pair stands for itself.
  if (parts.length % 2 === 0) out.textContent = message
  else
    parts.forEach((part, i) => {
      const piece = document.createElement(i % 2 ? "code" : "span")
      piece.textContent = part
      out.append(piece)
    })
  return out
}

export class TextEditor {
  /// `changed` takes each new text, and `moved` the line that the cursor is
  /// in, counted from 1, while the text has the focus.
  constructor(parent, text, label, changed, moved, offer) {
    this.view = new EditorView({
      parent,
      state: EditorState.create({
        doc: text,
        extensions: [
          highlightSpecialChars(),
          history(),
          drawSelection(),
          dropCursor(),
          indentUnit.of("  "),
          EditorState.allowMultipleSelections.of(true),
          EditorView.lineWrapping,
          StreamLanguage.define(stex),
          syntaxHighlighting(highlight),
          unspelled,
          highlightActiveLine(),
          bracketMatching(),
          closeBrackets(),
          highlightSelectionMatches(),
          search({top: true}),
          autocompletion({override: [references(offer)], icons: false, closeOnBlur: true}),
          placeholder("The requirement’s text, in LaTeX. Type @ to refer to an artifact."),
          keymap.of([
            ...closeBracketsKeymap,
            ...completionKeymap,
            ...searchKeymap,
            ...historyKeymap,
            ...lintKeymap,
            ...defaultKeymap,
          ]),
          EditorView.contentAttributes.of({"aria-label": label, spellcheck: "true", autocorrect: "off"}),
          EditorView.updateListener.of(u => {
            if (u.docChanged && !u.transactions.some(t => t.annotation(fromOutside))) changed(u.state.doc.toString())
            if (u.view.hasFocus && (u.docChanged || u.selectionSet || u.focusChanged)) {
              moved(u.state.doc.lineAt(u.state.selection.main.head).number)
            }
          }),
          theme,
        ],
      }),
    })
  }

  /// Replaces the text, unless it is what the editor holds already.
  setText(text) {
    const {state} = this.view
    if (state.doc.toString() === text) return
    this.view.dispatch({changes: {from: 0, to: state.doc.length, insert: text}, annotations: fromOutside.of(true)})
  }

  /// Marks problems: a flat list of from, to, "error" or "warning", message.
  setProblems(list) {
    const {state} = this.view
    const found = []
    for (let i = 0; i + 3 < list.length; i += 4) {
      const from = Math.min(list[i], state.doc.length)
      const to = Math.min(Math.max(list[i + 1], from), state.doc.length)
      const message = list[i + 3]
      found.push({from, to, severity: list[i + 2], message, renderMessage: () => phrase(message)})
    }
    this.view.dispatch(setDiagnostics(state, found))
  }

  /// Puts the selection between two texts.
  wrap(before, after) {
    const {state} = this.view
    this.view.dispatch(
      state.changeByRange(r => ({
        changes: [
          {from: r.from, insert: before},
          {from: r.to, insert: after},
        ],
        range: EditorSelection.range(r.from + before.length, r.to + before.length),
      })),
      {userEvent: "input"},
    )
    this.view.focus()
  }

  /// Makes a list of the selected lines, or starts one.
  list(environment) {
    const {state} = this.view
    const r = state.selection.main
    const first = state.doc.lineAt(r.from)
    const last = state.doc.lineAt(r.to)
    const lines = state
      .sliceDoc(first.from, last.to)
      .split("\n")
      .map(l => l.trim())
      .filter(Boolean)
    const items = (lines.length ? lines : [""]).map(l => `  \\item ${l}`)
    const insert = [`\\begin{${environment}}`, ...items, `\\end{${environment}}`].join("\n")
    const anchor = first.from + insert.length - `\n\\end{${environment}}`.length
    this.view.dispatch({changes: {from: first.from, to: last.to, insert}, selection: {anchor}, userEvent: "input"})
    this.view.focus()
  }

  /// Puts lines after the line of the cursor, or in its place where it is
  /// blank, indented as it is, and selects the first `select` in them: one
  /// change, which one undo takes back.
  block(text, select) {
    const {state} = this.view
    const line = state.doc.lineAt(state.selection.main.head)
    const indent = /^[ \t]*/.exec(line.text)[0]
    const body = text
      .split("\n")
      .map(l => (l ? indent + l : l))
      .join("\n")
    const blank = line.text.trim() === ""
    const start = blank ? line.from : line.to + 1
    const at = select ? body.indexOf(select) : -1
    const anchor = at < 0 ? start + body.length : start + at
    this.view.dispatch({
      changes: blank ? {from: line.from, to: line.to, insert: body} : {from: line.to, insert: "\n" + body},
      selection: {anchor, head: at < 0 ? anchor : anchor + select.length},
      scrollIntoView: true,
      userEvent: "input",
    })
    this.view.focus()
  }

  /// Starts a reference at the cursor, and offers the artifacts.
  refer() {
    const {state} = this.view
    const r = state.selection.main
    const insert = "\\reqref{}"
    this.view.dispatch({changes: {from: r.from, to: r.to, insert}, selection: {anchor: r.from + insert.length - 1}, userEvent: "input"})
    this.view.focus()
    startCompletion(this.view)
  }

  /// Shows and selects a passage, amid the text around it unless it is in
  /// view already.
  show(from, to) {
    this.view.dom.scrollIntoView({block: "nearest"})
    const end = this.view.state.doc.length
    const anchor = Math.min(from, end)
    const at = this.view.coordsAtPos(anchor)
    const shows = y => this.view.contentDOM.contains(document.elementFromPoint(at.left + 1, y))
    const seen = at && shows(at.top + 1) && shows(at.bottom - 1)
    this.view.dispatch({
      selection: {anchor, head: Math.min(to, end)},
      effects: seen ? [] : EditorView.scrollIntoView(anchor, {y: "center"}),
    })
    this.view.focus()
  }

  focus() {
    this.view.focus()
  }

  destroy() {
    this.view.destroy()
  }
}
