//! gcp-image: the steps that put gcp-provider's node image in the project
//! (src/lib.rs says why each is as it is).
//!
//! Usage:
//!   gcp-image sign --hashes DIR --bucket BUCKET --account ACCOUNT NAME
//!   gcp-image send --hashes DIR --bucket BUCKET --image OUTPUT NAME
//!   gcp-image make --hashes DIR --bucket BUCKET --project PROJECT
//!     --family FAMILY --labels LABELS --log LOG --landed COMMIT
//!     --checkout CHECKOUT NAME
//!
//! DIR is the output of image.nix's `hashes`, OUTPUT the image's own.
//! COMMIT is the commit the image was built from, which `make` holds to
//! main's first-parent line in CHECKOUT, a checkout of its repository
//! with main fetched, by main as `git ls-remote` there says it is now.
//! `sign` prints the signed URL, the only thing it prints, for `send` to
//! read on its stdin; neither ever writes it anywhere else. gcloud and
//! curl are the ones on the path, or `GCP_IMAGE_GCLOUD` and `GCP_IMAGE_CURL`;
//! git is too, or `GCP_IMAGE_GIT`.
//!
//! What differs by who makes machines comes by its environment, set by
//! whoever builds it (program.nix): `GCP_IMAGE_PREFIX`, what
//! every image's name starts with, and `GCP_IMAGE_LANDED_AS`, the field
//! make's log names the landed commit by. With either unset or out of
//! shape it asks nothing and ends 78.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit: its help, and a failure that says what
//! failed. It ends 1 on a refusal, 64 asked wrongly, and 69 when gcloud,
//! git or curl failed or couldn't run.

use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use gcp_image::{
    Build, LONGEST_URL, Object, Put, Refusal, check_answer, check_copy, check_features,
    check_object, check_on_main, check_unmoved, check_url, curl_config, guest_os_features_flag,
    image_prefix, landed_field, object_name, parse_image_id, parse_main, parse_object, read_build,
    read_status, sha256_hex, unsigned, whole_commit,
};
use terminal_kit::{Exit, Help, flags};

/// The steps, as a wrong one is told them.
const STEPS: [&str; 3] = ["sign", "send", "make"];

/// What went wrong: a refusal, a wrong ask, a setting it wasn't built
/// with, or a program that failed or couldn't run.
enum Failure {
    Refused(Refusal),
    Usage(String),
    Config(String),
    Program(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(formatter, "{refusal}"),
            Self::Usage(said) | Self::Config(said) | Self::Program(said) => {
                formatter.write_str(said)
            }
        }
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<Failure> for terminal_kit::Failure {
    /// As the kit says it, ending as it always has: 1 on a refusal, 64
    /// asked wrongly, 69 when a program it asks failed.
    fn from(failure: Failure) -> Self {
        let what = failure.to_string();
        match failure {
            Failure::Refused(_) => Self::new(Exit::Failed, what),
            Failure::Usage(_) => Self::new(Exit::Usage, what).try_this("gcp-image --help"),
            Failure::Config(_) => Self::new(Exit::Config, what),
            Failure::Program(_) => Self::new(Exit::Unavailable, what),
        }
    }
}

type Done = Result<(), Failure>;

/// What it says of itself, set as help and read by the check.
fn help() -> Help {
    let hashes = |help: Help| {
        help.argument("<name>", "the image's name, as its build gives it")
            .option("--hashes DIR", "the build's hashes, as its twin wrote them")
            .option("--bucket BUCKET", "the bucket the tarball goes through")
    };
    Help::new(
        "gcp-image",
        "puts a node image in a cloud project from a lender, by one signed PUT",
    )
    .group()
    // Each step reads only the options its help lists (sign, send and
    // make below), so the kit holds each to them: `sign` takes no
    // `--checkout`, which only `make` reads.
    .lists_every_option()
    .subcommand(
        hashes(Help::new(
            "sign",
            "prints a URL signed for one PUT of the build's tarball",
        ))
        .option("--account ACCOUNT", "the service account that signs")
        .example("gcp-image sign --help", "what sign is given")
        .exit(Exit::Failed, "gcloud's URL allows more than the one PUT")
        .exit(Exit::Unavailable, "gcloud failed or couldn't run"),
    )
    .subcommand(
        hashes(Help::new(
            "send",
            "sends the tarball by the URL on its input, once",
        ))
        .option(
            "--image OUTPUT",
            "the image's build, holding its one tarball",
        )
        .example("gcp-image send --help", "what send is given")
        .exit(
            Exit::Failed,
            "the URL, the tarball or one of the four PUTs isn't as it must be",
        )
        .exit(Exit::Unavailable, "curl failed or couldn't run"),
    )
    .subcommand(
        hashes(Help::new(
            "make",
            "makes the image from the object, of a landed commit alone",
        ))
        .option("--project PROJECT", "the project the image is made in")
        .option("--family FAMILY", "the image's family")
        .option("--labels LABELS", "the image's labels")
        .option("--log LOG", "the file a line is added to, made or not")
        .option("--landed COMMIT", "the commit the image was built from")
        .option("--checkout CHECKOUT", "a checkout with main fetched")
        .example("gcp-image make --help", "what make is given")
        .exit(
            Exit::Failed,
            "the commit hasn't landed, or the object isn't the build's or moved",
        )
        .exit(Exit::Unavailable, "gcloud or git failed or couldn't run"),
    )
    .example("gcp-image make --help", "what make is given")
    .exit(Exit::Failed, "a step refused, and says why")
    .exit(
        Exit::Unavailable,
        "gcloud, git or curl failed or couldn't run",
    )
    .exit(
        Exit::Config,
        "it was built without its images' prefix or its log's field",
    )
}

fn program(variable: &str, default: &str) -> String {
    env::var(variable).unwrap_or_else(|_| default.to_owned())
}

/// A setting whoever built it gives by its environment.
fn setting(variable: &str, what: &str) -> Result<String, Failure> {
    env::var(variable).map_err(|_| Failure::Config(format!("{variable}, {what}, isn't set")))
}

/// What every image's name starts with, as it was built to know.
fn prefix() -> Result<String, Failure> {
    let said = setting("GCP_IMAGE_PREFIX", "what every image's name starts with")?;
    match image_prefix(&said) {
        Ok(_) => Ok(said),
        Err(refusal) => Err(Failure::Config(format!("GCP_IMAGE_PREFIX: {refusal}"))),
    }
}

/// The field make's log names the landed commit by, as it was built to
/// know.
fn landed_as() -> Result<String, Failure> {
    let said = setting(
        "GCP_IMAGE_LANDED_AS",
        "the field the log names the landed commit by",
    )?;
    match landed_field(&said) {
        Ok(_) => Ok(said),
        Err(refusal) => Err(Failure::Config(format!("GCP_IMAGE_LANDED_AS: {refusal}"))),
    }
}

/// What gcloud prints when it succeeds. Its failure says the words it was
/// given, none of which is ever a URL or a token.
fn gcloud(arguments: &[&str]) -> Result<String, Failure> {
    let gcloud = program("GCP_IMAGE_GCLOUD", "gcloud");
    let output = Command::new(&gcloud)
        .args(arguments)
        .env("CLOUDSDK_CORE_DISABLE_FILE_LOGGING", "1")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| Failure::Program(format!("{gcloud} couldn't run: {error}")))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(Failure::Program(format!(
            "gcloud {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

/// What git prints when it succeeds, run in the checkout. Its failure says
/// the words it was given.
fn git(checkout: &str, arguments: &[&str]) -> Result<String, Failure> {
    let git = program("GCP_IMAGE_GIT", "git");
    let output = Command::new(&git)
        .args(arguments)
        .current_dir(checkout)
        .env("GIT_TERMINAL_PROMPT", "0")
        // A replace ref, a graft or a commit-graph in the checkout could
        // put a commit on main's line; with none read, a stale checkout can
        // only refuse (HBZALA 77b0a567, 1OGSE7 5cb6cb01). The settings go
        // by git's environment, as a `-c` would, and quiet the grafts'
        // hint, which would ride into a failure's words.
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_GRAFT_FILE", "/dev/null")
        .env("GIT_CONFIG_COUNT", "2")
        .env("GIT_CONFIG_KEY_0", "core.commitGraph")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_CONFIG_KEY_1", "advice.graftFileDeprecated")
        .env("GIT_CONFIG_VALUE_1", "false")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| Failure::Program(format!("{git} couldn't run in {checkout}: {error}")))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(Failure::Program(format!(
            "git {} failed in {checkout}: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

/// Whether the commit has landed: on the first-parent line of main as
/// the checkout's origin says it is now, walked in the checkout.
fn landed(checkout: &str, commit: &str) -> Done {
    let answer = git(checkout, &["ls-remote", "origin", "refs/heads/main"])?;
    let main = parse_main(&answer)?;
    let parents = format!("{commit}^@");
    let walked = git(
        checkout,
        &["rev-list", "--first-parent", main, "--not", &parents],
    )
    .map_err(|failure| {
        Failure::Program(format!(
            "{failure}: main {main} and commit {commit} must both be fetched there"
        ))
    })?;
    Ok(check_on_main(commit, main, &walked)?)
}

/// One PUT by curl, its config (URL included) on curl's stdin, and the
/// status it was answered with. A curl that fails is a program that
/// failed, not an answer: it prints a status of 000 where it reached
/// nothing, which would read as the bucket taking or refusing a write.
/// What curl says on failing is kept back, since it can quote the URL. Its first word has curl read no file of
/// the account's own, whose lines could trace the URL to a file or send
/// it by a proxy.
fn put(config: &str) -> Result<u16, Failure> {
    let curl = program("GCP_IMAGE_CURL", "curl");
    let mut running = Command::new(&curl)
        .args(["-q", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| Failure::Program(format!("{curl} couldn't run: {error}")))?;
    if let Some(mut input) = running.stdin.take() {
        input.write_all(config.as_bytes()).map_err(|error| {
            Failure::Program(format!("curl's config couldn't be given: {error}"))
        })?;
    }
    let output = running
        .wait_with_output()
        .map_err(|error| Failure::Program(format!("curl didn't finish: {error}")))?;
    if !output.status.success() {
        return Err(Failure::Program(format!(
            "curl failed, ending {}",
            output
                .status
                .code()
                .map_or_else(|| "on a signal".to_owned(), |code| code.to_string())
        )));
    }
    Ok(read_status(&String::from_utf8_lossy(&output.stdout))?)
}

/// The options given as `--name value`, and the words left after them.
struct Given {
    options: HashMap<String, String>,
    words: Vec<String>,
}

impl Given {
    fn read(arguments: &[String]) -> Result<Self, Failure> {
        let mut options = HashMap::new();
        let mut words = Vec::new();
        let mut rest = arguments.iter();
        while let Some(argument) = rest.next() {
            if let Some(name) = argument.strip_prefix("--") {
                let value = rest
                    .next()
                    .ok_or_else(|| Failure::Usage(format!("--{name} needs a value")))?;
                options.insert(name.to_owned(), value.clone());
            } else {
                words.push(argument.clone());
            }
        }
        Ok(Self { options, words })
    }

    fn option(&self, name: &str) -> Result<&str, Failure> {
        self.options
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| Failure::Usage(format!("--{name} is needed")))
    }

    /// The one word after the options: the image's name.
    fn name(&self) -> Result<&str, Failure> {
        match self.words.as_slice() {
            [name] => Ok(name),
            _ => Err(Failure::Usage(
                "the image's name, and only it, is needed after the options".to_owned(),
            )),
        }
    }
}

/// The build's hashes, from its twin's output.
fn build(given: &Given) -> Result<Build, Failure> {
    let hashes = Path::new(given.option("hashes")?);
    let read = |file: &str| {
        fs::read_to_string(hashes.join(file)).map_err(|error| {
            Failure::Program(format!(
                "{}/{file} can't be read: {error}",
                hashes.display()
            ))
        })
    };
    Ok(read_build(&read("sha256")?, &read("md5")?)?)
}

/// The object in the bucket, or nothing when there's none by its name.
fn described(url: &str) -> Result<Option<Object>, Failure> {
    let listed = gcloud(&["storage", "objects", "list", url, "--format=json"])?;
    if serde_json::from_str::<Vec<serde_json::Value>>(&listed).is_ok_and(|found| found.is_empty()) {
        return Ok(None);
    }
    Ok(Some(parse_object(&gcloud(&[
        "storage",
        "objects",
        "describe",
        url,
        "--format=json",
    ])?)?))
}

/// The output's one tarball.
fn tarball(output: &str) -> Result<PathBuf, Failure> {
    let tarballs: Vec<PathBuf> = fs::read_dir(output)
        .map_err(|error| Failure::Program(format!("{output} can't be read: {error}")))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.to_string_lossy().ends_with(".tar.gz"))
        .collect();
    match <[PathBuf; 1]>::try_from(tarballs) {
        Ok([one]) => Ok(one),
        Err(_) => Err(Failure::Program(format!(
            "{output} holds no one image tarball"
        ))),
    }
}

/// A path curl's config can quote: no quote, backslash or line break.
fn quotable(path: &Path) -> Result<String, Failure> {
    let text = path.to_string_lossy().into_owned();
    if text.contains(['"', '\\', '\n', '\r']) {
        Err(Failure::Program(format!("{text} can't be given to curl")))
    } else {
        Ok(text)
    }
}

fn sign(given: &Given) -> Done {
    let prefix = prefix()?;
    let name = given.name()?;
    let bucket = given.option("bucket")?;
    let object = object_name(&prefix, name)?;
    let build = build(given)?;
    let duration = format!("{LONGEST_URL}s");
    let headers = format!("content-md5={},x-goog-if-generation-match=0", build.md5);
    let account = format!("--impersonate-service-account={}", given.option("account")?);
    let signed = gcloud(&[
        "storage",
        "sign-url",
        &format!("gs://{bucket}/{object}"),
        "--http-verb=PUT",
        "--duration",
        &duration,
        "--headers",
        &headers,
        &account,
        "--format=value(signed_url)",
    ])?;
    let url = check_url(&signed, bucket, &object)?;
    let mut out = io::stdout().lock();
    writeln!(out, "{url}")
        .map_err(|error| Failure::Program(format!("the URL couldn't be given: {error}")))
}

fn send(given: &Given) -> Done {
    let prefix = prefix()?;
    let name = given.name()?;
    let bucket = given.option("bucket")?;
    let object = object_name(&prefix, name)?;
    let build = build(given)?;
    let mut given_url = String::new();
    io::stdin()
        .read_to_string(&mut given_url)
        .map_err(|error| Failure::Program(format!("the URL couldn't be read: {error}")))?;
    let url = check_url(&given_url, bucket, &object)?;
    let tarball = tarball(given.option("image")?)?;
    let copied = File::open(&tarball).and_then(sha256_hex).map_err(|error| {
        Failure::Program(format!("{} can't be read: {error}", tarball.display()))
    })?;
    check_copy(&build, &copied)?;
    // A body that isn't the tarball, for the refusals.
    let other = env::temp_dir().join(format!("gcp-image-other-{}", std::process::id()));
    // Made new, so a file or link already planted at the name is refused
    // rather than written through.
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&other)
        .and_then(|mut file| file.write_all(b"not the image\n"))
        .map_err(|error| {
            Failure::Program(format!("{} can't be written: {error}", other.display()))
        })?;
    let sent = Put::ALL.into_iter().try_for_each(|one| {
        let body = match one {
            Put::Unsigned | Put::OtherBody => quotable(&other)?,
            Put::Tarball | Put::Again => quotable(&tarball)?,
        };
        let to = if one.signed() { url } else { unsigned(url) };
        let status = check_answer(one, put(&curl_config(to, &build.md5, &body))?)?;
        println!("gcp-image: {one} answered {status}: {}", one.wanted());
        Ok::<(), Failure>(())
    });
    let _ = fs::remove_file(&other); // A leftover in the temp folder holds nothing.
    sent?;
    println!(
        "gcp-image: {name} is gs://{bucket}/{object}, sha256 {}, md5 {}",
        build.sha256, build.md5
    );
    Ok(())
}

/// What a make was asked of: the image's name, the commit it was built
/// from, and the field the log names that commit by.
struct Asked<'a> {
    name: &'a str,
    landed: &'a str,
    landed_as: &'a str,
}

/// The line `make` adds to its log: the image made, or why none was.
fn log(
    given: &Given,
    asked: &Asked,
    build: &Build,
    object: Option<&Object>,
    made: &Result<String, Failure>,
) -> Done {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let mut line = serde_json::json!({
        "at": at,
        "image": asked.name,
        "sha256": build.sha256,
        "md5": build.md5,
        "generation": object.map(|object| object.generation.clone()),
        "id": made.as_ref().ok(),
        "refused": made.as_ref().err().map(ToString::to_string),
    });
    line[asked.landed_as] = asked.landed.into();
    let log = given.option("log")?;
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .and_then(|mut file| writeln!(file, "{line}"))
        .map_err(|error| Failure::Program(format!("{log} can't be written: {error}")))
}

fn make(given: &Given) -> Done {
    let (prefix, landed_as) = (prefix()?, landed_as()?);
    let name = given.name()?;
    let build = build(given)?;
    for needed in ["project", "family", "labels", "log"] {
        given.option(needed)?;
    }
    let commit = whole_commit(given.option("landed")?)?;
    let checkout = given.option("checkout")?;
    let object = object_name(&prefix, name)?;
    let url = format!("gs://{}/{object}", given.option("bucket")?);
    let asked = Asked {
        name,
        landed: commit,
        landed_as: &landed_as,
    };
    // A commit that hasn't landed is refused before the bucket is read,
    // and logged, as every make is.
    let (read, made) = if let Err(refused) = landed(checkout, commit) {
        (None, Err(refused))
    } else {
        let before = described(&url);
        let made = match &before {
            Ok(Some(object)) => make_image(given, name, &build, &url, object),
            Ok(None) => Err(Failure::Program(format!("{url} isn't there"))),
            Err(failure) => Err(Failure::Program(format!(
                "{url} couldn't be read: {failure}"
            ))),
        };
        (before.ok().flatten(), made)
    };
    log(given, &asked, &build, read.as_ref(), &made)?;
    made.map(|id| println!("gcp-image: {name} is image {id}"))
}

/// Whether an image already stands under the name, deprecated ones
/// included. Its name is its build's, so one that stands was made and
/// checked by an earlier make and may be the image VMs boot.
fn image_stands(project: &str, name: &str) -> Result<bool, Failure> {
    let listed = gcloud(&[
        "compute",
        "images",
        "list",
        "--project",
        project,
        "--no-standard-images",
        "--show-deprecated",
        "--filter",
        &format!("name={name}"),
        "--format=json",
    ])?;
    let images: Vec<serde_json::Value> = serde_json::from_str(&listed).map_err(|_| {
        Failure::Program(format!(
            "gcloud's list of images named {name} couldn't be read"
        ))
    })?;
    Ok(images
        .iter()
        .any(|image| image.get("name").and_then(serde_json::Value::as_str) == Some(name)))
}

/// The image made from the object, and the object deleted once it holds
/// it. An image already standing under the name is never replaced or
/// deleted, nor one asked for when the images can't be listed. Once the
/// image is asked for it may stand under the name the provider boots, even
/// when gcloud says the create failed, so every failure from then on
/// deletes it: an image is kept only when the object it was made from is
/// shown unmoved.
fn make_image(
    given: &Given,
    name: &str,
    build: &Build,
    url: &str,
    before: &Object,
) -> Result<String, Failure> {
    let project = given.option("project")?;
    check_object(build, before)?;
    let features = guest_os_features_flag();
    if image_stands(project, name)? {
        return Err(Failure::Program(format!(
            "image {name} already stands, and make never replaces one: delete it by hand first if it's to be made again"
        )));
    }
    let kept = gcloud(&[
        "compute",
        "images",
        "create",
        name,
        "--project",
        project,
        "--source-uri",
        url,
        "--family",
        given.option("family")?,
        "--labels",
        given.option("labels")?,
        &features,
        "--format=json",
    ])
    .and_then(|made| {
        described(url).and_then(|after| {
            let after = after.unwrap_or(Object {
                generation: "none".to_owned(),
                md5: "none".to_owned(),
            });
            check_unmoved(before, &after)?;
            check_features(&made)?;
            Ok(parse_image_id(&made)?)
        })
    });
    let id = match kept {
        Ok(id) => id,
        Err(refused) => {
            let deleted = gcloud(&[
                "compute",
                "images",
                "delete",
                name,
                "--project",
                project,
                "--quiet",
            ]);
            return Err(match deleted {
                Ok(_) => refused,
                Err(left) => Failure::Program(format!(
                    "{refused}; and image {name} couldn't be deleted: if it was made, it stands under the name the provider boots and must be deleted by hand: {left}"
                )),
            });
        }
    };
    // The image is sound by now: an object left over costs a little
    // storage and no trust, so it's said and the image kept.
    if let Err(left) = gcloud(&["storage", "rm", url]) {
        eprintln!("gcp-image: image {id} is made, but {url} is left in the bucket: {left}");
    }
    Ok(id)
}

/// The step asked for, run over the words after it.
fn step(asked: &[String]) -> Result<(), terminal_kit::Failure> {
    let Some((step, rest)) = asked.split_first() else {
        // Typed bare it is a group, which the kit answers with its help
        // before this runs.
        return Ok(());
    };
    let run = match step.as_str() {
        "sign" => sign,
        "send" => send,
        "make" => make,
        _ => return Err(flags::unknown("step", step, &STEPS)),
    };
    Ok(Given::read(rest).and_then(|given| run(&given))?)
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        step(&context.args)
    })
}
