//! The Capsule Nexus's bodies, through the public surface of `capsule-nexus-daemon`:
//! the Matrix answering the public and the meta signal over an emitter that
//! answers from a script, and keeps what it was asked.

use capsule::emission::{
    AgentList_Data, AgentPrompt_Data, AgentStart_Data, Closing_Data, Creating_Data, Emission,
    Listing_Data, Outcome, PaneClose_Data, PaneReport_Data, Pressing_Data, Prompting_Data,
    Reporting_Data, Starting_Data, WorkspaceCreate_Data,
};
use capsule::matrix::Configuration;
use capsule::meta::Answerable as MetaAnswerable;
use capsule::meta::Set;
use capsule::signal::{
    Answerable, Directory, Harness, Herdr, Input, Key, Known, Latest, Latests, Milliseconds, Model,
    ModelId, Output, Pane, PaneId, Press_Data, Program, Prompt_Data, QuintupleEffort, Session,
    SextupleEffort, Start_Data,
};
use capsule_nexus_daemon::{Capsule, Emitter};
use capsule_nexus_wire::configuration::ConfigurationFile;
use capsule_nexus_wire::ValidAdmission;
use harness::{Launch, SessionId};
use loom::{Aspect, Domain, Faculty, ThreadName};
use message::signal::{Letter, Message, RequestId, Sender};
use nexus_serving::Unobserved;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// An emitter that answers from a script and keeps what it was asked.
struct Scripted {
    asked: Mutex<Vec<Emission>>,
    answers: Mutex<VecDeque<Result<Outcome, Unobserved>>>,
}

impl Scripted {
    fn answering(answers: Vec<Result<Outcome, Unobserved>>) -> Self {
        Self {
            asked: Mutex::new(Vec::new()),
            answers: Mutex::new(answers.into()),
        }
    }
}

/// The script, handed to the Nexus as its emitter.
struct ScriptedEmitter(Arc<Scripted>);

impl Emitter for ScriptedEmitter {
    fn emit(&self, emission: Emission) -> Result<Outcome, Unobserved> {
        self.0.asked.lock().unwrap().push(emission);
        self.0
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .expect("an answer was scripted for each emission")
    }
}

fn admission() -> ValidAdmission {
    ValidAdmission {
        deadline: Duration::from_secs(1),
        frame_capacity: 1 << 20,
        retry_delay: Duration::from_millis(5),
    }
}

fn herdr() -> Herdr {
    Herdr {
        program: Program("/example/bin/herdr".into()),
        milliseconds: Milliseconds(120_000),
    }
}

fn thread_name() -> ThreadName {
    ThreadName {
        domain: Domain("Test".into()),
        aspect: Aspect::Spiritual(Faculty("Capsule".into())),
    }
}

fn haiku() -> Model {
    Model::Haiku(QuintupleEffort::High)
}

/// The Latest of the model, as a Latest holds it: the model and its id.
fn latest(model: &Model, id: &str) -> Latest {
    Latest {
        model: model.clone(),
        model_id: ModelId(id.into()),
    }
}

/// The eight models, once each, at an effort each has.
fn every_model() -> [Model; 8] {
    [
        Model::Fable(QuintupleEffort::Low),
        Model::Opus(QuintupleEffort::Low),
        Model::Sonnet(QuintupleEffort::Low),
        Model::Haiku(QuintupleEffort::Low),
        Model::Astra(SextupleEffort::Low),
        Model::Sol(SextupleEffort::Low),
        Model::Luna(QuintupleEffort::Low),
        Model::Terra(SextupleEffort::Low),
    ]
}

/// One Latest for every Model but Haiku, each named by the model's own id.
fn every_latest_but_haiku() -> Vec<Latest> {
    every_model()
        .iter()
        .filter(|model| !matches!(model, Model::Haiku(_)))
        .map(|model| latest(model, &format!("{model:?}-id")))
        .collect()
}

fn directory(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("capsule-daemon-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&path).expect("test directory");
    path
}

fn nexus(
    label: &str,
    latests: Vec<Latest>,
    answers: Vec<Result<Outcome, Unobserved>>,
) -> (Capsule<ScriptedEmitter>, Arc<Scripted>, std::path::PathBuf) {
    let scripted = Arc::new(Scripted::answering(answers));
    let state = directory(label);
    let capsule = Capsule::new(
        Configuration {
            herdr: herdr(),
            latests: Latests(latests),
        },
        ConfigurationFile::in_state(&state),
        ScriptedEmitter(Arc::clone(&scripted)),
        admission(),
    );
    (capsule, scripted, state)
}

fn pane(identity: &str) -> Pane {
    Pane {
        session: Session("main".into()),
        pane_id: PaneId(identity.into()),
    }
}

fn start() -> Start_Data {
    Start_Data {
        session: Session("main".into()),
        thread_name: thread_name(),
        harness: Harness::Claude,
        model: haiku(),
        directory: Directory("/work".into()),
        launch_option: None,
    }
}

fn created(identity: &str) -> Result<Outcome, Unobserved> {
    Ok(Outcome::Creating(Creating_Data::Created(pane(identity))))
}

fn reported() -> Result<Outcome, Unobserved> {
    Ok(Outcome::Reporting(Reporting_Data::Reported))
}

fn started() -> Result<Outcome, Unobserved> {
    Ok(Outcome::Starting(Starting_Data::Started))
}

fn known(identity: &str, model: Option<Model>) -> Known {
    Known {
        pane: pane(identity),
        harness: Harness::Claude,
        thread_name_option: Some(thread_name()),
        model_option: model,
    }
}

fn closed() -> Result<Outcome, Unobserved> {
    Ok(Outcome::Closing(Closing_Data::Closed))
}

fn close_of(identity: &str) -> Emission {
    Emission::PaneClose(PaneClose_Data {
        herdr: herdr(),
        pane: pane(identity),
    })
}

#[test]
fn start_emits_three_emissions_and_answers_the_pane() {
    let (capsule, scripted, state) = nexus(
        "start",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![created("w:p"), reported(), started()],
    );
    let begun = Launch::Begin(SessionId("one".into()));
    let answer = Input::Start(Start_Data {
        launch_option: Some(begun.clone()),
        ..start()
    })
    .answer(&capsule);
    assert_eq!(answer, Output::Started(pane("w:p")));
    let asked = scripted.asked.lock().unwrap();
    assert_eq!(
        *asked,
        vec![
            Emission::WorkspaceCreate(WorkspaceCreate_Data {
                herdr: herdr(),
                session: Session("main".into()),
                directory: Directory("/work".into()),
                thread_name: thread_name(),
            }),
            Emission::PaneReport(PaneReport_Data {
                herdr: herdr(),
                pane: pane("w:p"),
                thread_name: thread_name(),
            }),
            Emission::AgentStart(AgentStart_Data {
                herdr: herdr(),
                pane: pane("w:p"),
                harness: Harness::Claude,
                model: haiku(),
                model_id: ModelId("claude-haiku-5-5".into()),
                launch_option: Some(begun),
            }),
        ]
    );
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_codex_start_that_names_a_session_to_begin_is_unlaunchable_and_emits_nothing() {
    let (capsule, scripted, state) = nexus(
        "unlaunchable",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![],
    );
    let answer = Input::Start(Start_Data {
        harness: Harness::Codex,
        launch_option: Some(Launch::Begin(SessionId("one".into()))),
        ..start()
    })
    .answer(&capsule);
    assert_eq!(answer, Output::Unlaunchable);
    assert!(scripted.asked.lock().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_start_refused_at_the_report_closes_the_pane_it_made_and_answers_unstarted() {
    let (capsule, scripted, state) = nexus(
        "refused-report",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![
            created("w:p"),
            Ok(Outcome::Reporting(Reporting_Data::Unreported(7))),
            Ok(Outcome::Closing(Closing_Data::Unclosed(9))),
        ],
    );
    assert_eq!(Input::Start(start()).answer(&capsule), Output::Unstarted(7));
    let asked = scripted.asked.lock().unwrap();
    assert_eq!(asked.len(), 3);
    assert_eq!(asked[2], close_of("w:p"));
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_start_refused_at_the_agent_closes_the_pane_it_made_and_answers_unstarted() {
    let (capsule, scripted, state) = nexus(
        "refused-agent",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![
            created("w:p"),
            reported(),
            Ok(Outcome::Starting(Starting_Data::Unstarted(19))),
            closed(),
        ],
    );
    assert_eq!(
        Input::Start(start()).answer(&capsule),
        Output::Unstarted(19)
    );
    let asked = scripted.asked.lock().unwrap();
    assert_eq!(asked.len(), 4);
    assert_eq!(asked[3], close_of("w:p"));
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_start_unobserved_after_its_pane_was_made_closes_the_pane() {
    let (capsule, scripted, state) = nexus(
        "unobserved-after",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![created("w:p"), Err(Unobserved::Unanswered), closed()],
    );
    assert_eq!(
        Input::Start(start()).answer(&capsule),
        Output::Unobserved(Unobserved::Unanswered)
    );
    let asked = scripted.asked.lock().unwrap();
    assert_eq!(asked.len(), 3);
    assert_eq!(asked[2], close_of("w:p"));
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_workspace_refused_leaves_no_pane_to_close() {
    let (capsule, scripted, state) = nexus(
        "refused-workspace",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![Ok(Outcome::Creating(Creating_Data::Uncreated(3)))],
    );
    assert_eq!(Input::Start(start()).answer(&capsule), Output::Unstarted(3));
    assert_eq!(scripted.asked.lock().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_start_whose_model_has_no_latest_is_unlaunchable_and_emits_nothing() {
    // The configuration holds a Latest for Opus only: no one Latest per model
    // is required, and a model without one has no id to start with.
    let (capsule, scripted, state) = nexus(
        "no-latest",
        vec![latest(
            &Model::Opus(QuintupleEffort::Low),
            "claude-opus-5-5",
        )],
        vec![],
    );
    assert_eq!(Input::Start(start()).answer(&capsule), Output::Unlaunchable);
    assert!(scripted.asked.lock().unwrap().is_empty());
    // A model of another variant is looked up by its variant alone.
    let (capsule, scripted, state_of_opus) = nexus(
        "latest-of-opus",
        vec![latest(
            &Model::Opus(QuintupleEffort::Low),
            "claude-opus-5-5",
        )],
        vec![created("w:p"), reported(), started()],
    );
    assert_eq!(
        Input::Start(Start_Data {
            model: Model::Opus(QuintupleEffort::Max),
            ..start()
        })
        .answer(&capsule),
        Output::Started(pane("w:p"))
    );
    assert_eq!(scripted.asked.lock().unwrap().len(), 3);
    // A configuration with no Latest at all is a configuration the Nexus
    // holds: every Start answers Unlaunchable.
    let (empty, emitted, state_of_empty) = nexus("empty", vec![], vec![]);
    assert_eq!(Input::Start(start()).answer(&empty), Output::Unlaunchable);
    assert!(emitted.asked.lock().unwrap().is_empty());
    for directory in [state, state_of_opus, state_of_empty] {
        let _ = std::fs::remove_dir_all(directory);
    }
}

#[test]
fn a_start_finds_the_latest_of_its_model_whatever_its_effort() {
    let (capsule, scripted, state) = nexus(
        "effort",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![created("w:p"), reported(), started()],
    );
    let begun = Input::Start(Start_Data {
        model: Model::Haiku(QuintupleEffort::Max),
        ..start()
    })
    .answer(&capsule);
    assert_eq!(begun, Output::Started(pane("w:p")));
    let asked = scripted.asked.lock().unwrap();
    let Emission::AgentStart(agent) = &asked[2] else {
        panic!("the third emission starts the agent");
    };
    assert_eq!(agent.model, Model::Haiku(QuintupleEffort::Max));
    assert_eq!(agent.model_id, ModelId("claude-haiku-5-5".into()));
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn an_emission_the_lane_could_not_complete_is_unobserved() {
    let (capsule, _scripted, state) = nexus(
        "unobserved",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![Err(Unobserved::Unanswered)],
    );
    assert_eq!(
        Input::Start(start()).answer(&capsule),
        Output::Unobserved(Unobserved::Unanswered)
    );
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn prompt_and_press_carry_their_emission_and_their_refusal() {
    let (capsule, scripted, state) = nexus(
        "prompt",
        vec![],
        vec![
            Ok(Outcome::Prompting(Prompting_Data::Prompted)),
            Ok(Outcome::Prompting(Prompting_Data::Unprompted(3))),
            Ok(Outcome::Pressing(Pressing_Data::Pressed)),
            Ok(Outcome::Pressing(Pressing_Data::Unpressed(4))),
        ],
    );
    // The real Message: the kind, then the sender, the id and the text.
    let message = Message::Notice(Letter {
        sender: Sender(thread_name()),
        request_id: RequestId("k7Ph".into()),
        string: "The fix is landed.".into(),
    });
    let prompt = Input::Prompt(Prompt_Data {
        pane: pane("w:p"),
        message: message.clone(),
    });
    assert_eq!(prompt.answer(&capsule), Output::Prompted);
    assert_eq!(prompt.answer(&capsule), Output::Unprompted(3));
    // The Message is handed to the translator whole, unworked.
    assert_eq!(
        scripted.asked.lock().unwrap()[0],
        Emission::AgentPrompt(AgentPrompt_Data {
            herdr: herdr(),
            pane: pane("w:p"),
            message,
        })
    );
    let press = Input::Press(Press_Data {
        pane: pane("w:p"),
        key_vector: vec![Key::Escape],
    });
    assert_eq!(press.answer(&capsule), Output::Pressed);
    assert_eq!(press.answer(&capsule), Output::Unpressed(4));
    assert_eq!(scripted.asked.lock().unwrap().len(), 4);
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn list_answers_what_the_translator_lists_and_may_be_refused() {
    let listed = vec![known("w:1", Some(haiku())), known("w:3", None)];
    let (capsule, scripted, state) = nexus(
        "list",
        vec![],
        vec![
            Ok(Outcome::Listing(Listing_Data::Listed(listed.clone()))),
            Ok(Outcome::Listing(Listing_Data::Unlisted(2))),
        ],
    );
    assert_eq!(
        Input::List(Session("main".into())).answer(&capsule),
        Output::Listed(listed)
    );
    assert_eq!(
        Input::List(Session("main".into())).answer(&capsule),
        Output::Unlisted(2)
    );
    assert_eq!(
        scripted.asked.lock().unwrap()[0],
        Emission::AgentList(AgentList_Data {
            herdr: herdr(),
            session: Session("main".into()),
        })
    );
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn close_emits_the_close_and_a_refusal_is_its_answer() {
    let (capsule, scripted, state) = nexus(
        "close",
        vec![],
        vec![
            Ok(Outcome::Closing(Closing_Data::Unclosed(5))),
            Ok(Outcome::Closing(Closing_Data::Closed)),
        ],
    );
    assert_eq!(
        Input::Close(pane("w:p")).answer(&capsule),
        Output::Unclosed(5)
    );
    assert_eq!(Input::Close(pane("w:p")).answer(&capsule), Output::Closed);
    assert_eq!(scripted.asked.lock().unwrap()[1], close_of("w:p"));
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn configure_latest_replaces_the_one_of_its_model_and_is_kept_in_the_file() {
    let (capsule, _scripted, state) = nexus(
        "configure",
        every_latest_but_haiku()
            .into_iter()
            .chain([latest(
                &Model::Haiku(QuintupleEffort::Low),
                "claude-haiku-5-5",
            )])
            .collect(),
        vec![],
    );
    let configure = |set: Set| capsule::meta::Input::Configure(set).answer(&capsule);
    let replacement = latest(&haiku(), "claude-haiku-5-6");
    assert_eq!(
        configure(Set::Latest(replacement.clone())),
        capsule::meta::Output::Configured(Set::Latest(replacement.clone()))
    );
    let sol = latest(&Model::Sol(SextupleEffort::Medium), "gpt-6.2-sol");
    configure(Set::Latest(sol.clone()));
    let other = Herdr {
        program: Program("/other/herdr".into()),
        milliseconds: Milliseconds(5_000),
    };
    configure(Set::Herdr(other.clone()));
    // A Latest is replaced by the variant of its model, its effort not read:
    // the others are retained, in their order, and each replacement is
    // pushed.
    let expected = Configuration {
        herdr: other,
        latests: Latests(
            every_latest_but_haiku()
                .into_iter()
                .filter(|held| !matches!(held.model, Model::Sol(_)))
                .chain([replacement, sol])
                .collect(),
        ),
    };
    assert_eq!(capsule.configuration(), expected);
    assert_eq!(
        ConfigurationFile::in_state(&state)
            .read()
            .expect("the file"),
        expected
    );
    let _ = std::fs::remove_dir_all(state);
}

#[test]
fn a_configure_that_cannot_be_written_is_unconfigured_and_changes_nothing() {
    let (capsule, scripted, state) = nexus(
        "unconfigured",
        vec![latest(&haiku(), "claude-haiku-5-5")],
        vec![created("w:p"), reported(), started()],
    );
    let before = capsule.configuration();
    // The state directory is gone: the file cannot be written.
    std::fs::remove_dir_all(&state).expect("remove the state directory");
    let configure = |set: Set| capsule::meta::Input::Configure(set).answer(&capsule);
    assert_eq!(
        configure(Set::Latest(latest(&haiku(), "claude-haiku-5-6"))),
        capsule::meta::Output::Unconfigured
    );
    assert_eq!(
        configure(Set::Herdr(Herdr {
            program: Program("/other/herdr".into()),
            milliseconds: Milliseconds(5_000),
        })),
        capsule::meta::Output::Unconfigured
    );
    assert_eq!(capsule.configuration(), before);
    // The Matrix still starts a pane with the id and the herdr it had.
    assert_eq!(
        Input::Start(start()).answer(&capsule),
        Output::Started(pane("w:p"))
    );
    let asked = scripted.asked.lock().unwrap();
    let Emission::AgentStart(agent) = &asked[2] else {
        panic!("the third emission starts the agent");
    };
    assert_eq!(agent.herdr, herdr());
    assert_eq!(agent.model_id, ModelId("claude-haiku-5-5".into()));
}
