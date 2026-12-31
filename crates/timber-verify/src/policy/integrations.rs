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
//! deployments = true                  # told of each deploy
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
//! `deployments` says which deploys the tool is told of ([`Deploys`]), by the
//! `tells.deployment` of its adapter's definition ([`super::tell`]), and
//! `credential` the key that tells it. A tell of timber's own may take
//! settings of the integration's table too, which are read there where it is
//! told of deploys, and one by a program of the repository's own `pass_env`, the
//! host's variables that the program sees beside the few. What the file says of each tool so
//! told is [`Turned::tools`].
//!
//! An integration with `on = false` declares nothing. The names that its
//! releases would have stay known ([`Off`]), for the words of a table that
//! names one.

use std::collections::BTreeMap;

use timber_seams::{
    ComponentName, CredentialName, InstallationId, InstallationName, IntegrationName,
    TargetProfile, ToolTold, REPOSITORY_COMPONENT,
};
use toml::{Table, Value};

use super::pass_env::{pass_env, PASS_ENV};
use super::tell::{tell_of, Tell};
use super::{
    applied_by_of, keys, listed, site_host, File, InstallationTable, POLICY_FILE, SITE_FORM,
};

/// timber's own definitions of integrations' adapters.
const OWN: &str = include_str!("integrations.toml");

/// An installation's table with its component, its name and its header.
pub(super) type Installed = (Option<ComponentName>, String, String, InstallationTable);

/// What an integration's adapter gives it: the adapter that its releases
/// install, none where it makes no release; what runs one, as written; and
/// how it tells its tool of a deploy, none where it tells of none.
#[derive(Default)]
struct Definition {
    release: Option<String>,
    runs: Option<Value>,
    tells: Option<Tell>,
}

impl Definition {
    /// The settings of the integration's table that its tell takes.
    fn taken(&self) -> impl Iterator<Item = &str> {
        let settings = self.tells.iter().flat_map(|tell| &tell.settings);
        let passes = self.tells_by_a_program().then_some(PASS_ENV);
        settings.map(String::as_str).chain(passes)
    }

    /// Whether its tell takes the setting `key` of the integration's table.
    fn takes(&self, key: &str) -> bool {
        self.taken().any(|taken| taken == key)
    }

    fn tells_by_a_program(&self) -> bool {
        self.tells
            .as_ref()
            .is_some_and(|tell| tell.written.is_some())
    }
}

/// What the integrations say beside the releases that they declare: the
/// names of those that are off, and each tool that is told of deploys, by
/// its integration's name.
#[derive(Default)]
pub(super) struct Turned {
    pub off: Off,
    pub tools: Vec<ToolTold>,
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
/// on, and what else the integrations say; `installed` are the ones that
/// `[installations]` declares, whose names no release has. The first table
/// that breaks its form is the words that make the file unreadable.
pub(super) fn turned(
    file: &File,
    components: &[ComponentName],
    installed: &[Installed],
) -> Result<(Vec<Installed>, Turned), String> {
    let adapters = definitions(file)?;
    let mut found = Vec::new();
    let mut turned = Turned::default();
    let mut told = Vec::new();
    let Some(integrations) = &file.integrations else {
        return Ok((found, turned));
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
                turned
                    .off
                    .0
                    .insert((of, name.clone()), integration.table.clone());
                continue;
            }
            let read = integration.release(&adapters, &table, release)?;
            found.push((of, name.clone(), table, read));
        }
        if integration.on {
            integration.judge(&adapters)?;
            told.push(integration);
        } else {
            integration.judge_off()?;
        }
    }
    let releases = |id: &InstallationId| {
        let of = (id.component.clone(), id.name.to_string());
        let table = |(component, name, table, _): &Installed| {
            (*component == of.0 && *name == of.1).then(|| table.clone())
        };
        found.iter().find_map(table).or_else(|| {
            let table = turned.off.0.get(&of)?;
            Some(format!("a release's table of {table}"))
        })
    };
    let mut installed: Vec<InstallationId> = installed
        .iter()
        .map(|(component, name, ..)| InstallationId {
            component: component.clone(),
            name: InstallationName::new(name),
        })
        .collect();
    installed.sort();
    for integration in told {
        turned
            .tools
            .extend(integration.told(&adapters, &installed, &releases)?);
    }
    turned
        .tools
        .sort_by(|a, b| a.integration.cmp(&b.integration));
    Ok((found, turned))
}

/// The definitions that an integration may name: timber's own, and over
/// them each of the policy's `[adapters.<name>]`, whole.
fn definitions(file: &File) -> Result<BTreeMap<String, Definition>, String> {
    let own: Table = toml::from_str(OWN)
        .map_err(|e| format!("timber's own integrations.toml: {}", e.message()))?;
    let mut read = BTreeMap::new();
    for (adapters, own) in [(own.get("adapters"), true), (file.adapters.as_ref(), false)] {
        for (name, definition) in adapters.and_then(Value::as_table).into_iter().flatten() {
            let by = told_by(file, name);
            read.insert(name.clone(), definition_of(name, definition, own, &by)?);
        }
    }
    Ok(read)
}

/// The integrations of `file` whose adapter is `adapter`, by name.
fn told_by<'a>(file: &'a File, adapter: &str) -> Vec<&'a str> {
    let integrations = file.integrations.as_ref().and_then(Value::as_table);
    let integrations = integrations.into_iter().flatten();
    let named = integrations.filter(|(name, table)| {
        let named = table.get("adapter").and_then(Value::as_str);
        named.unwrap_or(name) == adapter
    });
    named.map(|(name, _)| name.as_str()).collect()
}

/// The adapters that timber gives integrations, by name.
fn given() -> Vec<String> {
    toml::from_str::<Table>(OWN)
        .ok()
        .and_then(|own| Some(own.get("adapters")?.as_table()?.keys().cloned().collect()))
        .unwrap_or_default()
}

/// The words that refuse `adapter`, the one that the integration of `table`
/// names, which neither the policy defines nor timber gives.
pub fn no_such_adapter(table: &str, adapter: &str) -> String {
    format!(
        "{table} names the adapter {adapter}, which neither {POLICY_FILE} defines, as [adapters.{adapter}], nor timber gives: timber gives {}",
        given().join(", "),
    )
}

/// What the definition of the adapter `name` gives an integration, one of
/// timber's where `own`, which the integrations `by` name. One with neither `release` nor `tells` is a
/// target's, which its target reads, and gives nothing here. Any other holds
/// those two and, beside `release`, `runs` in the form of an installation's.
fn definition_of(
    name: &str,
    definition: &Value,
    own: bool,
    by: &[&str],
) -> Result<Definition, String> {
    let table = format!("[adapters.{name}]");
    let (release, tells) = (definition.get(keys::RELEASE), definition.get(keys::TELLS));
    let marked = match (release, tells) {
        (None, None) => return Ok(Definition::default()),
        (Some(_), _) => keys::RELEASE,
        (None, Some(_)) => keys::TELLS,
    };
    let beside = definition
        .as_table()
        .into_iter()
        .flat_map(Table::keys)
        .find(|key| ![keys::RELEASE, keys::TELLS, "runs"].contains(&key.as_str()));
    if let Some(key) = beside {
        return Err(format!(
            "{table} names {key} beside {marked}, and the definition of an integration's adapter holds release, runs and tells alone"
        ));
    }
    let runs = definition.get("runs").cloned();
    if release.is_none() && runs.is_some() {
        return Err(format!(
            "{table} names runs and no release, and runs is what runs the releases of an integration"
        ));
    }
    let release = release
        .map(|release| {
            let name = release.as_str().filter(|name| !name.is_empty());
            name.map(str::to_string).ok_or_else(|| {
                format!(
                    "{table} names release = {release}, and release is the name of the adapter that an integration's releases install"
                )
            })
        })
        .transpose()?;
    applied_by_of(&table, &runs)?;
    let tells = tells
        .map(|tells| tell_of(name, tells, own, by))
        .transpose()?;
    Ok(Definition {
        release,
        runs,
        tells,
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

/// Which deploys a tool is told of, as `deployments` says.
enum Deploys<'a> {
    /// `false`, or no `deployments`.
    None,
    /// `true`: those of each installation that is no release.
    Each,
    /// `{ only = [...] }`: those of the installations that it names, each
    /// `<component>/<installation>`.
    Only(Vec<&'a str>),
}

/// Which deploys `written`, the `deployments` of the integration's table
/// `table`, names.
fn deploys_of<'a>(table: &str, written: Option<&'a Value>) -> Result<Deploys<'a>, String> {
    let named = |only: &'a Value| -> Option<Vec<&'a str>> {
        let names: Vec<&str> = only
            .as_array()?
            .iter()
            .map(Value::as_str)
            .collect::<Option<_>>()?;
        (!names.is_empty()).then_some(names)
    };
    match written {
        None | Some(Value::Boolean(false)) => Ok(Deploys::None),
        Some(Value::Boolean(true)) => Ok(Deploys::Each),
        Some(other) => {
            let only = match other.as_table() {
                Some(keys) if keys.len() == 1 => keys.get("only").and_then(named),
                _ => None,
            };
            only.map(Deploys::Only).ok_or_else(|| {
                format!(
                    "{table} names deployments = {other}, and deployments is true, false or {{ only = [\"<component>/<installation>\"] }}, a list of one installation or more"
                )
            })
        }
    }
}

/// One `[integrations.<name>]`, its own keys read and the rest as written.
struct Integration<'a> {
    name: &'a str,
    /// The table as an answer names it.
    table: String,
    on: bool,
    adapter: &'a str,
    deploys: Deploys<'a>,
    credential: Option<CredentialName>,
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
        let deploys = deploys_of(&table, keys.get("deployments"))?;
        let credential = keys
            .get("credential")
            .map(|name| {
                let name = name.as_str().ok_or("it is no text");
                name.and_then(CredentialName::of).map_err(|why| {
                    // The value is in no words, since it may be the key itself.
                    format!(
                        "{table} names credential, and credential is the SecretSpec name of the key that timber tells its tool with: {why}"
                    )
                })
            })
            .transpose()?;
        Ok(Integration {
            name,
            table,
            on,
            adapter,
            deploys,
            credential,
            keys,
        })
    }

    /// The integration as the policy answers it, none where it is told of no
    /// deploy: told of those of `installed`, the installations that are no
    /// release, that its `deployments` takes. `release` answers the table of
    /// an installation that is one.
    fn told(
        self,
        adapters: &BTreeMap<String, Definition>,
        installed: &[InstallationId],
        release: &dyn Fn(&InstallationId) -> Option<String>,
    ) -> Result<Option<ToolTold>, String> {
        let installations = match &self.deploys {
            Deploys::None => return Ok(None),
            Deploys::Each => installed.to_vec(),
            Deploys::Only(names) => {
                let mut only = names
                    .iter()
                    .map(|name| self.only(name, installed, release))
                    .collect::<Result<Vec<_>, _>>()?;
                only.sort();
                only.dedup();
                only
            }
        };
        let definition = self.definition(adapters)?;
        let settings = self.tell_settings(definition)?;
        let pass_env = self.passed(definition)?;
        let tells = definition.tells.as_ref();
        Ok(Some(ToolTold {
            integration: IntegrationName::new(self.name),
            adapter: TargetProfile::new(self.adapter),
            credential: self.credential,
            definition: tells.and_then(|tell| tell.written.clone()),
            settings,
            pass_env,
            installations,
        }))
    }

    /// The one of `installed` that `only` names as `name`.
    fn only(
        &self,
        name: &str,
        installed: &[InstallationId],
        release: &dyn Fn(&InstallationId) -> Option<String>,
    ) -> Result<InstallationId, String> {
        if let Some(found) = installed.iter().find(|id| id.to_string() == name) {
            return Ok(found.clone());
        }
        let table = &self.table;
        let named = name
            .split_once('/')
            .map(|(component, name)| InstallationId {
                component: (component != REPOSITORY_COMPONENT)
                    .then(|| ComponentName::new(component)),
                name: InstallationName::new(name),
            });
        if let Some(release) = named.as_ref().and_then(release) {
            return Err(format!(
                "{table} names {name} in deployments, which {release} declares, and a release is no deploy: remove it"
            ));
        }
        let declared = match installed {
            [] => "none".to_string(),
            some => some
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        };
        Err(format!(
            "{table} names {name} in deployments, and {POLICY_FILE} declares no such installation: each is <component>/<installation>, and it declares {declared}"
        ))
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
        adapters
            .get(self.adapter)
            .ok_or_else(|| no_such_adapter(&self.table, self.adapter))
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
        if self.keys.contains_key("deployments") && definition.tells.is_none() {
            return Err(format!(
                "{table} names deployments, and its adapter {adapter} tells of no deploy: remove it"
            ));
        }
        let its_own = || {
            format!(
                "a release's table, {}, names its own",
                self.release_table("<component>")
            )
        };
        if self.keys.contains_key("credentials") {
            return Err(format!(
                "{table} names credentials, and an integration names one credential, the key that timber tells its tool of deploys with: {}",
                its_own()
            ));
        }
        if self.credential.is_some() {
            let said = match (&self.deploys, &definition.tells) {
                (Deploys::None, _) => Some("deployments tells it of none".to_string()),
                (_, Some(tell)) if !tell.takes_a_key => {
                    Some(format!("its adapter {adapter} takes no key"))
                }
                _ => None,
            };
            if let Some(said) = said {
                return Err(format!(
                    "{table} names credential, the key that timber tells its tool of deploys with, and {said}: {}",
                    its_own()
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
        if self.releases()?.is_empty() {
            let taken = |key: &str| self.told_any() && definition.takes(key);
            if let Some((key, _)) = self.settings().find(|(key, _)| !taken(key)) {
                return Err(self.untaken(key, definition));
            }
        }
        self.passed(definition)?;
        self.tell_settings(definition).map(drop)
    }

    /// Whether `deployments` tells its tool of any deploy.
    fn told_any(&self) -> bool {
        !matches!(self.deploys, Deploys::None)
    }

    /// The settings that the tell of `definition` takes from the table, none
    /// where the tool is told of no deploy; the words that refuse one that
    /// is missing or of another form, which never hold its value.
    fn tell_settings(&self, definition: &Definition) -> Result<BTreeMap<String, String>, String> {
        let tell = definition.tells.as_ref().filter(|_| self.told_any());
        let taken = tell.into_iter().flat_map(|tell| &tell.settings);
        taken
            .map(|key| {
                let table = &self.table;
                let form = match key.as_str() {
                    "site" => SITE_FORM.to_string(),
                    key => format!("{key} is text"),
                };
                let value = self.keys.get(key).ok_or_else(|| {
                    format!("{table} names deployments and no {key}, which timber tells {} with: {form}", self.adapter)
                })?;
                value
                    .as_str()
                    .filter(|text| key != "site" || site_host(text).is_some())
                    .map(|text| (key.clone(), text.to_string()))
                    .ok_or_else(|| format!("{table} names {key} in another form: {form}"))
            })
            .collect()
    }

    /// The host's variables that the table names for the program that tells its tool;
    /// none where no program of the repository's own does, or where the tool is told
    /// of no deploy.
    fn passed(&self, definition: &Definition) -> Result<Vec<String>, String> {
        let names = self.keys.get(PASS_ENV);
        let names = names.filter(|_| self.told_any() && definition.tells_by_a_program());
        let Some(names) = names else {
            return Ok(Vec::new());
        };
        let items = names.as_array();
        let items = items.map(|items| items.iter().map(Value::as_str));
        pass_env(items).map_err(|why| format!("{} {why}", self.table))
    }

    /// The table of an integration that is off keeps its settings, whatever
    /// its adapter; a key close to one of the integration's own is that key
    /// misspelled where no release's table would take it.
    fn judge_off(&self) -> Result<(), String> {
        let misspelled = self
            .settings()
            .find(|(key, _)| keys::INTEGRATION.closest(key).is_some());
        match misspelled {
            Some((key, _)) if self.releases()?.is_empty() => {
                Err(self.untaken(key, &Definition::default()))
            }
            _ => Ok(()),
        }
    }

    /// The words that refuse the setting `key`, which no release takes, nor
    /// the tell of `definition` as `deployments` stands.
    fn untaken(&self, key: &str, definition: &Definition) -> String {
        let release = self.release_table("<component>");
        if definition.takes(key) {
            return format!(
                "{} names {key}, a setting for its releases and for the deploys that it tells of, and it holds no release and names no deployments: add {release}, or write deployments = true",
                self.table
            );
        }
        let instead = keys::INTEGRATION
            .closest(key)
            .or_else(|| keys::closest(key, definition.taken()));
        let instead = match instead {
            Some(instead) => format!("write {instead} in its place, or "),
            None => String::new(),
        };
        format!(
            "{} names {key}, a setting for its releases, and it holds none: {instead}add {release}",
            self.table,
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
