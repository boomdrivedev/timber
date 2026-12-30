//! The address of the repository at a git remote, as each claim that timber
//! signs names it
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! It is the address that git's settings write, and it is refused where a
//! fetch or a push goes to another repository by those settings ([`way`]). An
//! SSH address is named by the host that `ssh -G` prints for it, which
//! connects to nothing, so a name from a computer's SSH settings is in no
//! claim. Sluice names a repository by the same rules, with the same list of
//! forges' hosts.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::net::Ipv6Addr;
use std::path::Path;
use std::time::Duration;

use timber_core::History;
use timber_seams::{without_secrets, Address, Remote, SeamError, SeamResult, Source};

use super::run::Tool;

mod way;

use way::{Does, Settings, Way};

/// The most that ssh takes to print a host's settings, and git its own.
const WITHIN: Duration = Duration::from_secs(10);

/// The address of the repository at the remote `remote` of the checkout at
/// `checkout`, as git's settings write it, the first where they write
/// several; none where they name no such remote or one that gives no address.
/// Unreadable where the settings do not read, where a fetch or a push goes to
/// another repository by them, and where ssh does not say a host or says one
/// with no name.
pub fn of_checkout(checkout: &Path, remote: &str) -> SeamResult<Option<Address>> {
    let unreadable = |said: String| {
        let what = format!("the address of the repository at the remote {remote}");
        SeamError::unreadable(&Source::history(remote), what, Some(said))
    };
    let settings = Settings::of(checkout).map_err(unreadable)?;
    let ssh = Ssh::of(settings.value("core", "sshcommand").map(String::from));
    let answers = RefCell::new(BTreeMap::<SshHost, Result<String, String>>::new());
    let says = |host: &SshHost| {
        if let Some(said) = answers.borrow().get(host) {
            return said.clone();
        }
        let said = ssh.says(checkout, host);
        answers.borrow_mut().insert(host.clone(), said.clone());
        said
    };
    let at = |does| match Way::of(&settings, remote, does) {
        Some(way) => way.repository(&says).map_err(unreadable),
        None => Ok(None),
    };
    let (fetches, pushes) = (at(Does::Fetch)?, at(Does::Push)?);
    if fetches != pushes {
        let said = |at: &Option<Address>| match at {
            Some(at) => at.to_string(),
            None => "a repository with no address".into(),
        };
        return Err(unreadable(format!(
            "git fetches {remote} from {} and pushes it to {}. timber cannot take the two for one \
             repository, so it signs no claim for it and counts none",
            said(&fetches),
            said(&pushes)
        )));
    }
    Ok(fetches)
}

/// The address that `text`, written in any way that git writes one, gives by
/// this computer's SSH settings, for a command that is given one.
pub fn of_text(text: &str) -> Result<Option<Address>, String> {
    let ssh = Ssh::of(None);
    Ok(Named::of(text, &|host| ssh.says(Path::new("."), host))?.address)
}

/// Where the page of the web is of the repository at `url`, a remote of
/// `history`: an SSH address is at the host that ssh says, on HTTPS's own
/// port.
pub fn web(history: &History, url: &str) -> SeamResult<Result<Remote, String>> {
    let Some((asked, path)) = SshHost::of(url) else {
        return Ok(Ok(Remote::read(url)));
    };
    let ssh = Ssh::of(history.ssh_command()?);
    let at = history.workdir().unwrap_or_else(|| ".".into());
    let reached = reached(&asked, &|host| ssh.says(&at, host));
    Ok(reached.map(|(host, port)| {
        let (host, _) = forge(&host, port);
        Remote::read(&format!("https://{host}/{path}"))
    }))
}

/// What `ssh -G` prints for a host, or why it printed nothing.
type Says<'a> = &'a dyn Fn(&SshHost) -> Result<String, String>;

/// A repository as its address names it once ssh has said its host.
struct Named {
    address: Option<Address>,
    /// The address for a person, with no user or password, and the name that
    /// the SSH settings give the host, where they give one.
    words: String,
}

impl Named {
    /// The repository at `url`, `says` giving its host where it is an SSH
    /// address.
    fn of(url: &str, says: Says<'_>) -> Result<Named, String> {
        let Some((asked, path)) = SshHost::of(url) else {
            return Ok(Named::of_text(url));
        };
        let (host, port) = reached(&asked, says)?;
        if let Some(what) = nameless(&host) {
            return Err(format!(
                "ssh says that the host `{}` is {host}, {what}. A claim's address is read on every \
                 computer, so timber signs no claim for this repository and counts none. Give the \
                 forge its name: write it as the host in the remote, or as its `HostName` in your \
                 SSH settings",
                asked.host
            ));
        }
        let mut named = Named::at(&host, port, &path);
        if !asked.host.eq_ignore_ascii_case(&host) {
            let alias = format!(" (`{}` in your SSH settings)", asked.host);
            named.words.push_str(&alias);
        }
        Ok(named)
    }

    /// The repository that `url` names by its text alone, with nothing asked
    /// of ssh; refused where git takes no such host or it has no name.
    fn written(url: &str) -> Result<Named, String> {
        let Some((asked, path)) = SshHost::of(url) else {
            return Ok(Named::of_text(url));
        };
        asked.checked()?;
        let port = asked.port.as_deref().map_or(Ok(22), str::parse::<u16>);
        let port = port.map_err(|e| e.to_string())?;
        let host = asked.host.to_ascii_lowercase();
        match nameless(&host) {
            Some(what) => Err(format!("{host} is {what}")),
            None => Ok(Named::at(&host, port, &path)),
        }
    }

    /// The repository at `url`, which is no SSH address.
    fn of_text(url: &str) -> Named {
        let address = Address::of_remote(url);
        let words = address.as_ref().map(Address::to_string);
        Named {
            words: words.unwrap_or_else(|| without_secrets(url)),
            address,
        }
    }

    /// The repository at `path` of `host`, over SSH at `port`: with the port
    /// in its address, but for 22.
    fn at(host: &str, port: u16, path: &str) -> Named {
        let (host, port) = forge(host, port);
        let address = Address::of_remote(&match port {
            22 => format!("https://{host}/{path}"),
            port => format!("https://{host}:{port}/{path}"),
        });
        let words = match &address {
            Some(address) => address.to_string(),
            None => format!("{host}:{path}"),
        };
        Named { address, words }
    }
}

/// What `host` is where it is no name that another computer reads as the same
/// one: an address of a network, in each form that ssh connects to, or this
/// computer itself.
fn nameless(host: &str) -> Option<&'static str> {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    let bare = bare.split('%').next().unwrap_or(bare);
    let last = host.rsplit('.').next().unwrap_or(&host);
    let number = match last.strip_prefix("0x") {
        Some(hex) => hex.chars().all(|c| c.is_ascii_hexdigit()),
        None => !last.is_empty() && last.chars().all(|c| c.is_ascii_digit()),
    };
    if number || bare.parse::<Ipv6Addr>().is_ok() {
        return Some("an IP address and no name");
    }
    (last == "localhost" || host == "localhost.localdomain")
        .then_some("this computer itself and no name")
}

/// The hosts that a forge serves its repositories at over SSH on HTTPS's port,
/// each with the forge that it is with port 443, and only there. Sluice holds
/// the same pairs.
const SSH_OVER_HTTPS: [(&str, &str); 3] = [
    ("ssh.github.com", "github.com"),
    ("altssh.gitlab.com", "gitlab.com"),
    ("altssh.bitbucket.org", "bitbucket.org"),
];

/// `host`, as an address of the web writes it, and `port`; or the forge and
/// 22, where they are its own for SSH on HTTPS's port.
fn forge(host: &str, port: u16) -> (String, u16) {
    match SSH_OVER_HTTPS.iter().find(|(ssh, _)| *ssh == host) {
        Some((_, forge)) if port == 443 => (forge.to_string(), 22),
        _ if host.contains(':') => (format!("[{host}]"), port),
        _ => (host.into(), port),
    }
}

/// The host and the port that `asked` is by the SSH settings.
fn reached(asked: &SshHost, says: Says<'_>) -> Result<(String, u16), String> {
    let said = asked.checked().and_then(|()| says(asked));
    said.and_then(|said| host_and_port(&said)).map_err(|why| {
        format!(
            "ssh does not say which host `{0}` is: {why}. So timber cannot tell which repository \
             is there, and signs no claim for it and counts none. Write the host's own name in \
             place of `{0}`, and name the key for this repository alone: `git config \
             core.sshCommand \"ssh -i <key> -o IdentitiesOnly=yes\"`",
            asked.host
        )
    })
}

/// The `hostname` and `port` that `ssh -G` printed.
fn host_and_port(said: &str) -> Result<(String, u16), String> {
    let value = |key: &str| {
        let mut lines = said.lines().filter_map(|line| line.split_once(' '));
        let line = lines.find(|(k, _)| k.eq_ignore_ascii_case(key));
        line.map(|(_, value)| value.trim())
    };
    let host = value("hostname").filter(|host| !host.is_empty());
    let host = host.ok_or("`ssh -G` printed no hostname")?;
    let port = value("port").and_then(|port| port.parse().ok());
    let port = port.ok_or("`ssh -G` printed no port")?;
    Ok((host.trim_end_matches('.').to_ascii_lowercase(), port))
}

/// The host of an SSH address, as git gives it to ssh.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SshHost {
    user: Option<String>,
    host: String,
    port: Option<String>,
}

impl SshHost {
    /// The arguments that ask ssh for the host's settings. The host is after
    /// `--`, so ssh takes no option from it.
    fn arguments(&self) -> Vec<String> {
        let mut arguments = vec!["-G".to_string()];
        if let Some(port) = &self.port {
            arguments.extend(["-p".into(), port.clone()]);
        }
        arguments.push("--".into());
        arguments.push(match &self.user {
            Some(user) => format!("{user}@{}", self.host),
            None => self.host.clone(),
        });
        arguments
    }

    /// Refused where git takes no such host, or reads another in its text.
    fn checked(&self) -> Result<(), String> {
        let texts = [Some(&self.host), self.user.as_ref()];
        for text in texts.into_iter().flatten() {
            let odd = |c: char| c == '%' || c.is_whitespace() || c.is_control();
            if text.is_empty() || text.starts_with('-') || text.contains(odd) {
                return Err("it is no name of a host".into());
            }
        }
        Ok(())
    }

    /// The host and path of the SSH address `url`; none for any other.
    fn of(url: &str) -> Option<(SshHost, String)> {
        let (authority, path) = match url.split_once("://") {
            Some((scheme, rest)) => {
                let scheme = scheme.to_ascii_lowercase();
                if !["ssh", "git+ssh", "ssh+git"].contains(&scheme.as_str()) {
                    return None;
                }
                let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
                (authority.to_string(), path)
            }
            // `[user@]host:path`, where nothing before the colon is a folder,
            // or `[user@][host:port]:path`.
            None => {
                let open = url
                    .find('[')
                    .filter(|at| *at == 0 || url[..*at].ends_with('@'));
                let colon = match open.and_then(|_| url.find("]:")) {
                    Some(at) => at + 1,
                    None => url.find(':')?,
                };
                let (authority, path) = (&url[..colon], &url[colon + 1..]);
                if authority.is_empty() || authority.contains('/') || path.starts_with(':') {
                    return None;
                }
                let inner = authority.replace(['[', ']'], "");
                let ported = open.is_some() && inner.matches(':').count() == 1;
                let authority = if ported { inner } else { authority.to_string() };
                (authority, path)
            }
        };
        let (user, at) = match authority.rsplit_once('@') {
            // git gives ssh no password.
            Some((user, at)) => (Some(user.split(':').next().unwrap_or(user).to_string()), at),
            None => (None, authority.as_str()),
        };
        let (host, port) = match at.strip_prefix('[').and_then(|at| at.split_once(']')) {
            Some((host, port)) => (host, port.strip_prefix(':')),
            None => match at.split_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (at, None),
            },
        };
        let host = SshHost {
            user,
            host: host.into(),
            port: port.filter(|p| !p.is_empty()).map(String::from),
        };
        Some((host, path.trim_start_matches('/').to_string()))
    }
}

/// The ssh that git itself runs for a connection, read as git reads it:
/// `GIT_SSH_COMMAND` or `core.sshCommand`, through the shell, then `GIT_SSH`,
/// then `ssh`.
struct Ssh {
    line: Option<String>,
    program: OsString,
}

impl Ssh {
    /// The ssh of a repository whose `core.sshCommand` is `configured`.
    fn of(configured: Option<String>) -> Ssh {
        let line = own("GIT_SSH_COMMAND").and_then(|line| line.into_string().ok());
        Ssh {
            line: line.or(configured),
            program: own("GIT_SSH").unwrap_or_else(|| "ssh".into()),
        }
    }

    /// What it prints for `host`, run in `at`.
    fn says(&self, at: &Path, host: &SshHost) -> Result<String, String> {
        let source = Source::history(&host.host);
        let (tool, mut args) = match &self.line {
            Some(line) => {
                let script = format!("{line} \"$@\"");
                let args = vec!["-c".to_string(), script, line.clone()];
                (Tool::new("sh", source), args)
            }
            None => (Tool::new(&self.program, source), Vec::new()),
        };
        args.extend(host.arguments());
        let ran = tool.within(WITHIN, at, &args, &[], &[])?;
        if ran.code != Some(0) {
            let said = String::from_utf8_lossy(&ran.stderr);
            return Err(format!("`ssh -G` failed, {}: {}", ran.status, said.trim()));
        }
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    }
}

/// The variable `name` of timber's own environment.
#[cfg(not(test))]
fn own(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

/// A unit test reads no variable, so none answers by the computer it runs on.
#[cfg(test)]
fn own(_: &str) -> Option<OsString> {
    None
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;

    type Read = Result<Option<String>, String>;

    /// A stand-in for ssh on a computer whose settings name `hosts`, each a
    /// name with the host and port that it is; any other host is itself, at
    /// the port that it is asked for.
    pub(crate) fn ssh_with(hosts: &'static [(&str, &str, u16)]) -> StandIn {
        let hosts = hosts
            .iter()
            .map(|(name, host, port)| (*name, Some((*host, *port))));
        ssh_saying(hosts.collect())
    }

    /// [`ssh_with`], where ssh fails for each name with no host.
    pub(super) fn ssh_saying(hosts: Vec<(&'static str, Option<(&'static str, u16)>)>) -> StandIn {
        StandIn::new("ssh", move |call| {
            let args: Vec<_> = call.args.iter().map(|a| a.to_string_lossy()).collect();
            let asked = args.last().unwrap();
            let host = asked.rsplit('@').next().unwrap();
            let port = args.iter().position(|a| a == "-p").map(|at| &args[at + 1]);
            let said = match hosts.iter().find(|(name, _)| *name == host) {
                Some((_, None)) => return Ok(Ran::exited(255, "", "ssh says nothing")),
                Some((_, Some((host, port)))) => {
                    format!("user git\nhostname {host}\nport {port}\n")
                }
                None => {
                    let port = port.map_or("22", |port| port);
                    format!("user git\nhostname {host}\nport {port}\n")
                }
            };
            Ok(Ran::exited(0, said, ""))
        })
    }

    /// The address of `url`, where the SSH settings name `hosts`.
    fn named(url: &str, hosts: &'static [(&str, &str, u16)]) -> Read {
        let _ssh = ssh_with(hosts);
        of_text(url).map(|at| at.map(|at| at.to_string()))
    }

    const SHOP: &str = "https://github.com/acme/shop";

    fn shop() -> Read {
        Ok(Some(SHOP.into()))
    }

    /// A name from the SSH settings is the host that ssh says, and the address
    /// never holds the name.
    #[test]
    fn an_alias_is_the_host_that_ssh_says() {
        for url in ["git@gh-work:acme/shop", "ssh://git@gh-work/acme/shop.git"] {
            assert_eq!(named(url, &[("gh-work", "github.com", 22)]), shop());
            assert_eq!(named(url, &[("gh-work", "GitHub.com", 22)]), shop());
            assert_eq!(named(url, &[("gh-work", "ssh.github.com", 443)]), shop());
        }
        // `Host github.com` with GitHub's host for SSH on HTTPS's port.
        let hosts = &[("github.com", "ssh.github.com", 443)];
        assert_eq!(named("git@github.com:acme/shop", hosts), shop());
        assert_eq!(named("git@github.com:acme/shop.git", &[]), shop());
    }

    /// A name from the SSH settings that is another host is another
    /// repository, and so is a port of its own, which is another server.
    #[test]
    fn an_alias_of_another_host_or_port_is_another_repository() {
        let url = "git@gh-work:acme/shop";
        let other = named(url, &[("gh-work", "evil.example", 22)]);
        assert_eq!(other, Ok(Some("https://evil.example/acme/shop".into())));
        let ported = named(url, &[("gh-work", "github.com", 2222)]);
        assert_eq!(ported, Ok(Some("https://github.com:2222/acme/shop".into())));
    }

    /// A forge's host for SSH on HTTPS's port is the forge, with port 443 and
    /// for exactly that host. Every other host keeps its port in the address;
    /// 443 is HTTPS's own, which an address leaves out.
    #[test]
    fn a_forges_host_for_ssh_on_https_port_is_the_forge() {
        for (host, is) in [
            ("ssh.github.com:443", "github.com"),
            ("altssh.gitlab.com:443", "gitlab.com"),
            ("altssh.bitbucket.org:443", "bitbucket.org"),
            ("ssh.github.com", "ssh.github.com"),
            ("ssh.github.com:2222", "ssh.github.com:2222"),
            ("altssh.gitlab.com:22", "altssh.gitlab.com"),
            ("my.ssh.github.com:443", "my.ssh.github.com"),
            (
                "ssh.github.com.evil.example:443",
                "ssh.github.com.evil.example",
            ),
            ("github.com:2222", "github.com:2222"),
            ("forge.example:7999", "forge.example:7999"),
            ("forge.example:443", "forge.example"),
        ] {
            let read = named(&format!("ssh://git@{host}/acme/shop"), &[]);
            assert_eq!(read, Ok(Some(format!("https://{is}/acme/shop"))), "{host}");
        }
        // Over HTTPS the host is what it says, and ssh is not asked.
        let web = of_text("https://ssh.github.com/acme/shop")
            .unwrap()
            .unwrap();
        assert_eq!(web.as_str(), "https://ssh.github.com/acme/shop");
        assert_eq!(of_text("/srv/git/shop.git"), Ok(None));
    }

    /// A host that has no name another computer reads as the same one is in no
    /// claim: an address of a network, in each form that ssh connects to, and
    /// this computer itself. The way out is the forge's name.
    #[test]
    fn a_host_that_ssh_says_with_no_name_is_refused() {
        for host in [
            "10.0.0.5",
            "127.1",
            "2130706433",
            "0x7f000001",
            "127.0.0.0x1",
            "::1",
            "fe80::1%en0",
            "::ffff:10.0.0.5",
            "localhost",
            "LOCALHOST",
            "git.localhost",
            "localhost.localdomain",
        ] {
            let _ssh = ssh_saying(vec![("gh-work", Some((host, 22)))]);
            let said = of_text("git@gh-work:acme/shop").unwrap_err();
            for part in [
                "the host `gh-work` is",
                &host.to_ascii_lowercase(),
                "no name",
                "signs no claim for this repository and counts none",
                "Give the forge its name",
            ] {
                assert!(said.contains(part), "{part} is not in: {said}");
            }
        }
        for url in ["git@10.0.0.5:acme/shop", "ssh://git@[::1]:7999/acme/shop"] {
            assert!(named(url, &[]).unwrap_err().contains("an IP address"));
        }
        // A name of digits and one that only begins as another are names.
        for host in ["10.0.0.5.example", "localhost.example", "git10", "0xforge"] {
            let named = named(&format!("git@{host}:acme/shop"), &[]);
            assert_eq!(named, Ok(Some(format!("https://{host}/acme/shop"))));
        }
        // An address in the remote that the SSH settings give a name is it.
        let named = named("git@10.0.0.5:acme/shop", &[("10.0.0.5", "github.com", 22)]);
        assert_eq!(named, shop());
    }

    /// Where ssh cannot say the host, there is no address, and the answer has
    /// the name and a key for this repository alone as the way out.
    #[test]
    fn a_host_that_ssh_cannot_say_is_refused_with_its_name() {
        type Answer = fn() -> std::io::Result<Ran>;
        let answers: [(Answer, &str); 4] = [
            (|| Err(std::io::Error::from_raw_os_error(2)), "No such file"),
            (|| Err(std::io::ErrorKind::TimedOut.into()), "timed out"),
            (
                || Ok(Ran::exited(255, "", "Bad configuration option")),
                "Bad configuration",
            ),
            (|| Ok(Ran::exited(0, "", "")), "printed no hostname"),
        ];
        for (answer, why) in answers {
            let _ssh = StandIn::new("ssh", move |_| answer());
            let said = of_text("git@gh-work:acme/shop").unwrap_err();
            for part in [
                "which host `gh-work` is",
                why,
                "signs no claim for it and counts none",
                "git config core.sshCommand",
                "IdentitiesOnly=yes",
            ] {
                assert!(said.contains(part), "{part} is not in: {said}");
            }
        }
        for printed in [
            "",
            "hostname github.com\n",
            "port 22\n",
            "hostname \nport 22\n",
        ] {
            assert!(host_and_port(printed).is_err(), "{printed:?}");
        }
    }

    /// The text of a host is never an option of ssh: one that begins as an
    /// option is not asked for, and each other is after `--`.
    #[test]
    fn a_host_is_never_an_option_of_ssh() {
        for url in [
            "ssh://-oProxyCommand=x/acme/shop",
            "ssh://-l@github.com/acme/shop",
            "-oProxyCommand=x:acme/shop",
            "ssh://%2doProxyCommand=x/acme/shop",
            "ssh:///acme/shop",
        ] {
            let ssh = ssh_with(&[]);
            assert!(of_text(url).is_err(), "{url}");
            assert!(ssh.calls().is_empty(), "ssh was asked of {url}");
        }
        let arguments = |url: &str| SshHost::of(url).unwrap().0.arguments().join(" ");
        for (url, asked) in [
            ("git@gh-work:acme/shop", "-G -- git@gh-work"),
            ("gh-work:acme/shop", "-G -- gh-work"),
            (
                "ssh://git@forge.example:7999/a/b",
                "-G -p 7999 -- git@forge.example",
            ),
            ("git+ssh://[::1]:7999/a/b", "-G -p 7999 -- ::1"),
            (
                "git@[forge.example:7999]:a/b",
                "-G -p 7999 -- git@forge.example",
            ),
            ("git@[::1]:a/b", "-G -- git@::1"),
        ] {
            assert_eq!(arguments(url), asked, "{url}");
        }
        for url in [
            "https://github.com/a/b",
            "/srv/a:b",
            "./a:b",
            "hg::ssh://a/b",
            "a",
        ] {
            assert_eq!(SshHost::of(url), None, "{url}");
        }
    }

    /// The command that git is configured to run for a connection is the one
    /// that is asked, through the shell, as git runs it.
    #[test]
    fn the_ssh_that_git_runs_is_asked() {
        let sh = StandIn::new("sh", |_| {
            Ok(Ran::exited(0, "hostname a.test\nport 22\n", ""))
        });
        let ssh = Ssh::of(Some("ssh -F work.conf".into()));
        let (host, _) = SshHost::of("git@gh-work:acme/shop").unwrap();
        assert!(ssh.says(Path::new("."), &host).unwrap().contains("a.test"));
        let asked = &sh.calls()[0];
        let line = [
            "-c",
            "ssh -F work.conf \"$@\"",
            "ssh -F work.conf",
            "-G",
            "--",
            "git@gh-work",
        ];
        assert_eq!(asked.args, line);
        assert_eq!(asked.limit, Some(WITHIN));
    }
}
