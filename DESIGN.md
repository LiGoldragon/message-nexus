# Message Nexus 0.3.0

From Notion message-nexus 0.1.0 (with nexus 1, translator 0, capsule-nexus 1,
codex-harness-nexus 1 and loom 0). 0.2.0 is the Nexus itself and its
translator; 0.2.1 stages the Matrix file by the temporary-file library; 0.3.0
repins to Ethos Zero 52.0.1, Signal 18, Nexus 0.18, Translator 0.14, Capsule
Nexus 1.3.1 and Codex Harness Nexus 1.3.0, and no longer holds `message` and
`loom`, which are signal-message-nexus's (UPGRADES).

## One Nexus, one translator

The Nexus is a Matrix and the answers over it. It matches on the variants of
its contracts and makes no string: a request's text, a thread's name, a pane
and a session's id pass through it unworked. Its one effect of its own is an
emission to its translator, the minting of an id. Its other effects are
calls by Signal to the Capsule Nexus and the Codex Harness Nexus, Nexus to
Nexus, over their public sockets, which it finds in its own place: the socket
is named after the Nexus called.

```mermaid
flowchart LR
    w["the world: datom"] <--> t["the translator"]
    t <-- "signal, one Mint" --> n["the Nexus: the Matrix"]
    n -- "List, Prompt" --> c["the Capsule Nexus"]
    n -- "List, Send" --> x["the Codex Harness Nexus"]
```

## The contracts

- **Public signal**: `message::signal`, in the `message` crate of
  signal-message-nexus (0.2.0, at `865d0e4`), which is not edited here. Its
  `Input` and `Output` are foreign to this workspace's contract and so is the
  translator's `Enveloping`, so the socket carries `message_contract::Call`
  and answers `Answer`, newtypes of the contract's own. `Call` is written by
  hand and bears `Greeting` with the signal's own greeting,
  `<message::signal::Input as Greeting>::GREETING`, so the socket greets as
  the signal does. They are not in the Notion; the orphan rule asks for them.
- **Meta signal**: `Configure.⟦Session⟧`, answered `Configured.⟦Session⟧`. It
  has no refusal: a Matrix file that cannot be written is reported and the
  Nexus goes on with what it holds.
- **Matrix**: `Configuration.{ ⟦Session⟧ }`, the Herdr sessions. It is the
  whole of what the Nexus keeps. The threads running now are not kept.
- **Emission**: `Mint`, answered `Minted.RequestId` or `Unminted.Integer`. The
  Notion's `NameRead` is not built: the Capsule's `List` gives each pane's
  thread name typed (`Known.{ Pane Harness Option<ThreadName> Option<Model> }`)
  and Codex's `List` gives each session's `ThreadName` and `Presence`, so no
  label is read.

## The threads running now

Each `List` and each `Send` finds them afresh: for each configured Herdr
session, the Capsule's `List`, keeping the panes whose harness is Claude and
which have a thread name; then the Codex Harness Nexus's `List`, keeping the
sessions that are Up. A Nexus that does not answer, or refuses, is reported on
standard error and leaves out only its own threads.

## A Send

```mermaid
flowchart TB
    s["Send"] --> g["the threads running now"]
    g -- "no thread of that name" --> d["Down: nothing is kept"]
    g -- "the thread of that name" --> i["the id: a Result's own, any other Mint"]
    i -- "Unminted.code" --> rf["Refused.code"]
    i -- "no outcome" --> uo["Unobserved"]
    i --> m["the Message: the kind, then Letter"]
    m -- "a Claude thread" --> p["the Capsule's Prompt, to its pane"]
    m -- "a Codex thread" --> x["the Codex Harness Nexus's Send, to its session"]
    p & x -- "taken" --> st["Sent: the id"]
    p & x -- "refused" --> rf2["Refused, with the code it gave"]
    p & x -- "no outcome seen" --> uo
    x -- "Down, or Unknown" --> d
```

A `Result` carries the id of the request it answers, so it mints nothing.

## The Matrix file

`message-matrix.signal` in the place's state directory, an archive of
`Configuration`. No file: no Herdr session, the Codex threads alone. A file of
another format is refused, and the Nexus does not start from it: ruling csz3,
no Matrix upgrade. The configuration tool writes the first file, only where
there is none, staging in a file of its own, named by the temporary-file library, in the
file's directory, and persisting it without overwriting (`Present` where a file
came meanwhile); the Nexus writes it whole at each Configure, staging the same
way, and renames over it. No staging name is written in code.

## The id

The translator mints four characters, each of `[A-Za-z0-9]`, the letters
case-sensitive, from the operating system's randomness; bytes that would favour
some characters are let go. A system that gives none answers `Unminted` with
the error number.

## What is not here

The tests live in a test repository; no crate keeps a surface for them. The
Nexus does not call the Loom.
