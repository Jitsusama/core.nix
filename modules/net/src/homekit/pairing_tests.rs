//! The pairing exchanges against a stand-in accessory that works each step
//! as HAP's accessory side does, so both halves are held to one reading of
//! the spec, and a change to either shows here before a real thermostat
//! refuses it. Companion Link's cases (`companion/link_tests.rs`) pair the
//! same stand-in through an Apple TV's frames.

use num_bigint::BigUint;
use ring::rand::SystemRandom;

use super::*;

const CODE: &str = "123-45-678";

/// `derived`, for the stand-in, which never draws past what ring takes.
fn drawn(secret: &[u8], salt: &[u8], info: &[u8]) -> [u8; 32] {
    derived(secret, salt, info).expect("a key is drawn")
}

/// `sealed`, for the stand-in.
fn seal(key: &[u8; 32], nonce: [u8; 12], plain: &[u8]) -> Vec<u8> {
    sealed(key, nonce, &[], plain).expect("it seals")
}

/// An accessory's half of pair-setup and pair-verify, as HAP says it.
pub(crate) struct Accessory {
    code: String,
    pub(crate) id: String,
    pair: Ed25519KeyPair,
    salt: [u8; 16],
    secret: [u8; 32],
    /// The SRP key, once the code is proven.
    key: Option<Vec<u8>>,
    /// The controller it was paired with: its name and key.
    pub(crate) paired: Option<(Vec<u8>, Vec<u8>)>,
    /// A verify under way: the shared secret and both fresh keys.
    verifying: Option<(Vec<u8>, Vec<u8>, Vec<u8>)>,
    /// The keys a finished verify left, and what it draws them under.
    pub(crate) keys: Option<Keys>,
    pub(crate) labels: &'static Labels,
    /// A step to answer with an error in place of its answer.
    erring: Option<(u8, u8)>,
    /// A step to answer with an HTTP status other than 200, and the body
    /// it comes with, in place of its answer.
    refusing: Option<(u8, u16, Vec<u8>)>,
    /// What it forges, to stand in for an impostor: one at a time, so
    /// each check that catches one is proven on its own.
    forging: Option<Forge>,
}

/// What an impostor gets wrong.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Forge {
    /// Its pair-setup proof, M4's, as one not knowing the code would.
    Proof,
    /// M4 answered though the controller's proof wasn't for its code.
    Anyway,
    /// Its signature, made with another accessory's key.
    Signature,
    /// Verify's M2 sealed under another message's nonce.
    Nonce,
    /// Verify's fresh key a byte short.
    Short,
}

impl Accessory {
    pub(crate) fn new(code: &str) -> Accessory {
        let random = SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&random).expect("a key");
        Accessory {
            code: code.to_owned(),
            id: "02:00:00:00:A0:01".to_owned(),
            pair: Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).expect("it opens"),
            salt: [0x5a; 16],
            secret: [0x6b; 32],
            key: None,
            paired: None,
            verifying: None,
            keys: None,
            labels: &Labels::HAP,
            erring: None,
            refusing: None,
            forging: None,
        }
    }

    /// `message` signed with its own key, or, forging, with a stranger's.
    fn sign(&self, message: &[u8]) -> Vec<u8> {
        if self.forging == Some(Forge::Signature) {
            let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("a key");
            let stranger = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).expect("it opens");
            stranger.sign(message).as_ref().to_vec()
        } else {
            self.pair.sign(message).as_ref().to_vec()
        }
    }

    fn b(&self) -> (BigUint, BigUint) {
        let (n, g) = (srp::n(), srp::g());
        let v = g.modpow(&srp::x(srp::USER, &self.salt, &self.code), &n);
        let b = (srp::k() * &v + g.modpow(&BigUint::from_bytes_be(&self.secret), &n)) % &n;
        (b, v)
    }

    fn setup(&mut self, asked: &Items) -> Items {
        let (n, b_secret) = (srp::n(), BigUint::from_bytes_be(&self.secret));
        match asked.byte(kind::STATE) {
            Some(1) => Items::new()
                .with(kind::STATE, &[2])
                .with(kind::SALT, &self.salt)
                .with(kind::PUBLIC_KEY, &srp::padded(&self.b().0)),
            Some(3) => {
                let (b, v) = self.b();
                let a_bytes = asked.get(kind::PUBLIC_KEY).expect("A").to_vec();
                let a = BigUint::from_bytes_be(&a_bytes);
                let shared = (a * v.modpow(&srp::u(&BigUint::from_bytes_be(&a_bytes), &b), &n))
                    .modpow(&b_secret, &n);
                let key = srp::hash(&[&srp::padded(&shared)]);
                let proof = srp::proof(srp::USER, &self.salt, &a_bytes, &srp::padded(&b), &key);
                if asked.get(kind::PROOF) != Some(proof.as_slice())
                    && self.forging != Some(Forge::Anyway)
                {
                    return Items::new()
                        .with(kind::STATE, &[4])
                        .with(kind::ERROR, &[Missed::AUTHENTICATION]);
                }
                let mut answer = srp::hash(&[&a_bytes, &proof, &key]);
                if self.forging == Some(Forge::Proof) {
                    answer[0] ^= 1;
                }
                self.key = Some(key);
                Items::new()
                    .with(kind::STATE, &[4])
                    .with(kind::PROOF, &answer)
            }
            Some(5) => {
                let key = self.key.clone().expect("proven");
                let sealing = drawn(&key, b"Pair-Setup-Encrypt-Salt", b"Pair-Setup-Encrypt-Info");
                let inner = asked
                    .get(kind::ENCRYPTED)
                    .and_then(|sealed| opened(&sealing, labelled(*b"PS-Msg05"), &[], sealed))
                    .and_then(|plain| Items::read(&plain))
                    .expect("it opens");
                let (id, theirs, signature) = (
                    inner.get(kind::IDENTIFIER).expect("id"),
                    inner.get(kind::PUBLIC_KEY).expect("key"),
                    inner.get(kind::SIGNATURE).expect("signature"),
                );
                let x = drawn(
                    &key,
                    b"Pair-Setup-Controller-Sign-Salt",
                    b"Pair-Setup-Controller-Sign-Info",
                );
                assert!(
                    signed(theirs, &[&x[..], id, theirs].concat(), signature),
                    "the controller signs its key with the key itself"
                );
                self.paired = Some((id.to_vec(), theirs.to_vec()));
                let x = drawn(
                    &key,
                    b"Pair-Setup-Accessory-Sign-Salt",
                    b"Pair-Setup-Accessory-Sign-Info",
                );
                let public = self.pair.public_key().as_ref().to_vec();
                let signature = self.sign(&[&x[..], self.id.as_bytes(), &public].concat());
                let inner = Items::new()
                    .with(kind::IDENTIFIER, self.id.as_bytes())
                    .with(kind::PUBLIC_KEY, &public)
                    .with(kind::SIGNATURE, &signature);
                Items::new().with(kind::STATE, &[6]).with(
                    kind::ENCRYPTED,
                    &seal(&sealing, labelled(*b"PS-Msg06"), &inner.bytes()),
                )
            }
            _ => panic!("no such setup step"),
        }
    }

    fn verify(&mut self, asked: &Items) -> Items {
        match asked.byte(kind::STATE) {
            Some(1) => {
                let theirs = asked.get(kind::PUBLIC_KEY).expect("their key").to_vec();
                let random = SystemRandom::new();
                let fresh = EphemeralPrivateKey::generate(&X25519, &random).expect("a key");
                let ours = fresh
                    .compute_public_key()
                    .expect("public")
                    .as_ref()
                    .to_vec();
                let shared = agreement::agree_ephemeral(
                    fresh,
                    &agreement::UnparsedPublicKey::new(&X25519, &theirs),
                    <[u8]>::to_vec,
                )
                .expect("agreed");
                let key = drawn(
                    &shared,
                    b"Pair-Verify-Encrypt-Salt",
                    b"Pair-Verify-Encrypt-Info",
                );
                let signature = self.sign(&[&ours[..], self.id.as_bytes(), &theirs].concat());
                let inner = Items::new()
                    .with(kind::IDENTIFIER, self.id.as_bytes())
                    .with(kind::SIGNATURE, &signature);
                let nonce = if self.forging == Some(Forge::Nonce) {
                    *b"PV-Msg03"
                } else {
                    *b"PV-Msg02"
                };
                let fresh = if self.forging == Some(Forge::Short) {
                    &ours[..31]
                } else {
                    &ours[..]
                };
                let answer = Items::new()
                    .with(kind::STATE, &[2])
                    .with(kind::PUBLIC_KEY, fresh)
                    .with(
                        kind::ENCRYPTED,
                        &seal(&key, labelled(nonce), &inner.bytes()),
                    );
                self.verifying = Some((shared, ours, theirs));
                answer
            }
            Some(3) => {
                let (shared, ours, theirs) = self.verifying.take().expect("begun");
                let key = drawn(
                    &shared,
                    b"Pair-Verify-Encrypt-Salt",
                    b"Pair-Verify-Encrypt-Info",
                );
                let inner = asked
                    .get(kind::ENCRYPTED)
                    .and_then(|sealed| opened(&key, labelled(*b"PV-Msg03"), &[], sealed))
                    .and_then(|plain| Items::read(&plain))
                    .expect("it opens");
                let (id, key) = self.paired.clone().expect("paired");
                let known = inner.get(kind::IDENTIFIER) == Some(id.as_slice())
                    && signed(
                        &key,
                        &[&theirs[..], &id, &ours].concat(),
                        inner.get(kind::SIGNATURE).expect("signature"),
                    );
                if !known {
                    return Items::new()
                        .with(kind::STATE, &[4])
                        .with(kind::ERROR, &[Missed::AUTHENTICATION]);
                }
                self.keys = Some(Keys {
                    write: drawn(&shared, self.labels.salt, self.labels.write),
                    read: drawn(&shared, self.labels.salt, self.labels.read),
                });
                Items::new().with(kind::STATE, &[4])
            }
            _ => panic!("no such verify step"),
        }
    }
}

impl Accessory {
    /// HAP's remove-pairing: it forgets the controller named, if it's the
    /// one it holds, and answers done either way, as HAP says.
    fn pairings(&mut self, asked: &Items) -> Items {
        assert_eq!(asked.byte(kind::METHOD), Some(4), "removing");
        let named = asked.get(kind::IDENTIFIER).expect("a name");
        if self.paired.as_ref().is_some_and(|(id, _)| id == named) {
            self.paired = None;
        }
        Items::new().with(kind::STATE, &[2])
    }
}

impl Exchange for Accessory {
    fn post(&mut self, path: &str, body: &[u8]) -> io::Result<Vec<u8>> {
        let asked = Items::read(body).expect("the controller writes TLV8");
        let state = asked.byte(kind::STATE).expect("a state");
        if let Some((at, status, body)) = &self.refusing
            && *at == state
        {
            return Err(io::Error::other(Refusal {
                path: path.to_owned(),
                status: *status,
                body: body.clone(),
            }));
        }
        if let Some((at, code)) = self.erring
            && at == state
        {
            return Ok(Items::new()
                .with(kind::STATE, &[state + 1])
                .with(kind::ERROR, &[code])
                .bytes());
        }
        let answer = match path {
            "/pair-setup" => self.setup(&asked),
            "/pair-verify" => self.verify(&asked),
            "/pairings" => self.pairings(&asked),
            _ => panic!("no such path {path}"),
        };
        Ok(answer.bytes())
    }
}

pub(crate) fn controller() -> Controller {
    Controller::new(&SystemRandom::new()).expect("a controller")
}

#[test]
fn a_controller_is_named_by_a_uuid() {
    let id = controller().id;
    let parts: Vec<usize> = id.split('-').map(str::len).collect();
    assert_eq!(parts, [8, 4, 4, 4, 12], "{id} is laid out as a UUID");
    assert!(
        id.chars().all(|c| c == '-' || c.is_ascii_hexdigit()),
        "{id} is hex digits and dashes"
    );
}

#[test]
fn setup_with_the_right_code_leaves_each_side_holding_the_others_key() {
    let mut accessory = Accessory::new(CODE);
    let controller = controller();
    let paired = setup(&mut accessory, CODE, &controller, &SystemRandom::new()).expect("paired");
    assert_eq!(paired.id, accessory.id, "net keeps the accessory's name");
    assert_eq!(
        paired.key,
        accessory.pair.public_key().as_ref(),
        "net keeps the accessory's key"
    );
    let ours = controller
        .pair()
        .expect("opens")
        .public_key()
        .as_ref()
        .to_vec();
    assert_eq!(
        accessory.paired,
        Some((controller.id.into_bytes(), ours)),
        "the accessory keeps the controller's name and key"
    );
}

#[test]
fn setup_begun_then_finished_with_the_code_pairs_as_setup_does() {
    let mut accessory = Accessory::new("4821");
    let controller = controller();
    let begun = begin(&mut accessory).expect("begun");
    assert_eq!(accessory.paired, None, "nothing is paired before the code");
    let paired = finish(
        &mut accessory,
        &begun,
        "4821",
        &controller,
        &SystemRandom::new(),
    )
    .expect("paired");
    assert_eq!(paired.id, accessory.id, "net keeps the accessory's name");
    assert_eq!(
        accessory.paired.map(|(id, _)| id),
        Some(controller.id.into_bytes()),
        "the accessory keeps the controller, by a four-digit code typed after the first step"
    );
}

#[test]
fn an_accessory_going_on_past_a_wrong_code_is_no_accessory_of_ours() {
    // What net decides itself when the code was wrong: an accessory that
    // answers M4 anyway can't have net's key, so its proof isn't net's.
    let mut accessory = Accessory::new(CODE);
    accessory.forging = Some(Forge::Anyway);
    let missed = setup(
        &mut accessory,
        "123-45-679",
        &controller(),
        &SystemRandom::new(),
    );
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "it's forged: {missed:?}"
    );
    assert_eq!(accessory.paired, None, "net went no further");
}

#[test]
fn an_accessory_already_paired_says_so_at_the_first_step() {
    let mut accessory = Accessory::new(CODE);
    accessory.erring = Some((1, Missed::UNAVAILABLE));
    let missed = setup(&mut accessory, CODE, &controller(), &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Said(Missed::UNAVAILABLE))),
        "a paired accessory is unavailable: {missed:?}"
    );
}

#[test]
fn an_accessory_that_cant_prove_the_code_is_no_accessory_of_ours() {
    let mut accessory = Accessory::new(CODE);
    accessory.forging = Some(Forge::Proof);
    let missed = setup(&mut accessory, CODE, &controller(), &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "it's forged: {missed:?}"
    );
    assert!(
        accessory.paired.is_none(),
        "net went on past a proof it couldn't check"
    );
}

#[test]
fn an_accessory_signing_its_setup_with_another_key_is_refused() {
    let mut accessory = Accessory::new(CODE);
    accessory.forging = Some(Forge::Signature);
    let missed = setup(&mut accessory, CODE, &controller(), &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "an impostor: {missed:?}"
    );
}

/// An accessory paired with `controller`, and what net kept of it.
fn paired(controller: &Controller) -> (Accessory, super::Accessory) {
    let mut accessory = Accessory::new(CODE);
    let kept = setup(&mut accessory, CODE, controller, &SystemRandom::new()).expect("paired");
    (accessory, kept)
}

#[test]
fn verify_leaves_both_sides_with_the_same_keys() {
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    let keys = verify(&mut accessory, &controller, &kept, &SystemRandom::new()).expect("verified");
    assert_eq!(
        Some(keys.clone()),
        accessory.keys,
        "both hold the same two keys"
    );
    assert_ne!(keys.write, keys.read, "each way has its own key");
}

#[test]
fn verify_under_companions_labels_draws_other_keys_both_sides_hold() {
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.labels = &Labels::COMPANION;
    let random = SystemRandom::new();
    let keys = verify_under(
        &mut accessory,
        (&controller, &kept),
        &random,
        &Labels::COMPANION,
    )
    .expect("verified");
    assert_eq!(
        Some(keys.clone()),
        accessory.keys,
        "both hold the same two keys"
    );
    accessory.labels = &Labels::HAP;
    let keys = verify_under(
        &mut accessory,
        (&controller, &kept),
        &random,
        &Labels::COMPANION,
    )
    .expect("verified");
    assert_ne!(
        Some(keys),
        accessory.keys,
        "an accessory drawing HAP's keys holds others than Companion Link's"
    );
}

#[test]
fn an_accessory_signing_with_another_key_is_refused() {
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.forging = Some(Forge::Signature);
    let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "an impostor: {missed:?}"
    );
}

#[test]
fn an_accessory_under_another_name_than_it_paired_with_is_refused() {
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.id = "02:00:00:00:A0:02".to_owned();
    let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "another name: {missed:?}"
    );
}

#[test]
fn an_accessory_that_no_longer_knows_this_machine_refuses_at_m4() {
    // Paired with another controller since, as a reset and a fresh
    // pairing leave it: it refuses net's proof in M4 rather than M2.
    let (mut accessory, kept) = paired(&controller());
    let missed = verify(&mut accessory, &controller(), &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forgotten)),
        "it no longer knows this machine: {missed:?}"
    );
    assert_eq!(accessory.keys, None, "it left no session keys");
}

#[test]
fn a_refusal_before_the_accessory_proves_itself_isnt_a_forgetting() {
    // Anything at its address can answer M1 with HAP's error 2, holding
    // no key at all, so that's said as said and never as forgotten.
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.erring = Some((1, Missed::AUTHENTICATION));
    let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Said(Missed::AUTHENTICATION))),
        "an unproven refusal was taken for a forgetting: {missed:?}"
    );
}

#[test]
fn a_forged_m2_is_forged_whatever_m4_would_say() {
    // An impostor signing as another, then ready to refuse at M4 as one
    // that forgot would: its proof fails first, so M4 is never asked.
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.forging = Some(Forge::Signature);
    accessory.erring = Some((3, Missed::AUTHENTICATION));
    let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "a forger's refusal was taken for a forgetting: {missed:?}"
    );
}

#[test]
fn only_haps_error_2_at_m4_is_a_forgetting() {
    let others = [
        1,
        Missed::BACKOFF,
        Missed::MAX_PEERS,
        Missed::MAX_TRIES,
        Missed::UNAVAILABLE,
        Missed::BUSY,
    ];
    for code in others {
        let controller = controller();
        let (mut accessory, kept) = paired(&controller);
        accessory.erring = Some((3, code));
        let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
        assert!(
            matches!(missed, Err(Missed::Said(said)) if said == code),
            "error {code} at M4 is said otherwise: {missed:?}"
        );
    }
}

#[test]
fn a_wrong_code_is_refused_with_haps_error_2() {
    let mut accessory = Accessory::new(CODE);
    let missed = setup(
        &mut accessory,
        "123-45-679",
        &controller(),
        &SystemRandom::new(),
    );
    assert!(
        matches!(missed, Err(Missed::Said(Missed::AUTHENTICATION))),
        "a wrong code: {missed:?}"
    );
}

#[test]
fn an_accessory_reset_on_its_own_screen_signs_as_another() {
    // A reset draws it a new long-term key, so the key net kept no
    // longer checks its signature, and it reads as forged: the case
    // forget's offer of `forget here` to an unproven answer rests on.
    let (ours, another_homes) = (controller(), controller());
    let (_, kept) = paired(&ours);
    let mut reset = Accessory::new(CODE);
    setup(&mut reset, CODE, &another_homes, &SystemRandom::new()).expect("paired anew");
    let missed = verify(&mut reset, &ours, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "a reset accessory: {missed:?}"
    );
}

#[test]
fn a_verify_refused_in_another_status_reads_as_its_body_says_at_its_step() {
    // Refused at the state its step answers, 2 for M1 and 4 for M3, as
    // an accessory sends it. Only the error is read from a refusal, so
    // no row holds an accessory to its state.
    let error = |state, code| {
        Items::new()
            .with(kind::STATE, &[state])
            .with(kind::ERROR, &[code])
            .bytes()
    };
    let said = |missed: &Missed| format!("{missed:?}");
    let answered = |status| Missed::Answered {
        path: "/pair-verify".to_owned(),
        status,
    };
    for (step, status, body, want) in [
        // Before M2's proof anything at its address can say error 2.
        (
            1,
            470,
            error(2, Missed::AUTHENTICATION),
            Missed::Said(Missed::AUTHENTICATION),
        ),
        // After it, the accessory that proved itself forgot this machine,
        // as in a 200.
        (3, 470, error(4, Missed::AUTHENTICATION), Missed::Forgotten),
        // Its error comes before its status: too many tries in a 503 is
        // too many tries, not a put-off.
        (
            3,
            503,
            error(4, Missed::MAX_TRIES),
            Missed::Said(Missed::MAX_TRIES),
        ),
        (3, 470, Vec::new(), answered(470)),
        (3, 503, Vec::new(), answered(503)),
        // A body that isn't TLV8 leaves the status to say it.
        (3, 470, br#"{"status":-70411}"#.to_vec(), answered(470)),
    ] {
        let controller = controller();
        let (mut accessory, kept) = paired(&controller);
        accessory.refusing = Some((step, status, body));
        let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
        assert_eq!(
            missed.as_ref().map(|_| ()).map_err(said),
            Err(said(&want)),
            "HTTP {status} at step {step} reads otherwise"
        );
    }
}

#[test]
fn an_http_refusal_is_the_accessorys_answer_not_a_lost_one() {
    /// Answers each ask with `status` and `body`.
    struct Refusing(u16, Vec<u8>);
    impl Exchange for Refusing {
        fn post(&mut self, path: &str, _: &[u8]) -> io::Result<Vec<u8>> {
            Err(io::Error::other(Refusal {
                path: path.to_owned(),
                status: self.0,
                body: self.1.clone(),
            }))
        }
    }
    struct Lost;
    impl Exchange for Lost {
        fn post(&mut self, _: &str, _: &[u8]) -> io::Result<Vec<u8>> {
            Err(io::Error::from(io::ErrorKind::ConnectionReset))
        }
    }
    let controller = controller();
    let refused = remove(&mut Refusing(470, Vec::new()), &controller);
    assert!(
        matches!(&refused, Err(Missed::Answered { path, status: 470 }) if path == "/pairings"),
        "an HTTP refusal: {refused:?}"
    );
    // HAP's error in the refusal's body says why, as in a 200's.
    let busy = Items::new()
        .with(kind::STATE, &[2])
        .with(kind::ERROR, &[Missed::BUSY])
        .bytes();
    let put_off = remove(&mut Refusing(400, busy), &controller);
    assert!(
        matches!(put_off, Err(Missed::Said(Missed::BUSY))),
        "a refusal saying HAP's busy: {put_off:?}"
    );
    let lost = remove(&mut Lost, &controller);
    assert!(
        matches!(lost, Err(Missed::Unreached(_))),
        "a connection lost: {lost:?}"
    );
}

#[test]
fn a_verify_answer_that_wont_open_is_refused() {
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.forging = Some(Forge::Nonce);
    let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Forged)),
        "sealed under M3's nonce: {missed:?}"
    );
}

#[test]
fn a_fresh_key_not_32_bytes_is_unlike_hap() {
    let controller = controller();
    let (mut accessory, kept) = paired(&controller);
    accessory.forging = Some(Forge::Short);
    let missed = verify(&mut accessory, &controller, &kept, &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Unlike("it gave no fresh key"))),
        "31 bytes: {missed:?}"
    );
}

#[test]
fn a_removed_pairing_is_forgotten_by_the_accessory() {
    let controller = controller();
    let (mut accessory, _) = paired(&controller);
    remove(&mut accessory, &controller).expect("removed");
    assert_eq!(accessory.paired, None, "it holds no pairing now");
}

#[test]
fn an_answer_of_another_step_is_refused() {
    struct Lagging;
    impl Exchange for Lagging {
        fn post(&mut self, _: &str, _: &[u8]) -> io::Result<Vec<u8>> {
            Ok(Items::new().with(kind::STATE, &[4]).bytes())
        }
    }
    let missed = setup(&mut Lagging, CODE, &controller(), &SystemRandom::new());
    assert!(
        matches!(missed, Err(Missed::Unlike("it answered as another step"))),
        "a step out of turn is unlike HAP: {missed:?}"
    );
}

#[test]
fn hkdf_draws_rfc_5869s_keys() {
    // RFC 5869's first case is SHA-256; this is the same input through
    // SHA-512, its first 32 bytes worked by Python's hmac module.
    let secret = [0x0b; 22];
    let salt: Vec<u8> = (0..=0x0c).collect();
    let info: Vec<u8> = (0xf0..=0xf9).collect();
    assert_eq!(
        crate::television::kept::hex(&drawn(&secret, &salt, &info)),
        "832390086cda71fb47625bb5ceb168e4c8e26a1a16ed34d9fc7fe92c14815793",
        "HKDF-SHA512 of RFC 5869's first inputs"
    );
}

#[test]
fn a_sealed_message_opens_only_under_its_own_nonce() {
    let key = [7; 32];
    let message = seal(&key, labelled(*b"PS-Msg05"), b"hello");
    assert_eq!(message.len(), 5 + 16, "the tag follows");
    assert_eq!(
        opened(&key, labelled(*b"PS-Msg05"), &[], &message),
        Some(b"hello".to_vec()),
        "it opens under its nonce"
    );
    assert_eq!(
        opened(&key, labelled(*b"PS-Msg06"), &[], &message),
        None,
        "another nonce fails"
    );
}
