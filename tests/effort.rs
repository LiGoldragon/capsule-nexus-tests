//! The effort words, written once in the contract (`capsule::effort`, plain
//! data under no feature): what each effort is called by, read back, and the
//! key Codex reads an effort from.

use capsule::effort::CODEX_EFFORT_CONFIGURATION_KEY;
use capsule::signal::{Model, QuintupleEffort, SextupleEffort};

/// Every sextuple effort and the harnesses' word for it.
fn every_effort_with_its_word() -> [(SextupleEffort, &'static str); 6] {
    [
        (SextupleEffort::Low, "low"),
        (SextupleEffort::Medium, "medium"),
        (SextupleEffort::High, "high"),
        (SextupleEffort::ExtraHigh, "xhigh"),
        (SextupleEffort::Max, "max"),
        (SextupleEffort::Ultra, "ultra"),
    ]
}

#[test]
fn each_effort_is_called_by_its_word_and_read_back_from_it() {
    for (effort, word) in every_effort_with_its_word() {
        assert_eq!(effort.word(), word);
        assert_eq!(SextupleEffort::of_word(word), Some(effort));
    }
}

#[test]
fn a_word_no_effort_has_reads_as_none() {
    for word in ["", "extrahigh", "ExtraHigh", "XHIGH", "minimal"] {
        assert_eq!(SextupleEffort::of_word(word), None, "{word}");
    }
}

#[test]
fn a_quintuple_effort_is_called_by_the_sextuples_word() {
    for (effort, word) in [
        (QuintupleEffort::Low, "low"),
        (QuintupleEffort::Medium, "medium"),
        (QuintupleEffort::High, "high"),
        (QuintupleEffort::ExtraHigh, "xhigh"),
        (QuintupleEffort::Max, "max"),
    ] {
        assert_eq!(effort.word(), word);
    }
}

#[test]
fn a_model_carries_its_effort_as_the_sextuples() {
    for (model, effort) in [
        (
            Model::Fable(QuintupleEffort::ExtraHigh),
            SextupleEffort::ExtraHigh,
        ),
        (Model::Opus(QuintupleEffort::Max), SextupleEffort::Max),
        (Model::Sonnet(QuintupleEffort::Low), SextupleEffort::Low),
        (Model::Haiku(QuintupleEffort::High), SextupleEffort::High),
        (Model::Astra(SextupleEffort::Ultra), SextupleEffort::Ultra),
        (Model::Sol(SextupleEffort::Medium), SextupleEffort::Medium),
        (Model::Luna(QuintupleEffort::Medium), SextupleEffort::Medium),
        (Model::Terra(SextupleEffort::Ultra), SextupleEffort::Ultra),
    ] {
        assert_eq!(model.effort_word(), effort.word(), "{model:?}");
        assert_eq!(model.effort(), effort, "{model:?}");
    }
}

#[test]
fn codex_reads_an_effort_from_its_reasoning_key() {
    assert_eq!(CODEX_EFFORT_CONFIGURATION_KEY, "model_reasoning_effort");
}
