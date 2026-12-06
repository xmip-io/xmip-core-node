//! Every executable Xmip builds, and what each says it is wherever an
//! operating system lists processes: its description, the product and its
//! maker, and the purpose its icon's badge shows (ADR-0053, amendment
//! 2026-12-06). Stated once, here, and everyone uses it: each binary
//! crate's build links it into its executables on Windows ([`linked`]); a
//! process says it in its declaration (`Declaration::described`), which
//! `Get-XmipProcess` shows on every system; the runtime's registration
//! names a node's service by it ([`node`]); and the System Tests give an
//! image copied for one instance the words and the icon that tell it from
//! the rest ([`named`], [`in_cluster`], [`resources`]).
//!
//! The owner, 2026-12-06: *The processes that Xmip starts needs a name and
//! a relevant description. Now I see names like .NET, what is that?*; and
//! *Also the processes started by Xmip has to have the Xmip icon. It would
//! be great if the icon could have a sub icon. Sub icon for what it does.*
//!
//! The .NET executables state theirs in their projects (`AssemblyTitle`,
//! `ApplicationIcon`) and read it back themselves. The icons are
//! `Write-XmipBrand`'s: one `xmip-x-<purpose>.ico` for each purpose, the
//! mark with a badge, which each crate keeps a copy of (`asset/brand`).

use codec::resource::{self, Icon, Resource};
use codec::version::Version;

use crate::Purpose;

/// The product every executable is part of.
pub const PRODUCT: &str = "Xmip";

/// Its maker.
pub const COMPANY: &str = "Xmip";

/// One executable Xmip builds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Executable {
    /// Its name, the one the operating system schedules (ADR-0053 clause 1).
    pub name: &'static str,
    /// The package cargo builds it in.
    pub package: &'static str,
    /// What it says it is, in a person's words.
    pub description: &'static str,
    /// The purpose its icon's badge shows, its icon `xmip-x-<icon>.ico`.
    pub icon: &'static str,
}

/// The System Tests' package, which builds four.
const SYSTEM_TEST: &str = "xmip-core-test-system-test";

/// The Xmip Service, which runs a node (ADR-0018).
pub const SERVICE: Executable = Executable {
    name: "xmip-service",
    package: "xmip",
    description: "Xmip node",
    icon: "node",
};

/// The System Tests' roll, which starts a run over a cluster.
pub const SYSTEM_TEST_ROLL: Executable = Executable {
    name: "xmip-system-test-roll",
    package: SYSTEM_TEST,
    description: "Xmip System Tests roll",
    icon: "test-roll",
};

/// The System Tests' far end, outside the cluster.
pub const SYSTEM_TEST_EXTERNAL: Executable = Executable {
    name: "xmip-system-test-external",
    package: SYSTEM_TEST,
    description: "Xmip System Tests far end",
    icon: "far-end",
};

/// The System Tests' cluster, which starts a cluster's simulated nodes.
pub const SYSTEM_TEST_CLUSTER: Executable = Executable {
    name: "xmip-system-test-cluster",
    package: SYSTEM_TEST,
    description: "Xmip System Tests cluster",
    icon: "test-cluster",
};

/// The System Tests' simulated node.
pub const SYSTEM_TEST_NODE: Executable = Executable {
    name: "xmip-system-test-node",
    package: SYSTEM_TEST,
    description: "Xmip System Tests simulated node",
    icon: "test-node",
};

/// Every executable Xmip builds in Rust. `test/XmipProcess.Test.ps1` holds
/// every `[[bin]]` of the estate to this list.
pub const EXECUTABLES: [Executable; 7] = [
    SERVICE,
    Executable {
        name: "xmip",
        package: "xmip-core-cli",
        description: "Xmip command line",
        icon: "command-line",
    },
    Executable {
        name: "xmip-lsp",
        package: "xmip-core-gui-vscode",
        description: "Xmip language server",
        icon: "language-server",
    },
    SYSTEM_TEST_ROLL,
    SYSTEM_TEST_CLUSTER,
    SYSTEM_TEST_NODE,
    SYSTEM_TEST_EXTERNAL,
];

/// What a node whose purpose is test says it is, and its icon's purpose:
/// a node a test started, the System Tests' among them, told apart from
/// one doing the product's work at a glance.
const TEST_NODE: (&str, &str) = ("Xmip test node", "test-node");

/// What a System Tests far end copied for one instance says it is, and
/// its icon's purpose, by which way it carries: into Xmip, or out of it.
const FAR_END: [(&str, &str); 2] = [
    ("Xmip System Tests sending far end", "far-end-sender"),
    ("Xmip System Tests receiving far end", "far-end-receiver"),
];

/// What one process says it is: its words and the purpose its icon shows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Described {
    /// Its words: `FileDescription` on Windows, `description` in its
    /// declaration everywhere.
    pub description: String,
    /// The purpose its icon's badge shows.
    pub icon: &'static str,
}

/// The executable called `name`, where Xmip builds one.
#[must_use]
pub fn executable(name: &str) -> Option<&'static Executable> {
    EXECUTABLES
        .iter()
        .find(|executable| executable.name == name)
}

/// `described` and which one it is: `Xmip System Tests cluster <cluster>`.
#[must_use]
pub fn named(described: &str, which: &str) -> String {
    format!("{described} {which}")
}

/// `described` and the cluster it belongs to: `Xmip System Tests roll,
/// cluster <cluster>`, and with [`named`], `Xmip node <node>, cluster
/// <cluster>`; where no cluster is named, `described` alone.
#[must_use]
pub fn in_cluster(described: &str, cluster: &str) -> String {
    if cluster.is_empty() {
        return described.to_string();
    }
    format!("{described}, cluster {cluster}")
}

/// What the node `name` of `cluster` says it is, started for `purpose`:
/// `Xmip node <node>, cluster <cluster>` with the node's badge, and where a
/// test started it, `Xmip test node <node>, cluster <cluster>` with the test
/// node's. The node says it in its declaration, the runtime names its
/// service by it, and the System Tests give a node's image it, so all three
/// agree.
#[must_use]
pub fn node(name: &str, cluster: &str, purpose: Purpose) -> Described {
    let (described, icon) = match purpose {
        Purpose::Runtime => (SERVICE.description, SERVICE.icon),
        Purpose::Test => TEST_NODE,
    };
    Described {
        description: in_cluster(&named(described, name), cluster),
        icon,
    }
}

/// What the far end `name` of `cluster` says it is, sending into Xmip
/// where `sends`, else receiving from it: `Xmip System Tests sending far end
/// <far end>, cluster <cluster>` with the sender's badge.
#[must_use]
pub fn far_end(name: &str, cluster: &str, sends: bool) -> Described {
    let (described, icon) = FAR_END[usize::from(!sends)];
    Described {
        description: in_cluster(&named(described, name), cluster),
        icon,
    }
}

impl Executable {
    /// What it says it is where nothing tells one of it from another.
    #[must_use]
    pub fn described(&self) -> Described {
        Described {
            description: self.description.to_string(),
            icon: self.icon,
        }
    }

    /// What one instance of it says it is: its words and `which` it is,
    /// in `cluster` where it belongs to one, with its own icon. `Xmip System
    /// Tests simulated node <node>, cluster <cluster>`; `Xmip System Tests
    /// cluster <cluster>`.
    #[must_use]
    pub fn instance(&self, which: &str, cluster: Option<&str>) -> Described {
        let description = named(self.description, which);
        let description = match cluster {
            Some(cluster) => in_cluster(&description, cluster),
            None => description,
        };
        Described {
            description,
            icon: self.icon,
        }
    }
}

/// The icon file a purpose's icon is, as `Write-XmipBrand` names it.
#[must_use]
pub fn icon_file(purpose: &str) -> String {
    format!("xmip-x-{purpose}.ico")
}

/// What the executable `name` at `version` is given on Windows to say
/// `described`: its icon's images and their group where `icon` holds the
/// `.ico` its purpose names, then its version resource. What a build
/// links, and what replaces them in an image copied for one instance.
///
/// # Errors
/// An icon that is no icon file, or words or a version a version resource
/// cannot carry, each named.
pub fn resources(
    name: &str,
    described: &str,
    version: &str,
    icon: Option<&[u8]>,
) -> Result<Vec<Resource>, String> {
    let mut filed = match icon {
        Some(bytes) => Icon::read(bytes)
            .and_then(|icon| icon.resources())
            .map_err(|problem| format!("{name}'s icon: {problem}"))?,
        None => Vec::new(),
    };
    let said = Version {
        description: described,
        product: PRODUCT,
        company: COMPANY,
        version,
        executable: name,
    };
    filed.push(
        said.resource()
            .map_err(|problem| format!("{name}: {problem}"))?,
    );
    Ok(filed)
}

/// The build's half of what every executable `package` builds says: each
/// one's resource file, its icon and its version at `version`, handed to
/// `link` with the executable's name. `icon` reads an icon file by its
/// name, none where the crate keeps none. This reads and writes nothing
/// itself, since a definition opens no file (ADR-0058 clause 1): a build
/// script passes `file::linked`'s reading and linking.
///
/// # Errors
/// As [`resources`], and a package that builds no executable named here:
/// one added without saying what it is.
pub fn linked(
    package: &str,
    version: &str,
    icon: impl Fn(&str) -> Option<Vec<u8>>,
    mut link: impl FnMut(&str, &[u8]) -> Result<(), String>,
) -> Result<(), String> {
    let built: Vec<&Executable> = EXECUTABLES
        .iter()
        .filter(|executable| executable.package == package)
        .collect();
    if built.is_empty() {
        return Err(format!(
            "{package} builds no executable xmip-core-node's executable names: say there \
             what each of its executables is"
        ));
    }
    for executable in built {
        let read = icon(&icon_file(executable.icon));
        let filed = resources(
            executable.name,
            executable.description,
            version,
            read.as_deref(),
        )?;
        let file =
            resource::file(&filed).map_err(|problem| format!("{}: {problem}", executable.name))?;
        link(executable.name, &file)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_executable_is_named_by_the_rule_and_once() {
        for (at, built) in EXECUTABLES.iter().enumerate() {
            let name = built.name;
            assert!(name == "xmip" || name.starts_with("xmip-"), "{name}");
            assert!(built.description.starts_with("Xmip "), "{name}");
            assert_eq!(executable(name), Some(built), "{name} once");
            assert!(
                EXECUTABLES[..at].iter().all(|other| other.name != name),
                "{name}"
            );
        }
    }

    #[test]
    fn every_executable_can_say_what_it_is_in_a_version_resource() {
        for executable in &EXECUTABLES {
            let filed = resources(executable.name, executable.description, "0.1.1", None)
                .expect("resources");
            let block = &filed[0].data;
            let said = codec::version::strings(block).expect("strings");
            assert!(
                said.contains(&("FileDescription".into(), executable.description.into())),
                "{}",
                executable.name
            );
            assert!(said.contains(&("ProductName".into(), PRODUCT.into())));
            assert!(said.contains(&("CompanyName".into(), COMPANY.into())));
        }
    }

    #[test]
    fn a_node_says_its_name_and_cluster_and_whether_a_test_started_it() {
        let cluster = configure::fixture::test_cluster();
        let (c, n) = (cluster.name.as_str(), cluster.node(0).name.as_str());
        let runtime = node(n, c, Purpose::Runtime);
        assert_eq!(runtime.description, format!("Xmip node {n}, cluster {c}"));
        assert_eq!(runtime.icon, "node");
        let test = node(n, c, Purpose::Test);
        assert_eq!(test.description, format!("Xmip test node {n}, cluster {c}"));
        assert_eq!(test.icon, "test-node");
    }

    #[test]
    fn an_instance_and_a_far_end_say_which_they_are_and_where() {
        let cluster = configure::fixture::test_cluster();
        let (c, n) = (cluster.name.as_str(), cluster.node(0).name.as_str());
        let said = SYSTEM_TEST_NODE.instance(n, Some(c));
        assert_eq!(
            said.description,
            format!("Xmip System Tests simulated node {n}, cluster {c}")
        );
        assert_eq!(said.icon, "test-node");
        assert_eq!(
            SYSTEM_TEST_CLUSTER.instance(c, None).description,
            format!("Xmip System Tests cluster {c}")
        );
        // A far end is named in the cluster's [environment], not a node; any
        // name it is given is said back.
        let sending = far_end("far", c, true);
        assert_eq!(
            sending.description,
            format!("Xmip System Tests sending far end far, cluster {c}")
        );
        assert_eq!(sending.icon, "far-end-sender");
        assert_eq!(far_end("far", c, false).icon, "far-end-receiver");
    }

    #[test]
    fn a_package_links_each_of_its_executables_and_one_unnamed_is_refused() {
        let mut linked_ones = Vec::new();
        let asked = std::cell::RefCell::new(Vec::new());
        linked(
            SYSTEM_TEST,
            "0.1.0",
            |file| {
                asked.borrow_mut().push(file.to_string());
                None
            },
            |name, file| {
                let held = resource::resources(file).map_err(|problem| problem.message)?;
                assert_eq!(held, vec![(codec::version::KIND, codec::version::NAME)]);
                linked_ones.push(name.to_string());
                Ok(())
            },
        )
        .expect("linked");
        assert_eq!(linked_ones.len(), 4);
        assert!(asked.borrow().contains(&"xmip-x-test-roll.ico".to_string()));
        let refused = linked("xmip-core-nothing", "0.1.0", |_| None, |_, _| Ok(()));
        assert!(refused.is_err_and(|why| why.contains("xmip-core-nothing")));
    }
}
