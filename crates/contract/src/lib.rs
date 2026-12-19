//! The Message Nexus's contracts. Its public signal is `message::signal`,
//! declared in the `message` crate, which the Capsule and the Codex Harness
//! Nexus import as well. Here, each generated whole from its Ethos: the
//! `meta` signal, the `matrix` the Nexus holds and the `emission` it sends
//! its translator. The Nexus works on these types and makes no string: it
//! matches on their variants. The minting of an id is the translator's,
//! under `translating`.

#[path = "generated/meta.rs"]
pub mod meta;

#[path = "generated/matrix.rs"]
pub mod matrix;

#[path = "generated/emission.rs"]
pub mod emission;

/// The call the public socket answers: a `message::signal::Input`. The
/// `Enveloping` trait and that input are both foreign to the translator's
/// callers, so the call a socket carries is this type of the contract's own,
/// greeted with the signal's own greeting.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Call(pub message::signal::Input);

impl signal::Greeting for Call {
    const GREETING: signal::ContractDigest = <message::signal::Input as signal::Greeting>::GREETING;
}

/// What the public socket answers a call with: a `message::signal::Output`.
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Answer(pub message::signal::Output);

#[cfg(feature = "translating")]
mod enveloping;

#[cfg(feature = "translating")]
mod minting;
