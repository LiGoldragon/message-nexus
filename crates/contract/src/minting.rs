//! The id a message is given: four characters, each one of the letters and
//! digits, the letters of either case, so `k7Ph` and `K7pH` are two ids. The
//! operating system gives the randomness; a byte that would favour some
//! characters over others is let go.

use crate::emission::{Emission, Emitted, Mint, Minting_Data, Outcome};
use message::signal::RequestId;
use nexus::Unobserved;
use rustix::rand::{getrandom, GetRandomFlags};
use translator_contract::Emittable;

/// The characters an id is made of.
const CHARACTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// How many characters an id has.
const LENGTH: usize = 4;

/// The bytes below this are as likely to give each character as any other.
const UNBIASED: usize = 256 - 256 % CHARACTERS.len();

fn minted() -> Result<String, rustix::io::Errno> {
    let mut id = String::with_capacity(LENGTH);
    while id.len() < LENGTH {
        let mut bytes = [0_u8; LENGTH];
        getrandom(&mut bytes, GetRandomFlags::empty())?;
        id.extend(
            bytes
                .iter()
                .map(|byte| usize::from(*byte))
                .filter(|byte| *byte < UNBIASED)
                .map(|byte| char::from(CHARACTERS[byte % CHARACTERS.len()]))
                .take(LENGTH - id.len()),
        );
    }
    Ok(id)
}

impl Emittable for Mint {
    type Outcome = <Self as Emitted>::Outcome;

    fn emit(&self) -> Result<Minting_Data, Unobserved> {
        Ok(match minted() {
            Ok(id) => Minting_Data::Minted(RequestId(id)),
            Err(errno) => Minting_Data::Unminted(i64::from(errno.raw_os_error())),
        })
    }
}

impl Emittable for Emission {
    type Outcome = Outcome;

    fn emit(&self) -> Result<Outcome, Unobserved> {
        match self {
            Emission::Mint => Mint {}.emit().map(Outcome::Minting),
        }
    }
}
