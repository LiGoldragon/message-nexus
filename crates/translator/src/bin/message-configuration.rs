//! Writes the first Matrix file the Message Nexus starts from, where there is
//! none.
//!
//! `message-configuration <file> '<Configuration datom>'`, for example
//! `message-configuration ~/.local/state/nexus/main/message-matrix.signal '{ [ main ] }'`:
//! the Herdr sessions whose Claude threads are listed. Where there is no
//! file, the Nexus holds no session and lists the Codex threads alone, so a
//! place with none needs no file. Every value is given here: none is written
//! in code.
//!
//! Only the Nexus writes over its Matrix file. Where a file is there, of any
//! format, this tool refuses and writes nothing, before it writes anything of
//! its own; its own bytes are staged in a file of their own, named by the
//! temporary-file library, so a Nexus writing at the same time loses nothing. Every
//! change after the first is a Configure on the Nexus's meta socket. A place
//! whose file is of another format is given a new one here once that file is
//! taken away.
use message_contract::matrix::Configuration;
use message_nexus_wire::matrix_file::MatrixFile;
use translator_serving::{Budgeting, ValidTextBudget};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(path), Some(text), None) = (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err("usage: message-configuration <file> '<Configuration datom>'".into());
    };
    let configuration =
        shared_translator::decode::<Configuration>(&text, &mut ValidTextBudget::MAXIMUM.budget())
            .map_err(|error| format!("not a Configuration: {error:?}"))?;
    MatrixFile::at(path)
        .create(&configuration)
        .map_err(|error| error.to_string())?;
    Ok(())
}
