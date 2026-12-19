//! The Capsule Nexus's contracts, through the public surface of `capsule-contract`:
//! what each contract's digest covers, and what each socket greets and refuses.

use ::signal::{ContractDigest, Contracted, Greeting, Handshake, HandshakeReceipt};
use capsule::signal::{Directory, Harness, Key, Model, Pane, Session};
use capsule::{matrix, meta, signal};

/// The public contract's digests cover what the contract imports: the message
/// contract and the Loom's library of signal-message-nexus, the harness
/// library and the Nexus's, so a change in any of them changes the greeting.
/// The meta contract's cover the Set it carries, and so the herdr and the
/// Latest it names. The greeting is the `Input`'s digest composed with the
/// `Output`'s.
#[test]
fn the_contracts_cover_what_they_import() {
    assert_eq!(
        <signal::Input as Contracted>::CONTRACT_DIGEST,
        Handshake::composed(
            ContractDigest(7_397_101_075_576_506_449),
            &[
                <Session as Contracted>::CONTRACT_DIGEST,
                <loom::ThreadName as Contracted>::CONTRACT_DIGEST,
                <Harness as Contracted>::CONTRACT_DIGEST,
                <Model as Contracted>::CONTRACT_DIGEST,
                <Directory as Contracted>::CONTRACT_DIGEST,
                <harness::Launch as Contracted>::CONTRACT_DIGEST,
                <Pane as Contracted>::CONTRACT_DIGEST,
                <message::signal::Message as Contracted>::CONTRACT_DIGEST,
                <Pane as Contracted>::CONTRACT_DIGEST,
                <Key as Contracted>::CONTRACT_DIGEST,
                <Pane as Contracted>::CONTRACT_DIGEST,
                <Session as Contracted>::CONTRACT_DIGEST,
            ],
        ),
    );
    assert_eq!(
        <signal::Output as Contracted>::CONTRACT_DIGEST,
        Handshake::composed(
            ContractDigest(5_271_026_837_142_880_155),
            &[
                <Pane as Contracted>::CONTRACT_DIGEST,
                <signal::Known as Contracted>::CONTRACT_DIGEST,
                <nexus::Unobserved as Contracted>::CONTRACT_DIGEST,
            ],
        ),
    );
    assert_eq!(
        <meta::Input as Contracted>::CONTRACT_DIGEST,
        Handshake::composed(
            ContractDigest(6_662_815_775_755_083_738),
            &[<meta::Set as Contracted>::CONTRACT_DIGEST],
        ),
    );
    assert_eq!(
        <meta::Output as Contracted>::CONTRACT_DIGEST,
        Handshake::composed(
            ContractDigest(1_680_212_034_508_709_934),
            &[<meta::Set as Contracted>::CONTRACT_DIGEST],
        ),
    );
    assert_eq!(
        <signal::Input as Greeting>::GREETING,
        Handshake::composed(
            <signal::Input as Contracted>::CONTRACT_DIGEST,
            &[<signal::Output as Contracted>::CONTRACT_DIGEST],
        ),
    );
    assert_eq!(
        <meta::Input as Greeting>::GREETING,
        Handshake::composed(
            <meta::Input as Contracted>::CONTRACT_DIGEST,
            &[<meta::Output as Contracted>::CONTRACT_DIGEST],
        ),
    );
}

/// The Matrix's Configuration bears a digest of its own, which the Matrix file
/// does not carry.
#[test]
fn the_configuration_bears_its_own_digest() {
    assert_eq!(
        <matrix::Configuration as Contracted>::CONTRACT_DIGEST,
        ContractDigest(5_748_657_824_762_717_695)
    );
}

/// The signal comes in nothing wrapped, so each socket greets with the
/// greeting of the signal itself. These two values identify the 1.3.0 wire
/// to outside clients.
#[test]
fn both_sockets_greet_with_the_signal_itself() {
    let public = Handshake {
        contract_digest: ContractDigest(PUBLIC_GREETING),
    };
    let meta_greeting = Handshake {
        contract_digest: ContractDigest(META_GREETING),
    };
    assert_eq!(
        <signal::Input as Greeting>::GREETING,
        public.contract_digest
    );
    assert_eq!(
        <meta::Input as Greeting>::GREETING,
        meta_greeting.contract_digest
    );
    assert_eq!(signal::Input::greeting(), public);
    assert_eq!(meta::Input::greeting(), meta_greeting);
    assert_eq!(
        signal::Input::receipt(&public),
        HandshakeReceipt::Greeted(public.contract_digest)
    );
    assert_eq!(
        meta::Input::receipt(&meta_greeting),
        HandshakeReceipt::Greeted(meta_greeting.contract_digest)
    );
}

/// Peers on 0.12.8, on 1.0.0, on 1.0.1 and 1.0.2, on 1.1.0, on 1.1.1, on
/// 1.2.0, on 1.2.1 to 1.2.3 and on 1.2.4 and 1.2.5 greeted with their own
/// digests, the four before 1.1.1 over the Call envelope. The receiver returns
/// its own digest to each of them.
#[test]
fn both_sockets_refuse_the_predecessors_with_the_current_digest() {
    for (old_public, old_meta) in [
        (3_954_104_776_897_008_619, -4_411_439_462_134_814_759),
        (3_670_452_718_644_902_924, 3_604_744_331_957_054_185),
        (-51_456_225_404_318_977, 2_503_255_465_091_722_664),
        (-4_786_689_020_765_508_702, -5_702_562_799_808_329_670),
        (4_665_067_373_384_797_199, -5_079_629_120_090_245_485),
        (3_492_370_245_616_432_822, 4_982_095_968_807_819_833),
        (-3_614_506_294_519_479_433, 7_445_254_433_655_848_084),
        (3_201_765_465_725_208_255, -5_205_579_676_146_819_623),
    ] {
        let old_public = Handshake {
            contract_digest: ContractDigest(old_public),
        };
        let old_meta = Handshake {
            contract_digest: ContractDigest(old_meta),
        };
        assert_eq!(
            signal::Input::receipt(&old_public),
            HandshakeReceipt::ContractMismatch(<signal::Input as Greeting>::GREETING)
        );
        assert_eq!(
            meta::Input::receipt(&old_meta),
            HandshakeReceipt::ContractMismatch(<meta::Input as Greeting>::GREETING)
        );
    }
}

#[test]
fn neither_socket_accepts_the_others_greeting() {
    assert_eq!(
        signal::Input::receipt(&meta::Input::greeting()),
        HandshakeReceipt::ContractMismatch(<signal::Input as Greeting>::GREETING)
    );
    assert_eq!(
        meta::Input::receipt(&signal::Input::greeting()),
        HandshakeReceipt::ContractMismatch(<meta::Input as Greeting>::GREETING)
    );
}

const PUBLIC_GREETING: i64 = 1_933_157_206_963_538_476;
const META_GREETING: i64 = -1_905_296_531_735_238_087;
