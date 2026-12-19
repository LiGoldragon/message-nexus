use message_nexus_wire::MessageNexus;
use translator_client::{TextCommand, TextInvocation, TextLane};

fn main() -> std::process::ExitCode {
    TextInvocation::run::<MessageNexus>(TextLane::PublicText, std::env::args().skip(1))
}
