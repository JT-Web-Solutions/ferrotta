//! The approvals entries pass before they're published. Each workflow is defined in
//! `content/workflows/{handle}.yaml` and chosen by the collections that use it.

use serde::{Deserialize, Serialize};

use crate::content::{Collection, Label};
use crate::content_files;
use crate::models::User;
use crate::roles::Role;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    /// The file's name without `.yaml`, which collections name the workflow by.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    /// The approvals an entry needs, in their order.
    pub steps: Vec<Step>,
    /// The handles of the roles that publish without asking anyone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bypass: Vec<String>,
}

/// One approval, and who may give it: anyone with one of the roles, and each of the users.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: Label,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub users: Vec<i64>,
}

impl Workflow {
    /// Every workflow, ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let handles = content_files::names(FOLDER).await?;

        let mut workflows = Vec::with_capacity(handles.len());

        for handle in handles {
            workflows.extend(Self::find(&handle).await?);
        }

        Ok(workflows)
    }

    /// Whether a name can be a workflow's handle and so its file name.
    pub fn is_handle(handle: &str) -> bool {
        handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the workflows folder is no workflow.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = format!("{FOLDER}/{handle}.yaml");

        let Some(yaml) = content_files::read(&path).await? else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{path}` isn\'t a valid workflow: {problem}")))
    }

    /// The workflow a collection's entries pass, if it names one that exists.
    pub async fn of(collection: &Collection) -> laravel::Result<Option<Self>> {
        match collection.workflow.as_deref().filter(|_| collection.revisions) {
            Some(handle) => Self::find(handle).await,
            None => Ok(None),
        }
    }

    /// Reads a workflow from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut workflow: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        workflow.handle = handle.to_owned();
        workflow.check()?;

        Ok(workflow)
    }

    fn check(&self) -> Result<(), String> {
        if !Self::is_handle(&self.handle) {
            return Err(format!("`{}` can't be a workflow's handle", self.handle));
        }

        if self.steps.is_empty() {
            return Err("a workflow needs at least one step".to_owned());
        }

        match self
            .steps
            .iter()
            .position(|step| step.roles.is_empty() && step.users.is_empty())
        {
            Some(position) => Err(format!("step {} needs someone who may approve", position + 1)),
            None => Ok(()),
        }
    }

    /// Writes the workflow to its YAML file, creating the workflows folder if needed.
    pub async fn save(&self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;

        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;

        content_files::write(&format!("{FOLDER}/{}.yaml", self.handle), &yaml).await?;

        Ok(())
    }

    pub async fn delete(self) -> laravel::Result<()> {
        content_files::remove(&format!("{FOLDER}/{}.yaml", self.handle)).await?;

        Ok(())
    }

    /// Whether someone publishes without asking anyone: an administrator, or one of the roles
    /// the workflow lets through.
    pub fn lets_through(&self, role: &Role) -> bool {
        role.is_admin() || self.bypass.contains(&role.handle)
    }

    /// Whether someone may give a step's approval. Whoever publishes without asking may also
    /// approve for others. A step the workflow no longer has counts as its last one.
    pub fn approves(&self, step: usize, user: &User, role: &Role) -> bool {
        let step = &self.steps[step.min(self.steps.len() - 1)];

        self.lets_through(role) || step.roles.contains(&role.handle) || step.users.contains(&user.id)
    }

    /// The first step from `from` on that someone can't approve themselves, which is where their
    /// entry waits next. Nothing means the entry is through.
    pub fn next_step(&self, from: usize, user: &User, role: &Role) -> Option<usize> {
        (from..self.steps.len()).find(|step| !self.approves(*step, user, role))
    }

    /// The users who may give a step's approval by name or by role. Administrators and roles
    /// that publish without asking aren't among them unless the step names them.
    pub async fn approvers_of(&self, step: usize) -> laravel::Result<Vec<User>> {
        let step = &self.steps[step.min(self.steps.len() - 1)];
        let users = User::query().get().await?;

        Ok(users
            .into_iter()
            .filter(|user| step.roles.contains(&user.role) || step.users.contains(&user.id))
            .collect())
    }
}

/// The folder of the content folder these files are kept in.
const FOLDER: &str = "workflows";
