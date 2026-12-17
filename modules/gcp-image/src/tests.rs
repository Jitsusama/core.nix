use super::*;

const PREFIX: &str = "made-gcp-machine-node-";
const NAME: &str = "made-gcp-machine-node-f3r08fcw8vyk";
const BUCKET: &str = "made-gcp-machine-images";
const SHA256: &str = "09edae3ed146b1a47de84eda6135ef12ee74783d409e7a207c912cb94e14aa35";
const MD5: &str = "1B2M2Y8AsgTpgAmY7PhCfg==";

fn build() -> Build {
    read_build(SHA256, MD5).expect("the build's hashes read")
}

fn object(generation: &str, md5: &str) -> Object {
    Object {
        generation: generation.to_owned(),
        md5: md5.to_owned(),
    }
}

fn object_of_name() -> String {
    object_name(PREFIX, NAME).expect("an image's name names its object")
}

/// A V4 signed URL as gcloud storage sign-url gives one, with `query`
/// after the object.
fn url(query: &str) -> String {
    format!("https://storage.googleapis.com/{BUCKET}/{NAME}.tar.gz?{query}")
}

const SIGNED: &str = "X-Goog-Algorithm=GOOG4-RSA-SHA256&X-Goog-Credential=pi-agents%40p.iam.gserviceaccount.com%2F20261121%2Fauto%2Fstorage%2Fgoog4_request&X-Goog-Date=20261121T191500Z&X-Goog-Expires=900&X-Goog-SignedHeaders=content-md5%3Bhost%3Bx-goog-if-generation-match&X-Goog-Signature=0a1b2c";

#[test]
fn an_image_name_is_the_prefix_and_twelve_of_the_hash() {
    assert_eq!(
        image_name(PREFIX, NAME),
        Ok(NAME),
        "image.nix's name was refused"
    );
    for name in [
        "made-gcp-machine-node-f3r08fcw8vy",
        "made-gcp-machine-node-f3r08fcw8vykk",
        "made-gcp-machine-node-F3R08FCW8VYK",
        "made-other-thing-f3r08fcw8vyk",
        "../made-gcp-machine-node-f3r08fcw8vyk",
    ] {
        assert_eq!(
            image_name(PREFIX, name),
            Err(Refusal::NotAnImageName(name.to_owned())),
            "{name} was taken for an image's name"
        );
    }
    assert_eq!(
        image_name("other-node-", NAME),
        Err(Refusal::NotAnImageName(NAME.to_owned())),
        "a name under another prefix was taken"
    );
    assert_eq!(
        object_of_name(),
        format!("{NAME}.tar.gz"),
        "the object isn't the image's tarball"
    );
}

#[test]
fn the_builds_hashes_are_hashes() {
    assert_eq!(
        read_build(&format!("{SHA256}\n"), &format!("{MD5}\n")),
        Ok(build()),
        "a newline wasn't trimmed"
    );
    assert!(
        read_build(&SHA256[1..], MD5).is_err(),
        "a short sha256 was read"
    );
    assert!(
        read_build(&SHA256.to_uppercase(), MD5).is_err(),
        "an uppercase sha256 was read"
    );
    assert!(
        read_build(SHA256, "1B2M2Y8AsgTpgAmY7PhCfg").is_err(),
        "an md5 without its padding was read"
    );
    assert!(
        read_build(SHA256, "1B2M2Y8AsgTpgAmY7Ph\"fg==").is_err(),
        "an md5 with a quote was read"
    );
    assert!(read_build(SHA256, "").is_err(), "an empty md5 was read");
}

#[test]
fn a_tarball_is_hashed_as_sha256sum_would() {
    assert_eq!(
        sha256_hex(&b""[..]).expect("nothing hashes"),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "the empty input's sha256 is wrong"
    );
}

#[test]
fn a_tarball_that_differs_from_its_build_is_never_sent() {
    assert_eq!(
        check_copy(&build(), SHA256),
        Ok(()),
        "the build's own tarball was refused"
    );
    // Planted: a tarball other than the one the build hashed.
    let other = sha256_hex(&b"another tarball"[..]).expect("it hashes");
    assert_eq!(
        check_copy(&build(), &other),
        Err(Refusal::CopyDiffers {
            built: SHA256.to_owned(),
            copied: other
        }),
        "a tarball that differs from its build was sent"
    );
}

/// The same URL by virtual host, the form gcloud's `storage sign-url`
/// gives.
fn hosted_url(query: &str) -> String {
    format!("https://{BUCKET}.storage.googleapis.com/{NAME}.tar.gz?{query}")
}

#[test]
fn the_narrow_url_is_taken() {
    let given = url(SIGNED);
    assert_eq!(
        check_url(&format!("{given}\n"), BUCKET, &object_of_name()),
        Ok(given.as_str()),
        "the URL signed as asked, by path, was refused"
    );
}

/// The query as gcloud's `storage sign-url` writes it (`sign_url_util.py`):
/// its keys in lower case, the signature first.
const SIGNED_BY_GCLOUD: &str = "x-goog-signature=0a1b2c&x-goog-algorithm=GOOG4-RSA-SHA256&x-goog-credential=pi-agents%40p.iam.gserviceaccount.com%2F20261121%2Fauto%2Fstorage%2Fgoog4_request&x-goog-date=20261121T191500Z&x-goog-expires=900&x-goog-signedheaders=content-md5%3Bhost%3Bx-goog-if-generation-match";

#[test]
fn the_narrow_url_as_gcloud_writes_it_is_taken() {
    let given = hosted_url(SIGNED_BY_GCLOUD);
    assert_eq!(
        check_url(&format!("{given}\n"), BUCKET, &object_of_name()),
        Ok(given.as_str()),
        "the URL gcloud signs, its keys in lower case, was refused"
    );
}

#[test]
fn the_narrow_url_by_virtual_host_is_taken() {
    let given = hosted_url(SIGNED);
    assert_eq!(
        check_url(&format!("{given}\n"), BUCKET, &object_of_name()),
        Ok(given.as_str()),
        "the URL gcloud signs as asked, by virtual host, was refused"
    );
}

#[test]
fn a_url_that_reaches_further_is_refused() {
    let object = object_of_name();
    let refused = |given: &str, why: &'static str| {
        assert_eq!(
            check_url(given, BUCKET, &object),
            Err(Refusal::NotTheUrl(why)),
            "{given} was taken"
        );
    };
    // Planted, one a line: each way a URL could allow more than one PUT of
    // the build's tarball under the image's name.
    refused(
        &format!(
            "https://storage.googleapis.com/{BUCKET}/made-gcp-machine-node-000000000000.tar.gz?{SIGNED}"
        ),
        "points at another object than the image's",
    );
    refused(
        &format!("https://storage.googleapis.com/another-bucket/{NAME}.tar.gz?{SIGNED}"),
        "points at another object than the image's",
    );
    refused(
        &format!("https://another-bucket.storage.googleapis.com/{NAME}.tar.gz?{SIGNED}"),
        "points at another object than the image's",
    );
    refused(
        &format!(
            "https://{BUCKET}.storage.googleapis.com/made-gcp-machine-node-000000000000.tar.gz?{SIGNED}"
        ),
        "points at another object than the image's",
    );
    refused(
        &format!("https://{BUCKET}.storage.googleapis.com/{BUCKET}/{NAME}.tar.gz?{SIGNED}"),
        "points at another object than the image's",
    );
    refused(
        &format!("https://{BUCKET}.storage.googleapis.com.evil.example/{NAME}.tar.gz?{SIGNED}"),
        "points at another object than the image's",
    );
    refused(
        &format!("http://{BUCKET}.storage.googleapis.com/{NAME}.tar.gz?{SIGNED}"),
        "points at another object than the image's",
    );
    refused(
        &hosted_url(&SIGNED.replace("X-Goog-Expires=900", "X-Goog-Expires=901")),
        "lives longer than 15 minutes",
    );
    refused(
        &format!("https://storage.googleapis.com/{BUCKET}/{NAME}.tar.gz"),
        "carries no signature",
    );
    refused(
        &url(&SIGNED.replace("X-Goog-Expires=900", "X-Goog-Expires=901")),
        "lives longer than 15 minutes",
    );
    refused(
        &url(&SIGNED.replace("X-Goog-Expires=900", "X-Goog-Expires=")),
        "lives longer than 15 minutes",
    );
    refused(
        &url(&SIGNED.replace("content-md5%3B", "")),
        "doesn't sign both content-md5 and x-goog-if-generation-match",
    );
    refused(
        &url(&SIGNED.replace("%3Bx-goog-if-generation-match", "")),
        "doesn't sign both content-md5 and x-goog-if-generation-match",
    );
    refused(
        &url(&SIGNED.replace("GOOG4-RSA-SHA256", "GOOG4-HMAC-SHA256")),
        "isn't signed by V4",
    );
    refused(
        &url(&SIGNED.replace("X-Goog-Signature=0a1b2c", "X-Goog-Signature=")),
        "carries no signature",
    );
    refused(
        &format!("{} \"x\"", url(SIGNED)),
        "holds a space, a quote or a backslash",
    );
}

#[test]
fn a_parameter_said_twice_or_in_disguise_is_refused() {
    let object = object_of_name();
    let refused = |given: &str, why: &'static str| {
        assert_eq!(
            check_url(given, BUCKET, &object),
            Err(Refusal::NotTheUrl(why)),
            "{given} was taken"
        );
    };
    // A parameter said twice, in any case: Cloud Storage reads one value,
    // which may not be the one checked.
    refused(
        &hosted_url(&format!("{SIGNED_BY_GCLOUD}&X-Goog-Expires=900")),
        "lives longer than 15 minutes",
    );
    refused(
        &url(&format!("x-goog-expires=604800&{SIGNED}")),
        "lives longer than 15 minutes",
    );
    refused(
        &url(&format!("{SIGNED}&x-goog-algorithm=GOOG4-RSA-SHA256")),
        "isn't signed by V4",
    );
    refused(
        &url(&format!("{SIGNED}&X-Goog-Expires=604800")),
        "lives longer than 15 minutes",
    );
    // A key in disguise, encoded or without a value, which a count of
    // plain names would miss.
    refused(
        &url(&format!("{SIGNED}&X-Goog-Expire%73=604800")),
        "names a parameter in an encoded or bare form",
    );
    refused(
        &url(&format!("{SIGNED}&X-Goog-Expires")),
        "names a parameter in an encoded or bare form",
    );
    refused(
        &url(&format!("{SIGNED}&=604800")),
        "names a parameter in an encoded or bare form",
    );
    // A parameter behind a fragment, which Cloud Storage never gets.
    refused(
        &url(&SIGNED.replace("X-Goog-Expires=900", "X-Goog-Expire=1#&X-Goog-Expires=900")),
        "carries a fragment",
    );
}

#[test]
fn the_unsigned_url_is_the_object_alone() {
    assert_eq!(
        unsigned(&url(SIGNED)),
        format!("https://storage.googleapis.com/{BUCKET}/{NAME}.tar.gz"),
        "the signature wasn't taken off"
    );
}

#[test]
fn curl_is_given_the_put_on_its_stdin() {
    let config = curl_config(&url(SIGNED), MD5, "/nix/store/x-image/nixos.tar.gz");
    for line in [
        "globoff".to_owned(),
        format!("url = \"{}\"", url(SIGNED)),
        "upload-file = \"/nix/store/x-image/nixos.tar.gz\"".to_owned(),
        format!("header = \"Content-MD5: {MD5}\""),
        "header = \"x-goog-if-generation-match: 0\"".to_owned(),
        "write-out = \"%{http_code}\\n\"".to_owned(),
    ] {
        assert!(
            config.lines().any(|said| said == line),
            "curl's config lacks {line}:\n{config}"
        );
    }
}

#[test]
fn each_put_must_be_answered_as_it_must() {
    for (put, status) in [
        (Put::Unsigned, 403),
        (Put::Unsigned, 401),
        (Put::OtherBody, 400),
        (Put::Tarball, 200),
        (Put::Again, 412),
    ] {
        assert_eq!(
            check_answer(put, status),
            Ok(status),
            "{put} answered {status} was refused"
        );
    }
    // Planted: each refusal landing, and the landing refused.
    for (put, status) in [
        (Put::Unsigned, 200),
        (Put::OtherBody, 200),
        (Put::Again, 200),
        (Put::Tarball, 412),
        (Put::Tarball, 403),
    ] {
        assert_eq!(
            check_answer(put, status),
            Err(Refusal::Answered { put, status }),
            "{put} answered {status} was taken"
        );
    }
    assert_eq!(read_status("412\n"), Ok(412), "curl's status wasn't read");
    assert!(read_status("").is_err(), "no status was read as one");
}

#[test]
fn no_image_is_made_from_a_swapped_object() {
    assert_eq!(
        check_object(&build(), &object("1", MD5)),
        Ok(()),
        "the build's own object was refused"
    );
    // Planted: the object under the image's name swapped for another.
    assert_eq!(
        check_object(&build(), &object("2", "XrY7u+Ae7tCTyyK7j1rNww==")),
        Err(Refusal::ObjectDiffers {
            built: MD5.to_owned(),
            object: "XrY7u+Ae7tCTyyK7j1rNww==".to_owned()
        }),
        "an image was made from an object other than the build's"
    );
}

#[test]
fn an_object_that_moves_while_the_image_is_made_loses_the_image() {
    assert_eq!(
        check_unmoved(&object("7", MD5), &object("7", MD5)),
        Ok(()),
        "an unmoved object was refused"
    );
    // Planted: the object replaced while the image was being made.
    assert!(
        matches!(
            check_unmoved(&object("7", MD5), &object("8", MD5)),
            Err(Refusal::ObjectMoved { .. })
        ),
        "an object that moved kept its image"
    );
}

#[test]
fn gclouds_answers_are_read() {
    let described = r#"{"name": "x.tar.gz", "generation": "1795269833123456", "md5_hash": "1B2M2Y8AsgTpgAmY7PhCfg=="}"#;
    assert_eq!(
        parse_object(described),
        Ok(object("1795269833123456", MD5)),
        "an object wasn't read"
    );
    assert!(
        parse_object(r#"{"generation": "1"}"#).is_err(),
        "an object with no md5 was read"
    );
    assert_eq!(
        parse_image_id(
            r#"[{"id": "4485624313914713517", "name": "made-gcp-machine-node-f3r08fcw8vyk"}]"#
        ),
        Ok("4485624313914713517".to_owned()),
        "a made image's id wasn't read"
    );
    assert!(
        parse_image_id("[]").is_err(),
        "an answer with no image gave an id"
    );
}

#[test]
fn an_image_must_declare_every_feature() {
    let all = r#"[{"id": "1", "guestOsFeatures": [{"type": "GVNIC"}, {"type": "UEFI_COMPATIBLE"}, {"type": "VIRTIO_SCSI_MULTIQUEUE"}, {"type": "IDPF"}]}]"#;
    assert_eq!(
        check_features(all),
        Ok(()),
        "an image with every feature was refused"
    );
    let no_uefi = r#"[{"id": "1", "guestOsFeatures": [{"type": "VIRTIO_SCSI_MULTIQUEUE"}, {"type": "GVNIC"}]}]"#;
    assert_eq!(
        check_features(no_uefi),
        Err(Refusal::FeaturesDiffer {
            declared: vec!["VIRTIO_SCSI_MULTIQUEUE".to_owned(), "GVNIC".to_owned()]
        }),
        "an image that doesn't boot by UEFI was kept"
    );
    let no_idpf = r#"[{"id": "1", "guestOsFeatures": [{"type": "GVNIC"}, {"type": "UEFI_COMPATIBLE"}, {"type": "VIRTIO_SCSI_MULTIQUEUE"}]}]"#;
    assert!(
        check_features(no_idpf).is_err(),
        "an image that a bare-metal C3 can't boot was kept"
    );
    assert!(
        check_features(r#"[{"id": "1"}]"#).is_err(),
        "an image declaring nothing was kept"
    );
    assert_eq!(
        guest_os_features_flag(),
        "--guest-os-features=VIRTIO_SCSI_MULTIQUEUE,GVNIC,UEFI_COMPATIBLE,IDPF"
    );
}

const LANDED: &str = "0123456789abcdef0123456789abcdef01234567";
const MAIN: &str = "89abcdef0123456789abcdef0123456789abcdef";

#[test]
fn what_landed_is_named_by_its_whole_commit() {
    assert_eq!(whole_commit(LANDED), Ok(LANDED));
    let longer = format!("{LANDED}0");
    for text in [
        &LANDED[..12],
        "0123456789ABCDEF0123456789ABCDEF01234567",
        "0123456789abcdef0123456789abcdef0123456g",
        longer.as_str(),
        "",
    ] {
        assert_eq!(
            whole_commit(text),
            Err(Refusal::NotACommit(text.to_owned())),
            "{text:?} was taken for a whole commit"
        );
    }
}

#[test]
fn main_is_read_from_its_one_line_alone() {
    let line = format!("{MAIN}\trefs/heads/main\n");
    assert_eq!(parse_main(&line), Ok(MAIN));
    for tail in ["x/refs/heads/main", "refs/heads/x/refs/heads/main"] {
        let answer = format!("{LANDED}\t{tail}\n{line}{LANDED}\t{tail}\n");
        assert_eq!(
            parse_main(&answer),
            Ok(MAIN),
            "{tail} beside main was read as main or stopped it"
        );
    }
    for answer in [
        String::new(),
        format!("{MAIN}\trefs/heads/other\n"),
        format!("{MAIN} refs/heads/main\n"),
        format!("{}\trefs/heads/main\n", &MAIN[..12]),
        format!("{line}{LANDED}\trefs/heads/main\n"),
    ] {
        assert_eq!(
            parse_main(&answer),
            Err(Refusal::NoMain(answer.clone())),
            "{answer:?} was read as main"
        );
    }
}

#[test]
fn only_a_commit_the_walk_names_is_on_mains_line() {
    let walked = format!("{MAIN}\n{LANDED}\n");
    assert_eq!(check_on_main(LANDED, MAIN, &walked), Ok(()));
    let off = Err(Refusal::OffMain {
        commit: LANDED.to_owned(),
        main: MAIN.to_owned(),
    });
    assert_eq!(check_on_main(LANDED, MAIN, &format!("{MAIN}\n")), off);
    assert_eq!(check_on_main(LANDED, MAIN, ""), off);
    // A line holding the commit within more is no line naming it.
    assert_eq!(
        check_on_main(LANDED, MAIN, &format!("{MAIN}\n{LANDED}0\n")),
        off
    );
}

#[test]
fn a_prefix_is_one_an_images_name_can_start_with() {
    for prefix in [PREFIX, "a-", "node9-"] {
        assert_eq!(image_prefix(prefix), Ok(prefix), "{prefix} was refused");
    }
    let long = format!("{}-", "a".repeat(51));
    for prefix in [
        "",
        "-",
        "made-gcp-machine-node",
        "Made-node-",
        "9node-",
        "made_node-",
        "../node-",
        long.as_str(),
    ] {
        assert_eq!(
            image_prefix(prefix),
            Err(Refusal::NotAPrefix(prefix.to_owned())),
            "{prefix:?} was taken for a prefix"
        );
    }
}

#[test]
fn the_landed_commits_field_is_none_of_the_logs_own() {
    for field in ["landed", "commit", "from_main", "built-from"] {
        assert_eq!(landed_field(field), Ok(field), "{field} was refused");
    }
    let long = "a".repeat(33);
    for field in [
        "",
        "id",
        "image",
        "refused",
        "at",
        "Landed",
        "9th",
        "a b",
        "a.b",
        long.as_str(),
    ] {
        assert_eq!(
            landed_field(field),
            Err(Refusal::NotAField(field.to_owned())),
            "{field:?} was taken for the landed commit's field"
        );
    }
}
