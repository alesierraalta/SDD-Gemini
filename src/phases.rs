use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SddPhase {
    Init,
    Explore,
    Propose,
    Spec,
    Design,
    Tasks,
    Apply,
    Verify,
    Archive,
}

#[derive(Debug, Clone, Copy)]
pub struct PhaseMeta {
    pub key: &'static str,
    pub title: &'static str,
    pub output_label: &'static str,
}

impl SddPhase {
    pub const ALL: [SddPhase; 9] = [
        SddPhase::Init,
        SddPhase::Explore,
        SddPhase::Propose,
        SddPhase::Spec,
        SddPhase::Design,
        SddPhase::Tasks,
        SddPhase::Apply,
        SddPhase::Verify,
        SddPhase::Archive,
    ];

    pub fn meta(self) -> PhaseMeta {
        match self {
            SddPhase::Init => PhaseMeta {
                key: "sdd-init",
                title: "Initialize",
                output_label: "initialization output",
            },
            SddPhase::Explore => PhaseMeta {
                key: "sdd-explore",
                title: "Explore",
                output_label: "exploration output",
            },
            SddPhase::Propose => PhaseMeta {
                key: "sdd-propose",
                title: "Propose",
                output_label: "proposal output",
            },
            SddPhase::Spec => PhaseMeta {
                key: "sdd-spec",
                title: "Spec",
                output_label: "specification output",
            },
            SddPhase::Design => PhaseMeta {
                key: "sdd-design",
                title: "Design",
                output_label: "design output",
            },
            SddPhase::Tasks => PhaseMeta {
                key: "sdd-tasks",
                title: "Tasks",
                output_label: "task breakdown output",
            },
            SddPhase::Apply => PhaseMeta {
                key: "sdd-apply",
                title: "Apply",
                output_label: "implementation output",
            },
            SddPhase::Verify => PhaseMeta {
                key: "sdd-verify",
                title: "Verify",
                output_label: "verification report",
            },
            SddPhase::Archive => PhaseMeta {
                key: "sdd-archive",
                title: "Archive",
                output_label: "archive output",
            },
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|phase| phase.meta().key == key)
    }
}

impl fmt::Display for SddPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.meta().key)
    }
}
