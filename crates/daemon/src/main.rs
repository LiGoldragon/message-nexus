use message_contract::matrix::Configuration;
use message_nexus::{
    AcceptedPublic, Lanes, Messaging, MetaConnection, PublicConnection, TranslatorLane,
};
use message_nexus_wire::matrix_file::MatrixFile;
use nexus_serving::{
    BootstrapReading, ConnectionServing, Listeners, Listening, MetaServing, NexusBootstrap,
};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let place = {
        let mut input = std::io::stdin().lock();
        let bootstrap = NexusBootstrap::read_bootstrap(&mut input)?;
        drop(input);
        nix::unistd::close(0)?;
        bootstrap
    };
    let admission = message_nexus_wire::ValidAdmission::try_from(&place.admission)
        .map_err(|message| format!("invalid Nexus bootstrap admission: {message}"))?;
    shared_translator::placement::validate_place_name(&place.place.place_name.0)?;
    shared_translator::placement::Preparable::prepare_for_start(&place.place)
        .map_err(|error| format!("place preparation failed: {error}"))?;
    // The Matrix is the file in the place's state directory: the Herdr
    // sessions configured. Where there is none, the Nexus holds no session
    // and lists the Codex threads alone. A file of another format is refused,
    // and the Nexus does not start: the place gets a new file from
    // message-configuration, once that file is taken away.
    let matrix_file = MatrixFile::in_state(&shared_translator::placement::state_path(&place.place));
    let configuration = matrix_file
        .read()
        .map_err(|error| format!("Message Nexus cannot read its Matrix: {error}"))?
        .unwrap_or(Configuration {
            session_vector: Vec::new(),
        });
    let listeners = Listeners::<message_nexus_wire::MessageNexus>::bind(
        &place.place,
        admission,
        place.peer_identity,
    )?;
    let message = Messaging::new(
        configuration,
        matrix_file,
        TranslatorLane::new(listeners.paths(), admission),
        Lanes::new(
            message_nexus_wire::capsule_socket(&place.place),
            message_nexus_wire::codex_socket(&place.place),
            admission,
        ),
        admission,
    );
    // Both sockets' connections run on this runtime; the accepting stays on
    // threads of its own.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listeners = Arc::new(listeners);

    let meta_listeners = Arc::clone(&listeners);
    let meta_message = Arc::new(message.clone());
    let meta_runtime = runtime.handle().clone();
    std::thread::spawn(move || loop {
        match meta_listeners.accept_meta() {
            Ok(stream) => {
                meta_runtime.spawn(MetaConnection::serve(
                    stream,
                    Arc::clone(&meta_message),
                    meta_listeners.admission(),
                ));
            }
            Err(error) => {
                eprintln!("Message Nexus meta listener failed permanently: {error}");
                std::process::exit(1);
            }
        }
    });

    // The Matrix is read: the public socket opens, which its accepting waits
    // for.
    let public = listeners.stage_public()?;
    listeners.publish_public(public);
    let bounds = message.bounds();
    loop {
        let accepted: AcceptedPublic = match listeners.accept_public(&message) {
            Ok(accepted) => accepted,
            Err(error) => {
                return Err(
                    format!("Message Nexus public listener failed permanently: {error}").into(),
                );
            }
        };
        runtime.spawn(PublicConnection::serve(
            accepted.stream,
            (),
            message.clone(),
            Arc::clone(&bounds),
        ));
    }
}
