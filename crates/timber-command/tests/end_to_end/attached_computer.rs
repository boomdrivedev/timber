//! A computer that is attached to its drive's account, end to end: the built
//! binary publishes into the registry that the cloud names for the drive, and
//! applies by a start that a launch hands on. The registry is a real one behind a
//! gate that takes no request without the token of the cloud's token service, which
//! gives one for the computer's statement alone. The serving process is the test's
//! own, on the socket in timber's state folder: it names the registry and gives the
//! statement, and timber's own lead answers every other ask.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use timber_command::commands::serve::drive_store::Leading;
use timber_command::profiles::drive_store::drive::open::HOST_TOML;
use timber_command::profiles::drive_store::drive::protocol::{Answer, Ask, Asked, Hello, SOCKET};

use crate::own_computer::{answered, command, Host, STUDIO};
use crate::registry::{Kind, Proxy, Server};
use crate::starts;

/// The computer's statement, and the token that the cloud gives for it.
const STATEMENT: &str = "statement-of-the-computer";
const TOKEN: &str = "token-of-the-computer";

/// The registry behind a gate that is the cloud's token service too.
fn signed_in_registry(server: &Server) -> Proxy {
    Proxy::answering(server, |port, asked| {
        let is_json = "content-type: application/json".to_string();
        if asked.path.starts_with("/token") {
            let form = String::from_utf8_lossy(&asked.body);
            let signed = form
                .split('&')
                .any(|pair| pair == format!("refresh_token={STATEMENT}"));
            return Some(match signed {
                true => (200, is_json, json!({ "token": TOKEN }).to_string()),
                false => (404, is_json, "{}".into()),
            });
        }
        if asked.authorization.as_deref() == Some(&format!("Bearer {TOKEN}")) {
            return None;
        }
        let realm = format!("http://127.0.0.1:{port}/token");
        let asks = format!("www-authenticate: Bearer realm=\"{realm}\",service=\"registry\"");
        Some((401, asks, "{}".into()))
    })
}

/// The serving process of the computer whose state folder is `state`, which names
/// `127.0.0.1:<port>/acme` as the drive's hosted registry and gives the statement for
/// the cloud there; the origin of each statement that it was asked.
fn serving(state: &Path, port: u16) -> Arc<Mutex<Vec<String>>> {
    fs::create_dir_all(state).unwrap();
    fs::set_permissions(state, fs::Permissions::from_mode(0o700)).unwrap();
    let listener = UnixListener::bind(state.join(SOCKET)).unwrap();
    let leading = Arc::new(Leading::new(state, None).unwrap());
    let statements = Arc::new(Mutex::new(Vec::new()));
    let kept = statements.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let (leading, kept) = (leading.clone(), kept.clone());
            std::thread::spawn(move || {
                // An asker that has its answer closes the connection.
                let _ = answers(stream.unwrap(), &leading, port, &kept);
            });
        }
    });
    statements
}

fn answers(
    mut stream: UnixStream,
    leading: &Leading,
    port: u16,
    statements: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    let hello = serde_json::to_string(&Hello::of("", true))?;
    writeln!(stream, "{hello}")?;
    for line in BufReader::new(stream.try_clone()?).lines() {
        let asked: Asked = serde_json::from_str(&line?)?;
        let answer = match &asked.ask {
            Ask::Registry => Ok(json!({
                "name": format!("127.0.0.1:{port}/acme"),
                "path": "shop",
                "hosted": true,
            })),
            Ask::RegistryStatement { origin } => {
                statements.lock().unwrap().push(origin.clone());
                Ok(STATEMENT.into())
            }
            _ => leading.ask(asked),
        };
        writeln!(stream, "{}", serde_json::to_string(&Answer { answer })?)?;
    }
    Ok(())
}

/// The account's folder of the computer whose configuration is in `config`, which
/// attaches the drive `d1`.
fn attach(config: &Path) {
    let account = config.join("flume/accounts/acc-a");
    fs::create_dir_all(&account).unwrap();
    let attachment = weir_attach::Attachment {
        host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        account_id: "acc-a".into(),
        cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
        drives: vec![weir_attach::Drive {
            id: "d1".into(),
            name: None,
            stores: vec!["timber".into()],
        }],
        tools: Default::default(),
    };
    weir_attach::write_attachment(&account.join(HOST_TOML), &attachment).unwrap();
}

// Requirement: An attached host's reader signs in to the hosted registry

/// A launch hands on a start. The deploy's program runs in the folder made for the
/// version, which is not the checkout that the command was started in, and the
/// version is read from the drive's registry with the computer's own sign-in.
#[test]
fn a_deploy_in_its_versions_folder_reads_the_version_as_the_attached_computer() {
    let server = Server::start(Kind::Zot);
    let registry = signed_in_registry(&server);
    let cloud = format!("http://127.0.0.1:{}", registry.port);
    let host = Host::new();
    let root = host.scratch.path();
    host.signs_as(STUDIO);
    host.deploys_at_the_revision();
    attach(&root.join("config"));
    let state = root.join("state/timber");
    let statements = serving(&state, registry.port);
    let repo = &host.scratch.repo;
    let deploy = fs::read_to_string(repo.path.join("deploy.sh")).unwrap();
    repo.write("deploy.sh", &format!("{deploy}pwd -P > \"$1.at\"\n"));
    let landed = host.land("feat: the site");

    let timber = |args: &[&str]| -> Value {
        let args = [args, &["--json"]].concat();
        let mut command = command(&root, &repo.path, &args);
        command
            .env("TIMBER_CLOUD", &cloud)
            .env_remove("DOCKER_CONFIG");
        let (code, json) = answered(command);
        assert_eq!(code, Some(0), "{args:?}: {json}");
        json
    };
    let published = timber(&["publish", &landed, "--drive", "d1"]);
    let offered = &published["value"]["components"][0]["value"];
    let text = |name: &str| offered[name].as_str().unwrap().to_string();
    let (version, index) = (text("version"), text("index"));
    timber(&["follow", &version, "--drive", "d1"]);

    let start = {
        let store = starts::store(&state, Some("d1"), &repo.path);
        starts::started(&store, "repository", "production")
    };
    let file = root.join("launch.json");
    let params = json!({
        "drive": "d1",
        "component": "repository",
        "installation": "production",
        "start": start,
    });
    fs::write(&file, params.to_string()).unwrap();
    registry.passed();
    statements.lock().unwrap().clear();
    let applied = timber(&["apply", "--yes", "--params", file.to_str().unwrap()]);

    assert_eq!(applied["start"], start.as_str(), "{applied}");
    assert_eq!(applied["value"]["applied"], true, "{applied}");
    assert_eq!(host.runs(), index);
    let ran_in = fs::read_to_string(host.folder.with_extension("at")).unwrap();
    let folders = fs::canonicalize(state.join("worktrees")).unwrap();
    assert!(Path::new(ran_in.trim()).starts_with(folders), "{ran_in}");

    // Each statement was for the cloud that the command's own variable names.
    let asked = statements.lock().unwrap().clone();
    assert!(!asked.is_empty(), "no statement was asked");
    assert!(asked.iter().all(|origin| *origin == cloud), "{asked:?}");
    let read = registry.passed();
    let was = |status: u16, start: &str| {
        read.iter()
            .any(|r| r.status == status && r.path.starts_with(start))
    };
    assert!(was(401, "/v2/"), "the registry wanted no sign-in: {read:?}");
    assert!(was(200, "/v2/acme/shop/"), "no version was read: {read:?}");

    let store = starts::store(&state, Some("d1"), &repo.path);
    let ends = starts::ends(&store, "repository", "production");
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(ends[0]["start"], start.as_str(), "{ends:?}");
    assert_eq!(ends[0]["answer"]["type"], "converged", "{ends:?}");
}
