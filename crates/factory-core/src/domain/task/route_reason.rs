use std::fmt;

use serde::{Deserialize, Serialize};

use super::complexity::Complexity;
use crate::domain::config::auto_merge::AutoMerge;
use crate::domain::finding::finding_id::FindingId;
use crate::domain::finding::severity::Severity;

/// One rule that makes a route `human`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "kebab-case")]
pub enum RouteReason {
    NoComplexity,
    AutoMergeNever,
    AboveLimit {
        complexity: Complexity,
        limit: AutoMerge,
    },
    HumanPath {
        file: String,
        glob: String,
    },
    DeploySteps,
    ManualRollback,
    FindingDecided {
        finding: FindingId,
    },
    RevisedFinding {
        finding: FindingId,
        severity: Severity,
    },
    HumanCheckFailed {
        check: String,
    },
    ForcedByPerson {
        reason: Option<String>,
    },
}

impl fmt::Display for RouteReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RouteReason::NoComplexity => f.write_str("no complexity reported"),
            RouteReason::AutoMergeNever => f.write_str("auto_merge is never"),
            RouteReason::AboveLimit { complexity, limit } => {
                write!(f, "complexity {complexity} is above auto_merge = {limit}")
            }
            RouteReason::HumanPath { file, glob } => write!(f, "touches {file} ({glob})"),
            RouteReason::DeploySteps => f.write_str("the last report has deploy steps"),
            RouteReason::ManualRollback => f.write_str("the last report needs a manual rollback"),
            RouteReason::FindingDecided { finding } => {
                write!(f, "finding {finding} needed a decision")
            }
            RouteReason::RevisedFinding { finding, severity } => {
                write!(f, "revise finding {finding} is {severity}")
            }
            RouteReason::HumanCheckFailed { check } => write!(f, "human check '{check}' failed"),
            RouteReason::ForcedByPerson { reason: None } => f.write_str("forced by a person"),
            RouteReason::ForcedByPerson {
                reason: Some(reason),
            } => write!(f, "forced by a person: {reason}"),
        }
    }
}
