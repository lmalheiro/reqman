---
name: reqman-check-requirements
description: Check this project's requirements specification, which reqman keeps in LaTeX, and report what is wrong with it. Covers the checks that the reqman program makes and those that take judgement, such as ambiguous or untestable statements, contradictions, solutions in place of needs, and test cases that prove nothing. Use it when you are asked to check, review, audit, validate or criticise requirements, a specification or a change to one, or whether a requirement is good, clear, complete or testable.
license: Apache-2.0
compatibility: Runs the reqman program, 0.4.0 or later, in a Git repository. Without it, the skill's references hold the format and reqman's default rules.
metadata:
  reqman-release: "0.4.0"
---

# Checking requirements

The program `reqman` finds what a program can find: a reference that leads
nowhere, a missing obligation, a word on the project's list of vague ones. It
does not know what the sentences mean. So run it first, and spend your own
attention on the rest.

A check reports, and changes nothing. Mend something only if you were asked to.

## Before you start

Run `reqman --version`. On Windows, the program may not be on the `PATH`: look
for `%LOCALAPPDATA%\Programs\reqman\reqman.exe`. If this machine has no reqman,
go on at [Without reqman](#without-reqman).

The commands work from any directory of the repository, and read the files as
they are now. If they take another specification than the one you mean, name its
main file: `reqman --spec docs/main.tex check`.

## 1. Take the project's rules

Run `reqman rules`. It prints every rule that this project has adopted, with the
name by which you will report a breach of it, such as `writing.vague`, and the
roles that each relationship may join. Judge by these rules, also where you
would have chosen others.

## 2. Let reqman check

- For a change, such as a branch or edits that nobody has committed:
  `reqman check --base`. It lists only what the change brings in, compared with
  the main line.
- For the whole specification: `reqman check`.

Each finding has its rule, its artifact, its file and its line. A blocking breach
keeps a change out of the main line. An obligation that nothing meets yet is work
to do: report it as that, and not as a mistake.

Take these findings into your report as they are. Do not look for the same things
by eye.

## 3. Read each artifact with its neighbours

Settle what is in scope: the artifacts of the change, those of a domain, or those
that the user named. `reqman overview` lists the domains, and `reqman search`
finds artifacts by their words. Then run `reqman show FUNC-FIND.LIST-01` for each,
and ask the questions below. Read the neighbours too. Most of what matters shows
only between two artifacts.

### Is the statement clear?

- Could two readers build different things from it? Which word lets them? reqman
  knows only the vague words that `reqman rules` names at its end, and passes
  over any other, such as “quickly”.
- Does it hold one thought, or two that can succeed and fail apart? Does a
  “should” or a “must” ask for more, beside its “shall”? reqman counts “shall”
  alone.
- Do “it”, “this” and “the data” each lead to one thing?
- Does the pattern fit the condition? WHEN is for an event, WHILE for a state
  that lasts, IF … THEN for what goes wrong, and WHERE for a part that only some
  systems have.
- Is one thing called by two names, here or in the artifacts around it?

### Can a test show it?

- Say in one sentence what the test does, and what it sees when the requirement
  is broken. If you cannot, what is missing: a number, a unit, a limit, a
  scenario?
- Does a number say whether it is the most, the least or typical, and where it
  comes from?

### Is it in its place?

- Does it answer the artifact that it rests on? Compare the two texts. Together
  with the others that rest on it, does it give all that is asked, and nothing
  that nobody asked for?
- Does a requirement prescribe one way, where several would do?
- Does the reason that follows the statement hold an obligation of its own?
- Does another artifact say the same, or the opposite? `reqman search` with its
  main words finds candidates.
- Do the artifacts that name it say of it what it says now?
- Is the relationship the right one, and would a `\trace` be better as another?

### Do the other types do their work?

- **Use case**: does each step have somebody who does it? What happens when a
  step fails? Do the steps lead to the outcome?
- **Decision**: are the alternatives real ones? Does the reason settle between
  them? Do the consequences name the unwelcome ones? Does it agree with the
  other decisions?
- **Design**: does it carry the decision out, without a new decision hidden in
  it? Could somebody build it from the text?
- **Test case**: does each expectation come from an artifact that it verifies?
  Is every condition of that artifact tried? Could the test pass although the
  requirement is broken?
- **Status**: does something accepted rest on a draft? Is something called
  implemented that no test case verifies?

## 4. Report

Put the gravest first, and group by artifact:

```markdown
### FUNC-FIND.LIST-01 — Notes listed by a word (docs/find.tex:120)

- **Major**, `writing.vague`: “in a robust way” asks for nothing that a test
  could see. Strike it.
- **Major**, no measure: “quickly”. Write: “within 200 ms, in a notebook of up to
  10 000 notes”, if the pilot group confirms the two numbers.
- **Major**, contradiction: CHOICE-FIND.SCAN-01 has the program read each note at
  every search, which takes 2 s for 10 000 notes.
```

- **Blocking** is what `reqman check` calls so. **Major** is what would have two
  readers build different things, or what cannot be tested or contradicts
  another artifact. **Minor** is the rest.
- Name the rule by its name in `reqman rules`. Where no rule covers the finding,
  say in a word or two what it is.
- Quote the words that you mean, and propose the text that should stand there.
  Where that takes a number or a choice that nobody has made, say who could make
  it, and do not make it yourself.
- Report what you are sure of. If something may be meant so, put it as a question
  at the end.

Say first how many artifacts you read and what reqman reported, and last which
three findings matter most. If you found nothing, say what you looked at.

## Without reqman

1. Read the project's types in the main `.tex` file, the one with
   `\reqmantype`, and its own rules, if there is a `reqman.toml`.
2. Take the names of the rules, and what they ask, from
   [references/default-rules.md](references/default-rules.md), which reqman
   takes where a project sets nothing else.
   [references/latex.md](references/latex.md) says how an artifact is written.
3. Go through the artifacts by eye: first for the rules, then for the questions
   above. Look up what each of them names, and what names it, by its identifier.
4. Say in your report that reqman has not checked the specification, and that you
   followed its default rules.
