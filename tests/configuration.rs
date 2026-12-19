//! The tool that writes the Nexus's configuration file: the archive it
//! writes is the one the Nexus reads.

use capsule::matrix::Configuration;
use capsule::signal::{
    Herdr, Latest, Latests, Milliseconds, Model, ModelId, Program, QuintupleEffort, SextupleEffort,
};
use capsule_nexus_tests::capsule_package_binary;
use capsule_nexus_wire::configuration::ConfigurationFile;
use std::process::Command;

/// The Latests the file holds, each a Model at an effort and its id: no one
/// Latest per Model is required, and the efforts need not be the lowest.
const LATESTS: &str = "[ { Fable.ExtraHigh claude-fable-5-2 } { Astra.Ultra gpt-6.4-astra } ]";

fn tool(arguments: &[&str]) -> std::process::Output {
    Command::new(capsule_package_binary("capsule-configuration"))
        .args(arguments)
        .output()
        .expect("run the tool")
}

fn directory(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "capsule-configuration-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("test directory");
    path
}

#[test]
fn the_file_it_writes_is_the_configuration_the_nexus_reads() {
    let directory = directory("written");
    let file = directory.join(capsule_nexus_wire::CONFIGURATION_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        &format!("{{ {{ /path/to/herdr 120000 }} {LATESTS} }}"),
    ]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        ConfigurationFile::at(&file).read().expect("the archive"),
        Configuration {
            herdr: Herdr {
                program: Program("/path/to/herdr".into()),
                milliseconds: Milliseconds(120_000),
            },
            latests: Latests(vec![
                Latest {
                    model: Model::Fable(QuintupleEffort::ExtraHigh),
                    model_id: ModelId("claude-fable-5-2".into()),
                },
                Latest {
                    model: Model::Astra(SextupleEffort::Ultra),
                    model_id: ModelId("gpt-6.4-astra".into()),
                },
            ]),
        }
    );
    assert!(!directory
        .join(format!(
            "{}.next",
            capsule_nexus_wire::CONFIGURATION_FILE_NAME
        ))
        .exists());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn what_is_not_a_configuration_writes_nothing() {
    let directory = directory("refused");
    let file = directory.join(capsule_nexus_wire::CONFIGURATION_FILE_NAME);
    let output = tool(&[
        file.to_str().expect("path"),
        "{ { /path/to/herdr 120000 } [ Haiku ] }",
    ]);
    assert!(!output.status.success());
    // The Latest of the 1.1 file, a variant holding an id, is not a Latest.
    let old = tool(&[
        file.to_str().expect("path"),
        "{ { /path/to/herdr 120000 } [ Haiku.claude-haiku-5-5 ] }",
    ]);
    assert!(!old.status.success());
    assert!(!file.exists());
    assert!(!tool(&[]).status.success());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_configuration_without_a_latest_for_every_model_is_written() {
    let directory = directory("partial");
    let file = directory.join(capsule_nexus_wire::CONFIGURATION_FILE_NAME);
    for latests in ["[]", "[ { Opus.Low claude-opus-5-5 } ]"] {
        let output = tool(&[
            file.to_str().expect("path"),
            &format!("{{ {{ /path/to/herdr 120000 }} {latests} }}"),
        ]);
        assert!(output.status.success(), "{latests}: {output:?}");
        assert!(file.exists(), "{latests}");
    }
    let _ = std::fs::remove_dir_all(directory);
}
