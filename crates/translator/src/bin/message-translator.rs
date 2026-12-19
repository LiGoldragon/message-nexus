use message_translator::MessageTranslator;
use translator_serving::{TranslatorError, TranslatorRunning};

fn main() -> Result<(), TranslatorError> {
    match TranslatorRunning::run(MessageTranslator)? {}
}
