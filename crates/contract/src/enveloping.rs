//! How the translator carries the two calls to its Nexus: as they were read,
//! nothing wrapped but the type that makes the public signal the contract's
//! own. The Nexus's sockets keep nobody out, so the caller goes no further.

use shared_translator::Caller;
use translator_contract::{Answered, Enveloping, NexusFailure};

impl Enveloping for crate::Call {
    type Caller = Caller;
    type Input = message::signal::Input;
    type Response = crate::Answer;

    fn enveloped(_caller: Caller, input: Self::Input) -> Self {
        Self(input)
    }
}

impl Answered for crate::Answer {
    type Output = message::signal::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        Ok(response.0)
    }
}

impl Enveloping for crate::meta::Input {
    type Caller = Caller;
    type Input = crate::meta::Input;
    type Response = crate::meta::Output;

    fn enveloped(_caller: Caller, input: Self::Input) -> Self {
        input
    }
}

impl Answered for crate::meta::Output {
    type Output = crate::meta::Output;

    fn answered(response: Self) -> Result<Self::Output, NexusFailure> {
        Ok(response)
    }
}
