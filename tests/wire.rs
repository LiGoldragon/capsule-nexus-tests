//! The Capsule Nexus's wire, through the public surface of `capsule-nexus-wire`.

#[test]
fn sockets_are_named_after_the_capsule_nexus() {
    let names = capsule_nexus_wire::socket_names();
    assert_eq!(names.public_nexus_socket.0, "capsule.sock");
    assert_eq!(names.meta_nexus_socket.0, "capsule-meta.sock");
    assert_eq!(names.public_translator_socket.0, "capsule-translator.sock");
    assert_eq!(
        names.meta_translator_socket.0,
        "capsule-meta-translator.sock"
    );
}

#[test]
fn the_configuration_file_is_named_for_the_capsule() {
    assert_eq!(
        capsule_nexus_wire::CONFIGURATION_FILE_NAME,
        "capsule-configuration.signal"
    );
}
