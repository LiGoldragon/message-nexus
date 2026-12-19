//! The Message Nexus's own wire: its name, which its sockets are named after,
//! the names of the two Nexuses it calls by Signal, whose sockets it finds in
//! the same place, and the file its Matrix is kept in. The exchange layer, the
//! lanes and the admission they share are every Nexus's, in `nexus-exchange`,
//! and the bootstrap a Nexus starts with is every Nexus's, in `nexus-serving`.
//! The two calls its sockets answer are the contracts' own: the public
//! signal's, `message`'s, and the meta signal.

pub mod matrix_file;

pub use nexus_exchange::ValidAdmission;

use nexus_exchange::{ComponentName, ComponentTitle, Named, SocketNaming, SocketPaths};
use shared_translator::placement::Place;
use std::path::PathBuf;

/// The Message Nexus, which its sockets are named after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageNexus;

impl Named for MessageNexus {
    fn name() -> ComponentName {
        ComponentName("message".into())
    }

    fn title() -> ComponentTitle {
        ComponentTitle("Message Nexus".into())
    }
}

pub fn socket_names() -> nexus_exchange::SocketNames {
    MessageNexus::name().socket_names()
}

/// The path of the Capsule Nexus's public socket in a place: where the Nexus
/// calls it. The socket is named after the Capsule's own name, in the same
/// place's runtime directory.
pub fn capsule_socket(place: &Place) -> PathBuf {
    SocketPaths::<capsule_wire::CapsuleNexus>::from(place).public
}

/// The path of the Codex Harness Nexus's public socket in a place: where the
/// Nexus calls it, named after the Codex Harness Nexus's own name.
pub fn codex_socket(place: &Place) -> PathBuf {
    SocketPaths::<codex_wire::CodexHarnessNexus>::from(place).public
}

/// The name of the file, in the place's state directory, that holds the
/// Nexus's Matrix: an archive of `message_contract::matrix::Configuration`.
pub const MATRIX_FILE_NAME: &str = "message-matrix.signal";
