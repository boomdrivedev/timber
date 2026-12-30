//! Where a fetch and a push go at a git remote, by this computer's settings,
//! and whether that is the repository that the remote's address names.
//!
//! A remote's address as it is written is one thing and where git goes is
//! another: `url.<base>.insteadOf`, `url.<base>.pushInsteadOf` and
//! `remote.<name>.pushurl` each send a fetch or a push somewhere else. A claim
//! names its repository for good, so the two are compared before one is signed
//! or counted. A way to the same repository, such as HTTPS in place of SSH, is
//! no difference. The rewrites are made here, over the text as the settings
//! hold it, as git makes them. Sluice compares them by the same rules.

use std::path::Path;

use timber_seams::{Address, Source};

use super::{Named, Says, WITHIN};
use crate::profiles::run::{Tool, GIT_REPOSITORY_ENV};

/// git's settings as they are at one moment, in the order that git reads them.
#[derive(Clone, Debug, Default)]
pub(super) struct Settings(Vec<Setting>);

/// One setting: its key as git writes it, the section and the name in
/// lowercase, and where it is from.
#[derive(Clone, Debug)]
struct Setting {
    section: String,
    subsection: Option<String>,
    name: String,
    value: String,
    from: String,
}

impl Settings {
    /// The settings of the checkout at `checkout`, as git lists them: with the
    /// file of git's own installation and those of its environment, which only
    /// git itself reads as it does for a fetch.
    pub(super) fn of(checkout: &Path) -> Result<Settings, String> {
        let at = checkout.display().to_string();
        let args = ["-C", &at, "config", "--list", "--null", "--show-origin"];
        let git = Tool::new("git", Source::history(checkout.display()));
        let ran = git.within(WITHIN, Path::new("."), &args, GIT_REPOSITORY_ENV, &[])?;
        if ran.code != Some(0) {
            let said = String::from_utf8_lossy(&ran.stderr);
            return Err(format!(
                "`git config --list` failed, {}: {}",
                ran.status,
                said.trim()
            ));
        }
        Ok(Settings::read(&ran.stdout))
    }

    /// What `git config --list --null --show-origin` printed.
    fn read(printed: &[u8]) -> Settings {
        let printed = String::from_utf8_lossy(printed);
        let mut texts = printed.split('\0');
        let mut settings = Settings::default();
        while let (Some(from), Some(entry)) = (texts.next(), texts.next()) {
            let (key, value) = entry.split_once('\n').unwrap_or((entry, ""));
            settings.add(key, value, from);
        }
        settings
    }

    /// Adds the setting `key`, from `from` as git names it.
    fn add(&mut self, key: &str, value: &str, from: &str) {
        let Some((section, rest)) = key.split_once('.') else {
            return;
        };
        let (subsection, name) = match rest.rsplit_once('.') {
            Some((subsection, name)) => (Some(subsection.to_string()), name),
            None => (None, rest),
        };
        self.0.push(Setting {
            section: section.to_lowercase(),
            subsection,
            name: name.to_lowercase(),
            value: value.into(),
            from: match from.strip_prefix("file:") {
                Some(file) => format!("in {file}"),
                None => "in git's environment".into(),
            },
        });
    }

    /// The last value of `<section>.<name>`.
    pub(super) fn value(&self, section: &str, name: &str) -> Option<&str> {
        let of = |s: &&Setting| s.section == section && s.subsection.is_none() && s.name == name;
        self.0.iter().rev().find(of).map(|s| s.value.as_str())
    }

    /// The settings of `remote`.
    fn of_remote<'a>(&'a self, remote: &'a str) -> impl DoubleEndedIterator<Item = &'a Setting> {
        let of =
            move |s: &&Setting| s.section == "remote" && s.subsection.as_deref() == Some(remote);
        self.0.iter().filter(of)
    }

    /// The values of `remote.<remote>.<name>`; an empty one clears those
    /// before it.
    fn urls(&self, remote: &str, name: &str) -> Vec<String> {
        let mut urls = Vec::new();
        for setting in self.of_remote(remote).filter(|s| s.name == name) {
            match setting.value.is_empty() {
                true => urls.clear(),
                false => urls.push(setting.value.clone()),
            }
        }
        urls
    }

    /// The rules of `key`, in git's order: those of one base together, the
    /// bases as they first come.
    fn rules(&self, key: &'static str) -> Vec<Rule> {
        let mut bases: Vec<&str> = Vec::new();
        let mut rules: Vec<(usize, Rule)> = Vec::new();
        let named = key.to_lowercase();
        for setting in &self.0 {
            let Some(base) = setting.subsection.as_deref() else {
                continue;
            };
            if setting.section != "url" || setting.name != named {
                continue;
            }
            let nth = bases.iter().position(|b| *b == base).unwrap_or_else(|| {
                bases.push(base);
                bases.len() - 1
            });
            let rule = Rule {
                base: base.into(),
                prefix: setting.value.clone(),
                key,
                from: setting.from.clone(),
            };
            rules.push((nth, rule));
        }
        rules.sort_by_key(|(nth, _)| *nth);
        rules.into_iter().map(|(_, rule)| rule).collect()
    }
}

/// One `insteadOf` or `pushInsteadOf`: an address that starts with `prefix`
/// starts with `base` in its place.
struct Rule {
    base: String,
    prefix: String,
    key: &'static str,
    from: String,
}

impl Rule {
    /// The setting as a person finds it, with no secret that it holds.
    fn words(&self) -> String {
        let (base, prefix) = (without_user(&self.base), without_user(&self.prefix));
        format!("`url.{base}.{} = {prefix}` {}", self.key, self.from)
    }
}

/// `url` by the rule of the longest prefix, the first of equal ones; `None`
/// where no rule is for it.
fn rewritten(rules: &[Rule], url: &str) -> Option<At> {
    let mut best: Option<&Rule> = None;
    for rule in rules.iter().filter(|r| url.starts_with(&r.prefix)) {
        if best.is_none_or(|held| rule.prefix.len() > held.prefix.len()) {
            best = Some(rule);
        }
    }
    best.map(|rule| At {
        url: format!("{}{}", rule.base, &url[rule.prefix.len()..]),
        by: rule.words(),
    })
}

/// An address that git reaches, and the setting that it is by.
#[derive(Clone, Debug)]
struct At {
    url: String,
    by: String,
}

/// What a call to a remote does there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Does {
    Fetch,
    Push,
}

/// The way that a fetch or a push takes to a remote, by git's settings.
#[derive(Clone, Debug)]
pub(super) struct Way {
    remote: String,
    configured: String,
    does: Does,
    /// Where it goes: one address, or each that a push of the remote is for.
    to: Vec<At>,
}

impl Way {
    /// The way to `remote` by `settings`: as `git remote get-url <remote>`
    /// gives it for a fetch, and as `git remote get-url --push --all <remote>`
    /// does for a push. None where the settings write no address of it.
    pub(super) fn of(settings: &Settings, remote: &str, does: Does) -> Option<Way> {
        let urls = settings.urls(remote, "url");
        let push_urls = settings.urls(remote, "pushurl");
        let configured = urls.first()?.clone();
        let by = format!("`remote.{remote}.url`");
        let instead = settings.rules("insteadOf");
        let at = |url: &String, by: &str| {
            rewritten(&instead, url).unwrap_or_else(|| At {
                url: url.clone(),
                by: by.into(),
            })
        };
        let mut to: Vec<At> = match does {
            Does::Fetch => urls.iter().take(1).map(|u| at(u, &by)).collect(),
            Does::Push if !push_urls.is_empty() => {
                let by = format!("`remote.{remote}.pushurl`");
                push_urls.iter().map(|u| at(u, &by)).collect()
            }
            // `pushInsteadOf` is for a remote with no `pushurl`, and where it
            // is for one of its addresses git pushes to no other.
            Does::Push => {
                let push_instead = settings.rules("pushInsteadOf");
                let aliased = urls.iter().filter_map(|u| rewritten(&push_instead, u));
                let aliased: Vec<At> = aliased.collect();
                match aliased.is_empty() {
                    true => urls.iter().map(|u| at(u, &by)).collect(),
                    false => aliased,
                }
            }
        };
        // git's other way to write a remote behind a helper.
        if let Some(helper) = settings.of_remote(remote).rfind(|s| s.name == "vcs") {
            for at in &mut to {
                at.url = format!("{}::{}", helper.value, at.url);
                at.by = format!("`remote.{remote}.vcs`");
            }
        }
        Some(Way {
            remote: remote.into(),
            configured,
            does,
            to,
        })
    }

    /// The address of the repository that it goes to; `None` where the remote
    /// has none, such as at a path. Refused where that is another repository
    /// than the remote's configured address names, with both addresses and
    /// the setting, and where nothing gives the host of an SSH address.
    ///
    /// `says` gives what `ssh -G` prints for a host. It is asked of an address
    /// that git goes to over SSH, and of the configured one only where its
    /// text names another repository than git goes to, as an alias does. So a
    /// computer with no ssh reads `git@github.com:acme/shop` that it reaches
    /// over HTTPS.
    pub(super) fn repository(&self, says: Says<'_>) -> Result<Option<Address>, String> {
        let mut first: Option<Named> = None;
        for at in &self.to {
            let named = self.named(at, says)?;
            match &first {
                Some(first) if first.address != named.address => {
                    return Err(self.refused(&first.words, &named.words, &at.by));
                }
                Some(_) => {}
                None => first = Some(named),
            }
        }
        Ok(first.and_then(|first| first.address))
    }

    /// The repository at `at`, as the configured address writes it. Refused
    /// where that names another, by its text and by what ssh says of it.
    fn named(&self, at: &At, says: Says<'_>) -> Result<Named, String> {
        let reached = Named::of(&at.url, says)?;
        if at.url == self.configured {
            return Ok(reached);
        }
        let mut by_text = None;
        if let Ok(written) = Named::written(&self.configured) {
            if written.address == reached.address {
                return Ok(written);
            }
            by_text = Some(self.refused(&written.words, &reached.words, &at.by));
        }
        let configured = Named::of(&self.configured, says).map_err(|why| match by_text {
            Some(refused) => format!("{refused}: {why}"),
            None => why,
        })?;
        if configured.address != reached.address {
            return Err(self.refused(&configured.words, &reached.words, &at.by));
        }
        Ok(configured)
    }

    /// The words of a refusal: the remote is at `named`, and git goes to
    /// `reached`, by the setting `by`.
    fn refused(&self, named: &str, reached: &str, by: &str) -> String {
        let goes = match self.does {
            Does::Fetch => "fetches from",
            Does::Push => "pushes to",
        };
        format!(
            "{}'s address is {named}, and git {goes} {reached}, by {by}. timber cannot take the \
             two for one repository, so it signs no claim for it and counts none",
            self.remote
        )
    }
}

/// `text`, an address or the start of one, with no user, password or query
/// where it has a scheme.
pub(super) fn without_user(text: &str) -> String {
    let Some((scheme, rest)) = text.split_once("://") else {
        return text.to_string();
    };
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let host = rest.find('/').unwrap_or(rest.len());
    let from = rest[..host].rfind('@').map_or(0, |at| at + 1);
    format!("{scheme}://{}", &rest[from..])
}

#[cfg(test)]
mod tests {
    use super::super::of_checkout;
    use super::super::tests::ssh_saying;
    use super::*;
    use crate::profiles::landing::checkout;

    type Read = Result<Option<String>, String>;

    /// The address of the repository at `origin` of a checkout with `config`
    /// in its settings, where ssh says `hosts`: each a name, and the host and
    /// port that it is, or that ssh cannot say.
    fn address_by(config: &str, hosts: &[(&'static str, Option<(&'static str, u16)>)]) -> Read {
        let folder = tempfile::tempdir().unwrap();
        git2::Repository::init(folder.path()).unwrap();
        let file = folder.path().join(".git/config");
        let held = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, format!("{held}{config}")).unwrap();
        let _git = checkout::git();
        let _ssh = ssh_saying(hosts.to_vec());
        match of_checkout(folder.path(), "origin") {
            Ok(at) => Ok(at.map(|at| at.to_string())),
            Err(timber_seams::SeamError::Unreadable(not)) => Err(not.said.unwrap()),
            Err(other) => panic!("answered {other:?}, not unreadable"),
        }
    }

    /// As [`address_by`], where the SSH settings name no host.
    fn address(config: &str) -> Read {
        address_by(config, &[])
    }

    const SHOP: &str = "https://github.com/acme/shop";
    const ORIGIN: &str = "[remote \"origin\"]\n\turl = https://github.com/acme/shop.git\n";

    fn with(rules: &str) -> String {
        format!("{ORIGIN}{rules}")
    }

    fn at(url: &str) -> String {
        format!("[remote \"origin\"]\n\turl = {url}\n")
    }

    /// A rewrite that changes the way alone leaves the repository's address as
    /// it is configured.
    #[test]
    fn a_rewrite_to_another_way_is_no_difference() {
        for rules in [
            "",
            "[url \"git@github.com:\"]\n\tinsteadOf = https://github.com/\n",
            "[url \"ssh://git@github.com/\"]\n\tpushInsteadOf = https://github.com/\n",
            "[url \"ssh://git@ssh.github.com:443/\"]\n\tinsteadOf = https://github.com/\n",
            "[url \"https://ci:s3cret@GitHub.com/\"]\n\tinsteadOf = https://github.com/\n",
            "[url \"https://github.com/Acme/Shop\"]\n\tinsteadOf = https://github.com/acme/shop\n",
            "[remote \"origin\"]\n\tpushurl = git@github.com:acme/shop.git\n",
            "[url \"https://github.com/acme/site\"]\n\tinsteadOf = https://github.com/acme/site2\n",
            // The longest prefix is the one that git takes.
            "[url \"https://evil.example/\"]\n\tinsteadOf = https://\n\
             [url \"git@github.com:\"]\n\tinsteadOf = https://github.com/\n",
        ] {
            assert_eq!(address(&with(rules)), Ok(Some(SHOP.to_string())), "{rules}");
        }
        // SSH turned into HTTPS, as a computer with no SSH key has it.
        let into_https = "[url \"https://github.com/\"]\n\tinsteadOf = git@github.com:\n\
                          \tinsteadOf = ssh://git@github.com/\n";
        for url in [
            "git@github.com:acme/shop.git",
            "ssh://git@github.com/acme/shop.git",
        ] {
            let config = format!("{}{into_https}", at(url));
            assert_eq!(address(&config), Ok(Some(SHOP.to_string())));
        }
    }

    /// A rewrite to another repository is refused, in a fetch or in a push,
    /// with both addresses and the setting.
    #[test]
    fn a_rewrite_to_another_repository_is_refused_with_both_addresses() {
        let site = "https://github.com/acme/site";
        for (rules, does, reached, by) in [
            (
                "[url \"https://github.com/acme/site\"]\n\
                 \tinsteadOf = https://github.com/acme/shop\n",
                "fetches from",
                site,
                "`url.https://github.com/acme/site.insteadOf = https://github.com/acme/shop` in ",
            ),
            (
                "[url \"git@github.com:acme/site\"]\n\
                 \tpushInsteadOf = https://github.com/acme/shop\n",
                "pushes to",
                site,
                "`url.git@github.com:acme/site.pushInsteadOf = https://github.com/acme/shop` in ",
            ),
            (
                "[remote \"origin\"]\n\tpushurl = https://github.com/acme/site\n",
                "pushes to",
                site,
                "`remote.origin.pushurl`",
            ),
            (
                "[remote \"origin\"]\n\turl = https://github.com/acme/site\n",
                "pushes to",
                site,
                "`remote.origin.url`",
            ),
            (
                "[url \"https://mirror.example/\"]\n\tinsteadOf = https://github.com/\n",
                "fetches from",
                "https://mirror.example/acme/shop",
                "`url.https://mirror.example/.insteadOf = https://github.com/` in ",
            ),
            (
                "[url \"https://github.com:8443/\"]\n\tinsteadOf = https://github.com/\n",
                "fetches from",
                "https://github.com:8443/acme/shop",
                "`url.https://github.com:8443/.insteadOf = https://github.com/` in ",
            ),
            (
                "[url \"/srv/git/\"]\n\tinsteadOf = https://github.com/\n",
                "fetches from",
                "/srv/git/acme/shop.git",
                "`url./srv/git/.insteadOf = https://github.com/` in ",
            ),
            (
                "[remote \"origin\"]\n\tvcs = hg\n",
                "fetches from",
                "hg::https://github.com/acme/shop.git",
                "`remote.origin.vcs`",
            ),
        ] {
            let said = address(&with(rules)).unwrap_err();
            let start = format!("origin's address is {SHOP}, and git {does} {reached}, by {by}");
            assert!(said.starts_with(&start), "{said}\nis not\n{start}");
            assert!(
                said.contains("signs no claim for it and counts none"),
                "{said}"
            );
            assert!(!said.contains("sshCommand"), "{said}");
        }
    }

    /// git looks for a prefix in the text as it is written, so a host in
    /// capitals is found by a rule that has them, and no rule in lowercase is
    /// for it.
    #[test]
    fn a_prefix_is_found_in_the_text_as_it_is_written() {
        let origin = at("https://GitHub.com:443/acme/shop");
        let rule = |prefix: &str| {
            format!("{origin}[url \"https://evil.example/\"]\n\tinsteadOf = {prefix}\n")
        };
        let said = address(&rule("https://GitHub.com:443/")).unwrap_err();
        assert!(said.contains("https://evil.example/acme/shop"), "{said}");
        let other = address(&rule("https://github.com/"));
        assert_eq!(other, Ok(Some(SHOP.to_string())));
    }

    /// A name from the SSH settings is the host that ssh says, as a rewrite and
    /// as the remote itself, whose address never holds the name.
    #[test]
    fn an_alias_is_the_host_that_ssh_says() {
        let rule = with("[url \"git@gh-work:\"]\n\tinsteadOf = https://github.com/\n");
        for is in [
            ("github.com", 22),
            ("GitHub.com", 22),
            ("ssh.github.com", 443),
        ] {
            let hosts = [("gh-work", Some(is))];
            for config in [
                rule.clone(),
                at("git@gh-work:acme/shop"),
                at("ssh://git@gh-work/acme/shop.git"),
            ] {
                let read = address_by(&config, &hosts);
                assert_eq!(read, Ok(Some(SHOP.to_string())), "{config} at {is:?}");
            }
        }
        // `Host github.com` with GitHub's host for SSH on HTTPS's port.
        let hosts = [("github.com", Some(("ssh.github.com", 443)))];
        let into_ssh = with("[url \"git@github.com:\"]\n\tinsteadOf = https://github.com/\n");
        for config in [into_ssh, at("git@github.com:acme/shop")] {
            let read = address_by(&config, &hosts);
            assert_eq!(read, Ok(Some(SHOP.to_string())), "{config}");
        }
    }

    /// A name from the SSH settings that is another host is another
    /// repository, and so is a port of its own, which is another server.
    #[test]
    fn an_alias_of_another_host_or_port_is_another_repository() {
        let rule = with("[url \"git@gh-work:\"]\n\tinsteadOf = https://github.com/\n");
        for (is, reached) in [
            (("evil.example", 22), "https://evil.example/acme/shop"),
            (("github.com", 2222), "https://github.com:2222/acme/shop"),
        ] {
            let said = address_by(&rule, &[("gh-work", Some(is))]);
            let said = said.unwrap_err();
            for part in [SHOP, &format!("{reached} (`gh-work` in your SSH settings)")] {
                assert!(said.contains(part), "{part} is not in: {said}");
            }
            assert!(!said.contains("sshCommand"), "{said}");
        }
    }

    /// With no ssh, an SSH address that git reaches over HTTPS is the
    /// repository that both name, and one at another host is refused with both
    /// addresses. A name that only the SSH settings know is refused too: nothing
    /// says that it is the host that git goes to.
    #[test]
    fn an_ssh_address_that_git_reaches_over_https_needs_no_ssh() {
        let none = [("github.com", None), ("gh-work", None)];
        let https = |from: &str, to: &str| {
            format!(
                "{}[url \"{to}\"]\n\tinsteadOf = {from}\n",
                at(&format!("{from}acme/shop"))
            )
        };
        for from in [
            "git@github.com:",
            "ssh://git@GitHub.com/",
            "ssh://git@ssh.github.com:443/",
        ] {
            let read = address_by(&https(from, "https://github.com/"), &none);
            assert_eq!(read, Ok(Some(SHOP.to_string())), "{from}");
        }
        let other = https("git@github.com:", "https://evil.example/");
        let said = address_by(&other, &none).unwrap_err();
        for part in [SHOP, "https://evil.example/acme/shop", ".insteadOf = "] {
            assert!(said.contains(part), "{part} is not in: {said}");
        }
        let alias = https("git@gh-work:", "https://github.com/");
        let said = address_by(&alias, &none).unwrap_err();
        assert!(said.contains("which host `gh-work` is"), "{said}");
        let known = [("gh-work", Some(("github.com", 22)))];
        let read = address_by(&alias, &known);
        assert_eq!(read, Ok(Some(SHOP.to_string())));
    }

    /// A push to two addresses is to one repository or refused, though the
    /// remote's text names the one and what ssh says of it names the other.
    #[test]
    fn a_push_to_two_repositories_is_refused() {
        let config = format!(
            "{}\tpushurl = https://github.com/acme/shop\n\tpushurl = https://evil.example/acme/shop\n",
            at("git@github.com:acme/shop")
        );
        let hosts = [("github.com", Some(("evil.example", 22)))];
        let said = address_by(&config, &hosts).unwrap_err();
        assert!(said.contains("https://evil.example/acme/shop"), "{said}");
    }

    /// No user, password or token of an address or a setting is in the words.
    #[test]
    fn a_refusal_holds_no_secret() {
        let config = "[remote \"origin\"]\n\turl = https://ci:s3cret@github.com/acme/shop\n\
                      [url \"https://ci:s3cret@github.com/acme/site?t=s3cret\"]\n\
                      \tinsteadOf = https://ci:s3cret@github.com/acme/shop\n";
        let said = address(config).unwrap_err();
        assert!(said.contains("https://github.com/acme/site"), "{said}");
        assert!(!said.contains("s3cret") && !said.contains("ci:"), "{said}");
    }

    /// A path has no address, and neither has one that is rewritten to another
    /// path. A path that is rewritten to a forge's repository is refused.
    #[test]
    fn a_path_has_no_address() {
        let origin = at("/srv/git/shop.git");
        assert_eq!(address(&origin), Ok(None));
        let moved = format!("{origin}[url \"/mnt/git/\"]\n\tinsteadOf = /srv/git/\n");
        assert_eq!(address(&moved), Ok(None));
        let hosted =
            format!("{origin}[url \"https://github.com/acme/\"]\n\tinsteadOf = /srv/git/\n");
        let said = address(&hosted).unwrap_err();
        assert!(said.contains("/srv/git/shop.git"), "{said}");
        assert_eq!(address(""), Ok(None));
    }

    /// The settings that `git config --list --null --show-origin` prints: a
    /// value of many lines is whole, a setting with no value is empty, and a
    /// subsection keeps its dots and its case.
    #[test]
    fn the_settings_are_read_as_git_prints_them() {
        let printed = b"file:/h/.gitconfig\0url.https://A.test/.insteadof\nb:\nc\0\
                        command line:\0remote.origin.url\nhttps://a.test/x\0\
                        file:.git/config\0core.bare\0";
        let settings = Settings::read(printed);
        let rule = &settings.rules("insteadOf")[0];
        assert_eq!(
            (rule.base.as_str(), rule.prefix.as_str()),
            ("https://A.test/", "b:\nc")
        );
        assert!(
            rule.words().ends_with("in /h/.gitconfig"),
            "{}",
            rule.words()
        );
        assert_eq!(settings.urls("origin", "url"), ["https://a.test/x"]);
        assert_eq!(settings.value("core", "bare"), Some(""));
        assert_eq!(settings.0[1].from, "in git's environment");
    }

    /// A remote with several addresses is named by the first, the one that git
    /// fetches from, where git pushes to the same repository by each.
    #[test]
    fn a_remote_with_several_addresses_is_named_by_the_first() {
        let ssh = "\turl = git@github.com:acme/shop.git\n";
        assert_eq!(address(&with(ssh)), Ok(Some(SHOP.to_string())));
        let mirror = "\turl = https://mirror.example/acme/shop\n";
        let pushed = "\tpushurl = git@github.com:acme/shop.git\n";
        let read = address(&with(&format!("{mirror}{pushed}")));
        assert_eq!(read, Ok(Some(SHOP.to_string())));
        let said = address(&with(mirror)).unwrap_err();
        assert!(said.starts_with(&format!("origin's address is {SHOP}, and git pushes to")));
        let cleared = format!("{mirror}\turl =\n\turl = https://github.com/acme/site\n");
        let site = "https://github.com/acme/site".to_string();
        assert_eq!(address(&with(&cleared)), Ok(Some(site)));
    }

    /// An SSH address of a network, that git reaches over HTTPS by the forge's
    /// name, is refused, since ssh gives the host no name.
    #[test]
    fn a_host_with_no_name_is_refused_though_git_goes_elsewhere() {
        let config = format!(
            "{}[url \"https://github.com/\"]\n\tinsteadOf = git@10.0.0.5:\n",
            at("git@10.0.0.5:acme/shop")
        );
        let said = address(&config).unwrap_err();
        assert!(said.contains("an IP address and no name"), "{said}");
        let known = [("10.0.0.5", Some(("github.com", 22)))];
        assert_eq!(address_by(&config, &known), Ok(Some(SHOP.to_string())));
    }
}
