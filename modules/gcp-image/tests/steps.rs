//! gcp-image's steps as the house and the lender run them, in a folder
//! of each test's own, with stand-ins for gcloud, git and curl answering
//! as the project and the checkout's origin would (tests/stand-ins/). Long because all
//! but one of its tests run the one program through the same stand-ins
//! and the same Run, kept beside them here rather than in a module shared
//! by parts.

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

const PREFIX: &str = "made-gcp-machine-node-";
const NAME: &str = "made-gcp-machine-node-0123456789ab";
const BUCKET: &str = "images";
const OBJECT: &str = "gs://images/made-gcp-machine-node-0123456789ab.tar.gz";
const SIGNATURE: &str = "5e3c7e7";
// The sha256 and md5 of an empty tarball.
const SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const MD5: &str = "1B2M2Y8AsgTpgAmY7PhCfg==";
const OTHER_MD5: &str = "AAAAAAAAAAAAAAAAAAAAAA==";
// The commit the image was built from, and main as the origin gives it.
const LANDED: &str = "1111111111111111111111111111111111111111";
const MAIN: &str = "2222222222222222222222222222222222222222";
// The shell the stand-ins run in, which Nix's build sandbox gives too.
const SH: &str = "/bin/sh";

/// The signed URL gcloud's stand-in gives, by virtual host, its keys in
/// lower case and the signature first, as gcloud's `storage sign-url`
/// writes it (`sign_url_util.py`).
fn signed() -> String {
    format!(
        "https://{BUCKET}.storage.googleapis.com/{NAME}.tar.gz?x-goog-signature={SIGNATURE}&x-goog-algorithm=GOOG4-RSA-SHA256&x-goog-expires=900&x-goog-signedheaders=content-md5%3Bhost%3Bx-goog-if-generation-match"
    )
}

/// An object as `gcloud storage objects describe --format=json` gives it.
fn object(generation: &str, md5: &str) -> String {
    format!(r#"{{"name": "{NAME}.tar.gz", "generation": "{generation}", "md5_hash": "{md5}"}}"#)
}

/// A run's folder: the stand-ins, their answers, what they were asked,
/// the build's hashes and its image.
struct Run(PathBuf);

impl Run {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!(
            "gcp-image-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a run's folder can be made");
        let run = Self(folder);
        run.stand_in("gcloud", "answer.sh");
        run.stand_in("curl", "curl.sh");
        run.stand_in("git", "answer.sh");
        run.hashes(SHA256, MD5);
        run.answer("compute-images-list", "[]");
        // Main, two commits past the commit the image was built from.
        run.answer(
            "ls-remote-origin-refs_heads_main",
            &format!("{MAIN}\trefs/heads/main\n"),
        );
        run.answer(
            &format!("rev-list---first-parent-{MAIN}"),
            &format!("{MAIN}\n{LANDED}\n"),
        );
        let image = run.0.join("image");
        fs::create_dir_all(&image).expect("an image's output can be made");
        fs::write(image.join("nixos-image.tar.gz"), "").expect("a tarball");
        run
    }

    fn stand_in(&self, name: &str, script: &str) {
        let body = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/stand-ins")
                .join(script),
        )
        .expect("the stand-in can be read");
        let stand_in = self.0.join(name);
        fs::write(&stand_in, format!("#!{SH}\n{body}")).expect("the stand-in can be written");
        fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("runnable");
    }

    fn hashes(&self, sha256: &str, md5: &str) {
        let hashes = self.0.join("hashes");
        fs::create_dir_all(&hashes).expect("the hashes' output can be made");
        fs::write(hashes.join("sha256"), format!("{sha256}\n")).expect("a sha256");
        fs::write(hashes.join("md5"), format!("{md5}\n")).expect("an md5");
    }

    /// A stand-in's answer to `step`, each time it's asked.
    fn answer(&self, step: &str, answer: &str) {
        fs::write(self.0.join(step), answer).expect("an answer can be written");
    }

    /// Its answer the `time`th time it's asked `step`.
    fn answer_at(&self, step: &str, time: u32, answer: &str) {
        self.answer(&format!("{step}.{time}"), answer);
    }

    /// What gcloud was asked, a line each.
    fn asked(&self) -> String {
        fs::read_to_string(self.0.join("asked")).unwrap_or_default()
    }

    /// The configs curl was given, one per PUT.
    fn puts(&self) -> Vec<String> {
        (1..)
            .map_while(|time| fs::read_to_string(self.0.join(format!("put.{time}"))).ok())
            .collect()
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }

    fn run(&self, arguments: &[&str], stdin: &str) -> Output {
        self.running(arguments, stdin, None)
    }

    /// A run with one of its settings another value, or unset.
    fn run_with(&self, arguments: &[&str], variable: &str, value: Option<&str>) -> Output {
        self.running(arguments, "", Some((variable, value)))
    }

    fn running(
        &self,
        arguments: &[&str],
        stdin: &str,
        setting: Option<(&str, Option<&str>)>,
    ) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gcp-image"));
        command
            .args(arguments)
            .env("GCP_IMAGE_GCLOUD", self.0.join("gcloud"))
            .env("GCP_IMAGE_CURL", self.0.join("curl"))
            .env("GCP_IMAGE_GIT", self.0.join("git"))
            .env("GCP_IMAGE_PREFIX", PREFIX)
            .env("GCP_IMAGE_LANDED_AS", "landed")
            .env("STAND_IN", &self.0);
        match setting {
            Some((variable, Some(value))) => command.env(variable, value),
            Some((variable, None)) => command.env_remove(variable),
            None => &mut command,
        };
        let mut running = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("gcp-image runs");
        running
            .stdin
            .take()
            .expect("its stdin")
            .write_all(stdin.as_bytes())
            .expect("its stdin takes the URL");
        running.wait_with_output().expect("gcp-image finishes")
    }

    fn sign(&self) -> Output {
        let hashes = self.path("hashes");
        self.run(
            &[
                "sign",
                "--hashes",
                &hashes,
                "--bucket",
                BUCKET,
                "--account",
                "pi-agents@p.iam.gserviceaccount.com",
                NAME,
            ],
            "",
        )
    }

    fn send(&self, url: &str) -> Output {
        let (hashes, image) = (self.path("hashes"), self.path("image"));
        self.run(
            &[
                "send", "--hashes", &hashes, "--bucket", BUCKET, "--image", &image, NAME,
            ],
            url,
        )
    }

    fn make(&self) -> Output {
        self.make_of(&["--landed", LANDED])
    }

    /// A make given these words for what landed, in place of the landed
    /// commit itself.
    fn make_of(&self, landed: &[&str]) -> Output {
        self.making(landed, None)
    }

    /// A make built with its log's field another value, or none.
    fn make_built_with(&self, field: Option<&str>) -> Output {
        self.making(&["--landed", LANDED], Some(("GCP_IMAGE_LANDED_AS", field)))
    }

    fn making(&self, landed: &[&str], setting: Option<(&str, Option<&str>)>) -> Output {
        let (hashes, log, checkout) = (self.path("hashes"), self.path("log"), self.path(""));
        let mut arguments = vec![
            "make",
            "--hashes",
            &hashes,
            "--bucket",
            BUCKET,
            "--project",
            "experiments",
            "--family",
            "made-gcp-machine-node",
            "--labels",
            "owner=somebody",
            "--log",
            &log,
            "--checkout",
            &checkout,
        ];
        arguments.extend_from_slice(landed);
        arguments.push(NAME);
        self.running(&arguments, "", setting)
    }

    /// The make log, a JSON line each.
    fn log(&self) -> Vec<serde_json::Value> {
        fs::read_to_string(self.0.join("log"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).expect("each line is JSON"))
            .collect()
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn the_house_signs_one_put_of_the_builds_md5_and_prints_the_url_alone() {
    let run = Run::new();
    run.answer(
        "storage-sign-url-gs:__images_made-gcp-machine-node-0123456789ab.tar.gz",
        &format!("{}\n", signed()),
    );
    let signing = run.sign();
    assert!(signing.status.success(), "{signing:?}");
    assert_eq!(
        String::from_utf8_lossy(&signing.stdout),
        format!("{}\n", signed())
    );
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "storage sign-url {OBJECT} --http-verb=PUT --duration 900s --headers content-md5={MD5},x-goog-if-generation-match=0 --impersonate-service-account=pi-agents@p.iam.gserviceaccount.com"
        )),
        "{asked}"
    );
}

#[test]
fn a_url_signed_too_wide_is_never_printed() {
    let run = Run::new();
    // Planted: gcloud signing without the generation condition.
    let wide = signed().replace("%3Bx-goog-if-generation-match", "");
    run.answer(
        "storage-sign-url-gs:__images_made-gcp-machine-node-0123456789ab.tar.gz",
        &wide,
    );
    let signing = run.sign();
    assert_eq!(signing.status.code(), Some(1), "{signing:?}");
    assert!(
        !said(&signing).contains(SIGNATURE),
        "the URL was printed: {}",
        said(&signing)
    );
}

#[test]
fn the_lender_shows_three_refusals_around_the_one_put_that_lands() {
    let run = Run::new();
    for (time, status) in [(1, "403"), (2, "400"), (3, "200"), (4, "412")] {
        run.answer_at("status", time, status);
    }
    let sent = run.send(&signed());
    assert!(sent.status.success(), "{sent:?}");
    let puts = run.puts();
    assert_eq!(puts.len(), 4, "{puts:?}");
    let unsigned = format!("url = \"https://{BUCKET}.storage.googleapis.com/{NAME}.tar.gz\"");
    assert!(
        puts[0].lines().any(|line| line == unsigned),
        "the first PUT signed: {}",
        puts[0]
    );
    for put in &puts[1..] {
        assert!(
            put.contains(&format!("url = \"{}\"", signed())),
            "a PUT went unsigned: {put}"
        );
    }
    let tarball = format!("upload-file = \"{}/nixos-image.tar.gz\"", run.path("image"));
    assert!(
        !puts[1].contains(&tarball),
        "another body was the tarball: {}",
        puts[1]
    );
    assert!(
        puts[2].contains(&tarball) && puts[3].contains(&tarball),
        "{puts:?}"
    );
    for put in &puts {
        assert!(
            put.contains(&format!("header = \"Content-MD5: {MD5}\"")),
            "{put}"
        );
    }
    let shown = said(&sent);
    assert!(!shown.contains(SIGNATURE), "the URL was printed: {shown}");
    assert!(
        shown.contains("the URL a second time answered 412"),
        "{shown}"
    );
}

#[test]
fn a_curl_that_fails_ends_the_send_as_a_program_that_failed() {
    let run = Run::new();
    // Planted: curl with no way to the bucket, which prints the status
    // of no answer and ends as a failure of its own.
    run.answer_at("status", 1, "000");
    fs::write(run.0.join("put.1.fails"), "").expect("the failure is planted");
    let sent = run.send(&signed());
    assert_eq!(sent.status.code(), Some(69), "{sent:?}");
    let shown = said(&sent);
    assert!(shown.contains("curl failed"), "{shown}");
    assert!(!shown.contains(SIGNATURE), "the URL was printed: {shown}");
    assert_eq!(run.puts().len(), 1, "a PUT went after curl failed");
}

#[test]
fn a_refusal_that_lands_stops_the_send() {
    let run = Run::new();
    run.answer_at("status", 1, "403");
    // Planted: Google taking a body whose md5 isn't the signed one.
    run.answer_at("status", 2, "200");
    let sent = run.send(&signed());
    assert_eq!(sent.status.code(), Some(1), "{sent:?}");
    assert_eq!(
        run.puts().len(),
        2,
        "the tarball went after a refusal landed"
    );
}

#[test]
fn a_tarball_unlike_its_build_is_never_sent() {
    let run = Run::new();
    run.hashes(&"0".repeat(64), MD5);
    let sent = run.send(&signed());
    assert_eq!(sent.status.code(), Some(1), "{sent:?}");
    assert!(run.puts().is_empty(), "a PUT went");
}

#[test]
fn a_url_for_another_object_is_never_used() {
    let run = Run::new();
    let other = signed().replace("0123456789ab", "ba9876543210");
    let sent = run.send(&other);
    assert_eq!(sent.status.code(), Some(1), "{sent:?}");
    assert!(run.puts().is_empty(), "a PUT went");
    assert!(
        !said(&sent).contains(SIGNATURE),
        "the URL was printed: {}",
        said(&sent)
    );
}

/// Whether gcloud's `compute images create` line declares the guest
/// features every offered machine needs: gVNIC, which a C3 refuses to boot
/// without, multiqueue SCSI, as Google's own images have, UEFI, without
/// which a VM can have no vTPM or integrity monitoring, and IDPF, which a
/// bare-metal C3 refuses to boot without.
fn declares_its_features(asked: &str) -> bool {
    asked
        .lines()
        .filter(|line| line.starts_with("compute images create "))
        .any(|line| {
            line.split(' ')
                .filter_map(|word| word.strip_prefix("--guest-os-features="))
                .any(|features| {
                    let named: Vec<&str> = features.split(',').collect();
                    ["GVNIC", "VIRTIO_SCSI_MULTIQUEUE", "UEFI_COMPATIBLE", "IDPF"]
                        .iter()
                        .all(|feature| named.contains(feature))
                })
        })
}

#[test]
fn the_features_check_catches_an_image_without_them() {
    // Planted: create lines as gcloud would be asked them with the features
    // missing, or with one left out, or named on another step.
    let create =
        format!("compute images create {NAME} --project experiments --source-uri {OBJECT}");
    assert!(!declares_its_features(&create), "no features passed");
    assert!(
        !declares_its_features(&format!("{create} --guest-os-features=GVNIC")),
        "gVNIC alone passed"
    );
    assert!(
        !declares_its_features(&format!(
            "{create} --guest-os-features=VIRTIO_SCSI_MULTIQUEUE,GVNIC"
        )),
        "an image without UEFI passed"
    );
    assert!(
        !declares_its_features(&format!(
            "{create} --guest-os-features=VIRTIO_SCSI_MULTIQUEUE,GVNIC,UEFI_COMPATIBLE"
        )),
        "an image a bare-metal C3 can't boot passed"
    );
    assert!(
        !declares_its_features(&format!(
            "{create}\nstorage rm {OBJECT} --guest-os-features=VIRTIO_SCSI_MULTIQUEUE,GVNIC,UEFI_COMPATIBLE,IDPF"
        )),
        "features on another step passed"
    );
    assert!(
        declares_its_features(&format!(
            "{create} --guest-os-features=VIRTIO_SCSI_MULTIQUEUE,GVNIC,UEFI_COMPATIBLE,IDPF"
        )),
        "the right line was refused"
    );
}

#[test]
fn an_image_is_made_from_the_builds_object_and_the_object_deleted() {
    let run = Run::new();
    run.answer("storage-objects-list", &format!("[{}]", object("7", MD5)));
    run.answer("storage-objects-describe", &object("7", MD5));
    run.answer("compute-images-create", &made_image(FEATURES));
    let made = run.make();
    assert!(made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "compute images create {NAME} --project experiments --source-uri {OBJECT}"
        )),
        "{asked}"
    );
    assert!(
        declares_its_features(&asked),
        "the image must declare gVNIC, or no C3 boots it, and UEFI, or no VM gets a vTPM: {asked}"
    );
    // Every image of the name in the project is looked for, a deprecated
    // one too, before the create.
    assert!(
        asked.contains(&format!(
            "compute images list --project experiments --no-standard-images --show-deprecated --filter name={NAME} --format=json\ncompute images create "
        )),
        "the images weren't listed as they must be, just before the create: {asked}"
    );
    assert!(asked.contains(&format!("storage rm {OBJECT}")), "{asked}");
    let log = run.log();
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["id"], "4242", "{log:?}");
    assert_eq!(log[0]["sha256"], SHA256, "{log:?}");
    assert_eq!(log[0]["generation"], "7", "{log:?}");
    assert_eq!(log[0]["landed"], LANDED, "{log:?}");
    // The line is the one kept beside these tests, but for when it was
    // written and the tarball's sha256, held above: the provider's check
    // reads that file as the log a make wrote, so what a make writes
    // can't change under the provider.
    let mut kept: serde_json::Value =
        serde_json::from_str(include_str!("a-make-logged.json")).expect("the kept line is JSON");
    assert!(log[0]["at"].is_u64(), "{log:?}");
    kept["at"] = log[0]["at"].clone();
    kept["sha256"] = SHA256.into();
    assert_eq!(log[0], kept, "a make's line is no longer the one kept");
    // Main is read from the origin, and the commit walked on its line, before
    // the bucket is.
    assert!(
        asked.starts_with(&format!(
            "ls-remote origin refs/heads/main\nrev-list --first-parent {MAIN} --not {LANDED}^@\nstorage objects list "
        )),
        "the commit wasn't held to main's line first: {asked}"
    );
}

#[test]
fn no_image_is_made_from_an_object_other_than_the_builds() {
    let run = Run::new();
    run.answer(
        "storage-objects-list",
        &format!("[{}]", object("7", OTHER_MD5)),
    );
    run.answer("storage-objects-describe", &object("7", OTHER_MD5));
    let made = run.make();
    assert_eq!(made.status.code(), Some(1), "{made:?}");
    assert!(
        !run.asked().contains("compute images create"),
        "{}",
        run.asked()
    );
    let log = run.log();
    assert!(
        log[0]["id"].is_null() && log[0]["refused"].is_string(),
        "{log:?}"
    );
}

#[test]
fn an_image_whose_object_moved_while_it_was_made_is_deleted() {
    let run = Run::new();
    run.answer("storage-objects-list", &format!("[{}]", object("7", MD5)));
    run.answer_at("storage-objects-describe", 1, &object("7", MD5));
    run.answer_at("storage-objects-describe", 2, &object("8", MD5));
    run.answer("compute-images-create", &made_image(FEATURES));
    let made = run.make();
    assert_eq!(made.status.code(), Some(1), "{made:?}");
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "compute images delete {NAME} --project experiments"
        )),
        "{asked}"
    );
    assert!(!asked.contains("storage rm"), "{asked}");
}

/// A run whose object is the build's, and whose image is made.
fn made_from_the_builds_object() -> Run {
    let run = Run::new();
    run.answer("storage-objects-list", &format!("[{}]", object("7", MD5)));
    run.answer("storage-objects-describe", &object("7", MD5));
    run.answer("compute-images-create", &made_image(FEATURES));
    run
}

/// Every guest feature a node image must declare, as gcloud lists them.
const FEATURES: &str = r#"[{"type": "VIRTIO_SCSI_MULTIQUEUE"}, {"type": "GVNIC"}, {"type": "UEFI_COMPATIBLE"}, {"type": "IDPF"}]"#;

/// gcloud's answer to `compute images create --format=json` for an image
/// that declares `features`.
fn made_image(features: &str) -> String {
    format!(r#"[{{"name": "{NAME}", "id": "4242", "guestOsFeatures": {features}}}]"#)
}

#[test]
fn an_image_made_without_its_features_is_deleted() {
    let run = made_from_the_builds_object();
    run.answer(
        "compute-images-create",
        &made_image(r#"[{"type": "VIRTIO_SCSI_MULTIQUEUE"}, {"type": "GVNIC"}]"#),
    );
    let made = run.make();
    assert_eq!(made.status.code(), Some(1), "{made:?}");
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "compute images delete {NAME} --project experiments"
        )),
        "an image that doesn't say it boots by UEFI was kept, so no Shielded VM boots it: {asked}"
    );
    assert!(!asked.contains("storage rm"), "{asked}");
    assert!(
        said(&made).contains("UEFI_COMPATIBLE"),
        "the refusal didn't name what the image lacks: {}",
        said(&made)
    );
    assert!(run.log()[0]["id"].is_null(), "{:?}", run.log());
}

#[test]
fn an_image_whose_object_cant_be_read_again_is_deleted() {
    let run = made_from_the_builds_object();
    fs::write(run.0.join("storage-objects-describe.2.fails"), "")
        .expect("a failure can be planted");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "compute images delete {NAME} --project experiments"
        )),
        "an image whose object wasn't shown unmoved was kept: {asked}"
    );
    assert!(!asked.contains("storage rm"), "{asked}");
    assert!(run.log()[0]["id"].is_null(), "{:?}", run.log());
}

#[test]
fn an_image_that_cant_be_deleted_is_named_as_left() {
    let run = made_from_the_builds_object();
    run.answer_at("storage-objects-describe", 2, &object("8", MD5));
    fs::write(run.0.join("compute-images-delete.1.fails"), "").expect("a failure can be planted");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let shown = said(&made);
    assert!(
        shown.contains("moved") && shown.contains(&format!("image {NAME} couldn't be deleted")),
        "the refusal or the image left was not said: {shown}"
    );
}

#[test]
fn an_image_gcloud_says_it_failed_to_make_is_deleted() {
    let run = made_from_the_builds_object();
    fs::write(run.0.join("compute-images-create.1.fails"), "").expect("a failure can be planted");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "compute images delete {NAME} --project experiments"
        )),
        "an image Compute Engine may have made was left unchecked: {asked}"
    );
    assert!(!asked.contains("storage rm"), "{asked}");
    assert!(run.log()[0]["id"].is_null(), "{:?}", run.log());
}

#[test]
fn an_image_that_cant_be_made_or_deleted_is_left_to_delete_by_hand() {
    let run = made_from_the_builds_object();
    fs::write(run.0.join("compute-images-create.1.fails"), "").expect("a failure can be planted");
    fs::write(run.0.join("compute-images-delete.1.fails"), "").expect("a failure can be planted");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let shown = said(&made);
    assert!(
        shown.contains(&format!("image {NAME} couldn't be deleted"))
            && shown.contains("must be deleted by hand"),
        "an image left standing unchecked was not named: {shown}"
    );
}

#[test]
fn an_image_that_stands_is_never_replaced_or_deleted() {
    let run = made_from_the_builds_object();
    run.answer(
        "compute-images-list",
        &format!(r#"[{{"name": "{NAME}", "id": "4141"}}]"#),
    );
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        !asked.contains("compute images create") && !asked.contains("compute images delete"),
        "an image standing under the name was touched: {asked}"
    );
    assert!(!asked.contains("storage rm"), "{asked}");
    let log = run.log();
    assert!(
        log[0]["id"].is_null()
            && log[0]["refused"]
                .as_str()
                .is_some_and(|refused| refused.contains("already stands")),
        "{log:?}"
    );
}

#[test]
fn an_image_of_another_name_doesnt_stand_in_the_way() {
    let run = made_from_the_builds_object();
    run.answer(
        "compute-images-list",
        &format!(r#"[{{"name": "{NAME}-older", "id": "4141"}}]"#),
    );
    let made = run.make();
    assert!(made.status.success(), "{made:?}");
    assert_eq!(run.log()[0]["id"], "4242", "{:?}", run.log());
}

#[test]
fn images_whose_list_cant_be_read_make_no_image() {
    let run = made_from_the_builds_object();
    run.answer("compute-images-list", "not a list");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        !asked.contains("compute images create") && !asked.contains("compute images delete"),
        "an image was asked for from a list never read: {asked}"
    );
}

#[test]
fn images_that_cant_be_listed_make_no_image() {
    let run = made_from_the_builds_object();
    fs::write(run.0.join("compute-images-list.1.fails"), "").expect("a failure can be planted");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        !asked.contains("compute images create") && !asked.contains("compute images delete"),
        "an image was asked for without the images listed: {asked}"
    );
}

#[test]
fn an_image_whose_id_cant_be_read_is_deleted() {
    let run = made_from_the_builds_object();
    run.answer("compute-images-create", "not an image");
    let made = run.make();
    assert!(!made.status.success(), "{made:?}");
    let asked = run.asked();
    assert!(
        asked.contains(&format!(
            "compute images delete {NAME} --project experiments"
        )),
        "an image whose answer wasn't read was kept: {asked}"
    );
    assert!(!asked.contains("storage rm"), "{asked}");
}

#[test]
fn an_object_that_cant_be_read_makes_no_image() {
    let run = made_from_the_builds_object();
    fs::write(run.0.join("storage-objects-list.1.fails"), "").expect("a failure can be planted");
    let made = run.make();
    assert_eq!(made.status.code(), Some(69), "{made:?}");
    assert!(
        !run.asked().contains("compute images create"),
        "an image was made from an object never read: {}",
        run.asked()
    );
    let shown = said(&made);
    assert!(shown.contains("couldn't be read"), "{shown}");
    assert!(run.log()[0]["id"].is_null(), "{:?}", run.log());
}

#[test]
fn an_object_left_after_a_sound_image_keeps_the_image() {
    let run = made_from_the_builds_object();
    let rm = format!("storage-rm-{}.1.fails", OBJECT.replace('/', "_"));
    fs::write(run.0.join(rm), "").expect("a failure can be planted");
    let made = run.make();
    let asked = run.asked();
    assert!(!asked.contains("compute images delete"), "{asked}");
    assert!(made.status.success(), "{made:?}");
    assert_eq!(run.log()[0]["id"], "4242", "{:?}", run.log());
    let shown = said(&made);
    assert!(
        shown.contains(&format!("{OBJECT} is left in the bucket")),
        "the object left was not said: {shown}"
    );
}

/// The make refused, with nothing of the bucket or the images asked, and
/// its refusal logged with the landed commit and no id.
fn refused_before_the_bucket(run: &Run, made: &Output, says: &str) {
    let asked = run.asked();
    assert!(
        !asked.contains("storage ") && !asked.contains("compute "),
        "the bucket or the images were asked of for a commit not shown landed: {asked}"
    );
    let shown = said(made);
    assert!(shown.contains(says), "{shown}");
    let log = run.log();
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0]["id"].is_null(), "{log:?}");
    assert_eq!(log[0]["landed"], LANDED, "{log:?}");
    assert!(
        log[0]["refused"]
            .as_str()
            .is_some_and(|refused| refused.contains(says)),
        "{log:?}"
    );
}

#[test]
fn a_commit_off_mains_first_parent_line_makes_no_image() {
    let run = made_from_the_builds_object();
    // A commit main holds by a merge's second parent alone, as a head
    // that hasn't landed is never on the line.
    run.answer(
        &format!("rev-list---first-parent-{MAIN}"),
        &format!("{MAIN}\n3333333333333333333333333333333333333333\n"),
    );
    let made = run.make();
    assert_eq!(made.status.code(), Some(1), "{made:?}");
    refused_before_the_bucket(&run, &made, "isn't on the first-parent line of main");
}

#[test]
fn a_main_the_origin_doesnt_name_makes_no_image() {
    let run = made_from_the_builds_object();
    run.answer(
        "ls-remote-origin-refs_heads_main",
        &format!("{MAIN}\trefs/heads/other\n"),
    );
    let made = run.make();
    assert_eq!(made.status.code(), Some(1), "{made:?}");
    refused_before_the_bucket(&run, &made, "git gave no main");
}

#[test]
fn a_main_that_isnt_fetched_makes_no_image() {
    let run = made_from_the_builds_object();
    fs::write(
        run.0
            .join(format!("rev-list---first-parent-{MAIN}.1.fails")),
        "",
    )
    .expect("a failure can be planted");
    let made = run.make();
    assert_eq!(made.status.code(), Some(69), "{made:?}");
    refused_before_the_bucket(&run, &made, "must both be fetched there");
}

#[test]
fn a_branch_ending_in_mains_name_stops_no_make() {
    let run = made_from_the_builds_object();
    // git matches ls-remote's pattern by a ref's tail, so a pushed
    // branch named so answers beside main (1OGSE7 56f954b7).
    run.answer(
        "ls-remote-origin-refs_heads_main",
        &format!("{LANDED}\trefs/heads/x/refs/heads/main\n{MAIN}\trefs/heads/main\n"),
    );
    let made = run.make();
    assert!(made.status.success(), "{made:?}");
    assert!(
        run.asked()
            .contains(&format!("rev-list --first-parent {MAIN} --not")),
        "{}",
        run.asked()
    );
}

#[test]
fn git_walks_in_the_checkout_and_reads_no_replace_refs_grafts_or_graph() {
    let run = made_from_the_builds_object();
    // git's stand-in, behind one that answers only when git runs in the
    // checkout with replace refs, grafts and the commit-graph off, and
    // fails otherwise.
    fs::rename(run.0.join("git"), run.0.join("git-answers")).expect("moved");
    let guard = run.0.join("git");
    fs::write(
        &guard,
        format!(
            "#!{SH}\n[ \"$GIT_NO_REPLACE_OBJECTS\" = 1 ] || exit 3\n\
             [ \"$GIT_GRAFT_FILE\" = /dev/null ] || exit 5\n\
             [ \"$GIT_CONFIG_COUNT:$GIT_CONFIG_KEY_0:$GIT_CONFIG_VALUE_0\" = \
             2:core.commitGraph:false ] || exit 6\n\
             [ \"$(pwd -P)\" = \"$(cd \"$STAND_IN\" && pwd -P)\" ] || exit 4\n\
             exec \"$STAND_IN/git-answers\" \"$@\"\n"
        ),
    )
    .expect("the guard can be written");
    fs::set_permissions(&guard, fs::Permissions::from_mode(0o755)).expect("runnable");
    let made = run.make();
    assert!(made.status.success(), "{made:?}");
}

#[test]
fn a_make_names_what_landed_by_a_whole_commit() {
    let run = made_from_the_builds_object();
    let short = &LANDED[..12];
    let made = run.make_of(&["--landed", short]);
    assert_eq!(made.status.code(), Some(1), "{made:?}");
    let shown = said(&made);
    assert!(shown.contains("is no whole commit"), "{shown}");
    assert!(run.asked().is_empty(), "{}", run.asked());
    let unnamed = run.make_of(&[]);
    assert_eq!(unnamed.status.code(), Some(64), "{unnamed:?}");
    assert!(said(&unnamed).contains("--landed is needed"), "{unnamed:?}");
    assert!(run.asked().is_empty(), "{}", run.asked());
    assert!(run.log().is_empty(), "{:?}", run.log());
}

#[test]
fn a_step_never_named_is_refused_as_usage() {
    let run = Run::new();
    let output = run.run(&["publish"], "");
    assert_eq!(output.status.code(), Some(64), "{output:?}");
}

#[test]
fn a_step_built_without_its_prefix_or_its_field_asks_nothing() {
    let run = made_from_the_builds_object();
    let hashes = run.path("hashes");
    let sign = ["sign", "--hashes", &hashes, "--bucket", BUCKET, NAME];
    for (variable, value, said_of) in [
        ("GCP_IMAGE_PREFIX", None, "GCP_IMAGE_PREFIX"),
        (
            "GCP_IMAGE_PREFIX",
            Some("Made-node"),
            "is no start of an image's name",
        ),
    ] {
        let output = run.run_with(&sign, variable, value);
        assert_eq!(output.status.code(), Some(78), "{output:?}");
        assert!(said(&output).contains(said_of), "{output:?}");
    }
    for (value, said_of) in [
        (None, "GCP_IMAGE_LANDED_AS"),
        (Some("id"), "is no field for the landed commit"),
    ] {
        let output = run.make_built_with(value);
        assert_eq!(output.status.code(), Some(78), "{output:?}");
        assert!(said(&output).contains(said_of), "{output:?}");
    }
    assert!(run.asked().is_empty(), "{}", run.asked());
    assert!(run.log().is_empty(), "{:?}", run.log());
}

#[test]
fn a_make_logs_what_landed_under_the_field_it_was_built_with() {
    let run = made_from_the_builds_object();
    let made = run.make_built_with(Some("built_from"));
    assert!(made.status.success(), "{made:?}");
    let log = run.log();
    assert_eq!(log[0]["built_from"], LANDED, "{log:?}");
    assert!(log[0].get("landed").is_none(), "{log:?}");
}

#[test]
fn it_says_what_it_is_and_what_each_step_takes() {
    let run = Run::new();
    let help = run.run(&["--help"], "");
    assert!(help.status.success(), "{help:?}");
    let shown = said(&help);
    for word in ["gcp-image", "sign", "send", "make"] {
        assert!(shown.contains(word), "{word} isn't in its help: {shown}");
    }
    let make = said(&run.run(&["make", "--help"], ""));
    for option in ["--landed", "--checkout", "--log", "--hashes"] {
        assert!(
            make.contains(option),
            "{option} isn't in make's help: {make}"
        );
    }
    assert!(run.asked().is_empty(), "{}", run.asked());
}
