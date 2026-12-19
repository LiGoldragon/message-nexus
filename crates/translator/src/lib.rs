//! The shared translator serves the Message Nexus's two calls and its native
//! emission: the minting of an id.
use message_nexus_wire::MessageNexus;
use translator_serving::Translator;

pub struct MessageTranslator;

impl Translator for MessageTranslator {
    type Component = MessageNexus;
}

#[cfg(feature = "text")]
impl translator_serving::Translating for MessageTranslator {
    type PublicCall = message_contract::Call;
    type MetaCall = message_contract::meta::Input;
    type Emission = message_contract::emission::Emission;
}
