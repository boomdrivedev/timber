//! What an apply tells each tool that is on of its deploy, once its version
//! is judged
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
//! Nothing a tool answers reaches the apply: what one did not take is handed
//! back to the binding, which shows it in the run's output
//! (a-forges-entry-of-a-deploy-decides-nothing).

use std::collections::BTreeSet;

use timber_seams::{
    AppliedBy, Before, CredentialName, Deploy, DeployState, Failure, Given, Installation,
    SeamError, SeamResult, Seams, Secrets, Step, Telling, ToolTold, Untold, Verified,
};

use crate::place;

/// The tools told of one deploy.
pub(crate) struct Told<'a> {
    seams: &'a Seams,
    secrets: Option<&'a Secrets>,
    installation: Installation,
    applied_by: Option<&'a AppliedBy>,
    /// Each credential that the policy names, where a bolt wrote the version.
    withheld: Option<&'a BTreeSet<CredentialName>>,
    deploy: Deploy,
    tools: Vec<&'a ToolTold>,
    /// Each tool that is told, opened at the first state, so an apply that
    /// has nothing to tell reads no key and names nothing that lacks.
    open: Option<Vec<(&'a ToolTold, Box<dyn Telling + 'a>)>>,
}

impl<'a> Told<'a> {
    /// Those of `tools` that are told of `deploy`, which `applied_by` runs
    /// for `installation`, each key read from the place that `secrets`
    /// gives. No program that tells one sees a variable of a name in `withheld`,
    /// for a version that a bolt wrote.
    pub(crate) fn of(
        seams: &'a Seams,
        tools: &'a [ToolTold],
        secrets: Option<&'a Secrets>,
        installation: Installation,
        applied_by: Option<&'a AppliedBy>,
        withheld: Option<&'a BTreeSet<CredentialName>>,
        deploy: Deploy,
    ) -> Told<'a> {
        let told = |tool: &&ToolTold| tool.told_of(&deploy.installation);
        Told {
            tools: tools.iter().filter(told).collect(),
            seams,
            secrets,
            installation,
            applied_by,
            withheld,
            deploy,
            open: None,
        }
    }

    /// The deploy's version is `version`, which carries its proof from here
    /// on, before any tool is opened: the first state is told after it.
    pub(crate) fn carries(&mut self, version: &Verified) {
        self.deploy.version = version.clone();
    }

    /// The deploy starts.
    pub(crate) fn started(&mut self) {
        self.tell(&DeployState::Started);
    }

    /// The deploy succeeded, its report signed and recorded.
    pub(crate) fn succeeded(&mut self) {
        self.tell(&DeployState::Succeeded);
    }

    /// The deploy ended at `step`, which answered `not`: the step and how it
    /// ended are told, and no word of the answer.
    pub(crate) fn failed(&mut self, step: Step, not: &SeamError) {
        let why = Failure::at(&self.deploy.installation, step, not);
        self.tell(&DeployState::Failed { why });
    }

    /// The version was deployed, and no report of it was signed and recorded.
    pub(crate) fn unreported(&mut self) {
        let why = Failure::unreported(&self.deploy.installation);
        self.tell(&DeployState::Failed { why });
    }

    /// The version that the deploy replaced is inactive, told to each tool
    /// that a program of the repository's own tells, once the deploy
    /// succeeded. `before` finds that version, asked only where such a tool is
    /// told; where it cannot, each such tool is named as not told of it.
    pub(crate) fn replaced(&mut self, before: impl FnOnce() -> SeamResult<Option<Before>>) {
        let open = self.open.iter().flatten();
        let programs: Vec<&ToolTold> = open
            .map(|(tool, _)| *tool)
            .filter(|tool| tool.told_by_a_program())
            .collect();
        if programs.is_empty() {
            return;
        }
        match before() {
            Ok(Some(before)) => {
                let before = Box::new(before);
                self.tell_those(&DeployState::Inactive { before }, |tool| {
                    tool.told_by_a_program()
                });
            }
            Ok(None) => {}
            Err(not) => {
                for tool in programs {
                    self.seams
                        .tools
                        .before_unread(&self.missed(tool, None, not.to_string()));
                }
            }
        }
    }

    /// `state` told to each tool.
    fn tell(&mut self, state: &DeployState) {
        self.tell_those(state, |_| true);
    }

    /// `state` told to each tool that `takes` it, in turn, the drive store let
    /// go first, since a tool may take a minute
    /// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
    fn tell_those(&mut self, state: &DeployState, takes: impl Fn(&ToolTold) -> bool) {
        if self.tools.is_empty() {
            return;
        }
        let mut open = match self.open.take() {
            Some(open) => open,
            None => self.opened(),
        };
        for (tool, telling) in open.iter_mut().filter(|(tool, _)| takes(tool)) {
            self.seams.drive_store.let_go();
            if let Err(why) = telling.tell(state) {
                self.untold(tool, Some(state.clone()), why);
            }
        }
        self.open = Some(open);
    }

    /// Each tool's telling, those named as untold left out that the binding
    /// tells nothing of this deploy or that lack a key. The binding asks for
    /// the key, once it knows that it tells the tool.
    fn opened(&self) -> Vec<(&'a ToolTold, Box<dyn Telling + 'a>)> {
        let mut open = Vec::new();
        for tool in &self.tools {
            self.seams.drive_store.let_go();
            let key = || {
                let given = self.key(tool)?;
                Ok(match self.withheld {
                    Some(names) => given.for_a_bolts_version(names.clone()),
                    None => given,
                })
            };
            let telling = self.seams.tools.open(tool, &self.deploy, &key);
            match telling {
                Ok(telling) => open.push((*tool, telling)),
                Err(why) => self.untold(tool, None, why),
            }
        }
        open
    }

    /// The key that tells `tool`, none where it takes none: the one that what
    /// runs the deploy gives, as the binding says of the tool, and otherwise
    /// the one that its table names, from the installation's place. A reading of its
    /// own, so it is no key of the deploy: no target is handed it, and no
    /// report names it. What lacks is the answer, naming the key.
    fn key(&self, tool: &ToolTold) -> Result<Given, String> {
        if !tool.takes_a_key() {
            return Ok(Given::none());
        }
        let credentials = &self.seams.credentials;
        let tools = &self.seams.tools;
        let given = tools.run_gives_credential(tool, self.applied_by);
        if let Some(token) = given.map_err(|not| not.to_string())? {
            let given = credentials.job_token(&self.installation, &[token]);
            return given.map_err(|not| not.to_string());
        }
        let Some(name) = &tool.credential else {
            return Err(format!(
                "[integrations.{}] names no credential, the name of the key that its tool is told with",
                tool.integration
            ));
        };
        let read = || -> SeamResult<Given> {
            let place = place::checked(
                self.seams,
                self.secrets,
                &self.installation,
                self.applied_by,
            )?;
            credentials.read(&self.installation, &place, std::slice::from_ref(name))
        };
        read().map_err(|not| format!("its key {name} was not read: {not}"))
    }

    /// Hands the binding what `tool` was not told.
    fn untold(&self, tool: &ToolTold, state: Option<DeployState>, why: String) {
        self.seams.tools.untold(&self.missed(tool, state, why));
    }

    /// What `tool` was not told of this deploy.
    fn missed(&self, tool: &ToolTold, state: Option<DeployState>, why: String) -> Untold {
        Untold {
            integration: tool.integration.clone(),
            installation: self.deploy.installation.clone(),
            version: self.deploy.version.version().clone(),
            state,
            why,
        }
    }
}
