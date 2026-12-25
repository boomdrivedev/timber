//! `[integrations.<name>]`, the tables by which a repository turns a tool on
//! and off by its name
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys),
//! read into the installations that their releases are: each
//! `[integrations.<name>.releases.<component>]` is the installation `<name>`
//! of `<component>`, as though `[installations]` declared it, so no reader of
//! installations knows of an integration.
//!
//! ```toml
//! [integrations.github]
//! draft = true                        # a setting of each release
//!
//! [integrations.github.releases.cli]  # the installation cli/github
//! channel = "stable"
//! files = ["cli.tar.gz"]
//! ```
//!
//! The integration's adapter is the one that `adapter` names, or `<name>`.
//! The policy's `[adapters.<adapter>]` defines it, or timber's own
//! definition, in `integrations.toml` beside this module
//! (timber-meets-each-system-through-an-adapter). Its `release` names the
//! adapter that applies each release, and its `runs` what runs one where
//! neither the release's table nor the integration's says. A key of a
//! release's table that is no installation's is a setting of that adapter,
//! and so is each key of the integration's table that is not its own, for a
//! release that does not name it. The adapter judges its settings, as it
//! judges a target's.
//!
//! An integration with `on = false` declares nothing. The names that its
//! releases would have stay known ([`Off`]), for the words of a table that
//! names one.

use std::collections::BTreeMap;

use timber_seams::{ComponentName, REPOSITORY_COMPONENT};
use toml::{Table, Value};

use super::{applied_by_of, keys, listed, File, InstallationTable, POLICY_FILE};

/// timber's own definitions of integrations' adapters.
const OWN: &str = include_str!("integrations.toml");

/// An installation's table with its component, its name and its header.
pub(super) type Installed = (Option<ComponentName>, String, String, InstallationTable);

/// What an integration's adapter gives it: the adapter that its releases
/// install, none where it makes no release, and what runs one, as written.
struct Definition {
    release: Option<String>,
    runs: Option<Value>,
}

/// The names that the releases of each integration that is off would have,
/// each with that integration's table.
#[derive(Default)]
pub(super) struct Off(BTreeMap<(Option<ComponentName>, String), String>);

impl Off {
    /// Why the file declares no `name` in `component`, where a release of an
    /// integration that is off would be that installation.
    pub(super) fn why(&self, component: &Option<ComponentName>, name: &str) -> Option<String> {
        let table = self.0.get(&(component.clone(), name.to_string()))?;
        Some(format!(
            "which is a release of {table}, and {table} is off: turn it on, or name no release of it"
        ))
    }
}

/// The installation of each release table of `file`'s integrations that are
/// on, and the names of those that are off; `installed` are the ones that
/// `[installations]` declares, whose names no release has. The first table
/// that breaks its form is the words that make the file unreadable.
pub(super) fn releases(
    file: &File,
    components: &[ComponentName],
    installed: &[Installed],
) -> Result<(Vec<Installed>, Off), String> {
    let adapters = definitions(file)?;
    let mut found = Vec::new();
    let mut off = Off::default();
    let Some(integrations) = &file.integrations else {
        return Ok((found, off));
    };
    let integrations = integrations.as_table().ok_or(
        "[integrations] is no table, and it holds a table for each integration, [integrations.<name>]",
    )?;
    for (name, table) in integrations {
        let integration = Integration::read(name, table)?;
        for (component, table, release) in integration.releases()? {
            let of = match integration.on {
                true => Some(component_of(&table, component, components)?),
                false => component_of(&table, component, components).ok(),
            };
            // An integration that is off may keep a release of a component
            // that the file no longer declares.
            let Some(of) = of else { continue };
            if let Some((_, _, other, _)) = installed
                .iter()
                .find(|(component, installed, ..)| *component == of && installed == name)
            {
                let shown = match &of {
                    Some(component) => format!("{component}/{name}"),
                    None => name.clone(),
                };
                return Err(format!(
                    "{other} and {table} each declare the installation {shown}: keep one of them"
                ));
            }
            if !integration.on {
                off.0.insert((of, name.clone()), integration.table.clone());
                continue;
            }
            let read = integration.release(&adapters, &table, release)?;
            found.push((of, name.clone(), table, read));
        }
        if integration.on {
            integration.judge(&adapters)?;
        } else {
            integration.judge_off()?;
        }
    }
    Ok((found, off))
}

/// The definitions that an integration may name: timber's own, and over
/// them each of the policy's `[adapters.<name>]`, whole.
fn definitions(file: &File) -> Result<BTreeMap<String, Definition>, String> {
    let own: Table = toml::from_str(OWN)
        .map_err(|e| format!("timber's own integrations.toml: {}", e.message()))?;
    let mut read = BTreeMap::new();
    for adapters in [own.get("adapters"), file.adapters.as_ref()] {
        for (name, definition) in adapters.and_then(Value::as_table).into_iter().flatten() {
            let table = format!("[adapters.{name}]");
            read.insert(name.clone(), definition_of(&table, definition)?);
        }
    }
    Ok(read)
}

/// The adapters that timber gives integrations, by name.
fn given() -> Vec<String> {
    toml::from_str::<Table>(OWN)
        .ok()
        .and_then(|own| Some(own.get("adapters")?.as_table()?.keys().cloned().collect()))
        .unwrap_or_default()
}

/// What the definition `table` gives an integration. One with no `release`
/// is a target's, which its target reads, and gives nothing here. One with
/// `release` holds that name and, where it names it, `runs` in the form of
/// an installation's.
fn definition_of(table: &str, definition: &Value) -> Result<Definition, String> {
    let Some(release) = definition.get(keys::RELEASE) else {
        return Ok(Definition {
            release: None,
            runs: None,
        });
    };
    let beside = definition
        .as_table()
        .into_iter()
        .flat_map(Table::keys)
        .find(|key| *key != keys::RELEASE && *key != "runs");
    if let Some(key) = beside {
        return Err(format!(
            "{table} names {key} beside release, and the definition of an integration's adapter holds release and runs alone"
        ));
    }
    let release = release.as_str().filter(|name| !name.is_empty()).ok_or_else(|| {
        format!(
            "{table} names release = {release}, and release is the name of the adapter that an integration's releases install"
        )
    })?;
    let runs = definition.get("runs").cloned();
    applied_by_of(table, &runs)?;
    Ok(Definition {
        release: Some(release.to_string()),
        runs,
    })
}

/// The component that the release's table `table` names as `written`: none
/// for `repository` where the file declares none, and otherwise one that it
/// declares.
fn component_of(
    table: &str,
    written: &str,
    components: &[ComponentName],
) -> Result<Option<ComponentName>, String> {
    if components.is_empty() {
        return match written {
            REPOSITORY_COMPONENT => Ok(None),
            _ => Err(format!(
                "{table} names the component {written}, and {POLICY_FILE} declares no component: the release's table is then named {REPOSITORY_COMPONENT}"
            )),
        };
    }
    let named = ComponentName::new(written);
    if components.contains(&named) {
        return Ok(Some(named));
    }
    Err(format!(
        "{table} names the component {written}, which {POLICY_FILE} does not declare; it declares {}",
        listed(components)
    ))
}

/// One `[integrations.<name>]`, its own keys read and the rest as written.
struct Integration<'a> {
    /// The table as an answer names it.
    table: String,
    on: bool,
    adapter: &'a str,
    keys: &'a Table,
}

impl<'a> Integration<'a> {
    fn read(name: &'a str, written: &'a Value) -> Result<Integration<'a>, String> {
        let table = format!("[integrations.{name}]");
        let keys = written
            .as_table()
            .ok_or_else(|| format!("{table} is no table, and an integration is one"))?;
        let on = match keys.get("on") {
            None => true,
            Some(on) => on
                .as_bool()
                .ok_or_else(|| format!("{table} names on = {on}, and on is true or false"))?,
        };
        let adapter = match keys.get("adapter") {
            None => name,
            Some(adapter) => adapter.as_str().ok_or_else(|| {
                format!("{table} names adapter = {adapter}, and adapter is the name of an adapter, text")
            })?,
        };
        Ok(Integration {
            table,
            on,
            adapter,
            keys,
        })
    }

    /// Each release's table: the component that it is named for, its header
    /// and its keys.
    fn releases(&self) -> Result<Vec<(&'a str, String, &'a Table)>, String> {
        let Some(releases) = self.keys.get("releases") else {
            return Ok(Vec::new());
        };
        let form = || {
            format!(
                "releases holds a table for each component, {}",
                self.release_table("<component>")
            )
        };
        let releases = releases.as_table().ok_or_else(|| {
            format!(
                "{} names releases, which is no table: {}",
                self.table,
                form()
            )
        })?;
        releases
            .iter()
            .map(|(component, release)| {
                let table = self.release_table(component);
                let release = release
                    .as_table()
                    .ok_or_else(|| format!("{table} is no table: {}", form()))?;
                Ok((component.as_str(), table, release))
            })
            .collect()
    }

    /// The header of the release's table of `component`.
    fn release_table(&self, component: &str) -> String {
        let header = self.table.strip_suffix(']').unwrap_or(&self.table);
        format!("{header}.releases.{component}]")
    }

    /// The integration's adapter among `adapters`; the words that nothing
    /// defines it otherwise.
    fn definition<'d>(
        &self,
        adapters: &'d BTreeMap<String, Definition>,
    ) -> Result<&'d Definition, String> {
        adapters.get(self.adapter).ok_or_else(|| {
            format!(
                "{} names the adapter {adapter}, which neither {POLICY_FILE} defines, as [adapters.{adapter}], nor timber gives: timber gives {}",
                self.table,
                given().join(", "),
                adapter = self.adapter,
            )
        })
    }

    /// The settings that the integration's table gives its releases: each
    /// key that is not the integration's own.
    fn settings(&self) -> impl Iterator<Item = (&'a String, &'a Value)> {
        self.keys
            .iter()
            .filter(|(key, _)| !keys::INTEGRATION.knows(key))
    }

    /// What the table of an integration that is on asks of its adapter, held
    /// to what the adapter gives.
    fn judge(&self, adapters: &BTreeMap<String, Definition>) -> Result<(), String> {
        let (table, adapter) = (&self.table, self.adapter);
        let definition = self.definition(adapters)?;
        if self.keys.contains_key("deployments") {
            return Err(format!(
                "{table} names deployments, and its adapter {adapter} tells of no deploy: remove it"
            ));
        }
        for key in ["credential", "credentials"] {
            if self.keys.contains_key(key) {
                return Err(format!(
                    "{table} names {key}, which is for telling a tool of deploys, and its adapter {adapter} tells of none: a release's table, {}, names its own",
                    self.release_table("<component>")
                ));
            }
        }
        if self.keys.contains_key("releases") && definition.release.is_none() {
            return Err(format!(
                "{table} names releases, and its adapter {adapter} makes none: [adapters.{adapter}] names no release"
            ));
        }
        for (key, _) in self.settings() {
            if key == "target" {
                return Err(format!(
                    "{table} names target, and the integration's adapter {adapter} gives the target of each release"
                ));
            }
            if keys::INSTALLATION.reads(key) {
                return Err(format!(
                    "{table} names {key}, a key of an installation: a release's table holds it, {}",
                    self.release_table("<component>")
                ));
            }
        }
        applied_by_of(table, &self.keys.get("runs").cloned())?;
        match self.settings().next() {
            Some((key, _)) if self.releases()?.is_empty() => Err(self.untaken(key)),
            _ => Ok(()),
        }
    }

    /// The table of an integration that is off keeps its settings, whatever
    /// its adapter; a key close to one of the integration's own is that key
    /// misspelled where no release's table would take it.
    fn judge_off(&self) -> Result<(), String> {
        let misspelled = self
            .settings()
            .find(|(key, _)| keys::INTEGRATION.closest(key).is_some());
        match misspelled {
            Some((key, _)) if self.releases()?.is_empty() => Err(self.untaken(key)),
            _ => Ok(()),
        }
    }

    /// The words that refuse the setting `key`, which no release takes.
    fn untaken(&self, key: &str) -> String {
        let instead = match keys::INTEGRATION.closest(key) {
            Some(instead) => format!("write {instead} in its place, or "),
            None => String::new(),
        };
        format!(
            "{} names {key}, a setting for its releases, and it holds none: {instead}add {}",
            self.table,
            self.release_table("<component>")
        )
    }

    /// The release's table `table`, its keys `release`, as the table of an
    /// installation: its own installation's keys; every other key, and each
    /// setting of the integration's that it does not name, under
    /// `target.<adapter>`; and `runs` from the first of the release's table,
    /// the integration's and the definition that names it.
    fn release(
        &self,
        adapters: &BTreeMap<String, Definition>,
        table: &str,
        release: &Table,
    ) -> Result<InstallationTable, String> {
        self.judge(adapters)?;
        let definition = self.definition(adapters)?;
        let adapter = definition.release.clone().unwrap_or_default();
        if release.contains_key("target") {
            return Err(format!(
                "{table} names target, and the integration's adapter {} gives the target, {adapter}: write a setting of it in the release's table itself",
                self.adapter
            ));
        }
        let mut installation = Table::new();
        let mut settings: Table = self
            .settings()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        for (key, value) in release {
            let into = match keys::INSTALLATION.reads(key) {
                true => &mut installation,
                false => &mut settings,
            };
            into.insert(key.clone(), value.clone());
        }
        if !installation.contains_key("runs") {
            let runs = self.keys.get("runs").or(definition.runs.as_ref());
            let runs = runs.ok_or_else(|| {
                format!(
                    "{table} names no runs, what runs its apply, and neither does {} nor its adapter {}",
                    self.table, self.adapter
                )
            })?;
            installation.insert("runs".into(), runs.clone());
        }
        let target = Table::from_iter([(adapter, Value::Table(settings))]);
        installation.insert("target".into(), Value::Table(target));
        Value::Table(installation)
            .try_into()
            .map_err(|e: toml::de::Error| format!("{table}: {}", e.message()))
    }
}

#[cfg(test)]
mod tests;
