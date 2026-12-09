//! What a scope names beneath its cluster or a node: an artifact, by its
//! kind and its name (ADR-0027, amendments 2026-10-06 and 2026-12-09). The
//! owner, 2026-10-06: *from an operator view the technology is not
//! important, it is what is failing. The readings should be like xmip
//! uris.* Two segments name each artifact, its kind's word, then its name:
//!
//! ```text
//! xmip:///<cluster>[/node/<node>]/ReceivePort/<name>/ReceiveLocation/<name>
//! xmip:///<cluster>[/node/<node>]/Subscription/<name>
//! xmip:///<cluster>[/node/<node>]/WorkProcess/<name>
//! xmip:///<cluster>[/node/<node>]/SendPortGroup/<name>
//! xmip:///<cluster>[/node/<node>]/SendPort/<name>/SendLocation/<name>
//! ```
//!
//! A Location no Port lists stands at `ReceiveLocation/<name>` or
//! `SendLocation/<name>` alone. An Instance sits beneath the Definition it is
//! a run of, `…/Instance/<id>` (ADR-0066, amendment 2026-12-09; the owner,
//! 2026-12-09: *A guid does not tell a person what it is. A complete Xmip
//! Uri does, drillable*). A name is written as a segment holds it
//! ([`segment`]): every byte outside RFC 3986's unreserved set
//! percent-encoded, so `Order in parts` is `Order%20in%20parts` and a `/` in
//! a name never splits it; a person reads it decoded ([`name`], [`label`]).
//!
//! **A kind says the stage.** Each kind is on one stage of the message path
//! ([`ArtifactKind::stage`]), so a scope's stage is its first kind's
//! ([`Scope::stage`]); since 2026-12-09 no scope names a stage by its word,
//! `…/receive/<Location>` (open problem 432).

use std::borrow::Cow;

use crate::{Scope, Stage};

/// The kind of an artifact a scope names, in the order a Message meets
/// them, an Instance last.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ArtifactKind {
    ReceivePort,
    ReceiveLocation,
    /// What the Work Process stage routes by: its destination a Work
    /// Process, a Send Port or a Send Port Group.
    Subscription,
    WorkProcess,
    SendPortGroup,
    SendPort,
    SendLocation,
    /// A run of a Definition — a Work Process, a Receive Location or a Send
    /// Location — beneath it.
    Instance,
}

impl ArtifactKind {
    /// Every kind, in message-path order, an Instance last.
    pub const ALL: [Self; 8] = [
        Self::ReceivePort,
        Self::ReceiveLocation,
        Self::Subscription,
        Self::WorkProcess,
        Self::SendPortGroup,
        Self::SendPort,
        Self::SendLocation,
        Self::Instance,
    ];

    /// The segment that names the kind in a scope: the owner's capitals run
    /// together, `ReceivePort`.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ReceivePort => "ReceivePort",
            Self::ReceiveLocation => "ReceiveLocation",
            Self::Subscription => "Subscription",
            Self::WorkProcess => "WorkProcess",
            Self::SendPortGroup => "SendPortGroup",
            Self::SendPort => "SendPort",
            Self::SendLocation => "SendLocation",
            Self::Instance => "Instance",
        }
    }

    /// The kind as a person reads it: `Receive Port`.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::ReceivePort => "Receive Port",
            Self::ReceiveLocation => "Receive Location",
            Self::Subscription => "Subscription",
            Self::WorkProcess => "Work Process",
            Self::SendPortGroup => "Send Port Group",
            Self::SendPort => "Send Port",
            Self::SendLocation => "Send Location",
            Self::Instance => "Instance",
        }
    }

    /// The kind a segment names, exactly, or `None` when no kind is called
    /// that.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// The stage of the message path the kind is on ([`Stage::kinds`]): a
    /// Receive Port and a Receive Location on Receive, a Subscription and a
    /// Work Process on Work Process, a Send Port Group, a Send Port and a
    /// Send Location on Send; an Instance on none of its own.
    #[must_use]
    pub fn stage(self) -> Option<Stage> {
        Stage::ALL
            .into_iter()
            .find(|stage| stage.kinds().contains(&self))
    }
}

/// One artifact a scope names: its kind, its name as the segment holds it,
/// and the scope up to and including that name, borrowed from the scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Artifact<'a> {
    pub kind: ArtifactKind,
    /// Its name as the segment holds it, percent-encoded.
    pub segment: &'a str,
    /// The scope that names it: the text read, up to its name.
    pub scope: &'a str,
}

impl Artifact<'_> {
    /// Its name as configured, decoded.
    #[must_use]
    pub fn name(&self) -> String {
        name(self.segment)
    }
}

/// The artifacts `scope` names, top first: from the first kind beneath its
/// node — or beneath its cluster where it names no node — each kind with
/// the name after it, until a segment where a kind stands is none.
/// `…/ReceivePort/Orders/ReceiveLocation/OrdersIn/json` names the Receive
/// Port `Orders` and its Receive Location `OrdersIn`.
#[must_use]
pub fn artifacts(scope: &str) -> Vec<Artifact<'_>> {
    let mut found = Vec::new();
    let mut segments = from_first_kind(scope);
    while let (Some(word), Some(segment)) = (segments.next(), segments.next()) {
        let Some(kind) = ArtifactKind::named(word) else {
            break;
        };
        found.push(Artifact {
            kind,
            segment,
            scope: &scope[..end_of(scope, segment)],
        });
    }
    found
}

/// What a person reads the last segment of `scope` as: a kind where a kind
/// stands by its title, `Receive Port`; a name after a kind decoded, as
/// configured; any other segment as it is.
#[must_use]
pub fn label(scope: &str) -> Cow<'_, str> {
    let last = Scope::new(scope).segments().last().unwrap_or_default();
    let mut read = Cow::Borrowed(last);
    let mut segments = from_first_kind(scope).peekable();
    while let Some(word) = segments.next() {
        let Some(kind) = ArtifactKind::named(word) else {
            break;
        };
        match segments.next() {
            None => read = Cow::Borrowed(kind.title()),
            Some(segment) if segments.peek().is_none() => read = Cow::Owned(name(segment)),
            Some(_) => {}
        }
    }
    read
}

/// The segments beneath `scope`'s node, or its cluster where it names no
/// node, from the first that names a kind.
fn from_first_kind(scope: &str) -> impl Iterator<Item = &str> {
    let parsed = Scope::new(scope);
    let skip = if parsed.node().is_some() { 3 } else { 1 };
    parsed
        .segments()
        .skip(skip)
        .skip_while(|segment| ArtifactKind::named(segment).is_none())
}

/// Where `part`, a slice of `text`, ends within it.
fn end_of(text: &str, part: &str) -> usize {
    part.as_ptr() as usize - text.as_ptr() as usize + part.len()
}

/// `scope` with the artifact of `kind` called `name` beneath it:
/// `<scope>/<kind's word>/<name as a segment holds it>`.
#[must_use]
pub fn beneath(scope: &str, kind: ArtifactKind, name: &str) -> String {
    format!("{}/{}", scope.trim_end_matches('/'), relative(kind, name))
}

/// The artifact of `kind` called `name` as two segments, with no scope
/// above them: `<kind's word>/<name as a segment holds it>`.
#[must_use]
pub fn relative(kind: ArtifactKind, name: &str) -> String {
    format!("{}/{}", kind.word(), segment(name))
}

/// `name` as a segment of a scope holds it: every byte outside RFC 3986's
/// unreserved set as `%XX`, a `/` too (`codec::percent`).
#[must_use]
pub fn segment(name: &str) -> String {
    codec::percent::encode(name, false)
}

/// A segment read back as the name it holds, decoded.
#[must_use]
pub fn name(segment: &str) -> String {
    codec::percent::decode(segment)
}

#[cfg(test)]
mod tests {
    use configure::fixture::test_cluster;

    use super::*;

    #[test]
    fn each_kind_is_its_owners_capitals_run_together_and_read_apart() {
        assert_eq!(
            ArtifactKind::ALL.map(ArtifactKind::word),
            [
                "ReceivePort",
                "ReceiveLocation",
                "Subscription",
                "WorkProcess",
                "SendPortGroup",
                "SendPort",
                "SendLocation",
                "Instance",
            ]
        );
        for kind in ArtifactKind::ALL {
            assert_eq!(kind.title().replace(' ', ""), kind.word(), "{kind:?}");
            assert_eq!(ArtifactKind::named(kind.word()), Some(kind));
        }
        assert_eq!(
            ArtifactKind::named("receive"),
            None,
            "a stage's word is no kind"
        );
    }

    #[test]
    fn each_kind_is_on_the_stage_it_serves_and_an_instance_on_none() {
        assert_eq!(
            ArtifactKind::ALL.map(ArtifactKind::stage),
            [
                Some(Stage::Receive),
                Some(Stage::Receive),
                Some(Stage::Process),
                Some(Stage::Process),
                Some(Stage::Send),
                Some(Stage::Send),
                Some(Stage::Send),
                None,
            ]
        );
    }

    #[test]
    fn an_artifact_is_two_segments_beneath_its_node_its_name_encoded() {
        let node = test_cluster().node_scope(0);
        let process = beneath(&node, ArtifactKind::WorkProcess, "Order in parts");
        assert_eq!(process, format!("{node}/WorkProcess/Order%20in%20parts"));
        let slashed = beneath(&format!("{node}/"), ArtifactKind::SendPort, "a/b");
        assert_eq!(slashed, format!("{node}/SendPort/a%2Fb"));
        let scope = Scope::new(&slashed);
        assert!(Scope::new(&node).contains(scope), "beneath its node");
        assert_eq!(
            scope.segments().count(),
            Scope::new(&node).segments().count() + 2
        );
        assert_eq!(
            segment("OrdersIn"),
            "OrdersIn",
            "an unreserved name as it is"
        );
        assert_eq!(name("Order%20in%20parts"), "Order in parts");
    }

    #[test]
    fn a_scope_names_its_artifacts_top_first_each_with_its_own_scope() {
        let cluster = test_cluster();
        let node = cluster.node_scope(0);
        let port = beneath(&node, ArtifactKind::ReceivePort, "Sales orders");
        let location = beneath(&port, ArtifactKind::ReceiveLocation, "OrdersIn");
        let deeper = format!("{location}/json");
        let named: Vec<(ArtifactKind, String, &str)> = artifacts(&deeper)
            .iter()
            .map(|one| (one.kind, one.name(), one.scope))
            .collect();
        assert_eq!(
            named,
            [
                (
                    ArtifactKind::ReceivePort,
                    "Sales orders".to_string(),
                    port.as_str()
                ),
                (
                    ArtifactKind::ReceiveLocation,
                    "OrdersIn".to_string(),
                    location.as_str()
                ),
            ]
        );
        assert!(artifacts(&node).is_empty(), "a node is no artifact");
        let test_run = format!("{}/round-trip/ReceiveLocation/tcp/json", cluster.scope());
        assert_eq!(
            artifacts(&test_run)
                .iter()
                .map(Artifact::name)
                .collect::<Vec<_>>(),
            ["tcp"],
            "beneath the cluster, from the first kind"
        );
    }

    #[test]
    fn a_kind_reads_by_its_title_and_a_name_decoded() {
        let node = test_cluster().node_scope(0);
        let port = beneath(&node, ArtifactKind::SendPort, "Billing out");
        assert_eq!(label(&format!("{node}/SendPort")), "Send Port");
        assert_eq!(label(&port), "Billing out");
        assert_eq!(label(&format!("{port}/SendLocation")), "Send Location");
        assert_eq!(label(&format!("{port}/SendLocation/https/xml")), "xml");
        assert_eq!(
            label(&format!("{node}/storage")),
            "storage",
            "no kind, as it is"
        );
        let name = test_cluster().node(0).name.clone();
        assert_eq!(label(&node), name.as_str(), "a node by its name");
    }
}
