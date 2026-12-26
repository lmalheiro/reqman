# Working with coding agents

A coding agent, such as Claude Code, Codex or Qwen Code, is a program in which a
language model works on the files of a project at your word. Yours can work on the
specification, too. reqman gives it two things for that: its commands, which any
agent can run, and skills, which tell it how to go about it.

## The skills

A skill is a text that an agent loads by itself when a task calls for it. reqman
has four:

- `reqman-read-requirements` finds an artifact, with what it rests on, what rests
  on it, and the code that cites it.
- `reqman-write-requirements` writes new artifacts by the rules of your project,
  and has reqman check them.
- `reqman-edit-requirements` changes one, and carries the change through: the
  next version, the references, and what no longer holds.
- `reqman-check-requirements` checks artifacts, for what a program can find and
  for what takes judgement.

They follow the open format Agent Skills, which the agents of many makers read.

## Installing them

“Skills for coding agents…”, in the menu “Project”, shows the directories of your
repository where agents look for skills, marks the agents of which it finds
files, and says what lies there. “Install” writes the four skills. For an agent
that looks elsewhere, write its directory into the field below.

On the command line, `reqman` does the same. Without a name, it installs the
skills for the agents whose files it finds, or else for all that it knows:

```sh
reqman skills install
reqman skills install --agent codex
reqman skills install --dir .tools/skills
```

The files belong to your project from then on. reqman commits nothing: review
them, and commit them, and everyone who clones the repository has the same ones.
An agent that is running may have to start again before it finds them.

## Asking an agent

Ask for what you want, as you would ask a colleague:

- “Write the requirements for the export of notes.”
- “What would a change of this one reach?”
- “Check the artifacts that this branch adds.”

The agent writes into the `.tex` files with its own tools, and this page shows
what it wrote as soon as a file is saved: **Changes**, on the left, lists what is
new or altered, and **Problems** what breaches a rule. Read it before you commit
it. A check finds a missing obligation, but not a wrong thought.

The agent asks reqman for the types and the rules of your project, so that a
change in `reqman.toml` reaches it, too. On a machine without reqman, it follows
reqman's default rules, and says that nothing has checked its text.

## A new release of reqman

Each skill names the release that it comes from. Where that is another one than
yours, the menu “Project” says so, and so does `reqman check`. “Update” in the
dialog, or `reqman skills update`, brings the skills to your release.

What you have changed in them stays. Where the release has something else in the
same lines, reqman names them, with its own text. A skill that did not come from
reqman stays as it is, and so do those of a later release than yours.

## Tools instead of commands

An agent that speaks the Model Context Protocol can also reach the specification
through tools. Have it start `reqman mcp` in the folder of the project.
