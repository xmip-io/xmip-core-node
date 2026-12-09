# xmip-core-node

The Node: one machine in an Xmip Cluster, its `NodeRole`s and what it
declares. It is the one declaration of what a node is for; anything else that
needs it reads it here rather than carrying a copy (ADR-0044).

`NodeRole` is that declaration (ADR-0056, amendments 2026-10-01 and
2026-12-08): seven roles — operational, monitoring, receiving,
work-processing, sending, development, storage. Receiving, work processing
and sending serve one stage of the message path each; a node declaring all
three serves the whole path in one process, the low-latency choice, and has
no name of its own (`NodeRole::serve_every_stage`, `Capability::serves_every_stage`);
storage is Xmip Storage, the doorway every other node calls for all storage,
and serves no stage. `NodeRole::stages` says which stages a role serves, and
`NodeRole::said` says a set of roles one way, each once in declaration
order. `NodeRole::declared` is the one parse: words separated by commas or
`+`, each exact and lowercase only (the owner, 2026-09-24), a word of two in
kebab case, an unknown word refused by name (ADR-0055); nothing is inferred
from a node's name. The
System Tests read every declaration through it, and every other surface calls
it: the runtime's library forwards `NodeRole::WORDS`, `declared` and `stages`
as `xmip_role_words_v1`, `xmip_role_declared_v1` and `xmip_role_stages_v1`
(`xmip_operate.h` section 7), which `Xmip.Surface` and the estate's PowerShell
module call rather than keep a copy.

`Stage` is a stage of the message path — `receive`, `process`, `send` — and
no scope's segment: a node does not declare one, and its words name a stage
in an Event's type, a unit's declaration and a node role. A stage says
whether an operator may pause it (`pausable`), the kinds of artifact on it
(`kinds`), where it begins beneath a node — a scope for each kind,
`<node>/ReceivePort` and `<node>/ReceiveLocation` (`begins`) — the kind it
configures and its card counts (`configured`; `location`: Receive Location,
Subscription, Send Port) and how a person reads it (`title`: Receive, Work
Process, Send — never a bare Process), and its words are
`xmip_stage_words_v1`, all forwarded the same way (`xmip_stage_title_v1`;
ADR-0027, amendments 2026-11-11 and 2026-12-09).

`artifact` is how a scope names an artifact: by kind and name
(`ArtifactKind`: `ReceivePort`, `ReceiveLocation`, `Subscription`,
`WorkProcess`, `SendPortGroup`, `SendPort`, `SendLocation`, `Instance`),
a Location beneath its Port, each name percent-encoded as one segment
(`segment`) and read decoded (`name`). `artifacts` reads the kinds and
names a scope holds, top first, `label` what a person reads a scope as — a
kind by its title, a name decoded — and `beneath` writes one more beneath a
scope (ADR-0027, amendment 2026-12-09).

A scope is an Xmip URI, and the tree is its path (ADR-0027 clauses 3 and 4).
`Scope` reads one — the scheme and the authority go, a slash at either end
is ignored, empty text is the root — `Scope::segments` splits it, and
`Scope::contains` is the one containment rule: at and beneath, by segment,
never by character. `Scope::node` is the node a scope is on — the segment
after the `node` marker beneath the cluster, `xmip:///<cluster>/node/<name>`
(ADR-0053), and none for a scope on no node, since the cluster is never one
— and `Scope::stage` the stage of the first kind of artifact beneath its
node or its cluster, so no name is read as a stage. The Event filter, the
audit, observe's snapshot and the runtime ask it alike, and the runtime's
library forwards it as `xmip_scope_contains_v1`, `xmip_scope_parts_v1` and
`xmip_scope_node_v1` (`xmip_operate.h` section 7; ADR-0027, amendment
2026-11-13).

The one wildcard over scopes is `wildcard::matches`: `*` and `?`, literal
everything else, case-insensitive, `*` crossing a `/`, both sides read as
scopes first (ADR-0052, amendment 2026-09-19). The audit read filters by it,
and the runtime forwards it as `xmip_scope_matches_v1`.

`Capability` is what a node declares — its roles, whether it may assume
the internet, and its Node capabilities (`with_declared`, `declared`) — and
the two forms it is said in: the evidence a node publishes about itself
(`evidence`, `from_evidence`) and the entry a run lists it by (`entry`,
`from_entry`: `RX1=receiving+sending`). The System Tests declare through it
and the surfaces read through it (`xmip_capability_published_v1`,
`xmip_capability_entry_v1`). A node's roles are Xmip's; its **Node
capabilities** name what its environment gives it, a firewall opening or
software installed, in words of whoever runs it: each lowercase letters,
digits and hyphens, none twice (`Capability::node_capabilities`, the one
rule, REFUSED in words otherwise). Xmip reads no meaning from them and only
matches them; they are the cluster's file's, read where work is placed, and
neither form says them (ADR-0056, amendment 2026-11-24).

`Requirement` is what a piece of work needs of the node that takes it, in
the same terms (ADR-0056 clause 3, amendments 2026-11-13 and 2026-11-24):
the stage it needs served — a Receive Location the receive stage, a Send
Port the send stage — and the Node capabilities the node must declare
(`requiring`), `online` (`node::ONLINE`, `Requirement::online`) among them
where the work reaches off the machine, the one Xmip asks after itself.
`Capability::satisfies` is the one match: one of the node's roles serves
the stage, and it declares every Node
capability the work requires. Which node takes the work is
`xmip-core-cluster`'s `place`.

`unit::Declaration` is a compiled unit as the crate implementing it declares
it (ADR-0066, amendment 2026-10-22): its name, what it can be called as, the
stages it runs at and its settings in `xmip-core`'s one shape. It is data,
written once beside the code, so the manifest that lists it, the check of a
step's settings and the opening read the same one, and `configure` knows the
standard units without linking them. Where the unit's code is linked,
`unit::Unit` opens it for a step, handed the stage it is opened at.

A System Process's declaration (ADR-0053) is TOML, its strings quoted by
`xmip-core-library-codec`: every control character is escaped, so any name,
location or path is one line a TOML reader takes back exactly. `Declaration`
is what it says — the name, the location and the purpose, and whatever else
the process says of itself (`with`, a bare key and none of the six every
declaration writes), which is how a System Tests node says its flags — and
`to_toml` is its text; `Standing::read` is the one reading of that text back.
The purpose is `test` or `runtime` exactly (`Purpose::declared`); any other
word is REFUSED, as a stage's is. This crate opens no file (ADR-0058 clause
1, amendment 2026-11-13): the file a process declares itself in, its
directory and the listing of every declaration standing there are
`xmip-core-runtime`'s (`declared`), and no other language writes or reads a
declaration — the runtime's library forwards both as `xmip_process_declare_v1`
and `xmip_process_declarations_v1` (`xmip_operate.h` section 13).

A process also says what it is, in a person's words, under `description`
(`Declaration::described`), since Linux and macOS keep no description of a
process and `Get-XmipProcess` shows it on every system. The words are
`executable`'s, stated once: `EXECUTABLES` names every executable Xmip
builds in Rust — its package, its description, `Xmip node` for
`xmip-service`, `Xmip command line` for `xmip`, and the purpose its icon's
badge shows. Each binary crate's build links what it says into it on
Windows, its icon and its version resource in one resource file
(`linked`, through `xmip-core-library-file`'s `linked`, which reads and
writes; this crate opens no file); `node` is what a node says,
`Xmip node <node>, cluster <cluster>`, or `Xmip test node <node>, cluster
<cluster>` where a test started it, which the node declares and its
service is registered under; `named` and `in_cluster` are the one
way an instance is told from the rest of its kind (ADR-0053, amendment
2026-12-06).

A Node is not the Xmip Service that runs on it and not a Host Service; those
are `xmip-core-runtime`'s. A Node does not hold cluster membership — the
Cluster does — and it does not decide where work runs.

`doc/architecture/deployment-model.md` section 3 governs the roles a node
combines; `architecture.toml` carries the maturity.
