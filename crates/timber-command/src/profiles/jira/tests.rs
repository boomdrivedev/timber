//! The client over the stand-in: which host is sent what, how long a request
//! takes, and what an answer is told by.

use std::sync::mpsc;
use std::time::Instant;

use super::stand_in::{Jira, ACCOUNT, CLIENT, CLOUD, SITE};
use super::*;
use crate::profiles::loopback::Loopback;

const FORM: &str = "<email>:<API token>";
const WITHIN: Duration = Duration::from_secs(5);
const PROJECT: &str = "/rest/api/3/project/SHOP";

fn credential(text: &str) -> Result<Credential, String> {
    Credential::read(&Secret::new(text.as_bytes().to_vec()), FORM)
}

fn read(text: &str) -> Credential {
    credential(text).unwrap_or_else(|why| panic!("{why}"))
}

fn get<'a>(host: &'a str, path: &'a str, key: Option<&'a Key>) -> Ask<'a> {
    Ask {
        method: Method::GET,
        host,
        path,
        key,
        body: None,
        within: WITHIN,
    }
}

// Requirement: One credential holds the account and its token

#[test]
fn client_asks_the_site_with_the_account_and_reads_its_answer() {
    #[derive(Deserialize)]
    struct Project {
        id: String,
    }
    let jira = Jira::with(&[]);
    let key = read(ACCOUNT).basic(SITE);
    let answered = jira.client().ask(&get(SITE, PROJECT, Some(&key))).unwrap();
    assert!(answered.is_taken());
    assert_eq!(answered.read::<Project>().unwrap().id, "10400");
    assert_eq!(jira.asked()[0].path, format!("/{SITE}{PROJECT}"));
}

/// Each key goes to the hosts that it was made for, and a request for
/// another is not sent.
#[test]
fn client_sends_a_key_to_its_own_hosts_alone() {
    let jira = Jira::with(&[]);
    let client = jira.client();
    let account = read(ACCOUNT).basic(SITE);
    let token = client.token(&read(CLIENT), None, WITHIN).ok().unwrap();
    let asked = jira.asked().len();
    for (host, key) in [("other.example", &account), (SITE, &token)] {
        let refused = client.ask(&get(host, PROJECT, Some(key))).unwrap_err();
        assert_eq!(
            refused,
            format!("https://{host}{PROJECT}: its host is none that the key is sent to")
        );
    }
    assert_eq!(jira.asked().len(), asked, "a request was sent");
}

/// The site is asked for its cloud's id with no key, and a token's request
/// goes to the one host.
#[test]
fn client_reads_the_clouds_id_with_no_key_and_asks_a_token_of_one_host() {
    let jira = Jira::with(&[]);
    assert_eq!(jira.client().cloud_id(SITE, WITHIN).as_deref(), Ok(CLOUD));
    jira.client()
        .token(&read(CLIENT), None, WITHIN)
        .ok()
        .unwrap();
    let asked = jira.asked();
    assert_eq!(asked[0].header("authorization"), None);
    assert_eq!(asked[1].path, format!("/{API}/oauth/token"));
    assert_eq!(asked.len(), 2);
}

#[test]
fn client_takes_no_text_of_another_form_for_a_clouds_id() {
    for (id, said) in [
        (
            "../x",
            format!("the cloud id of {SITE}: the site answered none"),
        ),
        (
            "",
            format!("the cloud id of {SITE}: the site answered none"),
        ),
    ] {
        let served = Loopback::start(move |_| (200, json!({ "cloudId": id }).to_string()));
        let answered = Client::over(served.address()).cloud_id(SITE, WITHIN);
        assert_eq!(answered, Err(said));
    }
}

// Scenario: Jira answers with another address

#[test]
fn client_follows_no_redirect() {
    let other = Loopback::start(|_| (200, "{}".to_string()));
    let jira = Jira::with(&[]);
    jira.sends_on(1, format!("{}/taken", other.address()));
    let key = read(ACCOUNT).basic(SITE);
    let answered = jira.client().ask(&get(SITE, PROJECT, Some(&key))).unwrap();
    assert_eq!(answered.said(), "302 Found");
    assert!(!answered.is_taken());
    assert!(other.asked().is_empty(), "the other host was asked");
}

#[test]
fn client_ends_a_request_at_its_time() {
    let (ended, wait) = mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let hangs = Loopback::start(move |_| {
        let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(30));
        (200, "{}".to_string())
    });
    let client = Client::over(hangs.address());
    let ask = |within| Ask {
        within,
        ..get(SITE, "/_edge/tenant_info?a=b", None)
    };
    let began = Instant::now();
    let why = client.ask(&ask(Duration::from_millis(100))).unwrap_err();
    assert!(began.elapsed() < Duration::from_secs(20), "it waited");
    let named = format!("https://{SITE}/_edge/tenant_info: ");
    assert!(why.starts_with(&named), "{why}");
    let why = client.ask(&ask(Duration::ZERO)).unwrap_err();
    assert_eq!(why, format!("{named}no time is left to ask it"));
    assert_eq!(hangs.asked().len(), 1);
    let _ = ended.send(());
}

/// The words of each of Jira's interfaces, on one line.
#[test]
fn client_says_an_answers_own_words() {
    for (body, words) in [
        (
            r#"{"errorMessages":["one\ntwo"],"errors":{"fixVersions":"Field 'fixVersions' cannot be set"}}"#,
            ": one two; fixVersions: Field 'fixVersions' cannot be set",
        ),
        (r#"[{"message":"three","errorTraceId":"4"}]"#, ": three"),
        (r#"{"code":401,"message":"four"}"#, ": four"),
        (r#"{"errorMessages":[],"errors":{}}"#, ""),
        ("<html>five</html>", ""),
        ("", ""),
    ] {
        let served = Loopback::start(move |_| (400, body.to_string()));
        let answered = Client::over(served.address()).ask(&get(SITE, PROJECT, None));
        assert_eq!(answered.unwrap().said(), format!("400 Bad Request{words}"));
    }
}

// Scenario: A token alone

#[test]
fn credential_is_split_at_its_first_colon() {
    let split = read("me@acme.example:a:b\n");
    assert_eq!(
        (split.one.as_str(), split.other.as_str()),
        ("me@acme.example", "a:b")
    );
}

#[test]
fn credential_of_another_form_is_refused_without_its_text() {
    for text in [
        "held-secret",
        ":held-secret",
        "held-secret:",
        "held-secret:\n",
        "",
    ] {
        let refused = credential(text).err();
        assert_eq!(
            refused.as_deref(),
            Some("it is not of the form <email>:<API token>")
        );
    }
    let bytes = Secret::new(vec![0xff, b':', 0xff]);
    assert!(Credential::read(&bytes, FORM).is_err());
}

// Scenario: Jira repeats the key

/// Each form of the credential, plain or in JSON's escapes, in words, in a
/// member's name or where the answer is of another form.
#[test]
fn credential_that_an_answer_repeats_is_told_by_its_status() {
    let account = read("me@acme.example:held/secret");
    let key = account.basic(SITE);
    let encoded = account.encoded();
    for held in [
        "me@acme.example:held/secret",
        "me@acme.example",
        "held/secret",
        r"held\/secret",
        r"\u0068eld/secret",
        encoded.as_str(),
    ] {
        let bodies = [
            format!(r#"{{"errorMessages":["denied for {held}"]}}"#),
            format!(r#"{{"message":"denied","{held}":1}}"#),
            format!("<html>{held}</html>"),
        ];
        let statuses = [
            (200, "200 OK"),
            (400, "400 Bad Request"),
            (401, "401 Unauthorized"),
        ];
        for (body, (status, named)) in bodies.iter().flat_map(|b| statuses.map(|s| (b, s))) {
            let served = Loopback::start({
                let body = body.clone();
                move |_| (status, body.clone())
            });
            let client = Client::over(served.address());
            let answered = client.ask(&get(SITE, PROJECT, Some(&key))).unwrap();
            // Only JSON has escapes to read. A page that writes them is no
            // Jira answer, and none of a page is shown.
            if body.starts_with('<') && held.contains('\\') {
                assert_eq!(answered.said(), named, "{body}");
                continue;
            }
            let unshown = format!(
                "{named}, and the answer repeats the credential it was sent, so its text is not \
                 shown"
            );
            assert_eq!(answered.said(), unshown, "{body}");
            assert_eq!(answered.read::<Vec<u8>>().unwrap_err(), unshown, "{body}");
        }
        assert_eq!(
            key.shown(&held.replace(r"\u0068", "h").replace(r"\/", "/")),
            "a text that repeats the credential, which is not shown"
        );
    }
    assert_eq!(key.shown("acme/shop\nweb"), "acme/shop web");
}

/// The client's id and secret, and the token made with them.
#[test]
fn credential_and_its_token_are_in_no_words() {
    let answers = std::sync::Mutex::new(vec![
        (400, r#"{"message":"no held-token"}"#),
        (400, r#"{"message":"no held-secret"}"#),
        (200, r#"{"access_token":"held-token"}"#),
        (200, r#"{"tokens":"held-token"}"#),
        (403, r#"{"message":"no held-secret"}"#),
    ]);
    let served = Loopback::start(move |_| {
        let (status, body) = answers.lock().unwrap().pop().unwrap();
        (status, body.to_string())
    });
    let client = Client::over(served.address());
    let credential = read("held-id:held-secret");
    let refused = |status: &str| {
        let why = client.token(&credential, None, WITHIN).err().unwrap();
        assert!(
            why.starts_with(&format!("the token for deployments: {status}")),
            "{why}"
        );
        assert!(!why.contains("held-"), "{why}");
    };
    refused("403 Forbidden, and the answer repeats");
    refused("200 OK, and the answer holds no token");
    let key = client.token(&credential, None, WITHIN).ok().unwrap();
    for _ in 0..2 {
        let answered = client.ask(&get(API, "/bulk", Some(&key))).unwrap();
        assert!(!answered.said().contains("held-"), "{}", answered.said());
    }
    let path = "/bulk/held-token";
    let refused = client.ask(&Ask {
        within: Duration::ZERO,
        ..get(API, path, Some(&key))
    });
    let named = format!("https://{API}: no time is left to ask it");
    assert_eq!(refused.unwrap_err(), named);
}
