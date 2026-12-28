//! The keys that sign the cloud's heads: the current one, and each earlier
//! one after it, as the cloud lists them, a line each, at
//! `/.well-known/<word>/tree-head-key` of its origin
//! (each-stores-log-is-proved-by-a-hash-tree).
//!
//! timber reads the list itself, with no credential, under the family's
//! retry policy, since weir's read of that address takes one line alone. A
//! line is the served form that weir's crate reads. An answer with a line
//! that does not read is no list, so no key is left out unsaid.

use std::time::Duration;

use backon::Retryable as _;
use signed_note::Signature;
use timber_verify::export::{read_head, HeadKey};
use weir_attach::{HeadWords, Origin};

use crate::profiles::signer::workflow::Retry;

/// The largest answer read, in bytes.
const ANSWER_LIMIT: u64 = 64 * 1024;

/// The keys that sign the cloud's heads, the current one first and each
/// earlier one after it: one at least.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CloudKeys(Vec<HeadKey>);

impl CloudKeys {
    /// The keys that `text` lists, a served line each, with or without a
    /// newline after the last; or why it is no list, naming the line.
    pub(super) fn listed(text: &str) -> Result<CloudKeys, String> {
        text.strip_suffix('\n')
            .unwrap_or(text)
            .split('\n')
            .enumerate()
            .map(|(at, line)| {
                HeadKey::served(line).map_err(|why| format!("its line {}: {why}", at + 1))
            })
            .collect::<Result<_, _>>()
            .map(CloudKeys)
    }

    /// The keys that the cloud at `origin` lists at the address that `words`
    /// give, each try ended after `within`; or why they were not read.
    pub(super) async fn read(
        origin: &Origin,
        words: &HeadWords,
        within: Duration,
    ) -> Result<CloudKeys, String> {
        let address = format!("{origin}/.well-known/{}/tree-head-key", words.word());
        let ask = || asked(address.clone(), within);
        ask.retry(Retry::default().0)
            .when(|unread: &Unread| unread.passes)
            .await
            .map_err(|unread| format!("{address}: {}", unread.why))
    }

    /// How many keys the list holds.
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    /// The place in the list, 0 the current key's, of the latest key that
    /// signed `checkpoint` as a note of `origin`; none where none did.
    pub(super) fn signer(&self, checkpoint: &str, origin: &str) -> Option<usize> {
        self.0
            .iter()
            .position(|key| read_head(checkpoint, origin, &[*key]).signed.is_ok())
    }

    /// The fingerprint of the key that signed `checkpoint` under `origin`,
    /// where the list holds none that its signatures name: the key's id, by
    /// which a C2SP signed note names its signer, in hexadecimal digits,
    /// since a note holds no public key.
    pub(super) fn unlisted(&self, checkpoint: &str, origin: &str) -> Option<String> {
        let ids: Vec<String> = checkpoint
            .lines()
            .filter_map(|line| Signature::from_bytes(line.as_bytes()).ok())
            .filter(|signature| signature.name() == origin)
            .map(|signature| format!("{:08x}", signature.id()))
            .collect();
        let listed = |id: &String| {
            let named = format!("{origin}+{id}+");
            self.0
                .iter()
                .any(|key| key.verifier_key(origin).starts_with(&named))
        };
        match ids.iter().any(listed) {
            true => None,
            false => ids.into_iter().next(),
        }
    }
}

/// Why a try read no list, and whether a later try may.
#[derive(Debug)]
struct Unread {
    why: String,
    passes: bool,
}

/// One try of the list at `address`, on a thread of its own that ends
/// within `within`, so a caller that stops waiting waits for nothing.
async fn asked(address: String, within: Duration) -> Result<CloudKeys, Unread> {
    let (tell, told) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tell.send(answered(&address, within));
    });
    told.await.unwrap_or_else(|_| {
        Err(Unread {
            why: "its read ended with no answer".into(),
            passes: false,
        })
    })
}

/// What `address` answers: a 200 of type `text/plain` whose body is a list.
fn answered(address: &str, within: Duration) -> Result<CloudKeys, Unread> {
    let lasting = |why: String| Unread { why, passes: false };
    let unreached = |error: ureq::Error| Unread {
        why: error.to_string(),
        passes: true,
    };
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .timeout_global(Some(within));
    let mut answer = ureq::Agent::new_with_config(config.build())
        .get(address)
        .call()
        .map_err(unreached)?;
    let status = answer.status().as_u16();
    if status != 200 {
        return Err(Unread {
            why: format!("it answered {status}"),
            passes: matches!(status, 429 | 502 | 503 | 504),
        });
    }
    let kind = answer
        .headers()
        .get("content-type")
        .and_then(|kind| kind.to_str().ok())
        .unwrap_or_default();
    let essence = kind.split(';').next().unwrap_or_default().trim();
    if !essence.eq_ignore_ascii_case("text/plain") {
        return Err(lasting(format!(
            "its answer is of the type `{kind}`, and the keys are text/plain"
        )));
    }
    let body = answer
        .body_mut()
        .with_config()
        .limit(ANSWER_LIMIT)
        .read_to_vec()
        .map_err(|error| lasting(error.to_string()))?;
    let text =
        String::from_utf8(body).map_err(|_| lasting("its answer is not UTF-8 text".into()))?;
    CloudKeys::listed(&text).map_err(lasting)
}

#[cfg(test)]
pub(super) mod tests {
    use std::io::{BufRead as _, BufReader, Write as _};
    use std::net::TcpListener;

    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use timber_verify::export::TreeHash;
    use weir_resident::kit::cloud::{head_note, OTHER_SEED, SEED};

    use super::*;

    /// The served line of the key of `seed`.
    fn line(seed: [u8; 32]) -> String {
        let key = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key();
        STANDARD.encode([&[1u8][..], key.as_bytes()].concat())
    }

    /// The list of the keys of `seeds`, the current one first.
    pub(in crate::profiles::keys) fn list(seeds: &[[u8; 32]]) -> CloudKeys {
        let lines: Vec<String> = seeds.iter().map(|seed| line(*seed)).collect();
        CloudKeys::listed(&lines.join("\n")).unwrap()
    }

    /// The first line of the request that a cloud took which answers it with
    /// `status`, the type `kind` and `body`, and what the read of its list
    /// gave.
    fn read_of(status: u16, kind: &str, body: &str) -> (String, Result<CloudKeys, String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let answer = format!(
            "HTTP/1.1 {status} Said\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let cloud = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let asked: Vec<String> = lines
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .collect();
            stream.write_all(answer.as_bytes()).unwrap();
            asked[0].clone()
        });
        let read = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(CloudKeys::read(
                &Origin::of_address(&address).unwrap(),
                &HeadWords::new("example.dev", "example").unwrap(),
                Duration::from_secs(10),
            ));
        (cloud.join().unwrap(), read)
    }

    /// account-ledger-copy: A list of one line, and of several.
    #[test]
    fn a_list_of_one_line_or_several_is_read_at_the_address_of_the_key() {
        for seeds in [&[SEED][..], &[OTHER_SEED, SEED][..]] {
            let lines: String = seeds.iter().map(|seed| line(*seed) + "\n").collect();
            let (asked, read) = read_of(200, "text/plain; charset=utf-8", &lines);
            assert_eq!(asked, "GET /.well-known/example/tree-head-key HTTP/1.1");
            assert_eq!(read, Ok(list(seeds)));
        }
    }

    /// account-ledger-copy: An answer that is no list.
    #[test]
    fn an_answer_that_is_no_list_is_not_read_saying_why() {
        let key = line(SEED);
        for (status, kind, body, why) in [
            (404, "text/plain", String::new(), "it answered 404"),
            (200, "application/json", key.clone(), "application/json"),
            (200, "text/plain", String::new(), "its line 1"),
            (200, "text/plain", format!("{key}\nno key\n"), "its line 2"),
            (200, "text/plain", format!("{key}\n\n{key}\n"), "its line 2"),
        ] {
            let (_, read) = read_of(status, kind, &body);
            let said = read.unwrap_err();
            assert!(said.contains(why), "{said}");
        }
    }

    /// A head's signer is its place in the list, and one that the list does
    /// not hold is named by the id that the note gives it.
    #[test]
    fn a_heads_signer_is_told_by_the_list_and_an_unlisted_one_by_its_id() {
        let origin = "example.dev/TimberStore/timber_d1";
        let note = head_note(origin, 5, TreeHash([1; 32]), SEED);
        assert_eq!(list(&[SEED]).signer(&note, origin), Some(0));
        let both = list(&[OTHER_SEED, SEED]);
        assert_eq!(both.signer(&note, origin), Some(1));
        assert_eq!(both.unlisted(&note, origin), None);
        let other = list(&[OTHER_SEED]);
        assert_eq!(other.signer(&note, origin), None);
        let id = other.unlisted(&note, origin).unwrap();
        let named = list(&[SEED]).0[0].verifier_key(origin);
        assert!(named.starts_with(&format!("{origin}+{id}+")), "{named}");
    }
}
