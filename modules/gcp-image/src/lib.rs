//! gcp-image puts gcp-provider's node image (image.nix) in the project
//! with no byte of it sent from the house and no credential leaving
//! the machine that holds the project's login, as Joel asked on 21
//! November and ISXEG8 ruled (8fbe9f13). That machine is the house here;
//! a lender is a machine lent to build on.
//!
//! 1. The image's build, on a lender, has a twin (image.nix's `hashes`)
//!    that writes the tarball's sha256 in hex and its md5 in base64, as
//!    Cloud Storage gives an object's. The house fetches that twin alone,
//!    a few bytes, never the image.
//! 2. `gcp-image sign`, in the house, asks gcloud for a V4 signed URL that
//!    allows one PUT of the image's one object for 15 minutes, with the
//!    build's md5 and "no object there yet" as signed headers. Google
//!    refuses that URL any other body and any write over an object, so
//!    whoever reads it can at most send the same tarball.
//! 3. `gcp-image send`, on the lender, reads the URL on stdin, checks it
//!    names that object and carries both headers, and checks its own copy
//!    of the tarball against the build's sha256. It then shows the three
//!    refusals ISXEG8 asked for (a PUT with no signature, the URL with
//!    another body, the URL a second time) around the one PUT that
//!    lands, and prints each answer, never the URL.
//! 4. `gcp-image make`, in the house after the merge, makes the image only
//!    from an object whose md5 is the merged build's, under the merged
//!    build's name, then reads the object again: one that moved while
//!    the image was made loses the image. The object is deleted after.
//!    It first holds the commit the image was built from to main's
//!    first-parent line, read from the checkout's origin, and its log
//!    line names that commit, so no image is made from a head that
//!    hasn't landed, and the provider falls back only to an image whose
//!    line has one.
//!
//! Two things differ by who makes machines, and it is told both: what
//! every image's name starts with, and the field its log names the
//! landed commit by, which the provider is told too.
//!
//! This file holds what each step decides; main.rs asks gcloud, curl and
//! nix.

use std::fmt::{self, Write as _};
use std::io::{self, Read};

use serde_json::Value;
use sha2::{Digest, Sha256};

/// The fields of a log line that are make's own, which the landed
/// commit's field can't be named as.
const LOG_FIELDS: [&str; 7] = [
    "at",
    "image",
    "sha256",
    "md5",
    "generation",
    "id",
    "refused",
];

/// How many characters of the machine's derivation's hash end the name.
const NAME_HASH_LENGTH: usize = 12;

/// Where a V4 signed URL for an object in a bucket points, by path: the
/// bucket is the path's first part.
const STORAGE: &str = "https://storage.googleapis.com/";

/// The host a V4 signed URL names, after its bucket, by virtual host: the
/// form gcloud's `storage sign-url` gives.
const STORAGE_HOST: &str = "storage.googleapis.com";

/// The longest a signed URL may live, in seconds (ISXEG8 8fbe9f13).
pub const LONGEST_URL: u32 = 900;

/// The headers the URL must sign, as V4 lists them, lowercase.
pub const SIGNED_HEADERS: [&str; 2] = ["content-md5", "x-goog-if-generation-match"];

/// Why a step refuses to go on.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A start of a name no image's name could have.
    NotAPrefix(String),
    /// A name for the landed commit's field no log line could carry.
    NotAField(String),
    /// A name image.nix never gives.
    NotAnImageName(String),
    /// A commit that isn't a whole one.
    NotACommit(String),
    /// git's answer for main that names no commit.
    NoMain(String),
    /// A commit that isn't on main's first-parent line.
    OffMain { commit: String, main: String },
    /// A hash file the build wrote that isn't one.
    NotAHash { what: &'static str, text: String },
    /// The tarball on the lender isn't the one its build hashed.
    CopyDiffers { built: String, copied: String },
    /// The object in the bucket isn't the tarball the build hashed.
    ObjectDiffers { built: String, object: String },
    /// The object changed while the image was made from it.
    ObjectMoved { before: String, after: String },
    /// gcloud answered without a field this needs.
    Unanswered { what: &'static str, answer: String },
    /// A signed URL that isn't the narrow one: why, never the URL.
    NotTheUrl(&'static str),
    /// One of the four PUTs answered other than it must.
    Answered { put: Put, status: u16 },
    /// The image made declares other guest features than it was asked to.
    FeaturesDiffer { declared: Vec<String> },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnImageName(name) => write!(f, "{name} is no name image.nix gives"),
            Self::NotAPrefix(text) => write!(
                f,
                "{text:?} is no start of an image's name: lowercase letters, digits and hyphens, a letter first and a hyphen last"
            ),
            Self::NotAField(text) => write!(
                f,
                "{text:?} is no field for the landed commit: lowercase letters, digits, hyphens and underscores, a letter first, and none of the log's own"
            ),
            Self::NotACommit(text) => write!(f, "{text:?} is no whole commit"),
            Self::NoMain(answer) => write!(f, "git gave no main in {answer:?}"),
            Self::OffMain { commit, main } => write!(
                f,
                "commit {commit} isn't on the first-parent line of main {main}, so no image is made: one is made only from a landed commit"
            ),
            Self::NotAHash { what, text } => write!(f, "the build's {what} is no hash: {text:?}"),
            Self::CopyDiffers { built, copied } => write!(
                f,
                "the tarball's sha256 is {copied}, but its build's is {built}, so it isn't sent"
            ),
            Self::ObjectDiffers { built, object } => write!(
                f,
                "the object's md5 is {object}, but the build's is {built}, so no image is made from it"
            ),
            Self::ObjectMoved { before, after } => write!(
                f,
                "the object moved from {before} to {after} while the image was made, so the image is deleted"
            ),
            Self::Unanswered { what, answer } => write!(f, "gcloud gave no {what} in {answer}"),
            Self::NotTheUrl(why) => write!(f, "the signed URL {why}, so nothing is sent with it"),
            Self::Answered { put, status } => {
                write!(f, "{put} answered {status}, but must be {}", put.wanted())
            }
            Self::FeaturesDiffer { declared } => write!(
                f,
                "the image declares {}, but must declare {}, so the image is deleted",
                declared.join(","),
                GUEST_OS_FEATURES.join(",")
            ),
        }
    }
}

impl std::error::Error for Refusal {}

/// The hashes the image's build wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// The tarball's sha256, in lowercase hex.
    pub sha256: String,
    /// The tarball's md5, in base64, as Cloud Storage gives an object's.
    pub md5: String,
}

/// An object in the bucket, as gcloud describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub generation: String,
    pub md5: String,
}

/// What every image's name starts with, if it can start one: Compute
/// Engine names an image in lowercase letters, digits and hyphens, a
/// letter first, at most 63 long, and the hash takes twelve of those.
///
/// # Errors
/// When it can't.
pub fn image_prefix(text: &str) -> Result<&str, Refusal> {
    let plain = text
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if plain
        && text.starts_with(|first: char| first.is_ascii_lowercase())
        && text.ends_with('-')
        && text.len() <= 63 - NAME_HASH_LENGTH
    {
        Ok(text)
    } else {
        Err(Refusal::NotAPrefix(text.to_owned()))
    }
}

/// The field a log line names the landed commit by, if a line can carry
/// it beside its own.
///
/// # Errors
/// When it can't.
pub fn landed_field(text: &str) -> Result<&str, Refusal> {
    let plain = text
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if plain
        && text.starts_with(|first: char| first.is_ascii_lowercase())
        && text.len() <= 32
        && !LOG_FIELDS.contains(&text)
    {
        Ok(text)
    } else {
        Err(Refusal::NotAField(text.to_owned()))
    }
}

/// The name, if it's one image.nix gives under `prefix`.
///
/// # Errors
/// When it isn't: the prefix, then twelve lowercase letters or digits.
pub fn image_name<'a>(prefix: &str, name: &'a str) -> Result<&'a str, Refusal> {
    let hash = name.strip_prefix(prefix).unwrap_or_default();
    if hash.len() == NAME_HASH_LENGTH
        && hash
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        Ok(name)
    } else {
        Err(Refusal::NotAnImageName(name.to_owned()))
    }
}

/// The object an image's tarball goes to.
///
/// # Errors
/// When the name isn't an image's.
pub fn object_name(prefix: &str, name: &str) -> Result<String, Refusal> {
    Ok(format!("{}.tar.gz", image_name(prefix, name)?))
}

/// The build's hashes, from the files its twin wrote.
///
/// # Errors
/// When either isn't a hash of its kind.
pub fn read_build(sha256: &str, md5: &str) -> Result<Build, Refusal> {
    let sha256 = sha256.trim();
    let md5 = md5.trim();
    if sha256.len() != 64
        || !sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(Refusal::NotAHash {
            what: "sha256",
            text: sha256.to_owned(),
        });
    }
    // An md5 in base64 is 24 characters, the last two padding.
    let base64 = |b: u8| b.is_ascii_alphanumeric() || b == b'+' || b == b'/';
    if md5.len() != 24 || !md5.ends_with("==") || !md5.bytes().take(22).all(base64) {
        return Err(Refusal::NotAHash {
            what: "md5",
            text: md5.to_owned(),
        });
    }
    Ok(Build {
        sha256: sha256.to_owned(),
        md5: md5.to_owned(),
    })
}

/// The sha256 of what `reader` holds, in lowercase hex.
///
/// # Errors
/// When it can't be read.
pub fn sha256_hex(mut reader: impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().iter().fold(String::new(), |mut hex, b| {
        // Writing to a String can't fail.
        let _ = write!(hex, "{b:02x}");
        hex
    }))
}

/// Whether the lender's tarball is the one its build hashed.
///
/// # Errors
/// When its sha256 differs.
pub fn check_copy(build: &Build, copied: &str) -> Result<(), Refusal> {
    if build.sha256 == copied {
        Ok(())
    } else {
        Err(Refusal::CopyDiffers {
            built: build.sha256.clone(),
            copied: copied.to_owned(),
        })
    }
}

/// Whether the object is the tarball the build hashed.
///
/// # Errors
/// When its md5 differs.
pub fn check_object(build: &Build, object: &Object) -> Result<(), Refusal> {
    if build.md5 == object.md5 {
        Ok(())
    } else {
        Err(Refusal::ObjectDiffers {
            built: build.md5.clone(),
            object: object.md5.clone(),
        })
    }
}

/// Whether the object stayed as it was while the image was made from it.
///
/// # Errors
/// When its generation or its hash moved.
pub fn check_unmoved(before: &Object, after: &Object) -> Result<(), Refusal> {
    if before == after {
        Ok(())
    } else {
        Err(Refusal::ObjectMoved {
            before: format!("generation {} ({})", before.generation, before.md5),
            after: format!("generation {} ({})", after.generation, after.md5),
        })
    }
}

/// A query parameter's value, still percent-encoded, its name matched in
/// any case, since gcloud's `storage sign-url` writes `x-goog-…` where
/// Cloud Storage's own documents write `X-Goog-…`. None when it is given
/// twice, so a second value can never pass the check while the first is
/// the one Cloud Storage reads.
fn parameter<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    let mut values = query.split('&').filter_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        key.eq_ignore_ascii_case(name).then_some(value)
    });
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

/// The signed URL, if it is the narrow one: a V4 URL for one object in
/// one bucket, named by path or by virtual host and in no other way,
/// living at most 15 minutes, with both headers signed. The
/// refusal says why without the URL, which no log may hold.
///
/// # Errors
/// When it points elsewhere, lives longer, or signs too little.
pub fn check_url<'a>(url: &'a str, bucket: &str, object: &str) -> Result<&'a str, Refusal> {
    let url = url.trim();
    if url
        .bytes()
        .any(|b| b.is_ascii_whitespace() || b == b'"' || b == b'\\')
    {
        return Err(Refusal::NotTheUrl("holds a space, a quote or a backslash"));
    }
    // A fragment never reaches Cloud Storage, so parameters in one would be
    // checked here and never read there.
    if url.contains('#') {
        return Err(Refusal::NotTheUrl("carries a fragment"));
    }
    let (path, query) = url
        .split_once('?')
        .ok_or(Refusal::NotTheUrl("carries no signature"))?;
    if path != format!("{STORAGE}{bucket}/{object}")
        && path != format!("https://{bucket}.{STORAGE_HOST}/{object}")
    {
        return Err(Refusal::NotTheUrl(
            "points at another object than the image's",
        ));
    }
    // Every key plain, so none can be a checked one in disguise: an
    // encoded key (`X-Goog-Expire%73`) or one with no value would be read
    // by Cloud Storage but never counted here as given twice.
    if query.split('&').any(|pair| {
        pair.split_once('=').is_none_or(|(key, _)| {
            key.is_empty()
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
    }) {
        return Err(Refusal::NotTheUrl(
            "names a parameter in an encoded or bare form",
        ));
    }
    if parameter(query, "X-Goog-Algorithm") != Some("GOOG4-RSA-SHA256") {
        return Err(Refusal::NotTheUrl("isn't signed by V4"));
    }
    if parameter(query, "X-Goog-Signature").is_none_or(str::is_empty) {
        return Err(Refusal::NotTheUrl("carries no signature"));
    }
    let lives = parameter(query, "X-Goog-Expires").and_then(|seconds| seconds.parse::<u32>().ok());
    if lives.is_none_or(|seconds| seconds > LONGEST_URL) {
        return Err(Refusal::NotTheUrl("lives longer than 15 minutes"));
    }
    let signed = parameter(query, "X-Goog-SignedHeaders").unwrap_or_default();
    let signed: Vec<String> = signed
        .split("%3B")
        .flat_map(|part| part.split(';'))
        .map(str::to_ascii_lowercase)
        .collect();
    if SIGNED_HEADERS
        .iter()
        .any(|header| !signed.iter().any(|one| one == header))
    {
        return Err(Refusal::NotTheUrl(
            "doesn't sign both content-md5 and x-goog-if-generation-match",
        ));
    }
    Ok(url)
}

/// The URL with its signature taken off: the same object, asked with no
/// right to write it.
pub fn unsigned(url: &str) -> &str {
    url.split_once('?').map_or(url, |(path, _)| path)
}

/// One PUT as curl's config, read on curl's stdin (`curl -K -`), so the
/// URL is never a word on any command line. Every value was checked to
/// hold no quote, backslash or line break, and curl reads the URL as it
/// stands, with no `[]` or `{}` globbing that would make it another.
pub fn curl_config(url: &str, md5: &str, body: &str) -> String {
    [
        "globoff".to_owned(),
        format!("url = \"{url}\""),
        format!("upload-file = \"{body}\""),
        format!("header = \"Content-MD5: {md5}\""),
        "header = \"x-goog-if-generation-match: 0\"".to_owned(),
        "output = \"/dev/null\"".to_owned(),
        "silent".to_owned(),
        "show-error".to_owned(),
        "write-out = \"%{http_code}\\n\"".to_owned(),
    ]
    .join("\n")
        + "\n"
}

/// The HTTP status curl's `write-out` printed.
///
/// # Errors
/// When it printed none.
pub fn read_status(said: &str) -> Result<u16, Refusal> {
    said.trim().parse().map_err(|_| Refusal::Unanswered {
        what: "HTTP status",
        answer: said.to_owned(),
    })
}

/// The four PUTs `send` makes, in the order it makes them: the refusals
/// ISXEG8 asked to see, and the one that lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Put {
    /// The object's URL with no signature: Google must refuse the write.
    Unsigned,
    /// The signed URL with a body whose md5 isn't the signed one: Google
    /// must refuse the digest, so nothing lands.
    OtherBody,
    /// The signed URL with the tarball: it lands.
    Tarball,
    /// The signed URL with the tarball again: Google must refuse it, since
    /// an object is there now.
    Again,
}

impl Put {
    /// Every PUT, in the order `send` makes them.
    pub const ALL: [Self; 4] = [Self::Unsigned, Self::OtherBody, Self::Tarball, Self::Again];

    /// The statuses it must be answered with.
    fn statuses(self) -> &'static [u16] {
        match self {
            Self::Unsigned => &[401, 403],
            Self::OtherBody => &[400],
            Self::Tarball => &[200],
            Self::Again => &[412],
        }
    }

    /// What it must be answered with, in words.
    pub fn wanted(self) -> &'static str {
        match self {
            Self::Unsigned => "401 or 403, refused for no signature",
            Self::OtherBody => "400, refused for a digest that isn't the signed one",
            Self::Tarball => "200, landed",
            Self::Again => "412, refused since the object is there",
        }
    }

    /// Whether it signs, and so sends the build's md5 and the generation
    /// condition, or goes bare.
    pub fn signed(self) -> bool {
        self != Self::Unsigned
    }
}

impl fmt::Display for Put {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unsigned => "a PUT with no signature",
            Self::OtherBody => "the URL with another body",
            Self::Tarball => "the tarball's PUT",
            Self::Again => "the URL a second time",
        })
    }
}

/// Whether `put` was answered as it must be.
///
/// # Errors
/// When it wasn't: a refusal that landed, or a landing that was refused.
pub fn check_answer(put: Put, status: u16) -> Result<u16, Refusal> {
    if put.statuses().contains(&status) {
        Ok(status)
    } else {
        Err(Refusal::Answered { put, status })
    }
}

/// A field of gcloud's JSON answer as text, numbers included, since an
/// id or a generation is a number Compute Engine and Cloud Storage give
/// as a string.
fn field(answer: &Value, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| match answer.get(name)? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    })
}

fn parse(answer: &str, what: &'static str) -> Result<Value, Refusal> {
    serde_json::from_str(answer).map_err(|_| Refusal::Unanswered {
        what,
        answer: answer.to_owned(),
    })
}

/// An object, from `gcloud storage objects describe --format=json`.
///
/// # Errors
/// When the answer holds no generation or md5.
pub fn parse_object(answer: &str) -> Result<Object, Refusal> {
    let value = parse(answer, "object")?;
    let unanswered = |what| Refusal::Unanswered {
        what,
        answer: answer.to_owned(),
    };
    Ok(Object {
        generation: field(&value, &["generation"]).ok_or_else(|| unanswered("generation"))?,
        md5: field(&value, &["md5_hash", "md5Hash"]).ok_or_else(|| unanswered("md5"))?,
    })
}

/// A whole commit, as `make --landed` is given one.
///
/// # Errors
/// When it isn't forty lowercase hex digits.
pub fn whole_commit(text: &str) -> Result<&str, Refusal> {
    if text.len() == 40
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        Ok(text)
    } else {
        Err(Refusal::NotACommit(text.to_owned()))
    }
}

/// Main's commit, from `git ls-remote origin refs/heads/main`.
/// git matches the pattern by a ref's tail, so a branch named
/// `x/refs/heads/main` answers too; only the line whose ref is exactly
/// `refs/heads/main` is main's, and anyone able to push such a branch
/// could otherwise stop every make (1OGSE7 56f954b7, point 2).
///
/// # Errors
/// When no line, or more than one, names exactly main.
pub fn parse_main(answer: &str) -> Result<&str, Refusal> {
    let no_main = || Refusal::NoMain(answer.to_owned());
    let named = answer
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(_, reference)| *reference == "refs/heads/main")
        .collect::<Vec<_>>();
    match named.as_slice() {
        [(commit, _)] => whole_commit(commit).map_err(|_| no_main()),
        _ => Err(no_main()),
    }
}

/// Whether the commit is on main's first-parent line, from the walk
/// `git rev-list --first-parent MAIN --not COMMIT^@`. That walk leaves
/// out only what COMMIT's parents reach, which never holds a commit
/// after COMMIT, so it names COMMIT exactly when COMMIT is on the line.
///
/// # Errors
/// When the walk doesn't name it.
pub fn check_on_main(commit: &str, main: &str, walked: &str) -> Result<(), Refusal> {
    if walked.lines().any(|line| line.trim() == commit) {
        Ok(())
    } else {
        Err(Refusal::OffMain {
            commit: commit.to_owned(),
            main: main.to_owned(),
        })
    }
}

/// An image's numeric id, from `gcloud compute images create
/// --format=json`, which answers with a list of what it made.
///
/// # Errors
/// When the answer holds no id.
pub fn parse_image_id(answer: &str) -> Result<String, Refusal> {
    let value = parse(answer, "image id")?;
    let image = value
        .as_array()
        .and_then(|made| made.first())
        .unwrap_or(&value);
    field(image, &["id"]).ok_or_else(|| Refusal::Unanswered {
        what: "image id",
        answer: answer.to_owned(),
    })
}

/// The guest features every node image declares. Every machine the
/// provider offers is a C3, which has only a gVNIC network card, and
/// Compute Engine refuses to boot an image on one unless the image says it
/// supports gVNIC. Multiqueue SCSI, as Google's own images declare. UEFI, since the image
/// boots by an EFI loader and Compute Engine lets a VM have a vTPM and
/// integrity monitoring only from an image that says it boots so. IDPF,
/// since a bare-metal C3 has only an IDPF network card and Compute Engine
/// boots there only an image that says it supports one; the node's kernel
/// carries the idpf driver as a module, loaded when its card is seen
/// (IKQ63G 953f6e3c, for YSD6OO's speed-against-disk run).
pub const GUEST_OS_FEATURES: [&str; 4] =
    ["VIRTIO_SCSI_MULTIQUEUE", "GVNIC", "UEFI_COMPATIBLE", "IDPF"];

/// gcloud's flag that asks for [`GUEST_OS_FEATURES`].
#[must_use]
pub fn guest_os_features_flag() -> String {
    format!("--guest-os-features={}", GUEST_OS_FEATURES.join(","))
}

/// That the image `gcloud compute images create --format=json` made
/// declares every one of [`GUEST_OS_FEATURES`], read back from its answer
/// rather than trusted from the flag: an image published without UEFI
/// left every Shielded make refused.
///
/// # Errors
/// When the answer can't be read, or the image lacks one of them.
pub fn check_features(answer: &str) -> Result<(), Refusal> {
    let value = parse(answer, "guest features")?;
    let image = value
        .as_array()
        .and_then(|made| made.first())
        .unwrap_or(&value);
    let declared: Vec<String> = image
        .get("guestOsFeatures")
        .and_then(Value::as_array)
        .map(|features| {
            features
                .iter()
                .filter_map(|feature| field(feature, &["type"]))
                .collect()
        })
        .unwrap_or_default();
    if GUEST_OS_FEATURES
        .iter()
        .all(|wanted| declared.iter().any(|feature| feature == wanted))
    {
        Ok(())
    } else {
        Err(Refusal::FeaturesDiffer { declared })
    }
}

#[cfg(test)]
mod tests;
