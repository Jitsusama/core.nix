//! The door as a fenced gh reaches it: the real program, a stand-in for
//! GitHub on localhost with a certificate of the tests' own, and a token
//! read by a stand-in gh from a file, so every call refused is seen never
//! to reach GitHub, and every call passed to reach it with the token.
//!
//! Long because each case drives the real program through the same
//! helpers, a control socket, a session's tunnel and the stand-in, and
//! its cases are each a call a fenced command makes, which read best
//! beside the calls they're told apart from.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine;
use pi_github_door::http;
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned,
};
use serde_json::{Value, json};

/// What the fence holds as `GH_TOKEN`.
const PLACEHOLDER: &str = "pi-github-door-placeholder";

/// A request as the stand-in for GitHub saw it.
#[derive(Debug, Clone)]
struct Seen {
    method: String,
    target: String,
    host: String,
    authorization: Option<String>,
    body: Vec<u8>,
}

/// The stand-in for GitHub: where it listens, and what it's seen.
struct GitHub {
    address: SocketAddr,
    seen: Arc<Mutex<Vec<Seen>>>,
}

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// A CA of the tests' own, as PEM, and a server config for GitHub's hosts
/// it signs.
fn github_certificate() -> (String, Arc<ServerConfig>) {
    let ca_key = KeyPair::generate().expect("a key");
    let mut ca = CertificateParams::new(Vec::<String>::new()).expect("params");
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca_cert = ca.self_signed(&ca_key).expect("signed");
    let issuer = Issuer::new(ca, ca_key);
    let key = KeyPair::generate().expect("a key");
    let leaf = CertificateParams::new(vec!["api.github.com".to_owned(), "github.com".to_owned()])
        .expect("params")
        .signed_by(&key, &issuer)
        .expect("signed");
    let mut config = ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_no_client_auth()
        .with_single_cert(
            vec![leaf.der().clone()],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
        )
        .expect("a config");
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    (ca_cert.pem(), Arc::new(config))
}

/// Start the stand-in, answering 401 to any token but `token good`, 200
/// with `{"ok": true}` otherwise.
fn github(config: Arc<ServerConfig>) -> GitHub {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let address = listener.local_addr().expect("bound");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&seen);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let config = Arc::clone(&config);
            let kept = Arc::clone(&kept);
            thread::spawn(move || {
                let connection = ServerConnection::new(config).expect("a connection");
                let mut tls = StreamOwned::new(connection, stream);
                let mut buffer = Vec::new();
                let Ok(head) = http::read_head(&mut tls, &mut buffer) else {
                    return;
                };
                let body =
                    http::read_body(&mut tls, &mut buffer, &head, 1 << 20).unwrap_or_default();
                let authorization = head.header("authorization").map(str::to_owned);
                kept.lock().expect("held").push(Seen {
                    method: head.method.clone(),
                    target: head.target.clone(),
                    host: head.header("host").unwrap_or_default().to_owned(),
                    authorization: authorization.clone(),
                    body,
                });
                let good = matches!(
                    authorization.as_deref(),
                    Some("token good" | "Basic eC1hY2Nlc3MtdG9rZW46Z29vZA==")
                );
                let (status, body) = if good {
                    (200, r#"{"ok":true}"#)
                } else {
                    (401, r#"{"message":"Bad credentials"}"#)
                };
                let _ = write!(
                    tls,
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                tls.conn.send_close_notify();
                let _ = tls.flush();
            });
        }
    });
    GitHub { address, seen }
}

/// The door running, its folder and what it says.
struct Running {
    child: Child,
    folder: tempfile::TempDir,
    github: GitHub,
}

impl Drop for Running {
    fn drop(&mut self) {
        // A door that already ended is only reaped; failing to stop one
        // that hasn't leaves nothing to reap.
        let _ = self.child.kill().and_then(|()| self.child.wait());
    }
}

impl Running {
    fn control(&self) -> PathBuf {
        self.folder.path().join("control.sock")
    }

    fn journal(&self) -> String {
        fs::read_to_string(self.folder.path().join("journal")).unwrap_or_default()
    }

    fn token_file(&self) -> PathBuf {
        self.folder.path().join("token")
    }

    /// The control socket's answer to `ask`.
    fn ask(&self, ask: &Value) -> Value {
        let mut stream = UnixStream::connect(self.control()).expect("the control socket");
        writeln!(stream, "{ask}").expect("asked");
        let mut line = String::new();
        BufReader::new(&stream)
            .read_line(&mut line)
            .expect("answered");
        serde_json::from_str(&line).expect("JSON")
    }

    /// The session `id` opened: its socket and its bundle.
    fn open(&self, id: &str) -> (PathBuf, PathBuf) {
        let answer = self.ask(&json!({"ask": "open", "session": id}));
        assert_eq!(answer["ok"], json!(true), "{answer}");
        (
            PathBuf::from(answer["socket"].as_str().expect("a socket")),
            PathBuf::from(answer["bundle"].as_str().expect("a bundle")),
        )
    }

    fn seen(&self) -> Vec<Seen> {
        self.github.seen.lock().expect("held").clone()
    }
}

/// Start the door, with the stand-in for GitHub behind it and a stand-in
/// gh printing `token`.
fn door(token: &str) -> Running {
    let folder = tempfile::tempdir().expect("a folder");
    let (ca, config) = github_certificate();
    let github = github(config);
    let roots = folder.path().join("roots.pem");
    fs::write(&roots, &ca).expect("written");
    // The system's roots, which the session's bundle starts with; the
    // tests' CA stands in for them.
    let system = folder.path().join("system.pem");
    fs::write(&system, &ca).expect("written");
    fs::write(folder.path().join("token"), format!("{token}\n")).expect("written");
    let gh = folder.path().join("gh");
    fs::write(
        &gh,
        format!(
            "#!/bin/sh\ncat '{}'\n",
            folder.path().join("token").display()
        ),
    )
    .expect("written");
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).expect("made runnable");
    let journal = fs::File::create(folder.path().join("journal")).expect("a journal");
    let address = github.address.to_string();
    let child = Command::new(env!("CARGO_BIN_EXE_pi-github-door"))
        .arg("serve")
        .arg("--control")
        .arg(folder.path().join("control.sock"))
        .arg("--sessions")
        .arg(folder.path().join("sessions"))
        .arg("--system-bundle")
        .arg(&system)
        .arg("--roots")
        .arg(&roots)
        .arg("--gh")
        .arg(&gh)
        .args(["--resolve", &format!("api.github.com={address}")])
        .args(["--resolve", &format!("github.com={address}")])
        .stdout(Stdio::null())
        .stderr(journal)
        .spawn()
        .expect("the door started");
    let running = Running {
        child,
        folder,
        github,
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while UnixStream::connect(running.control()).is_err() {
        assert!(
            Instant::now() < deadline,
            "the door never listened: {}",
            running.journal()
        );
        // Polled, since the door says nothing when it's listening.
        thread::sleep(Duration::from_millis(20));
    }
    running
}

/// An answer: its status and its body.
#[derive(Debug)]
struct Answer {
    status: u16,
    body: String,
}

/// Ask for a tunnel to `target` over `stream`, saying how it was answered.
fn connect(stream: &mut impl ReadWrite, target: &str) -> String {
    write!(
        stream,
        "CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n"
    )
    .expect("asked");
    let mut said = Vec::new();
    let mut byte = [0u8; 1];
    while !said.ends_with(b"\r\n\r\n") {
        if stream.read(&mut byte).expect("answered") == 0 {
            break;
        }
        said.push(byte[0]);
    }
    String::from_utf8_lossy(&said).into_owned()
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

/// A client trusting the roots in `bundle`.
fn client(bundle: &Path) -> Arc<ClientConfig> {
    let mut roots = RootCertStore::empty();
    for der in CertificateDer::pem_file_iter(bundle).expect("a bundle") {
        roots.add(der.expect("a root")).expect("added");
    }
    Arc::new(
        ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )
}

/// `request` sent through a tunnel already open on `stream` to `host`,
/// trusting `bundle`, and how it was answered; an error when TLS failed.
fn through<S: Read + Write>(
    stream: S,
    host: &str,
    bundle: &Path,
    request: &[u8],
) -> io::Result<Answer> {
    let name = ServerName::try_from(host.to_owned()).expect("a name");
    let connection = ClientConnection::new(client(bundle), name).expect("a connection");
    let mut tls = StreamOwned::new(connection, stream);
    tls.write_all(request)?;
    tls.flush()?;
    let mut answer = Vec::new();
    match tls.read_to_end(&mut answer) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof && !answer.is_empty() => {}
        Err(error) => return Err(error),
    }
    let text = String::from_utf8_lossy(&answer).into_owned();
    let status = text
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let body = text
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_owned())
        .unwrap_or_default();
    Ok(Answer { status, body })
}

/// `request` sent to `host` through the session's socket.
fn call(socket: &Path, bundle: &Path, host: &str, request: &str) -> Answer {
    let mut stream = UnixStream::connect(socket).expect("the session's socket");
    let said = connect(&mut stream, &format!("{host}:443"));
    assert!(said.starts_with("HTTP/1.1 200"), "{said}");
    through(stream, host, bundle, request.as_bytes()).expect("answered")
}

fn get(path: &str, authorization: Option<&str>) -> String {
    let authorization = authorization
        .map(|value| format!("Authorization: {value}\r\n"))
        .unwrap_or_default();
    format!(
        "GET {path} HTTP/1.1\r\nHost: api.github.com\r\n{authorization}User-Agent: test\r\n\r\n"
    )
}

fn post(path: &str, host: &str, body: &str) -> String {
    format!(
        "POST {path} HTTP/1.1\r\nHost: {host}\r\nAuthorization: token {PLACEHOLDER}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

#[test]
fn a_read_reaches_github_with_the_token_in_the_placeholders_place() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let answer = call(
        &socket,
        &bundle,
        "api.github.com",
        &get("/user?x=1", Some(&format!("token {PLACEHOLDER}"))),
    );
    assert_eq!(answer.status, 200, "{answer:?} {}", running.journal());
    assert_eq!(answer.body, r#"{"ok":true}"#);
    let seen = running.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].authorization.as_deref(), Some("token good"));
    assert_eq!(seen[0].host, "api.github.com");
    assert_eq!(seen[0].target, "/user?x=1");
    let journal = running.journal();
    assert!(
        journal.contains("pi-github-door: passed session=s1 claimed-session=")
            && journal.contains("method=GET host=api.github.com path=/user status=200"),
        "{journal}"
    );
    assert!(
        !journal.contains("good"),
        "the token is never said: {journal}"
    );
}

#[test]
fn a_read_without_a_credential_is_sent_with_the_token_too() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    assert_eq!(
        call(&socket, &bundle, "api.github.com", &get("/user", None)).status,
        200
    );
    assert_eq!(
        running.seen()[0].authorization.as_deref(),
        Some("token good")
    );
}

#[test]
fn a_refused_call_never_reaches_github_and_names_its_route() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let merge = format!(
        "PUT /repos/o/r/pulls/1/merge HTTP/1.1\r\nHost: api.github.com\r\n\
         Authorization: token {PLACEHOLDER}\r\nContent-Length: 2\r\n\r\n{{}}"
    );
    let answer = call(&socket, &bundle, "api.github.com", &merge);
    assert_eq!(answer.status, 403);
    assert!(
        answer.body.contains("review_offer merge"),
        "{}",
        answer.body
    );
    let push = post("/o/r.git/git-receive-pack", "github.com", "0000");
    let answer = call(&socket, &bundle, "github.com", &push);
    assert_eq!(answer.status, 403);
    assert!(answer.body.contains("work tool"), "{}", answer.body);
    assert!(running.seen().is_empty(), "{:?}", running.seen());
    let journal = running.journal();
    assert!(journal.contains("refused why=merge "), "{journal}");
    assert!(journal.contains("refused why=receive-pack "), "{journal}");
}

#[test]
fn merge_nets_answer_reaches_github_and_another_status_never_does() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let head = "0123456789abcdef0123456789abcdef01234567";
    let path = format!("/repos/o/r/statuses/{head}");
    let other = json!({"state": "success", "context": "ci/build"}).to_string();
    let answer = call(
        &socket,
        &bundle,
        "api.github.com",
        &post(&path, "api.github.com", &other),
    );
    assert_eq!(
        answer.status, 403,
        "a status under another name wasn't refused: {answer:?}"
    );
    assert!(
        answer.body.contains("merge-net/ready"),
        "the refusal doesn't name the one status the door carries: {}",
        answer.body
    );
    assert!(
        running.seen().is_empty(),
        "a refused status reached GitHub: {:?}",
        running.seen()
    );
    let yes = json!({
        "state": "success",
        "context": "merge-net/ready",
        "description": "ready said yes to 0123456789ab, with main at fedcba987654",
    })
    .to_string();
    let answer = call(
        &socket,
        &bundle,
        "api.github.com",
        &post(&path, "api.github.com", &yes),
    );
    assert_eq!(
        answer.status, 200,
        "merge-net's answer on a commit was refused: {answer:?}"
    );
    let seen = running.seen();
    assert_eq!(
        seen.len(),
        1,
        "GitHub saw something other than the one answer: {seen:?}"
    );
    assert_eq!(
        (seen[0].method.as_str(), seen[0].target.as_str()),
        ("POST", path.as_str()),
        "the answer reached GitHub by another method or at another path"
    );
    assert_eq!(
        seen[0].body,
        yes.as_bytes(),
        "the answer reached GitHub changed"
    );
    let journal = running.journal();
    assert!(
        journal.contains("refused why=not-allowed "),
        "the journal doesn't say the other status was refused: {journal}"
    );
    assert!(
        journal.lines().any(|line| line.contains("passed ")
            && line.contains(&path)
            && line.contains("status=200")),
        "the journal doesn't name the repository and the commit the answer was written on: \
         {journal}"
    );
}

#[test]
fn a_mutation_named_for_another_is_refused_by_its_field() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let harm = "mutation addSubIssue { deleteRepository(input: {repositoryId: \"R\"}) \
        { clientMutationId } }";
    let body = json!({ "query": harm }).to_string();
    let answer = call(
        &socket,
        &bundle,
        "api.github.com",
        &post("/graphql", "api.github.com", &body),
    );
    assert_eq!(answer.status, 403, "{answer:?}");
    assert!(
        running.seen().is_empty(),
        "a refused mutation never reaches GitHub"
    );
    assert!(
        running.journal().contains("refused why=mutation "),
        "{}",
        running.journal()
    );
    assert!(
        running
            .journal()
            .contains("fields=mutation:deleteRepository"),
        "{}",
        running.journal()
    );
}

#[test]
fn a_listed_mutation_and_a_query_pass() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let position = "mutation { updateProjectV2ItemPosition(input: {projectId: \"P\", \
        itemId: \"I\"}) { clientMutationId } }";
    let reorder = json!({ "query": position }).to_string();
    assert_eq!(
        call(
            &socket,
            &bundle,
            "api.github.com",
            &post("/graphql", "api.github.com", &reorder)
        )
        .status,
        200
    );
    let query = json!({"query": "query { viewer { login } }"}).to_string();
    assert_eq!(
        call(
            &socket,
            &bundle,
            "api.github.com",
            &post("/graphql", "api.github.com", &query)
        )
        .status,
        200
    );
    let seen = running.seen();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].body, reorder.as_bytes());
    assert!(
        running
            .journal()
            .contains("fields=mutation:updateProjectV2ItemPosition status=200"),
        "{}",
        running.journal()
    );
}

#[test]
fn any_credential_but_the_placeholder_is_refused() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let answer = call(
        &socket,
        &bundle,
        "api.github.com",
        &get("/user", Some("token ghp_someone_elses")),
    );
    assert_eq!(answer.status, 403);
    assert!(
        running.seen().is_empty(),
        "another credential never reaches GitHub"
    );
    assert!(
        running.journal().contains("refused why=authorization "),
        "{}",
        running.journal()
    );
}

#[test]
fn a_401_reads_the_token_again_and_tries_once_more() {
    let running = door("stale");
    let (socket, bundle) = running.open("s1");
    let first = call(&socket, &bundle, "api.github.com", &get("/user", None));
    assert_eq!(first.status, 401, "the same token isn't tried twice");
    assert_eq!(running.seen().len(), 1);
    fs::write(running.token_file(), "good\n").expect("written");
    let second = call(&socket, &bundle, "api.github.com", &get("/user", None));
    assert_eq!(second.status, 200, "{second:?}");
    let seen = running.seen();
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[1].authorization.as_deref(), Some("token stale"));
    assert_eq!(seen[2].authorization.as_deref(), Some("token good"));
}

#[test]
fn git_fetch_carries_the_token_as_git_sends_one() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let basic =
        base64::engine::general_purpose::STANDARD.encode(format!("x-access-token:{PLACEHOLDER}"));
    let fetch = format!(
        "POST /o/r.git/git-upload-pack HTTP/1.1\r\nHost: github.com\r\n\
         Authorization: Basic {basic}\r\nTransfer-Encoding: chunked\r\n\r\n\
         4\r\n0000\r\n0\r\n\r\n"
    );
    assert_eq!(
        call(&socket, &bundle, "github.com", &fetch).status,
        200,
        "{}",
        running.journal()
    );
    let seen = running.seen();
    assert_eq!(seen[0].host, "github.com");
    assert_eq!(seen[0].body, b"0000", "chunks joined");
    assert_eq!(seen[0].method, "POST");
}

#[test]
fn another_host_is_tunnelled_untouched_and_unsaid() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let echo = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let address = echo.local_addr().expect("bound");
    thread::spawn(move || {
        let (mut stream, _) = echo.accept().expect("accepted");
        let mut said = [0u8; 5];
        stream.read_exact(&mut said).expect("read");
        stream.write_all(&said).expect("echoed");
    });
    let mut stream = UnixStream::connect(&socket).expect("the session's socket");
    assert!(
        connect(&mut stream, &address.to_string()).starts_with("HTTP/1.1 200"),
        "another host's tunnel opens"
    );
    stream.write_all(b"hello").expect("sent");
    let mut back = [0u8; 5];
    stream.read_exact(&mut back).expect("echoed");
    assert_eq!(&back, b"hello");
    drop(stream);
    assert!(
        !running.journal().contains("127.0.0.1"),
        "{}",
        running.journal()
    );
}

#[test]
fn one_sessions_bundle_doesnt_trust_anothers_door() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let (_, other_bundle) = running.open("s2");
    let mut stream = UnixStream::connect(&socket).expect("the session's socket");
    assert!(
        connect(&mut stream, "api.github.com:443").starts_with("HTTP/1.1 200"),
        "GitHub's tunnel opens"
    );
    assert!(
        through(
            stream,
            "api.github.com",
            &other_bundle,
            get("/user", None).as_bytes()
        )
        .is_err(),
        "another session's door isn't trusted"
    );
    assert!(
        running.seen().is_empty(),
        "a call to an untrusted door never reaches GitHub"
    );
}

#[test]
fn github_on_another_port_is_refused() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let mut stream = UnixStream::connect(&socket).expect("the session's socket");
    assert!(
        connect(&mut stream, "api.github.com:8443").starts_with("HTTP/1.1 403"),
        "GitHub on another port is refused"
    );
    assert!(
        running.journal().contains("refused why=port "),
        "{}",
        running.journal()
    );
}

#[test]
fn open_prints_the_sessions_folder_for_the_harness() {
    let running = door("good");
    let opened = |session: &str| {
        Command::new(env!("CARGO_BIN_EXE_pi-github-door"))
            .args(["open", session, "--control"])
            .arg(running.control())
            .output()
            .expect("open ran")
    };
    let output = opened("s1");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let folder = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    assert_eq!(folder, running.folder.path().join("sessions/s1"));
    assert!(
        folder.join("door.sock").exists() && folder.join("bundle.pem").exists(),
        "the folder holds the socket and the bundle"
    );
    let refused = opened("../x");
    assert!(
        !refused.status.success(),
        "a session's id that could leave its folder is refused"
    );
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("open"),
        "the refusal says it was an open"
    );
}

#[test]
fn a_door_holding_its_most_gives_back_the_session_asked_for_least_lately() {
    let running = door("good");
    let (kept, _) = running.open("kept");
    let (stalest, _) = running.open("s0");
    for each in 1..255 {
        running.open(&format!("s{each}"));
    }
    running.open("kept");
    let (newest, _) = running.open("newest");
    assert!(
        newest.exists() && kept.exists(),
        "the newest and the one asked for again stay"
    );
    assert!(!stalest.exists(), "s0 was given back");
    assert!(
        running.journal().contains("gave-back session=s0 "),
        "{}",
        running.journal()
    );
}

#[test]
fn a_session_opens_once_closes_and_is_lifted_by_name() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    assert_eq!(
        running.open("s1"),
        (socket.clone(), bundle.clone()),
        "an open is idempotent"
    );
    let text = fs::read_to_string(&bundle).expect("a bundle");
    assert_eq!(
        text.matches("BEGIN CERTIFICATE").count(),
        2,
        "the system's roots and its own"
    );
    assert_eq!(
        fs::metadata(socket.parent().expect("a folder"))
            .expect("there")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        running.ask(&json!({"ask": "lift", "session": "s1"}))["ok"],
        json!(true)
    );
    assert_eq!(
        running.ask(&json!({"ask": "close", "session": "s1"}))["ok"],
        json!(true)
    );
    assert!(!socket.exists(), "a closed session's socket is gone");
    assert_eq!(
        running.ask(&json!({"ask": "lift", "session": "s1"}))["ok"],
        json!(false)
    );
    assert_eq!(
        running.ask(&json!({"ask": "open", "session": "../x"}))["ok"],
        json!(false)
    );
}

/// A relay for the session socket `socket`, started as a fence's shell
/// starts it, and the process it watches, which ends it once killed.
fn relay_for(socket: &Path) -> (Child, u16) {
    let watched = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("a process to watch");
    let output = Command::new(env!("CARGO_BIN_EXE_pi-github-door"))
        .args(["relay", "--socket"])
        .arg(socket)
        .args(["--while", &watched.id().to_string()])
        .output()
        .expect("the relay");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let port = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("a port");
    (watched, port)
}

/// What a client of the relay at `port` hears back for `asked`, sent
/// whole, once the relay closes.
fn ask_relay(port: u16, asked: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
    // A relay that never answers fails the test rather than hanging it.
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .expect("a timeout");
    stream.write_all(asked.as_bytes()).expect("asked");
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    said
}

#[test]
fn the_relay_carries_plain_http_straight_out_one_request_a_connection_but_never_githubs() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let (mut watched, port) = relay_for(&socket);
    let far = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let address = far.local_addr().expect("bound").to_string();
    let seen = thread::spawn(move || {
        let (mut stream, _) = far.accept().expect("accepted");
        // Long enough for a loaded machine to say the one request.
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("a timeout");
        let mut buffer = Vec::new();
        let head = http::read_head(&mut stream, &mut buffer).expect("a head");
        let body = http::read_body(&mut stream, &mut buffer, &head, 1024).expect("a body");
        // Whatever comes after the one request, until the relay goes quiet
        // well past the client's second.
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .expect("a timeout");
        let _ = stream.read_to_end(&mut buffer);
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nplain")
            .expect("said");
        (head, body, buffer)
    });
    // As Ruby's Net::HTTP asks a proxy, which dev drives, with a hop's
    // own header, the length and Host named in Connection, as a request
    // smuggled past a proxy that honoured them would be, another host in
    // Host, and the fence's placeholder for the token.
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .expect("a timeout");
    write!(
        stream,
        "POST http://{address}/gems?x=1#top HTTP/1.1\r\nHost: elsewhere.example\r\n\
         Proxy-Connection: keep-alive\r\nConnection: keep-alive, X-Hop, Content-Length, Host\r\n\
         X-Hop: 1\r\nKeep-Alive: 300\r\nProxy-Authorization: Basic eDp5\r\n\
         Authorization: token {PLACEHOLDER}\r\nAccept: */*\r\nContent-Length: 3\r\n\r\na=1"
    )
    .expect("asked");
    // A second request, written on its own once the first is out, so a
    // relay that spliced the connection through would pass it on.
    thread::sleep(Duration::from_millis(200));
    write!(
        stream,
        "GET http://{address}/again HTTP/1.1\r\nHost: {address}\r\n\r\n"
    )
    .expect("asked again");
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    assert!(
        said.starts_with("HTTP/1.1 200") && said.ends_with("plain"),
        "{said}"
    );
    let (head, body, after) = seen.join().expect("the far end");
    assert_eq!(
        (head.method.as_str(), head.target.as_str()),
        ("POST", "/gems?x=1"),
        "the far end wasn't asked in origin form, without the fragment"
    );
    assert_eq!(body, b"a=1", "the body didn't arrive whole");
    assert_eq!(head.header("Content-Length"), Some("3"));
    assert_eq!(head.count("Transfer-Encoding"), 0);
    assert!(
        after.is_empty(),
        "more than the one request reached the host: {}",
        String::from_utf8_lossy(&after)
    );
    assert_eq!(
        head.header("Host"),
        Some(address.as_str()),
        "the host asked isn't the one the address named"
    );
    assert_eq!(head.header("Accept"), Some("*/*"));
    assert_eq!(
        head.header("Authorization"),
        Some(format!("token {PLACEHOLDER}").as_str()),
        "plain HTTP leaves with the placeholder, never the token, which the door alone holds"
    );
    assert_eq!(
        head.header("Connection"),
        Some("close"),
        "one request per connection, so a second can't reach this host meant for another"
    );
    for hop in [
        "Proxy-Connection",
        "Keep-Alive",
        "X-Hop",
        "Proxy-Authorization",
    ] {
        assert_eq!(head.count(hop), 0, "{hop} went past the relay");
    }
    for host in [
        "api.github.com",
        "GitHub.com",
        "codeload.github.com:80",
        "uploads.github.com.",
        "[github.com]:8080",
    ] {
        let said = ask_relay(
            port,
            &format!("GET http://{host}/ HTTP/1.1\r\nHost: {host}\r\n\r\n"),
        );
        assert!(
            said.starts_with("HTTP/1.1 403"),
            "plain HTTP to {host} wasn't refused: {said}"
        );
    }
    for asked in [
        "GET /gems HTTP/1.1\r\nHost: rubygems.org\r\n\r\n",
        "GET http://user@rubygems.org/ HTTP/1.1\r\nHost: rubygems.org\r\n\r\n",
        "GET https://rubygems.org/ HTTP/1.1\r\nHost: rubygems.org\r\n\r\n",
        "GET http://api.github.com:80:80/ HTTP/1.1\r\nHost: rubygems.org\r\n\r\n",
        "GET http://rubygems.org/ HTTP/1.0\r\nHost: rubygems.org\r\n\r\n",
        "CONNECT rubygems.org HTTP/1.1\r\nHost: rubygems.org\r\n\r\n",
    ] {
        let said = ask_relay(port, asked);
        assert!(
            said.starts_with("HTTP/1.1 400"),
            "{asked:?} wasn't refused: {said}"
        );
    }
    let _ = watched.kill();
    let _ = watched.wait();
}

/// How long a host that ignores the close holds the connection, well past
/// [`ANSWERED_WITHIN`], so a relay that waits on it fails the test.
const HELD: Duration = Duration::from_secs(10);
/// How soon a client hears an answer whose framing ends it.
const ANSWERED_WITHIN: Duration = Duration::from_secs(5);

/// A host on localhost that reads one request, answers `answer`, and
/// holds the connection `lingers` before closing it; the address it
/// listens on, and the request's body once read.
fn far_end(answer: &[u8], lingers: Duration) -> (String, mpsc::Receiver<Vec<u8>>) {
    let far = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let address = far.local_addr().expect("bound").to_string();
    let answer = answer.to_vec();
    let (seen, body) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = far.accept().expect("accepted");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("a timeout");
        let mut buffer = Vec::new();
        let head = http::read_head(&mut stream, &mut buffer).expect("a head");
        let read = http::read_body(&mut stream, &mut buffer, &head, 1024).expect("a body");
        let _ = seen.send(read);
        let _ = stream.write_all(&answer);
        // Held open as long as the case says, so the relay must end an
        // answer framed to close on its own rather than on the host.
        thread::sleep(lingers);
    });
    (address, body)
}

/// What a client of the relay at `port` hears for a `method` request to
/// `address`, and how long it took.
fn timed_ask(port: u16, method: &str, address: &str) -> (String, Duration) {
    let started = std::time::Instant::now();
    let said = ask_relay(
        port,
        &format!("{method} http://{address}/ HTTP/1.1\r\nHost: {address}\r\n\r\n"),
    );
    (said, started.elapsed())
}

/// One framing case: what's asked, what the host answers and how long it
/// holds on, the status heard, how the client's answer ends, and what it
/// holds and doesn't, lower-cased.
type FramingCase = (
    &'static str,
    &'static [u8],
    Duration,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

#[test]
fn the_relay_frames_each_kind_of_answer_by_what_it_says() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let (mut watched, port) = relay_for(&socket);
    for (method, answer, held, status, ending, holds, lacks) in framing_cases() {
        let (address, _) = far_end(answer, held);
        let (said, took) = timed_ask(port, method, &address);
        let case = String::from_utf8_lossy(answer);
        assert!(
            took < ANSWERED_WITHIN,
            "the client waited on a host that never closed: {case:?}"
        );
        assert!(
            said.starts_with(&format!("HTTP/1.1 {status} ")),
            "{case:?}: {said:?}"
        );
        assert!(said.ends_with(ending), "{case:?}: {said:?}");
        let lower = said.to_ascii_lowercase();
        assert!(lower.contains("\r\nconnection: close\r\n"), "{said:?}");
        for held in holds {
            assert!(lower.contains(held), "{case:?} lost {held}: {said:?}");
        }
        for lacked in lacks {
            assert!(!lower.contains(lacked), "{case:?} kept {lacked}: {said:?}");
        }
    }
    let _ = watched.kill();
    let _ = watched.wait();
}

/// Each kind of answer a host gives, and how the relay must frame it.
fn framing_cases() -> [FramingCase; 9] {
    // A host's answer with a second smuggled behind it, where the first
    // has no body: a client that read on would take the second as its own.
    [
        (
            "HEAD",
            b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nHTTP/1.1 200 OK\r\n\r\nsmuggled",
            HELD,
            "200",
            "\r\n\r\n",
            &["content-length: 5"],
            &["smuggled"],
        ),
        (
            "GET",
            b"HTTP/1.1 204 No Content\r\n\r\nHTTP/1.1 200 OK\r\n\r\nsmuggled",
            HELD,
            "204",
            "\r\n\r\n",
            &[],
            &["smuggled", "content-length"],
        ),
        (
            "GET",
            b"HTTP/1.1 304 Not Modified\r\nContent-Length: 9\r\n\r\n\
              HTTP/1.1 200 OK\r\n\r\nsmuggled",
            HELD,
            "304",
            "\r\n\r\n",
            &[],
            &["smuggled"],
        ),
        // Framed anew: the host's size extension, trailer and length go,
        // and nothing after the last chunk is copied.
        (
            "GET",
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 99\r\n\r\n\
              2;x=y\r\nok\r\n0\r\nX-T: 1\r\n\r\nHTTP/1.1 200 OK\r\n\r\n",
            HELD,
            "200",
            "\r\n\r\n2\r\nok\r\n0\r\n\r\n",
            &["transfer-encoding: chunked"],
            &["content-length", "x-t", "x=y"],
        ),
        // A coding under the chunks is said, so the client undoes it.
        (
            "GET",
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip, Chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n",
            HELD,
            "200",
            "\r\n\r\n2\r\nok\r\n0\r\n\r\n",
            &["transfer-encoding: gzip, chunked"],
            &[],
        ),
        (
            "GET",
            concat!(
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 100 Continue\r\n\r\n",
                "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok",
            )
            .as_bytes(),
            HELD,
            "200",
            "\r\n\r\nok",
            &[],
            &["100 continue"],
        ),
        (
            "GET",
            b"HTTP/1.1 103 Early Hints\r\nLink: </a>\r\n\r\nHTTP/1.1 100 Continue\r\n\r\n\
              HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok",
            HELD,
            "200",
            "\r\n\r\nok",
            &[],
            &["103", "link:", "100 continue"],
        ),
        (
            "GET",
            b"HTTP/1.1 200 OK\r\nConnection: X-Secret, Content-Length\r\nX-Secret: s\r\n\
              X-Kept: k\r\nContent-Length: 2\r\n\r\nok",
            HELD,
            "200",
            "\r\n\r\nok",
            &["x-kept: k", "content-length: 2"],
            &["x-secret"],
        ),
        (
            "GET",
            b"HTTP/1.1 200 OK\r\n\r\nuntil it closes",
            Duration::ZERO,
            "200",
            "\r\n\r\nuntil it closes",
            &[],
            &[],
        ),
    ]
}

#[test]
fn the_relay_says_502_for_a_host_that_fails_before_its_answer_and_cuts_one_that_fails_midway() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let (mut watched, port) = relay_for(&socket);
    let interim = b"HTTP/1.1 100 Continue\r\n\r\n".repeat(9);
    let cases: [(&[u8], &str); 6] = [
        (
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\n\r\nxx",
            "transfer coding the relay doesn't carry",
        ),
        (b"", "closed without answering"),
        (b"nonsense\r\n\r\n", "gave an answer that won't parse"),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Length: 3\r\n\r\nok",
            "length isn't one number",
        ),
        (
            b"HTTP/1.1 200 OK\r\nContent-Length: two\r\n\r\n",
            "length isn't one number",
        ),
        (&interim, "more than 8 interim answers"),
    ];
    for (answer, why) in cases {
        let (address, _) = far_end(answer, Duration::ZERO);
        let (said, _) = timed_ask(port, "GET", &address);
        assert!(
            said.starts_with("HTTP/1.1 502") && said.contains(why) && said.contains(&address),
            "{:?} wasn't said as {why}: {said}",
            String::from_utf8_lossy(answer)
        );
    }
    // A host that closes partway through its body: the client is reset,
    // never handed what looks like a whole answer or an orderly end.
    let (address, _) = far_end(
        b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nok",
        Duration::ZERO,
    );
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .expect("a timeout");
    write!(
        stream,
        "GET http://{address}/ HTTP/1.1\r\nHost: {address}\r\n\r\n"
    )
    .expect("asked");
    let mut heard = Vec::new();
    let ended = stream.read_to_end(&mut heard);
    let said = String::from_utf8_lossy(&heard);
    assert!(
        matches!(&ended, Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset),
        "a host cut off midway ended as {ended:?}, not a reset, after {said:?}"
    );
    let _ = watched.kill();
    let _ = watched.wait();
}

#[test]
fn the_relay_passes_back_one_answer_framed_to_close_and_says_why_it_refuses() {
    let running = door("good");
    let (socket, _) = running.open("s1");
    let (mut watched, port) = relay_for(&socket);
    // A host that would keep the connection, answers twice, and never
    // closes: the client hears the first answer alone, told the
    // connection closes, as soon as it's whole.
    let (address, seen) = far_end(
        b"HTTP/1.1 200 OK\r\nConnection: keep-alive\r\nKeep-Alive: timeout=60\r\n\
          Content-Length: 2\r\n\r\nok\
          HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nmore",
        HELD,
    );
    // A client that waits to be told to go on before its body, as curl
    // and Net::HTTP may.
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .expect("a timeout");
    write!(
        stream,
        "PUT http://{address}/up HTTP/1.1\r\nHost: {address}\r\nExpect: 100-continue\r\n\
         Transfer-Encoding: chunked\r\n\r\n"
    )
    .expect("asked");
    let mut go_on = [0u8; 25];
    stream.read_exact(&mut go_on).expect("told to go on");
    assert_eq!(&go_on, b"HTTP/1.1 100 Continue\r\n\r\n");
    stream.write_all(b"2\r\nup\r\n0\r\n\r\n").expect("the body");
    let started = std::time::Instant::now();
    let mut said = String::new();
    stream.read_to_string(&mut said).expect("answered");
    assert!(
        started.elapsed() < ANSWERED_WITHIN,
        "the client waited on a host that never closed"
    );
    assert!(said.starts_with("HTTP/1.1 200 OK\r\n"), "{said}");
    assert!(
        said.ends_with("\r\n\r\nok"),
        "more than the one answer: {said}"
    );
    let said = said.to_ascii_lowercase();
    assert!(said.contains("\r\nconnection: close\r\n"), "{said}");
    assert!(
        !said.contains("keep-alive"),
        "the host's keep-alive came back: {said}"
    );
    assert_eq!(seen.recv().expect("the far end"), b"up");
    refusals_say_why(port);
    let _ = watched.kill();
    let _ = watched.wait();
}

/// Each refusal the relay at `port` gives says why, the client hearing it
/// whole even with its body still arriving.
fn refusals_say_why(port: u16) {
    let closed = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let gone = closed.local_addr().expect("bound").to_string();
    drop(closed);
    let big = 64 * 1024 * 1024 + 1;
    for (asked, status, why) in [
        (
            format!(
                "PUT http://{gone}/ HTTP/1.1\r\nHost: x\r\nExpect: 100-continue\r\n\
                 Content-Length: {big}\r\n\r\n"
            ),
            "413",
            "64 MiB",
        ),
        (
            format!("PUT http://{gone}/ HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: gzip\r\n\r\n"),
            "400",
            "other than chunked",
        ),
        // A host is reached only once the body is read, so this one is
        // said gone after it.
        (
            format!("PUT http://{gone}/ HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\n"),
            "502",
            gone.as_str(),
        ),
        (
            "GET https://rubygems.org/ HTTP/1.1\r\nHost: x\r\n\r\n".to_owned(),
            "400",
            "CONNECT",
        ),
        (
            "GET http://user@rubygems.org/ HTTP/1.1\r\nHost: x\r\n\r\n".to_owned(),
            "400",
            "user",
        ),
        (
            "PUT http://rubygems.org/ HTTP/1.1\r\nHost: x\r\nExpect: tea\r\n\r\n".to_owned(),
            "417",
            "100-continue",
        ),
    ] {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
        stream
            .set_read_timeout(Some(Duration::from_secs(20)))
            .expect("a timeout");
        stream.write_all(asked.as_bytes()).expect("asked");
        // A megabyte of the body behind the head, still arriving.
        let _ = stream.write_all(&vec![b'x'; 1024 * 1024]);
        let mut said = String::new();
        stream
            .read_to_string(&mut said)
            .expect("answered, not reset");
        assert!(
            said.starts_with(&format!("HTTP/1.1 {status}")) && said.contains(why),
            "{asked:?} wasn't told {status} for {why}: {said}"
        );
        assert!(
            !said.contains("100 Continue"),
            "{asked:?} was told to send a body it was then refused: {said}"
        );
    }
}

#[test]
fn the_relay_sends_githubs_hosts_to_the_door_and_the_rest_straight_out() {
    let running = door("good");
    let (socket, bundle) = running.open("s1");
    let (mut watched, port) = relay_for(&socket);
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
    assert!(
        connect(&mut stream, "api.github.com:443").starts_with("HTTP/1.1 200"),
        "GitHub's tunnel opens through the relay"
    );
    let answer = through(
        stream,
        "api.github.com",
        &bundle,
        get("/user", None).as_bytes(),
    )
    .expect("answered");
    assert_eq!(answer.status, 200, "{answer:?} {}", running.journal());
    let echo = TcpListener::bind(("127.0.0.1", 0)).expect("a port");
    let address = echo.local_addr().expect("bound");
    thread::spawn(move || {
        let (mut stream, _) = echo.accept().expect("accepted");
        stream.write_all(b"straight").expect("said");
    });
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the relay");
    assert!(
        connect(&mut stream, &address.to_string()).starts_with("HTTP/1.1 200"),
        "another host's tunnel opens through the relay"
    );
    let mut said = [0u8; 8];
    stream.read_exact(&mut said).expect("read");
    assert_eq!(&said, b"straight");
    let _ = watched.kill();
    let _ = watched.wait();
    let deadline = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect(("127.0.0.1", port)).is_ok() {
        assert!(
            Instant::now() < deadline,
            "the relay outlived the process it watched"
        );
        // Polled, since the relay looks for it every 2 s and says nothing.
        thread::sleep(Duration::from_millis(100));
    }
}
