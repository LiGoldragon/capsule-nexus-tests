//! The Latests, `Latests.⟦Latest⟧`, and their two lookups, written once in
//! the contract: a Model's id by its variant, and a Latest replacing the one
//! of its variant.

use capsule::signal::{Latest, Latests, Model, ModelId, QuintupleEffort, SextupleEffort};

fn latest(model: Model, id: &str) -> Latest {
    Latest {
        model,
        model_id: ModelId(id.into()),
    }
}

fn held() -> Latests {
    Latests(vec![
        latest(Model::Fable(QuintupleEffort::Low), "claude-fable-5-2"),
        latest(Model::Astra(SextupleEffort::Medium), "gpt-6.3-astra"),
        latest(Model::Haiku(QuintupleEffort::Max), "claude-haiku-5-5"),
    ])
}

#[test]
fn a_models_id_is_found_by_its_variant_its_effort_not_read() {
    let latests = held();
    assert_eq!(
        latests.model_id_of_model_variant(&Model::Fable(QuintupleEffort::ExtraHigh)),
        Some(&ModelId("claude-fable-5-2".into()))
    );
    assert_eq!(
        latests.model_id_of_model_variant(&Model::Astra(SextupleEffort::Ultra)),
        Some(&ModelId("gpt-6.3-astra".into()))
    );
    assert_eq!(
        latests.model_id_of_model_variant(&Model::Opus(QuintupleEffort::Low)),
        None
    );
    assert_eq!(
        Latests(vec![]).model_id_of_model_variant(&Model::Sol(SextupleEffort::Low)),
        None
    );
}

#[test]
fn a_latest_replaces_the_one_of_its_variant_and_is_pushed() {
    let replacement = latest(Model::Astra(SextupleEffort::Ultra), "gpt-6.4-astra");
    assert_eq!(
        held().with_latest_replacing_model_variant(replacement.clone()),
        Latests(vec![
            latest(Model::Fable(QuintupleEffort::Low), "claude-fable-5-2"),
            latest(Model::Haiku(QuintupleEffort::Max), "claude-haiku-5-5"),
            replacement,
        ])
    );
}

#[test]
fn a_latest_of_a_variant_not_held_is_pushed_and_the_others_retained() {
    let sol = latest(Model::Sol(SextupleEffort::Medium), "gpt-6.2-sol");
    let mut expected = held().0;
    expected.push(sol.clone());
    assert_eq!(
        held().with_latest_replacing_model_variant(sol),
        Latests(expected)
    );
}
