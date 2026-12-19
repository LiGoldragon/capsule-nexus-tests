//! The Capsule Nexus's contracts, through the public surface of `capsule-contract`:
//! what each contract's digest covers, and what each socket greets and refuses.

use ::signal::{ContractDigest, Contracted, Handshake, HandshakeReceipt};
use capsule::{meta, signal};

/// The public contract covers the stand-in message and Loom contracts, the
/// harness library and the Nexus's, and the meta contract covers the public
/// one, so a change in any of them changes the greeting.
#[test]
fn the_contracts_cover_what_they_import() {
    assert_eq!(
        signal::DIGEST,
        Handshake::composed(
            ContractDigest(-663_980_972_862_077_864),
            &[
                nexus::DIGEST,
                message::signal::DIGEST,
                harness::DIGEST,
                loom::DIGEST,
            ],
        ),
    );
    assert_eq!(
        meta::DIGEST,
        Handshake::composed(
            ContractDigest(-5_931_411_499_486_824_252),
            &[signal::DIGEST]
        ),
    );
}

/// The signal comes in nothing wrapped, so each socket greets with the
/// digest of the signal itself. These two values identify the 1.2.0 wire
/// to outside clients.
#[test]
fn both_sockets_greet_with_the_signal_itself() {
    assert_eq!(signal::Input::greeting().contract_digest, signal::DIGEST);
    assert_eq!(meta::Input::greeting().contract_digest, meta::DIGEST);
    let public = Handshake {
        contract_digest: ContractDigest(PUBLIC_GREETING),
    };
    let meta = Handshake {
        contract_digest: ContractDigest(META_GREETING),
    };
    assert_eq!(
        signal::Input::receipt(&public),
        HandshakeReceipt::Greeted(public.contract_digest)
    );
    assert_eq!(
        meta::Input::receipt(&meta),
        HandshakeReceipt::Greeted(meta.contract_digest)
    );
}

/// Peers on 0.12.8, on 1.0.0, on 1.0.1 and 1.0.2, on 1.1.0 and on 1.1.1
/// greeted with their own digests, the four before 1.1.1 over the Call
/// envelope. The receiver returns its own digest to each of them.
#[test]
fn both_sockets_refuse_the_predecessors_with_the_current_digest() {
    for (old_public, old_meta) in [
        (3_954_104_776_897_008_619, -4_411_439_462_134_814_759),
        (3_670_452_718_644_902_924, 3_604_744_331_957_054_185),
        (-51_456_225_404_318_977, 2_503_255_465_091_722_664),
        (-4_786_689_020_765_508_702, -5_702_562_799_808_329_670),
        (4_665_067_373_384_797_199, -5_079_629_120_090_245_485),
    ] {
        let old_public = Handshake {
            contract_digest: ContractDigest(old_public),
        };
        let old_meta = Handshake {
            contract_digest: ContractDigest(old_meta),
        };
        assert_eq!(
            signal::Input::receipt(&old_public),
            HandshakeReceipt::ContractMismatch(signal::DIGEST)
        );
        assert_eq!(
            meta::Input::receipt(&old_meta),
            HandshakeReceipt::ContractMismatch(meta::DIGEST)
        );
    }
}

#[test]
fn neither_socket_accepts_the_others_greeting() {
    assert_eq!(
        signal::Input::receipt(&meta::Input::greeting()),
        HandshakeReceipt::ContractMismatch(signal::DIGEST)
    );
    assert_eq!(
        meta::Input::receipt(&signal::Input::greeting()),
        HandshakeReceipt::ContractMismatch(meta::DIGEST)
    );
}

const PUBLIC_GREETING: i64 = 3_492_370_245_616_432_822;
const META_GREETING: i64 = 4_982_095_968_807_819_833;
