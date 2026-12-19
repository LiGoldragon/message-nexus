//! The Message Nexus: the threads running now, found by calling the Capsule
//! Nexus and the Codex Harness Nexus by Signal, and a message handed to the
//! one it is for. The Matrix is the Herdr sessions configured, behind a mutex,
//! kept whole in a file. The Nexus makes no string and works on none: it
//! matches on the variants of its contracts, and a request's text, a label and
//! a thread's name pass through it unworked. The serving itself is every
//! Nexus's, in `nexus-serving`.
//!
//! The threads running now are not kept. Each `List` and each `Send` finds
//! them: for each Herdr session configured, the Capsule's `List`, the panes
//! whose harness is Claude and which have a thread name; and the Codex Harness
//! Nexus's `List`, the sessions that are Up. A Nexus that does not answer is
//! reported, and leaves out only its own threads.
//!
//! A `Send` to a thread not running is `Down`, and nothing is kept. Otherwise
//! it is given its id (a `Result` carries the id of the request it answers and
//! is given none), its `Message` is built, and it is handed to the Capsule's
//! `Prompt`, to the thread's pane, or to the Codex Harness Nexus's `Send`, to
//! its session. Taken, it is `Sent`; refused, `Refused` with the code given;
//! with no outcome seen, `Unobserved`.

use capsule::signal::{Harness, Pane, Session};
use codex::signal::Presence;
use loom::ThreadName;
use message::signal::{
    Answerable, Answering, Letter, Message, Receiver, Request, RequestId, Send_Data, Sender,
};
use message_contract::emission::{Emission, Minting_Data, Outcome};
use message_contract::matrix::Configuration;
use message_contract::{meta, Answer, Call};
use message_nexus_wire::matrix_file::MatrixFile;
use message_nexus_wire::{MessageNexus, ValidAdmission};
use nexus_exchange::ExchangeError;
use nexus_querying::{ExchangeFollowing, Patience, Querying, QueryingConnection};
use nexus_serving::{
    EmissionLane, Emitting, MetaAnswering, PeerAdmitting, PublicServing, Reply,
    SubscriptionClosing, TransportBounded, Unobserved,
};
use shared_translator::Caller;
use signal::{
    Contracted, Delivery, Dispatch, Frame, FrameCapacity, Restorable, Signal, Signalizable,
};
use std::convert::Infallible;
use std::marker::PhantomData;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The Capsule Nexus's call contract, which the Nexus calls it by.
pub use capsule::signal::{Input as CapsuleInput, Output as CapsuleOutput};

/// The Codex Harness Nexus's call contract, which the Nexus calls it by.
pub use codex::signal::{Input as CodexInput, Output as CodexOutput};

/// What the public signal answers.
use message::signal::Output;

/// The Message Nexus's four socket paths in its place.
pub type SocketPaths = nexus_serving::SocketPaths<MessageNexus>;

/// One accepted public connection.
pub type AcceptedPublic = nexus_serving::AcceptedPublic<()>;

/// One public connection, served with the Nexus's bodies.
pub type PublicConnection = nexus_serving::PublicConnection<Messaging<TranslatorLane, Lanes>>;

/// One meta connection, served with the Nexus's bodies.
pub type MetaConnection = nexus_serving::MetaConnection<Messaging<TranslatorLane, Lanes>>;

/// The bounds the public socket is served within: the admission the pair
/// launcher handed the Nexus.
pub struct Bounds {
    pub admission: ValidAdmission,
}

impl TransportBounded for Bounds {
    fn transport_timeout(&self) -> Duration {
        self.admission.deadline
    }

    fn frame_capacity(&self) -> FrameCapacity {
        FrameCapacity::from(self.admission.frame_capacity)
    }
}

/// What carries an emission to its translator and brings its outcome back,
/// or says that it could not.
pub trait Emitter: Send + Sync + 'static {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved>;
}

/// The lane to the paired translator's public socket, within the admission.
pub struct TranslatorLane {
    lane: EmissionLane,
    admission: ValidAdmission,
}

impl TranslatorLane {
    pub fn new(paths: &SocketPaths, admission: ValidAdmission) -> Self {
        Self {
            lane: EmissionLane::from(paths.translator.clone()),
            admission,
        }
    }
}

impl Emitter for TranslatorLane {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved> {
        self.lane.emit::<_, Outcome>(
            &emission,
            self.admission.deadline,
            self.admission.frame_capacity,
        )
    }
}

/// What calls the Capsule Nexus and the Codex Harness Nexus with one of their
/// inputs and brings its output back, or says that it could not.
pub trait Calling: Send + Sync + 'static {
    fn capsule(&self, input: CapsuleInput) -> Result<CapsuleOutput, Unobserved>;

    fn codex(&self, input: CodexInput) -> Result<CodexOutput, Unobserved>;
}

/// One Nexus's public socket, called by Signal: each call is one connection,
/// greeted with that Nexus's contract digest, one query, and its answer read
/// to the exchange's end, within the admission.
struct Lane<Query, Response> {
    socket: PathBuf,
    admission: ValidAdmission,
    called: PhantomData<fn(Query) -> Response>,
}

impl<Query, Response> Lane<Query, Response>
where
    Query: Contracted,
    Dispatch<Query>: Signalizable,
    Response: rkyv::Archive,
    Delivery<Response>: rkyv::Archive,
    Signal<Delivery<Response>>: Restorable<Delivery<Response>>,
{
    fn new(socket: PathBuf, admission: ValidAdmission) -> Self {
        Self {
            socket,
            admission,
            called: PhantomData,
        }
    }

    /// Nothing was done where the socket cannot be reached, the greeting is
    /// refused or the query cannot be written whole: `Unsubmitted`. Once it
    /// was written, a connection that ends before an answer, or a second one,
    /// is `Unanswered`: the call may have been made.
    fn call(&self, query: Query) -> Result<Response, Unobserved> {
        let unsubmitted = |_: ExchangeError| Unobserved::Unsubmitted;
        let stream = UnixStream::connect(&self.socket).map_err(|_| Unobserved::Unsubmitted)?;
        let mut connection = QueryingConnection::<Query, Response>::greeted(
            stream,
            Patience::Progress(self.admission.deadline),
            FrameCapacity::from(self.admission.frame_capacity),
        )
        .map_err(unsubmitted)?;
        connection.open(query).map_err(unsubmitted)?;
        let mut answers = Vec::new();
        connection
            .follow(|answer| {
                answers.push(answer);
                Ok::<(), ExchangeError>(())
            })
            .map_err(|_| Unobserved::Unanswered)?;
        match (answers.pop(), answers.is_empty()) {
            (Some(answer), true) => Ok(answer),
            _ => Err(Unobserved::Unanswered),
        }
    }
}

/// The public sockets of the Capsule Nexus and of the Codex Harness Nexus.
pub struct Lanes {
    capsule: Lane<CapsuleInput, CapsuleOutput>,
    codex: Lane<CodexInput, CodexOutput>,
}

impl Lanes {
    pub fn new(capsule: PathBuf, codex: PathBuf, admission: ValidAdmission) -> Self {
        Self {
            capsule: Lane::new(capsule, admission),
            codex: Lane::new(codex, admission),
        }
    }
}

impl Calling for Lanes {
    fn capsule(&self, input: CapsuleInput) -> Result<CapsuleOutput, Unobserved> {
        self.capsule.call(input)
    }

    fn codex(&self, input: CodexInput) -> Result<CodexOutput, Unobserved> {
        self.codex.call(input)
    }
}

fn locked<Held>(mutex: &Mutex<Held>) -> MutexGuard<'_, Held> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where a running thread is reached: a Claude thread in its pane, a Codex
/// thread in its session.
enum Route {
    Claude(Pane),
    Codex(harness::SessionId),
}

/// A thread running now: its name, and where it is reached.
struct Running {
    name: ThreadName,
    route: Route,
}

struct Held<Carrying, Calls> {
    configuration: Mutex<Configuration>,
    emitter: Carrying,
    calls: Calls,
    matrix_file: MatrixFile,
    bounds: Arc<Bounds>,
}

/// The Message Nexus, shared by the accepting threads and every connection.
pub struct Messaging<Carrying, Calls> {
    held: Arc<Held<Carrying, Calls>>,
}

impl<Carrying, Calls> Clone for Messaging<Carrying, Calls> {
    fn clone(&self) -> Self {
        Self {
            held: Arc::clone(&self.held),
        }
    }
}

impl<Carrying: Emitter, Calls: Calling> Messaging<Carrying, Calls> {
    pub fn new(
        configuration: Configuration,
        matrix_file: MatrixFile,
        emitter: Carrying,
        calls: Calls,
        admission: ValidAdmission,
    ) -> Self {
        Self {
            held: Arc::new(Held {
                configuration: Mutex::new(configuration),
                emitter,
                calls,
                matrix_file,
                bounds: Arc::new(Bounds { admission }),
            }),
        }
    }

    /// The bounds its public socket is served within.
    pub fn bounds(&self) -> Arc<Bounds> {
        Arc::clone(&self.held.bounds)
    }

    /// The threads running now: those of each Herdr session configured, then
    /// those of the Codex Harness Nexus.
    fn running(&self) -> Vec<Running> {
        let sessions = locked(&self.held.configuration).session_vector.clone();
        let mut running: Vec<Running> = sessions
            .into_iter()
            .flat_map(|session| self.claude_threads(session))
            .collect();
        running.extend(self.codex_threads());
        running
    }

    /// The panes a Session of the Capsule lists whose harness is Claude and
    /// which have a thread name. A Capsule that does not answer, or refuses,
    /// is reported and leaves out its threads.
    fn claude_threads(&self, session: Session) -> Vec<Running> {
        match self.held.calls.capsule(CapsuleInput::List(session.clone())) {
            Ok(CapsuleOutput::Listed(known)) => known
                .into_iter()
                .filter_map(|known| match (known.harness, known.thread_name_option) {
                    (Harness::Claude, Some(name)) => Some(Running {
                        name,
                        route: Route::Claude(known.pane),
                    }),
                    _ => None,
                })
                .collect(),
            other => {
                eprintln!(
                    "Message Nexus: the Capsule did not list the panes of the Session {} ({other:?}): its threads are left out",
                    session.0
                );
                Vec::new()
            }
        }
    }

    /// The sessions the Codex Harness Nexus lists that are Up. A Nexus that
    /// does not answer, or refuses, is reported and leaves out its threads.
    fn codex_threads(&self) -> Vec<Running> {
        match self.held.calls.codex(CodexInput::List) {
            Ok(CodexOutput::Listed(observed)) => observed
                .into_iter()
                .filter(|observed| observed.presence == Presence::Up)
                .map(|observed| Running {
                    name: observed.thread_name,
                    route: Route::Codex(observed.session_id),
                })
                .collect(),
            other => {
                eprintln!(
                    "Message Nexus: the Codex Harness Nexus did not list its sessions ({other:?}): its threads are left out"
                );
                Vec::new()
            }
        }
    }

    /// The id a request is given: the id of the request a `Result` answers,
    /// and, for any other, the one the translator mints.
    fn identified(&self, request: &Request) -> Result<RequestId, Output> {
        if let Request::Result(answer) = request {
            return Ok(answer.request_id.clone());
        }
        match self.held.emitter.emit(Emission::Mint) {
            Ok(Outcome::Minting(Minting_Data::Minted(id))) => Ok(id),
            Ok(Outcome::Minting(Minting_Data::Unminted(code))) => Err(Output::Refused(code)),
            Err(unobserved) => Err(Output::Unobserved(unobserved)),
        }
    }

    /// The Message a thread is handed: the kind of the request, then the
    /// Letter of its sender, its id and its text.
    fn message(sender: &Sender, request: &Request, id: RequestId) -> Message {
        let letter = |string: &String| Letter {
            sender: sender.clone(),
            request_id: id.clone(),
            string: string.clone(),
        };
        match request {
            Request::Order(string) => Message::Order(letter(string)),
            Request::Question(string) => Message::Question(letter(string)),
            Request::Verbatim(string) => Message::Verbatim(letter(string)),
            Request::Paraphrased(string) => Message::Paraphrased(letter(string)),
            Request::Notice(string) => Message::Notice(letter(string)),
            Request::Result(answer) => Message::Result(letter(&answer.string)),
        }
    }

    /// The Message handed to the thread: a Claude thread's pane is prompted,
    /// a Codex thread's session is sent to. What the call answers, other than
    /// that it took the Message, is what the Send is answered with.
    fn delivered(&self, receiver: &Receiver, route: Route, message: Message) -> Result<(), Output> {
        match route {
            Route::Claude(pane) => {
                let prompt = capsule::signal::Prompt_Data { pane, message };
                match self.held.calls.capsule(CapsuleInput::Prompt(prompt)) {
                    Ok(CapsuleOutput::Prompted) => Ok(()),
                    Ok(CapsuleOutput::Unprompted(code)) => Err(Output::Refused(code)),
                    Ok(CapsuleOutput::Unobserved(unobserved)) | Err(unobserved) => {
                        Err(Output::Unobserved(unobserved))
                    }
                    Ok(_) => Err(Output::Unobserved(Unobserved::Unanswered)),
                }
            }
            Route::Codex(session_id) => {
                let send = codex::signal::Send_Data {
                    session_id,
                    message,
                };
                match self.held.calls.codex(CodexInput::Send(send)) {
                    Ok(CodexOutput::Sent) => Ok(()),
                    Ok(CodexOutput::Refused(code)) => Err(Output::Refused(code)),
                    Ok(CodexOutput::Down | CodexOutput::Unknown) => {
                        Err(Output::Down(receiver.clone()))
                    }
                    Ok(CodexOutput::Unobserved(unobserved)) | Err(unobserved) => {
                        Err(Output::Unobserved(unobserved))
                    }
                    Ok(_) => Err(Output::Unobserved(Unobserved::Unanswered)),
                }
            }
        }
    }
}

/// The public signal: a `List` is the names of the threads running now, a
/// `Send` hands a Message to the thread it is for.
impl<Carrying: Emitter, Calls: Calling> Answering for Messaging<Carrying, Calls> {
    fn send(&self, send: &Send_Data) -> Result<RequestId, Output> {
        let thread = self
            .running()
            .into_iter()
            .find(|running| running.name == send.receiver.0)
            .ok_or_else(|| Output::Down(send.receiver.clone()))?;
        let id = self.identified(&send.request)?;
        let message = Self::message(&send.sender, &send.request, id.clone());
        self.delivered(&send.receiver, thread.route, message)?;
        Ok(id)
    }

    fn list(&self) -> Result<Vec<ThreadName>, Output> {
        Ok(self
            .running()
            .into_iter()
            .map(|running| running.name)
            .collect())
    }
}

/// The meta signal: a Configure replaces the Herdr sessions, and writes the
/// file. A Matrix that cannot be written is reported, and the Nexus goes on
/// with it as it is held.
impl<Carrying: Emitter, Calls: Calling> meta::Answering for Messaging<Carrying, Calls> {
    fn configure(&self, sessions: &Vec<Session>) -> Result<Vec<Session>, meta::Output> {
        let configured = Configuration {
            session_vector: sessions.clone(),
        };
        let mut held = locked(&self.held.configuration);
        if let Err(error) = self.held.matrix_file.write(&configured) {
            eprintln!("Message Nexus could not keep its Matrix: {error}");
        }
        *held = configured;
        Ok(sessions.clone())
    }
}

impl<Carrying: Emitter, Calls: Calling> MetaAnswering for Messaging<Carrying, Calls> {
    type Component = MessageNexus;
    type Query = meta::Input;
    type Response = meta::Output;
    type State = Infallible;
    type Change = Infallible;

    fn answer(&self, query: Self::Query) -> Reply<Self::Response, Infallible, Infallible> {
        Reply::Once(meta::Answerable::answer(&query, self))
    }

    fn subscribed(frame: Frame<Infallible, Infallible>) -> Self::Response {
        match frame {
            Frame::Opened(never) | Frame::Lagged(never) => match never {},
            Frame::Changed(never) => match never {},
        }
    }
}

/// The public socket keeps nobody out: the translator and a caller that
/// reaches the socket directly each have the one authority there is.
impl<Carrying: Emitter, Calls: Calling> PeerAdmitting for Messaging<Carrying, Calls> {
    type Authority = ();

    fn translator() {}

    fn peer(&self, _caller: &Caller) {}
}

impl<Carrying: Emitter, Calls: Calling> PublicServing for Messaging<Carrying, Calls> {
    type Component = MessageNexus;
    type Query = Call;
    type Response = Answer;
    type Output = Output;
    type State = Infallible;
    type Change = Infallible;
    type Configuration = Bounds;
    type Authority = ();
    type Grant = ();
    type Input = message::signal::Input;

    fn configuration(&self) -> Option<Arc<Bounds>> {
        Some(Arc::clone(&self.held.bounds))
    }

    fn admitted(
        &self,
        _authority: &(),
        _caller: &Caller,
        query: Call,
    ) -> Option<((), message::signal::Input)> {
        Some(((), query.0))
    }

    /// Every input is answered once: the public signal has no subscription.
    fn answer(
        &self,
        _grant: (),
        input: message::signal::Input,
        _configuration: Arc<Bounds>,
    ) -> Reply<Output, Infallible, Infallible> {
        Reply::Once(Answerable::answer(&input, self))
    }

    fn carried(&self, _grant: &(), _closing: &Arc<SubscriptionClosing>) -> bool {
        true
    }

    fn answered(output: Output) -> Answer {
        Answer(output)
    }

    fn subscribed(frame: Frame<Infallible, Infallible>) -> Output {
        match frame {
            Frame::Opened(never) | Frame::Lagged(never) => match never {},
            Frame::Changed(never) => match never {},
        }
    }
}
