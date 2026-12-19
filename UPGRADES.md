# Upgrades

## 0.2.1 — a revision: the Matrix file is staged by the temporary-file library

**Nothing moves together on the wire.** No type, input or output changes: the
contracts, their digests and the Matrix file's format are 0.2.0's, and a 0.2.0
peer and a 0.2.1 peer speak the same wire and read the same file. `wire`,
`daemon` and `translator` are 0.2.1; `message` 0.1.0, `loom` 1.2.0 and
`message-contract` 0.2.0 are untouched, in content and in version. The tests
follow in message-nexus-tests 0.1.2.

| Greeting | 0.2.0 | 0.2.1 |
|---|---|---|
| public socket | `7413983324309847871` | `7413983324309847871` (unchanged) |
| meta socket | `-8843218506556817923` | `-8843218506556817923` (unchanged) |

- **No staging name in code.** The Nexus staged its write in `<file>.next`, a
  literal, and the configuration tool in `<file>.<its process id>` and then
  hard-linked it. Both now stage in a file of their own in the Matrix file's
  own directory, named by the `tempfile` crate, the way Codex Harness Nexus
  1.2.6 does: `write` persists it by rename over the file, and `create`
  persists it without overwriting, answering `Present` where a file is there,
  and a staged file that does not become the file is removed.
- **Pins.** Unchanged from 0.2.0; `tempfile` 3 is new in `message-nexus-wire`.

## 0.2.0 — the Message Nexus itself, from Notion message-nexus 0.1.0

**Nothing moves in `message` 0.1.0 or `loom` 1.2.0.** They are untouched, in
content and in version: the Capsule and the Codex Harness Nexus pin them by
git rev `2192306`, and this workspace sends those pins to its own members
with a `[patch]`, so one `Message` and one `ThreadName` are in the build.
Four new members start at 0.2.0 (`message-contract`, `message-nexus-wire`,
`message-nexus-daemon`, `message-nexus-translator`); nothing is upgraded from.

| Greeting | 0.2.0 |
|---|---|
| public socket | `7413983324309847871` |
| meta socket | `-8843218506556817923` |

The public greeting is `message::signal::DIGEST`: the socket speaks the
`message` crate's own signal, carried as `message_contract::Call`.

- **`message-contract`** holds `meta.ethos`, `matrix.ethos` and
  `emission.ethos`, generated whole with the flake's ethos-zero
  (`480fa44`). The meta signal is `Configure.⟦Session⟧` answered
  `Configured.⟦Session⟧`; the Matrix is `Configuration.{ ⟦Session⟧ }`; the
  emission is `Mint` alone, answered `Minted.RequestId` or `Unminted.Integer`.
  The Notion's `NameRead` is not built: the Capsule's `List` already gives
  each pane's thread name typed, and Codex's `List` gives each session's
  `ThreadName` and `Presence`.
- **The call types.** `message::signal::Input` and `Output` are foreign to
  this crate and so is the translator's `Enveloping`, so the public socket
  carries `Call(Input)` and answers `Answer(Output)`, newtypes of this crate
  that bear the signal's digest and nothing else. The Notion does not draw
  them; the orphan rule asks for them.
- **`message-nexus-daemon`** (binary `message-nexus`) finds the threads
  running now (Capsule panes whose harness is Claude and whose thread name is
  Some, for each configured Herdr session; Codex sessions that are Up), and
  `Send` hands a `Message` to a Claude thread's pane by the Capsule's
  `Prompt`, or to a Codex thread's session by the Codex Harness Nexus's
  `Send`. Nothing is kept of the threads. A Nexus that does not answer leaves
  out its own threads and is reported on standard error.
- **Matrix file.** `message-matrix.signal` in the place's state directory, an
  archive of `Configuration`. No file: no Herdr session, the Codex threads
  alone. A file of another format is refused and the Nexus does not start
  (ruling csz3: no upgrade). A Configure replaces the sessions and writes the
  file whole; a file that cannot be written is reported and the Nexus goes
  on.
- **`message-nexus-translator`** has the library `message_translator` and the
  binaries `message-translator`, `message` (the public text lane),
  `message-meta`, `message-place`, `message-pair` and
  `message-configuration` (the first Matrix file, where there is none). It
  mints an id of four characters of `[A-Za-z0-9]`, case-sensitive, from the
  operating system's randomness.
- **Pins.** capsule-nexus `e2edf14` (`capsule-contract`, `capsule-nexus-wire`);
  codex-harness-nexus `8592cec19e9b50cc0f3ee02f0a88b68b283849b2`
  (`codex-harness-contract`, `codex-harness-nexus-wire`); harness-nexus-library
  `1baa0d9`, signal `f8483cd`, nexus `7708f8f`, translator `ec49803` and
  `1c5c8f1`, datom-codec `f95ddde`, protos `e1d7e96`.

## 0.1.0 — from Notion message-nexus 0.1.0

The first release; nothing is upgraded from.

- **`message` 0.1.0** holds `message::signal`: `Send.{ Sender Receiver
  Request }` and `List`, answered `Sent.RequestId`, `Down.Receiver`,
  `Refused.Integer`, `Listed.⟦ThreadName⟧` or `Unobserved`; the outputs are
  ordered by position, `Listed` second, so `List` pairs with `Listed` (the
  Notion writes it fourth); a `Request` is an
  `Order`, `Question`, `Verbatim`, `Paraphrased`, `Notice` or a `Result` of a
  `RequestId` and a string, and a `Message` carries a `Letter` of the same
  kinds.
- **`loom` 1.2.0** is the Capsule's stand-in for the Loom's library, moved
  here whole and unchanged, so that the Capsule, the Harness Nexuses and the
  Message Nexus share one `ThreadName` until the Loom has a repository.
