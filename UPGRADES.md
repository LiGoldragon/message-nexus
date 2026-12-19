# Upgrades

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
