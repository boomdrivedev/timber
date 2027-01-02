//! The serving process's pages
//! (absent-refused-and-unreadable-are-three-answers,
//! status-reads-what-an-environment-runs-from-its-reports,
//! a-versions-notes-are-rendered-by-the-version-rules-tool): each one HTML
//! document, its styles inline and no script, rendered from one answer of
//! the core and nothing else (every-surface-renders-the-one-cores-answer),
//! every installation with the notes between among it. Every string is
//! escaped, and every refusal and unreadable answer is shown with the
//! source's own words in a `<pre>` of their own.

use std::fmt::Write as _;

use timber_core::{
    unanswered, AskedMove, Between, Channel, ChannelStatus, Channels, Direction, HeadAt,
    InstallationCounts, InstallationStatus, Installations, Logged, MovesOn, Overview, Repositories,
    RepositoryName, Row, State, Status, Unversioned,
};
use timber_seams::{ComponentName, Digest, Promotion, Read, SeamError, SeamResult, StoreSync};
use weir_resident::store::DriveId;

use crate::commands::status::{landing_read, satisfied};
use crate::render::{merges_waiting, utc};

/// `text` with every character HTML gives a meaning escaped.
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            c => escaped.push(c),
        }
    }
    escaped
}

const STYLE: &str = "body{font-family:system-ui,sans-serif;margin:2rem;max-width:72rem;color:#1b1b1b;background:#fff}\
table{border-collapse:collapse;margin:0.5rem 0 1.5rem}\
th,td{text-align:left;padding:0.25rem 0.75rem;border-bottom:1px solid #ddd;vertical-align:top}\
pre{white-space:pre-wrap;background:#f4f4f4;padding:0.5rem;margin:0.25rem 0}\
.not{color:#8a1c1c}.chain{margin:0;padding-left:1.25rem;color:#444}\
@media (prefers-color-scheme:dark){body{color:#e8e8e8;background:#161616}th,td{border-color:#333}pre{background:#222}.not{color:#f09b9b}.chain{color:#bbb}}";

/// One HTML document titled `title` holding `body`.
fn document(title: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(title)
    )
}

/// `not` as a person reads it: timber's reason, then the source's own
/// words, unchanged, in a `<pre>` of their own
/// (absent-refused-and-unreadable-are-three-answers).
pub fn not(not: &SeamError) -> String {
    let mut reason = not.clone();
    let said = match &mut reason {
        SeamError::Absent(_) => None,
        SeamError::Refused(r) => r.said.take(),
        SeamError::Unreadable(u) => u.said.take(),
    };
    let mut html = format!("<span class=\"not\">{}</span>", escape(&reason.to_string()));
    if let Some(said) = said {
        let _ = write!(html, "<pre>{}</pre>", escape(&said));
    }
    html
}

/// A link to the page of `repository`.
fn link(repository: &RepositoryName) -> String {
    format!(
        "<a href=\"{}/status\">{}</a>",
        escape(&repository.path()),
        escape(&repository.to_string())
    )
}

/// The root's page, from every repository the host knows: one row each,
/// the repository linked to its own page, every channel's head, and the
/// installations' four counts or the answer given in their place; a row's
/// own answer spanning the row. `warnings` stand above it all.
pub fn root(answer: &SeamResult<Repositories>, warnings: &[String]) -> String {
    let mut body = String::from("<h1>Every repository on this host</h1>\n");
    warnings_html(&mut body, warnings);
    match answer {
        Err(not) => {
            let _ = writeln!(body, "<p>{}</p>", self::not(not));
        }
        Ok(repositories) => {
            let _ = writeln!(body, "<p>As of {}</p>", utc(repositories.asked_at));
            if repositories.repositories.is_empty() {
                body.push_str(
                    "<p>No checkout on this host has named a repository yet. \
                     <code>timber status --page</code>, run in a checkout, names its \
                     repository here.</p>\n",
                );
            } else {
                body.push_str(
                    "<table>\n<tr><th>repository</th><th>channels</th><th>installations</th></tr>\n",
                );
                for row in &repositories.repositories {
                    match row {
                        Ok(row) => row_html(&mut body, row),
                        Err(not) => {
                            let _ = writeln!(
                                body,
                                "<tr><td colspan=\"3\">{}</td></tr>",
                                self::not(not)
                            );
                        }
                    }
                }
                body.push_str("</table>\n");
            }
        }
    }
    document("timber on this host", &body)
}

/// Each of `warnings` in a paragraph of its own, as the command line says it.
fn warnings_html(body: &mut String, warnings: &[String]) {
    for warning in warnings {
        let _ = writeln!(body, "<p class=\"not\">warning: {}</p>", escape(warning));
    }
}

fn row_html(body: &mut String, row: &Row) {
    let heads = match &row.heads {
        Err(not) => self::not(not),
        Ok(heads) if heads.is_empty() => "no channel declared".to_string(),
        Ok(heads) => {
            let mut list = String::from("<ul class=\"chain\">");
            for head in heads {
                let at = match &head.at {
                    Ok(HeadAt::Empty) => "empty".to_string(),
                    Ok(HeadAt::At { version, index }) => format!(
                        "{} <code>{}</code>",
                        escape(version.as_str()),
                        escape(index.as_str())
                    ),
                    Err(not) => self::not(not),
                };
                let _ = write!(
                    list,
                    "<li>{}/{} {at}</li>",
                    escape(head.component.as_str()),
                    escape(head.channel.as_str())
                );
            }
            list.push_str("</ul>");
            list
        }
    };
    let _ = writeln!(
        body,
        "<tr><td>{}</td><td>{heads}</td><td>{}</td></tr>",
        link(&row.repository),
        installations(&row.installations)
    );
}

/// `repository`'s page, from its status answer: its channels by
/// component, each with its version or empty or its own answer and its
/// chain newest first, each promotion with the notes of the version it
/// moved to, then every installation with the notes between beside one
/// that is behind, and what this host published, each version with its
/// notes beneath it; `warnings` stand above it all
/// (status-reads-what-an-environment-runs-from-its-reports,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
pub fn repository(
    repository: &RepositoryName,
    answer: &SeamResult<Overview>,
    drive: Option<&DriveId>,
    warnings: &[String],
) -> String {
    let mut body = String::from("<p><a href=\"/\">Every repository on this host</a></p>\n");
    let _ = writeln!(body, "<h1>{}</h1>", escape(&repository.to_string()));
    warnings_html(&mut body, warnings);
    match answer {
        Err(not) => {
            let _ = writeln!(body, "<p>{}</p>", self::not(not));
        }
        Ok(overview) => overview_html(&mut body, overview, drive),
    }
    document(&format!("{repository} status"), &body)
}

fn overview_html(body: &mut String, overview: &Overview, drive: Option<&DriveId>) {
    let asked = utc(overview.asked_at);
    match &overview.channels {
        Ok(channels) => {
            let _ = writeln!(
                body,
                "<p>{} at <code>{}</code>, as of {asked}</p>",
                escape(overview.branch.as_str()),
                escape(channels.revision.as_str())
            );
            landing_html(body, &channels.landing);
            channels_html(body, channels);
            waiting_html(body, &overview.waiting);
        }
        Err(not) => {
            let _ = writeln!(
                body,
                "<p>{}, as of {asked}</p>\n<h2>Channels</h2>\n<p>{}</p>",
                escape(overview.branch.as_str()),
                self::not(not)
            );
        }
    }
    store_html(body, drive, &overview.sync);
    installations_html(body, &overview.installations);
    body.push_str("<h2>Published from this host</h2>\n");
    published(body, &overview.published);
}

/// The merges that wait for the next version of each component, as the command
/// line says them, or why they are not known; nothing where none waits.
fn waiting_html(body: &mut String, waiting: &[Unversioned]) {
    for waits in waiting {
        let said = match &waits.merges {
            Ok(merges) => escape(&merges_waiting(merges, "")),
            Err(not) => self::not(not),
        };
        let component = escape(waits.component.as_str());
        let _ = writeln!(body, "<p>{component}: {said}</p>");
    }
}

/// The drive status read, its store, and the store's sync as the drive store
/// gives it, as the command line says them: no backend; or whether it is
/// connected and how many events wait to go, with its last failure, the
/// cloud's refusal of its token and of a push, each with when and its own
/// words in a `<pre>` of their own; or the sync's own answer
/// (a-refused-push-waits-on-its-copy-and-is-shown).
fn store_html(body: &mut String, drive: Option<&DriveId>, sync: &SeamResult<StoreSync>) {
    let named = escape(&crate::commands::status::kept_in(drive));
    body.push_str("<h2>Store</h2>\n");
    match sync {
        Ok(StoreSync::NoBackend) => {
            let _ = writeln!(body, "<p>{named}: no backend</p>");
        }
        Ok(StoreSync::Cloud(cloud)) => {
            let _ = writeln!(
                body,
                "<p>{named}: {}</p>",
                escape(&crate::commands::status::synced(cloud))
            );
            if let Some(failure) = &cloud.last_error {
                let _ = writeln!(
                    body,
                    "<p>last failed {}</p>\n<pre>{}</pre>",
                    utc(failure.at),
                    escape(&failure.words)
                );
            }
            if let Some(refusal) = &cloud.token_refusal {
                let _ = writeln!(
                    body,
                    "<p>the cloud refuses the token</p>\n<pre>{}</pre>",
                    escape(refusal)
                );
            }
            if let Some(refusal) = &cloud.push_refusal {
                let _ = writeln!(
                    body,
                    "<p>the cloud refuses a push of <code>{}</code>, since {}</p>\n<pre>{}</pre>",
                    escape(&refusal.event),
                    utc(refusal.since),
                    escape(&refusal.reason)
                );
            }
        }
        Err(not) => {
            let _ = writeln!(body, "<p>{named}</p>\n<p>{}</p>", self::not(not));
        }
    }
}

/// How the landing read the branch's head, as the command line says it:
/// nothing where it read itself, and where it read the host's copy,
/// when that was fetched or merged and the remote's words, unchanged, in a
/// `<pre>` of their own
/// (absent-refused-and-unreadable-are-three-answers).
fn landing_html(body: &mut String, read: &Read) {
    if let Some((when, said)) = read.away() {
        let _ = writeln!(
            body,
            "<p>landing: {}</p>\n<pre>{}</pre>",
            landing_read(when),
            escape(said)
        );
    }
}

/// Each component's channels in a table of its own, in the order the
/// policy declares them.
fn channels_html(body: &mut String, channels: &Channels) {
    let mut components: Vec<(ComponentName, Vec<&ChannelStatus>)> = Vec::new();
    for channel in &channels.channels {
        let component = channel.declared.channel.component_name();
        match components.iter_mut().find(|(c, _)| *c == component) {
            Some((_, of)) => of.push(channel),
            None => components.push((component, vec![channel])),
        }
    }
    if components.is_empty() {
        body.push_str("<h2>Channels</h2>\n<p>The policy declares no channel.</p>\n");
    }
    for (component, of) in components {
        let _ = writeln!(
            body,
            "<h2>{}</h2>\n<table>\n<tr><th>channel</th><th>bound to</th><th>at</th></tr>",
            escape(component.as_str())
        );
        for channel in of {
            channel_html(body, channel);
        }
        body.push_str("</table>\n");
    }
}

fn channel_html(body: &mut String, channel: &ChannelStatus) {
    let bound = channel
        .declared
        .promotes_from
        .as_ref()
        .map(|to| escape(to.as_str()))
        .unwrap_or_default();
    let at = match &channel.at {
        Ok(Channel::Empty { .. }) => "empty".to_string(),
        Ok(Channel::At { head, chain, read }) => {
            let mut at = format!(
                "{} <code>{}</code>",
                escape(head.to.version.as_str()),
                escape(head.to.index.as_str())
            );
            if let Read::Kept { at: when, said } = read {
                let _ = write!(
                    at,
                    ", as last read {}<pre>{}</pre>",
                    utc(*when),
                    escape(said)
                );
            }
            at.push_str("<ol class=\"chain\" reversed>");
            for (claim, promotion) in chain.iter().rev() {
                let _ = write!(
                    at,
                    "<li>{}{}</li>",
                    promoted(claim, promotion),
                    logged(&channel.notes, promotion)
                );
            }
            at.push_str("</ol>");
            at
        }
        Err(not) => self::not(not),
    };
    let _ = writeln!(
        body,
        "<tr><td>{}</td><td>{bound}</td><td>{at}</td></tr>",
        escape(channel.name().as_str())
    );
}

/// One promotion of a chain, where it moved the channel from, who
/// asked, the policy revision it was judged under with the claims that
/// satisfied it, when, and its claim and its predecessor's
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
/// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
fn promoted(claim: &Digest, promotion: &AskedMove) -> String {
    let from = promotion.from.as_ref().map_or_else(
        || "the first".to_string(),
        |f| {
            format!(
                "from {} <code>{}</code>",
                escape(f.version.as_str()),
                escape(f.index.as_str())
            )
        },
    );
    let after = promotion
        .predecessor
        .as_ref()
        .map_or_else(String::new, |p| {
            format!(" after <code>{}</code>", escape(p.as_str()))
        });
    let satisfied = satisfied(
        promotion
            .policy
            .claims
            .iter()
            .map(|c| format!("<code>{}</code>", escape(c.as_str()))),
    );
    format!(
        "{} <code>{}</code>, {from}, asked by {}, under the policy at <code>{}</code> satisfied by {satisfied}, {}; claim <code>{}</code>{after}",
        escape(promotion.to.version.as_str()),
        escape(promotion.to.index.as_str()),
        escape(promotion.asked_by.as_ref().map_or("no one", timber_seams::SignerId::as_str)),
        escape(promotion.policy.revision.as_str()),
        utc(promotion.at),
        escape(claim.as_str())
    )
}

/// The notes of the version `promotion` moved its channel to, as
/// `notes` answers them, beneath the promotion
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
fn logged(notes: &[Logged], promotion: &Promotion) -> String {
    let to = &promotion.to;
    notes
        .iter()
        .find(|l| l.version == to.version && l.index == to.index)
        .map_or_else(String::new, |l| notes_html(&l.notes))
}

/// A version's notes, escaped in a `<pre>` of their own, or why they
/// cannot be read with the source's own words
/// (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn notes_html(notes: &SeamResult<String>) -> String {
    match notes {
        Ok(text) => format!("<pre>{}</pre>", escape(text)),
        Err(not) => self::not(not),
    }
}

/// The installations' four counts, then a table of every installation: the
/// channel it follows, its state, what it runs and since when, what it
/// should run and what its channel moves on, and beside one that is
/// behind the versions between, each with its notes escaped in a `<pre>`;
/// or the part's own answer
/// (status-reads-what-an-environment-runs-from-its-reports,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn installations_html(body: &mut String, answer: &SeamResult<Installations>) {
    body.push_str("<h2>Installations</h2>\n");
    let part = match answer {
        Ok(part) => part,
        Err(not) => {
            let _ = writeln!(body, "<p>{}</p>", self::not(not));
            return;
        }
    };
    let _ = writeln!(body, "<p>{}</p>", installations(&Ok(part.counts.clone())));
    if part.installations.is_empty() {
        body.push_str("<p>The policy declares no installation.</p>\n");
        return;
    }
    body.push_str(
        "<table>\n<tr><th>installation</th><th>follows</th><th>state</th><th>runs</th>\
         <th>should run</th><th>moves on</th></tr>\n",
    );
    for installation in &part.installations {
        installation_html(body, installation);
    }
    body.push_str("</table>\n");
}

/// One installation's row, each answer in its own cell with its source's
/// words, a reason its state gives that no other cell shows beside the
/// state; then, where it is behind, the versions between on a row of
/// their own (absent-refused-and-unreadable-are-three-answers,
/// an-environment-that-waits-converges-only-by-a-promotion,
/// status-reads-what-an-environment-runs-from-its-reports).
fn installation_html(body: &mut String, installation: &InstallationStatus) {
    let mut shown: Vec<&SeamError> = Vec::new();
    let runs = match &installation.runs {
        Ok(runs) => {
            let mut cell = format!(
                "{} <code>{}</code> since {}",
                escape(runs.version.as_str()),
                escape(runs.index.as_str()),
                escape(&runs.converged_at)
            );
            if let Read::Kept { at, said } = &runs.read {
                let _ = write!(
                    cell,
                    ", reports as last read {}<pre>{}</pre>",
                    utc(*at),
                    escape(said)
                );
            }
            cell
        }
        Err(not) => {
            shown.push(not);
            self::not(not)
        }
    };
    let should = match &installation.should {
        Ok(at) => head_html(at),
        Err(not) => {
            shown.push(not);
            self::not(not)
        }
    };
    let moves_on = match &installation.moves_on {
        Some(MovesOn::Asking { promotes_from, at }) => {
            let whom = if installation.approvers.is_empty() {
                "any member that may claim a promotion".to_string()
            } else {
                installation
                    .approvers
                    .iter()
                    .map(|a| escape(a.as_str()))
                    .collect::<Vec<_>>()
                    .join(" or ")
            };
            let at = match at {
                Ok(at) => head_html(at),
                Err(not) => {
                    shown.push(not);
                    self::not(not)
                }
            };
            format!(
                "waits on {whom} for {} at {at}",
                escape(promotes_from.as_str())
            )
        }
        Some(MovesOn::Reports { after }) => format!(
            "after {}",
            after
                .iter()
                .map(|a| escape(a.as_str()))
                .collect::<Vec<_>>()
                .join(" and ")
        ),
        None => String::new(),
    };
    let state = match &installation.state {
        Ok(State::Converged) => "running what it should".to_string(),
        Ok(State::Behind) => "behind".to_string(),
        Ok(State::Waiting) => "waiting on a person".to_string(),
        Err(not) if shown.contains(&not) => unanswered(not).to_string(),
        Err(not) => format!("unreadable: {}", self::not(not)),
    };
    let _ = writeln!(
        body,
        "<tr><td>{}</td><td>{}/{}</td><td>{state}</td><td>{runs}</td><td>{should}</td>\
         <td>{moves_on}</td></tr>",
        escape(installation.installation.as_str()),
        escape(installation.component.as_str()),
        escape(installation.channel.as_str())
    );
    if let Some(between) = &installation.between {
        let _ = writeln!(
            body,
            "<tr><td></td><td colspan=\"5\">{}</td></tr>",
            between_html(between)
        );
    }
}

/// Where a channel's head puts an installation: a version and its index,
/// or empty.
fn head_html(at: &HeadAt) -> String {
    match at {
        HeadAt::At { version, index } => format!(
            "{} <code>{}</code>",
            escape(version.as_str()),
            escape(index.as_str())
        ),
        HeadAt::Empty => "nothing, its channel is empty".to_string(),
    }
}

/// The versions between, each by its version and its tag's revision
/// with its notes escaped in a `<pre>` beneath, or why they cannot be
/// read (absent-refused-and-unreadable-are-three-answers,
/// a-versions-notes-are-rendered-by-the-version-rules-tool).
fn between_html(answer: &SeamResult<Between>) -> String {
    let between = match answer {
        Ok(between) => between,
        Err(not) => return self::not(not),
    };
    let which = match between.direction {
        Direction::Ahead => "ahead, the versions between",
        Direction::Back => "back, the versions whose changes it leaves",
    };
    if between.versions.is_empty() {
        return format!("{which}: none");
    }
    let mut html = format!("{which}:<ol class=\"chain\">");
    for version in &between.versions {
        let _ = write!(
            html,
            "<li>{} at <code>{}</code>{}</li>",
            escape(version.version.as_str()),
            escape(version.revision.as_str()),
            notes_html(&version.notes)
        );
    }
    html.push_str("</ol>");
    html
}

/// The installations' four counts, or the part's own answer
/// (status-reads-what-an-environment-runs-from-its-reports).
pub fn installations(answer: &SeamResult<InstallationCounts>) -> String {
    match answer {
        Ok(counts) => format!(
            "{} running what they should, {} behind, {} waiting on a person, {} unreadable",
            counts.converged, counts.behind, counts.waiting, counts.unreadable
        ),
        Err(not) => self::not(not),
    }
}

fn published(body: &mut String, answer: &SeamResult<Status>) {
    let status = match answer {
        Ok(status) => status,
        Err(not) => {
            let _ = writeln!(body, "<p>{}</p>", self::not(not));
            return;
        }
    };
    body.push_str(
        "<table>\n<tr><th>component</th><th>version</th><th>tag</th><th>revision</th>\
         <th>branch</th><th>index</th><th>store</th></tr>\n",
    );
    for component in &status.components {
        for shown in &component.versions {
            let entry = &shown.entry;
            let _ = writeln!(
                body,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td><td>{}</td>\
                 <td><code>{}</code></td><td>{}</td></tr>",
                escape(component.component.as_str()),
                escape(entry.version.as_str()),
                escape(&entry.tag),
                escape(entry.revision.as_str()),
                escape(entry.branch.as_str()),
                escape(entry.index.as_str()),
                escape(&entry.store.to_string())
            );
            if let Some(notes) = &shown.notes {
                let _ = writeln!(
                    body,
                    "<tr><td colspan=\"7\">{}</td></tr>",
                    notes_html(notes)
                );
            }
        }
    }
    body.push_str("</table>\n");
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// Whatever words a source or a policy says, the page shows them as
        /// text and never as markup: escaped, they hold no character HTML
        /// gives a meaning but the `&` that opens an entity, and they read
        /// back as the words.
        #[test]
        fn every_character_html_gives_a_meaning_is_escaped(
            text in prop_oneof![any::<String>(), "[<>&\"';#a-z0-9 ]{0,32}"]
        ) {
            let escaped = escape(&text);
            prop_assert!(!escaped.contains(['<', '>', '"', '\'']), "{escaped}");
            let read = escaped
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&amp;", "&");
            prop_assert_eq!(read, text);
        }
    }
}
