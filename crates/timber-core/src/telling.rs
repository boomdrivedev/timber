//! What an apply tells each tool that is on of its deploy, once its version
//! is judged
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
//! Nothing a tool answers reaches the apply: what one did not take is handed
//! back to the binding, which shows it in the run's output
//! (a-forges-entry-of-a-deploy-decides-nothing).

use timber_seams::{
    one_line, without, AppliedBy, Deploy, DeployState, Given, Installation, SeamError, SeamResult,
    Seams, Secrets, Telling, ToolTold, Untold,
};

use crate::actions::job_token_of;
use crate::place;

/// The tools told of one deploy.
pub(crate) struct Told<'a> {
    seams: &'a Seams,
    secrets: Option<&'a Secrets>,
    installation: Installation,
    applied_by: Option<&'a AppliedBy>,
    deploy: Deploy,
    tools: Vec<&'a ToolTold>,
    /// Each tool that is told, opened at the first state, so an apply that
    /// has nothing to tell reads no key and names nothing that lacks.
    open: Option<Vec<(&'a ToolTold, Box<dyn Telling + 'a>)>>,
    /// Each key that the apply read, its target's and its tools', which are
    /// taken out of why a deploy failed.
    read: Vec<Given>,
}

impl<'a> Told<'a> {
    /// Those of `tools` that are told of `deploy`, which `applied_by` runs
    /// for `installation`, each key read from the place that `secrets`
    /// gives.
    pub(crate) fn of(
        seams: &'a Seams,
        tools: &'a [ToolTold],
        secrets: Option<&'a Secrets>,
        installation: Installation,
        applied_by: Option<&'a AppliedBy>,
        deploy: Deploy,
    ) -> Told<'a> {
        let told = |tool: &&ToolTold| tool.told_of(&deploy.installation);
        Told {
            tools: tools.iter().filter(told).collect(),
            seams,
            secrets,
            installation,
            applied_by,
            deploy,
            open: None,
            read: Vec::new(),
        }
    }

    /// The apply read `keys`, which its target is handed.
    pub(crate) fn read(&mut self, keys: &Given) {
        self.read.push(keys.clone());
    }

    /// The deploy starts.
    pub(crate) fn started(&mut self) {
        self.tell(&DeployState::Started);
    }

    /// The deploy succeeded, its report signed.
    pub(crate) fn succeeded(&mut self) {
        self.tell(&DeployState::Succeeded);
    }

    /// The deploy ended with `not`, whose first line is told as one plain
    /// line. It can hold what the target's program said, so each key that the
    /// apply read is taken out first, its name in its place, before any tool
    /// cuts the line (no-tool-repeats-a-secret-or-a-private-name).
    pub(crate) fn failed(&mut self, not: &SeamError) {
        if self.tools.is_empty() {
            return;
        }
        // The tools' own keys are read as they are opened.
        let open = self.taken();
        self.open = Some(open);
        let keys = self.read.iter().flat_map(|given| {
            let named = given.names().map(|name| (name, given.secret(name)));
            named.filter_map(|(name, key)| Some((key?, format!("({name})"))))
        });
        let said = without(keys, &not.to_string());
        let why = one_line(said.lines().next().unwrap_or_default());
        self.tell(&DeployState::Failed { why });
    }

    /// `state` told to each tool in turn, the drive store let go first,
    /// since a tool may take a minute
    /// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
    fn tell(&mut self, state: &DeployState) {
        if self.tools.is_empty() {
            return;
        }
        let mut open = self.taken();
        for (tool, telling) in &mut open {
            self.seams.drive_store.let_go();
            if let Err(why) = telling.tell(state) {
                self.untold(tool, Some(state.clone()), why);
            }
        }
        self.open = Some(open);
    }

    /// The tools that are told, taken out of `open`, opened where they were
    /// not yet.
    fn taken(&mut self) -> Vec<(&'a ToolTold, Box<dyn Telling + 'a>)> {
        match self.open.take() {
            Some(open) => open,
            None => self.opened(),
        }
    }

    /// Each tool's telling, those named as untold left out that lack a key
    /// or that the binding tells nothing of this deploy.
    fn opened(&mut self) -> Vec<(&'a ToolTold, Box<dyn Telling + 'a>)> {
        let mut open = Vec::new();
        for tool in self.tools.clone() {
            self.seams.drive_store.let_go();
            let telling = self.key(tool).and_then(|key| {
                self.read.push(key.clone());
                self.seams.tools.open(tool, &self.deploy, key)
            });
            match telling {
                Ok(telling) => open.push((tool, telling)),
                Err(why) => self.untold(tool, None, why),
            }
        }
        open
    }

    /// The key that tells `tool`, none where it takes none: the job's own
    /// token where that tells it ([`job_token_of`]), and otherwise the one
    /// that its table names, from the installation's place. A reading of its
    /// own, so it is no key of the deploy: no target is handed it, and no
    /// report names it. What lacks is the answer, naming the key.
    fn key(&self, tool: &ToolTold) -> Result<Given, String> {
        if !tool.takes_a_key() {
            return Ok(Given::none());
        }
        let credentials = &self.seams.credentials;
        if let Some(token) = job_token_of(tool, self.applied_by) {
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
        self.seams.tools.untold(&Untold {
            integration: tool.integration.clone(),
            installation: self.deploy.installation.clone(),
            version: self.deploy.version.version().clone(),
            state,
            why,
        });
    }
}
