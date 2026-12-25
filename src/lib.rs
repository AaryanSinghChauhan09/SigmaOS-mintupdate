//! SigmaOS-mintupdate — update policy engine and backend-reported update
//! lifecycle for SigmaOS.
//!
//! The component classifies available updates reported by a pluggable
//! [`UpdateBackend`] and decides, per item, whether the update should be
//! applied automatically, only surfaced as a notification, or held by
//! policy. It performs **no** repository or package operations itself —
//! backends report, the engine decides.
//!
//! Channel model (inspired by the two-track stable/current update
//! channels used by desktop distributions):
//! - [`Channel::Stable`] — auto-apply security updates; minor updates are
//!   notifications unless `auto_minor` is enabled.
//! - [`Channel::Current`] — auto-apply security and minor updates;
//!   major releases are always notifications.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Classification of an available update, mirroring how distributions
/// bucket changelog urgency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateClass {
    /// Security fix — highest priority, eligible for unattended install.
    Security,
    /// Bug fix with no user-facing feature change.
    Bugfix,
    /// New feature or enhancement.
    Feature,
    /// Major release (kernel, desktop, toolchain) — never auto-applied.
    Major,
}

impl UpdateClass {
    /// Parse a class keyword (`security|bugfix|feature|major`).
    pub fn parse(raw: &str) -> Result<Self, MintUpdateError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "security" => Ok(Self::Security),
            "bugfix" => Ok(Self::Bugfix),
            "feature" => Ok(Self::Feature),
            "major" => Ok(Self::Major),
            other => Err(MintUpdateError::InvalidClass(other.to_string())),
        }
    }

    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Security => "security",
            Self::Bugfix => "bugfix",
            Self::Feature => "feature",
            Self::Major => "major",
        }
    }
}

/// Update channel — the distribution's release cadence track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    /// Conservative track: security auto, minor updates notify.
    Stable,
    /// Current track: security and minor updates auto, major notify.
    Current,
}

impl Channel {
    /// Parse a channel keyword (`stable|current`).
    pub fn parse(raw: &str) -> Result<Self, MintUpdateError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "stable" => Ok(Self::Stable),
            "current" => Ok(Self::Current),
            other => Err(MintUpdateError::InvalidChannel(other.to_string())),
        }
    }

    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Current => "current",
        }
    }
}

/// What the engine decided for one reported update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    /// Policy allows unattended application.
    Apply,
    /// Surface to the user; do not apply automatically.
    Notify,
    /// Explicitly held back by policy.
    Hold,
}

impl Decision {
    /// Canonical string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Apply => "apply",
            Self::Notify => "notify",
            Self::Hold => "hold",
        }
    }
}

/// One update reported by a backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateItem {
    /// Package/component name.
    pub name: String,
    /// Currently installed version.
    pub from_version: String,
    /// Candidate version.
    pub to_version: String,
    /// Update classification.
    #[serde(default = "default_class")]
    pub class: UpdateClass,
    /// Backend that reported the item (e.g. `apt`, `pacman`, `file`).
    #[serde(default = "default_backend_name")]
    pub backend: String,
}

fn default_class() -> UpdateClass {
    UpdateClass::Bugfix
}

fn default_backend_name() -> String {
    "unknown".to_string()
}

/// Update policy: channel plus per-class automation switches and holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePolicy {
    /// Release track.
    pub channel: Channel,
    /// Auto-apply [`UpdateClass::Security`] updates.
    pub auto_security: bool,
    /// Auto-apply [`UpdateClass::Bugfix`] and [`UpdateClass::Feature`]
    /// updates.
    pub auto_minor: bool,
    /// Package names pinned by the administrator — always [`Decision::Hold`].
    #[serde(default)]
    pub held: BTreeSet<String>,
}

impl Default for UpdatePolicy {
    fn default() -> Self {
        Self {
            channel: Channel::Stable,
            auto_security: true,
            auto_minor: false,
            held: BTreeSet::new(),
        }
    }
}

impl UpdatePolicy {
    /// Decide the action for one update under this policy.
    pub fn decide(&self, item: &UpdateItem) -> Decision {
        if self.held.contains(&item.name) {
            return Decision::Hold;
        }
        match item.class {
            UpdateClass::Security => {
                if self.auto_security {
                    Decision::Apply
                } else {
                    Decision::Notify
                }
            }
            UpdateClass::Bugfix | UpdateClass::Feature => {
                if self.auto_minor {
                    Decision::Apply
                } else {
                    Decision::Notify
                }
            }
            // Major releases always require a human decision, on every
            // channel — the same rule desktop updaters apply to kernel and
            // desktop upgrades.
            UpdateClass::Major => Decision::Notify,
        }
    }
}

/// An update item paired with the engine's decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportItem {
    /// The reported update.
    pub item: UpdateItem,
    /// Policy decision for it.
    pub decision: Decision,
}

/// Result of one backend check pass through the policy engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateReport {
    /// Name of the backend that produced the items.
    pub backend: String,
    /// Items sorted by name for deterministic output.
    pub items: Vec<ReportItem>,
}

impl UpdateReport {
    /// Count items per decision.
    pub fn decision_counts(&self) -> (usize, usize, usize) {
        let mut apply = 0;
        let mut notify = 0;
        let mut hold = 0;
        for ri in &self.items {
            match ri.decision {
                Decision::Apply => apply += 1,
                Decision::Notify => notify += 1,
                Decision::Hold => hold += 1,
            }
        }
        (apply, notify, hold)
    }
}

/// Errors raised by backends and the update engine.
#[derive(Debug, thiserror::Error)]
pub enum MintUpdateError {
    /// Filesystem or read failure.
    #[error("io error on '{0}': {1}")]
    Io(String, String),
    /// Backend payload could not be parsed.
    #[error("backend '{0}' reported malformed data: {1}")]
    BackendPayload(String, String),
    /// A reported update item is invalid.
    #[error("invalid update item: {0}")]
    InvalidItem(String),
    /// Unknown update class keyword.
    #[error("invalid update class '{0}' (expected security|bugfix|feature|major)")]
    InvalidClass(String),
    /// Unknown channel keyword.
    #[error("invalid channel '{0}' (expected stable|current)")]
    InvalidChannel(String),
    /// Backend check failed.
    #[error("backend check failed: {0}")]
    Backend(String),
    /// Disallowed floating suite or invalid release-upgrade transition.
    #[error("release upgrade error: {0}")]
    ReleaseUpgrade(String),
}

/// Floating suite names rejected for reproducible release upgrades.
pub const FLOATING_SUITES: &[&str] = &["stable", "testing", "oldstable", "oldoldstable"];

/// Planned major release upgrade transition (`mintupgrade` parity).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseUpgradePlan {
    /// Current pinned suite (e.g. `bookworm`).
    pub from_suite: String,
    /// Target pinned suite (e.g. `trixie`).
    pub to_suite: String,
    /// Whether a pre-upgrade system snapshot is required before switching sources.
    pub requires_snapshot: bool,
    /// Ordered release-upgrade steps.
    pub steps: Vec<String>,
}

/// Plan a deterministic major release upgrade (`from_suite` -> `to_suite`),
/// rejecting floating suites (`stable`, `testing`) and requiring a pre-upgrade snapshot.
pub fn plan_release_upgrade(
    from_suite: &str,
    to_suite: &str,
    snapshot_verified: bool,
) -> Result<ReleaseUpgradePlan, MintUpdateError> {
    let from = from_suite.trim();
    let to = to_suite.trim();
    if from.is_empty() || to.is_empty() {
        return Err(MintUpdateError::ReleaseUpgrade(
            "from_suite and to_suite cannot be empty".into(),
        ));
    }
    if FLOATING_SUITES.contains(&from) || FLOATING_SUITES.contains(&to) {
        return Err(MintUpdateError::ReleaseUpgrade(format!(
            "floating suite disallowed in release upgrade ({from} -> {to})"
        )));
    }
    if from == to {
        return Err(MintUpdateError::ReleaseUpgrade(format!(
            "target suite '{to}' matches current suite"
        )));
    }
    if !snapshot_verified {
        return Err(MintUpdateError::ReleaseUpgrade(
            "pre-upgrade snapshot must be verified before release upgrade".into(),
        ));
    }

    Ok(ReleaseUpgradePlan {
        from_suite: from.to_string(),
        to_suite: to.to_string(),
        requires_snapshot: true,
        steps: vec![
            format!("verify SigmaOS-timeshift snapshot before {from} -> {to}"),
            format!(
                "rewrite deb822 .sources Suites from '{from}' to '{to}' with Signed-By preserved"
            ),
            "sigmaos-apt update && sigmaos-apt full-upgrade".into(),
            "sigmaos-needrestart check kernel/service restarts".into(),
        ],
    })
}

/// A source of available updates. Implementations report; they never act.
pub trait UpdateBackend {
    /// Stable backend identifier recorded in reports.
    fn name(&self) -> &str;
    /// Return the currently available updates.
    fn check(&self) -> Result<Vec<UpdateItem>, MintUpdateError>;
}

/// Validate a single reported item (fail-fast at the trust boundary).
fn validate_item(item: &UpdateItem) -> Result<(), MintUpdateError> {
    if item.name.trim().is_empty() {
        return Err(MintUpdateError::InvalidItem("empty package name".into()));
    }
    if item.name.chars().any(char::is_whitespace) {
        return Err(MintUpdateError::InvalidItem(format!(
            "package name '{}' contains whitespace",
            item.name
        )));
    }
    if item.from_version.trim().is_empty() || item.to_version.trim().is_empty() {
        return Err(MintUpdateError::InvalidItem(format!(
            "'{}' has an empty version field",
            item.name
        )));
    }
    Ok(())
}

/// JSON file backend: reads an array of [`UpdateItem`] objects. Useful for
/// CI fixtures, offline mirrors of backend output, and testing the policy
/// engine without touching a live package system.
pub struct FileBackend {
    path: PathBuf,
}

impl FileBackend {
    /// Create a backend reading updates from `path`.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Path this backend reads.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl UpdateBackend for FileBackend {
    fn name(&self) -> &str {
        "file"
    }

    fn check(&self) -> Result<Vec<UpdateItem>, MintUpdateError> {
        let raw = fs::read_to_string(&self.path)
            .map_err(|e| MintUpdateError::Io(self.path.display().to_string(), e.to_string()))?;
        let mut items: Vec<UpdateItem> = serde_json::from_str(&raw)
            .map_err(|e| MintUpdateError::BackendPayload("file".to_string(), e.to_string()))?;
        for item in &mut items {
            if item.backend.is_empty() {
                item.backend = "file".to_string();
            }
            validate_item(item)?;
        }
        Ok(items)
    }
}

/// The update engine: a backend plus the policy applied to its reports.
pub struct UpdateEngine<B: UpdateBackend> {
    backend: B,
    policy: UpdatePolicy,
}

impl<B: UpdateBackend> UpdateEngine<B> {
    /// Create an engine over `backend` with the default stable policy.
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            policy: UpdatePolicy::default(),
        }
    }

    /// Create an engine with an explicit policy.
    pub fn with_policy(backend: B, policy: UpdatePolicy) -> Self {
        Self { backend, policy }
    }

    /// Borrow the active policy.
    pub fn policy(&self) -> &UpdatePolicy {
        &self.policy
    }

    /// Borrow the backend.
    pub fn backend(&self) -> &B {
        &self.backend
    }

    /// Run one check pass: query the backend, validate items, sort by name,
    /// and attach a policy decision to each.
    pub fn check(&self) -> Result<UpdateReport, MintUpdateError> {
        let mut items = self.backend.check()?;
        for item in &items {
            validate_item(item)?;
        }
        items.sort_by(|a, b| a.name.cmp(&b.name));
        let report_items = items
            .into_iter()
            .map(|item| {
                let decision = self.policy.decide(&item);
                ReportItem { item, decision }
            })
            .collect();
        Ok(UpdateReport {
            backend: self.backend.name().to_string(),
            items: report_items,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StaticBackend(Vec<UpdateItem>);

    impl UpdateBackend for StaticBackend {
        fn name(&self) -> &str {
            "static"
        }
        fn check(&self) -> Result<Vec<UpdateItem>, MintUpdateError> {
            Ok(self.0.clone())
        }
    }

    fn item(name: &str, class: UpdateClass) -> UpdateItem {
        UpdateItem {
            name: name.to_string(),
            from_version: "1.0".to_string(),
            to_version: "1.1".to_string(),
            class,
            backend: "static".to_string(),
        }
    }

    #[test]
    fn stable_policy_applies_security_notifies_minor() {
        // Arrange
        let backend = StaticBackend(vec![
            item("alpha", UpdateClass::Security),
            item("beta", UpdateClass::Bugfix),
            item("gamma", UpdateClass::Major),
        ]);
        let engine = UpdateEngine::new(backend);

        // Act
        let report = engine.check().unwrap();

        // Assert
        assert_eq!(report.decision_counts(), (1, 2, 0));
        assert_eq!(report.items[0].item.name, "alpha");
        assert_eq!(report.items[0].decision, Decision::Apply);
        assert_eq!(report.items[2].decision, Decision::Notify);
    }

    #[test]
    fn held_package_is_never_applied() {
        // Arrange
        let backend = StaticBackend(vec![item("pinned", UpdateClass::Security)]);
        let mut policy = UpdatePolicy::default();
        policy.held.insert("pinned".to_string());
        let engine = UpdateEngine::with_policy(backend, policy);

        // Act
        let report = engine.check().unwrap();

        // Assert
        assert_eq!(report.items[0].decision, Decision::Hold);
    }

    #[test]
    fn current_channel_auto_applies_minor() {
        // Arrange
        let backend = StaticBackend(vec![
            item("a", UpdateClass::Bugfix),
            item("b", UpdateClass::Feature),
        ]);
        let mut policy = UpdatePolicy {
            channel: Channel::Current,
            ..UpdatePolicy::default()
        };
        policy.auto_minor = true;
        let engine = UpdateEngine::with_policy(backend, policy);

        // Act
        let report = engine.check().unwrap();

        // Assert
        assert_eq!(report.decision_counts(), (2, 0, 0));
    }

    #[test]
    fn invalid_item_fails_fast() {
        // Arrange
        let mut bad = item("", UpdateClass::Bugfix);
        bad.from_version = "  ".to_string();
        let engine = UpdateEngine::new(StaticBackend(vec![bad]));

        // Act
        let result = engine.check();

        // Assert
        assert!(matches!(result, Err(MintUpdateError::InvalidItem(_))));
    }

    #[test]
    fn release_upgrade_requires_snapshot_and_pinned_suites() {
        // Arrange & Act
        let ok = plan_release_upgrade("bookworm", "trixie", true).expect("valid upgrade plan");
        let no_snap = plan_release_upgrade("bookworm", "trixie", false)
            .expect_err("missing snapshot must fail");
        let floating =
            plan_release_upgrade("bookworm", "stable", true).expect_err("floating suite must fail");

        // Assert
        assert_eq!(ok.from_suite, "bookworm");
        assert_eq!(ok.to_suite, "trixie");
        assert_eq!(ok.steps.len(), 4);
        assert!(matches!(no_snap, MintUpdateError::ReleaseUpgrade(_)));
        assert!(matches!(floating, MintUpdateError::ReleaseUpgrade(_)));
    }
}
