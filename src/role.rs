//! What a node is for: its roles, the one declaration of them, and the one
//! parse of a declaration (ADR-0056, amendment 2026-10-01).
//!
//! Seven roles. Three serve one stage of the message path each — receiving,
//! work processing, sending (the owner, 2026-12-08: *So let's retire
//! Executing and introduce Work Processing to be clear, other roles are
//! Receiving and Sending*). A node declaring all three carries a Message's
//! whole Journey in one process, without a process hop, which is what buys
//! latency (ADR-0018 clause 10a); that is what it declares, and it has no
//! name of its own ([`NodeRole::serve_every_stage`]). The other four serve
//! no stage: operational changes runtime state, monitoring reads it,
//! development is the System Tests', and storage is Xmip Storage, the
//! doorway every other node calls for all storage (the owner, 2026-10-01:
//! *to have one or more Xmip Nodes with role Storage would be a safety… Xmip
//! could just do a round robin over Xmip Nodes roled Storage*; ADR-0056,
//! amendment 2026-10-01, the Storage role).
//!
//! The words are exact lowercase only, the owner's rule of 2026-09-24 for the
//! stage words this declaration replaced: `Receiving` is an unknown word. A
//! word of two is written in kebab case, as every value of Xmip's
//! configuration is: `work-processing`. An unknown word is REFUSED, naming
//! it and the words there are (ADR-0055); it is never dropped. Nothing is
//! ever read out of a node's name.

use serde::{Deserialize, Serialize};

use crate::Stage;

/// What a node is for. Kebab-case is the form the host plan writes; the
/// order is the order a declaration is said in.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NodeRole {
    /// Changes runtime state or an operational outcome: claims, checkpoints,
    /// retries, resumes, suspends.
    Operational,
    /// Reads runtime state: health, figures, history, lineage.
    Monitoring,
    /// Serves the receive stage: a Receive Location starts here.
    Receiving,
    /// Serves the process stage: a Subscription routes here and a Work
    /// Process runs here.
    WorkProcessing,
    /// Serves the send stage: a Send Port starts here.
    Sending,
    /// The System Tests': exercises Xmip from outside (ADR-0028).
    Development,
    /// Xmip Storage: serves every storage operation the other nodes call,
    /// in front of the runtime and the administration databases
    /// (`deployment-model.md` sections 3 and 7).
    Storage,
}

impl NodeRole {
    /// Every role, in the order a declaration is said in.
    pub const ALL: [NodeRole; 7] = [
        NodeRole::Operational,
        NodeRole::Monitoring,
        NodeRole::Receiving,
        NodeRole::WorkProcessing,
        NodeRole::Sending,
        NodeRole::Development,
        NodeRole::Storage,
    ];

    /// The words a node may declare: each role's [`name`](Self::name).
    pub const WORDS: [&'static str; 7] = [
        "operational",
        "monitoring",
        "receiving",
        "work-processing",
        "sending",
        "development",
        "storage",
    ];

    /// The role's canonical word, as a declaration, a flag and a published
    /// record say it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Operational => "operational",
            Self::Monitoring => "monitoring",
            Self::Receiving => "receiving",
            Self::WorkProcessing => "work-processing",
            Self::Sending => "sending",
            Self::Development => "development",
            Self::Storage => "storage",
        }
    }

    /// The role a word names, exactly and in lowercase, or `None`.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.name() == word)
    }

    /// The stages of the message path the role serves, in path order: one
    /// for each of the three stage roles, none otherwise.
    #[must_use]
    pub const fn stages(self) -> &'static [Stage] {
        match self {
            Self::Receiving => &[Stage::Receive],
            Self::WorkProcessing => &[Stage::Process],
            Self::Sending => &[Stage::Send],
            Self::Operational | Self::Monitoring | Self::Development | Self::Storage => &[],
        }
    }

    /// Whether `roles` together serve every stage of the message path: a
    /// node declaring them carries a Message its whole Journey in one
    /// process, the low-latency choice (ADR-0018 clause 10a). The one
    /// reading of it, from what a node declares and never from a name.
    #[must_use]
    pub fn serve_every_stage(roles: &[NodeRole]) -> bool {
        Stage::ALL
            .into_iter()
            .all(|stage| roles.iter().any(|role| role.stages().contains(&stage)))
    }

    /// What a node declaring the role is for, in the words every surface
    /// shows a node's purpose in — on hover over it on the Topology and the
    /// Monitor, Web and Desktop alike, and beside it in the command line's
    /// and PowerShell's node rows (the owner, 2026-11-12: *There has to be a
    /// tooltip, regardless of Web or MAUI. what are nodes purpose*). Worded
    /// from `deployment-model.md` section 3's *May* column; said here once.
    #[must_use]
    pub const fn meaning(self) -> &'static str {
        match self {
            Self::Operational => "changes runtime state or an operational outcome",
            Self::Monitoring => "inspects runtime state: health, figures, history, lineage",
            Self::Receiving => "takes Streams in and makes Messages",
            Self::WorkProcessing => "routes and transforms Messages by Subscription",
            Self::Sending => "delivers Messages out",
            Self::Development => "exercises Xmip from outside",
            Self::Storage => "is the doorway to all storage: Xmip Storage",
        }
    }

    /// What a node declaring `roles` is for: each role said as
    /// [`said`](Self::said) says them, with its [`meaning`](Self::meaning),
    /// one per line; a node declaring none says so, since declaring none is
    /// a choice, not an absence. The one purpose every surface shows
    /// (`xmip_role_purpose_v1`, `xmip_operate.h` section 7).
    #[must_use]
    pub fn purpose(roles: &[NodeRole]) -> String {
        let said = Self::said(roles);
        if said.is_empty() {
            return "declares no role".to_string();
        }
        let mut purpose = String::new();
        for role in said {
            if !purpose.is_empty() {
                purpose.push('\n');
            }
            purpose.push_str(role.name());
            purpose.push_str(": ");
            purpose.push_str(role.meaning());
        }
        purpose
    }

    /// The role that serves exactly `stage`.
    #[must_use]
    pub const fn serving(stage: Stage) -> Self {
        match stage {
            Stage::Receive => Self::Receiving,
            Stage::Process => Self::WorkProcessing,
            Stage::Send => Self::Sending,
        }
    }

    /// `roles` as one declaration says them: each at most once, in
    /// [`ALL`](Self::ALL)'s order.
    #[must_use]
    pub fn said(roles: &[NodeRole]) -> Vec<NodeRole> {
        Self::ALL
            .into_iter()
            .filter(|role| roles.contains(role))
            .collect()
    }

    /// The roles a declaration names: words separated by commas or `+`,
    /// blanks ignored, returned as [`said`](Self::said) says them. The empty
    /// declaration declares no role, which is a real answer.
    ///
    /// # Errors
    ///
    /// When any word is no role: REFUSED, naming every such word and the
    /// words a node may declare (ADR-0055).
    pub fn declared(raw: &str) -> Result<Vec<Self>, String> {
        let words: Vec<&str> = raw
            .split([',', '+'])
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .collect();
        let strangers: Vec<&str> = words
            .iter()
            .copied()
            .filter(|word| Self::named(word).is_none())
            .collect();
        if !strangers.is_empty() {
            return Err(format!(
                "REFUSED: no role is called {}; a node declares {}, or nothing at all.",
                strangers.join(", "),
                Self::WORDS.join(", ")
            ));
        }
        let roles: Vec<Self> = words.into_iter().filter_map(Self::named).collect();
        Ok(Self::said(&roles))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_the_roles_names_in_order() {
        assert_eq!(NodeRole::ALL.map(NodeRole::name), NodeRole::WORDS);
        assert!(NodeRole::Development > NodeRole::Sending);
        assert!(NodeRole::Storage > NodeRole::Development);
        assert_eq!(NodeRole::Storage.stages(), []);
        for stage in Stage::ALL {
            assert_eq!(NodeRole::serving(stage).stages(), [stage]);
        }
    }

    #[test]
    fn the_three_stage_roles_serve_every_stage_and_are_said_each() {
        let three = NodeRole::declared("sending + receiving, work-processing").expect("three");
        assert_eq!(
            three,
            [
                NodeRole::Receiving,
                NodeRole::WorkProcessing,
                NodeRole::Sending
            ]
        );
        assert!(NodeRole::serve_every_stage(&three));
        assert_eq!(
            NodeRole::declared("work-processing+sending"),
            Ok(vec![NodeRole::WorkProcessing, NodeRole::Sending])
        );
        assert!(!NodeRole::serve_every_stage(&[
            NodeRole::WorkProcessing,
            NodeRole::Sending
        ]));
        assert!(!NodeRole::serve_every_stage(&[]));
        assert_eq!(NodeRole::Operational.stages(), []);
    }

    #[test]
    fn every_role_has_a_meaning_and_a_purpose_says_each_once_in_order() {
        for role in NodeRole::ALL {
            assert!(!role.meaning().is_empty(), "{}", role.name());
        }
        assert_eq!(
            NodeRole::purpose(&[NodeRole::Monitoring, NodeRole::Operational]),
            "operational: changes runtime state or an operational outcome\n\
             monitoring: inspects runtime state: health, figures, history, lineage"
        );
        assert_eq!(
            NodeRole::purpose(&[
                NodeRole::Sending,
                NodeRole::Receiving,
                NodeRole::WorkProcessing
            ]),
            "receiving: takes Streams in and makes Messages\n\
             work-processing: routes and transforms Messages by Subscription\n\
             sending: delivers Messages out",
            "the three said each, in order"
        );
        assert_eq!(NodeRole::purpose(&[]), "declares no role");
    }

    #[test]
    fn a_declaration_reads_once_each_and_empty_is_none() {
        assert_eq!(
            NodeRole::declared(" sending + receiving ,, receiving"),
            Ok(vec![NodeRole::Receiving, NodeRole::Sending])
        );
        assert_eq!(NodeRole::declared(""), Ok(Vec::new()));
        assert_eq!(NodeRole::declared(" , + "), Ok(Vec::new()));
    }

    #[test]
    fn a_word_is_exact_lowercase_and_an_unknown_one_is_refused_by_name() {
        assert_eq!(
            NodeRole::declared("Sending + RECEIVING"),
            Err(
                "REFUSED: no role is called Sending, RECEIVING; a node declares operational, \
                 monitoring, receiving, work-processing, sending, development, storage, or \
                 nothing at all."
                    .to_string()
            )
        );
        let refusal = NodeRole::declared("receiving,receive").expect_err("receive is a stage");
        assert!(refusal.contains("called receive;"), "{refusal}");
        let refusal = NodeRole::declared("work processing").expect_err("kebab case only");
        assert!(refusal.contains("called work processing;"), "{refusal}");
        assert!(NodeRole::named("").is_none());
    }
}
