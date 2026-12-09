//! The stages of the message path: receive, process, send.
//!
//! A stage is where a Message is on its path; it is not what a node
//! declares. A node declares its roles, and a role says which stages it
//! serves ([`NodeRole::stages`](crate::NodeRole::stages); ADR-0056,
//! amendment 2026-10-01). A scope names no stage: it names an artifact by
//! kind and name, and each kind is on one stage ([`Stage::kinds`]), so a
//! scope's stage is its kind's (ADR-0027, amendment 2026-12-09; until then
//! the stage words were scope segments, `<node>/receive`). The stage words,
//! exact lowercase, name a stage in an Event's type, a unit's declaration
//! and a node role.
//!
//! No other language writes the words or the facts of a stage again: the
//! runtime's library forwards [`Stage::WORDS`], [`Stage::title`],
//! [`Stage::pausable`] and [`Stage::location`] to the surfaces
//! (`xmip_operate.h` section 7), and `Xmip.Surface` calls those (ADR-0056,
//! amendment 2026-09-24). The title is what a person reads: the process
//! stage is the Work Process, never a bare Process (ADR-0018, amendment
//! 2026-10-06; ADR-0027, amendment 2026-11-11).

use crate::artifact::ArtifactKind;

/// A stage of the message path, in path order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Stage {
    Receive,
    Process,
    Send,
}

impl Stage {
    /// Every stage, in message-path order.
    pub const ALL: [Stage; 3] = [Stage::Receive, Stage::Process, Stage::Send];

    /// The stage words, in message-path order: each stage's
    /// [`name`](Self::name).
    pub const WORDS: [&'static str; 3] = ["receive", "process", "send"];

    /// The stage's canonical word, as it appears in an Event's type, a flag
    /// and a unit's declaration.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Stage::Receive => "receive",
            Stage::Process => "process",
            Stage::Send => "send",
        }
    }

    /// The stage as a person reads it on a card, a drawing or a heading:
    /// Receive, Work Process, Send. The owner, 2026-11-10: *it is "Work
    /// Process", never "Process"*. A scope keeps the [`name`](Self::name).
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Stage::Receive => "Receive",
            Stage::Process => "Work Process",
            Stage::Send => "Send",
        }
    }

    /// The stage a word names, exactly and in lowercase, or `None` when no
    /// stage is called that.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stage| stage.name() == word)
    }

    /// The stage a handoff goes on to: receive to process, process to send.
    /// Send closes the path and hands nothing on.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self {
            Self::Receive => Some(Self::Process),
            Self::Process => Some(Self::Send),
            Self::Send => None,
        }
    }

    /// Whether an operator may pause the stage: a Receive or a Send Location
    /// can be held; a Work Process runs off a subscription, and an operator
    /// pauses the Location that feeds it, not the Process itself.
    #[must_use]
    pub const fn pausable(self) -> bool {
        matches!(self, Self::Receive | Self::Send)
    }

    /// The kinds of artifact on the stage, the one its box in a drawing
    /// stands at first: a Receive Port and a Receive Location; a
    /// Subscription and a Work Process; a Send Port, a Send Port Group and a
    /// Send Location (ADR-0027, amendment 2026-12-09).
    #[must_use]
    pub const fn kinds(self) -> &'static [ArtifactKind] {
        match self {
            Self::Receive => &[ArtifactKind::ReceivePort, ArtifactKind::ReceiveLocation],
            Self::Process => &[ArtifactKind::Subscription, ArtifactKind::WorkProcess],
            Self::Send => &[
                ArtifactKind::SendPort,
                ArtifactKind::SendPortGroup,
                ArtifactKind::SendLocation,
            ],
        }
    }

    /// Where the stage begins beneath the node at `node_scope`: one scope
    /// for each of its [`kinds`](Self::kinds), `<node>/ReceivePort` and
    /// `<node>/ReceiveLocation`. All the stage holds is at or beneath one of
    /// them, and nothing of another stage is (ADR-0027, amendment
    /// 2026-12-09).
    #[must_use]
    pub fn begins(self, node_scope: &str) -> Vec<String> {
        let node = node_scope.trim_end_matches('/');
        self.kinds()
            .iter()
            .map(|kind| format!("{node}/{}", kind.word()))
            .collect()
    }

    /// The kind configured at the stage that its card counts: a Receive
    /// Location; a Subscription — what the process stage routes by; and a
    /// Send Port — what a Subscription routes to, never a Send Location
    /// (ADR-0027 clause 4, amendments 2026-11-11 and 2026-12-09).
    #[must_use]
    pub const fn configured(self) -> ArtifactKind {
        match self {
            Self::Receive => ArtifactKind::ReceiveLocation,
            Self::Process => ArtifactKind::Subscription,
            Self::Send => ArtifactKind::SendPort,
        }
    }

    /// What the kind configured at the stage is called, in the owner's
    /// capitals: Receive Location, Subscription, Send Port.
    #[must_use]
    pub const fn location(self) -> &'static str {
        self.configured().title()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_the_stages_names_in_path_order() {
        assert_eq!(Stage::ALL.map(Stage::name), Stage::WORDS);
        assert_eq!(Stage::Receive.next(), Some(Stage::Process));
        assert_eq!(Stage::Send.next(), None);
    }

    #[test]
    fn a_location_can_be_paused_and_a_process_cannot() {
        assert_eq!(Stage::ALL.map(Stage::pausable), [true, false, true]);
        assert_eq!(
            Stage::ALL.map(Stage::location),
            ["Receive Location", "Subscription", "Send Port"]
        );
    }

    #[test]
    fn each_kind_is_on_one_stage_and_each_stage_configures_one_of_its_own() {
        for stage in Stage::ALL {
            assert!(stage.kinds().contains(&stage.configured()), "{stage:?}");
            for kind in stage.kinds() {
                assert_eq!(kind.stage(), Some(stage), "{kind:?}");
            }
        }
        let on_a_stage = Stage::ALL
            .iter()
            .map(|stage| stage.kinds().len())
            .sum::<usize>();
        assert_eq!(
            on_a_stage,
            ArtifactKind::ALL.len() - 1,
            "every kind but an Instance"
        );
    }

    #[test]
    fn a_stage_begins_at_each_of_its_kinds_beneath_the_node() {
        let node = configure::fixture::test_cluster().node_scope(0);
        assert_eq!(
            Stage::Receive.begins(&format!("{node}/")),
            [
                format!("{node}/ReceivePort"),
                format!("{node}/ReceiveLocation")
            ]
        );
        assert_eq!(Stage::Send.begins(&node).len(), 3);
    }

    #[test]
    fn the_process_stage_reads_as_the_work_process_and_keeps_its_word() {
        assert_eq!(
            Stage::ALL.map(Stage::title),
            ["Receive", "Work Process", "Send"]
        );
        assert_eq!(Stage::Process.name(), "process", "an Event keeps its word");
    }
}
