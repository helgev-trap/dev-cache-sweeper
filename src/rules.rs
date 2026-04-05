use crate::{TargetKind, TargetRule};

pub const DEFAULT_RULES: &[TargetRule] = &[
    TargetRule {
        name: "target",
        kind: TargetKind::Directory,
        requires_parent_contains: Some("Cargo.toml"),
        requires_child_contains: None,
    },
    TargetRule {
        name: "node_modules",
        kind: TargetKind::Directory,
        requires_parent_contains: Some("package.json"),
        requires_child_contains: None,
    },
    TargetRule {
        name: ".venv",
        kind: TargetKind::Directory,
        requires_parent_contains: None,
        requires_child_contains: None,
    },
    TargetRule {
        name: "venv",
        kind: TargetKind::Directory,
        requires_parent_contains: None,
        requires_child_contains: None,
    },
    TargetRule {
        name: "__pycache__",
        kind: TargetKind::Directory,
        requires_parent_contains: None,
        requires_child_contains: None,
    },
    TargetRule {
        name: ".pytest_cache",
        kind: TargetKind::Directory,
        requires_parent_contains: None,
        requires_child_contains: None,
    },
    TargetRule {
        name: ".mypy_cache",
        kind: TargetKind::Directory,
        requires_parent_contains: None,
        requires_child_contains: None,
    },
    TargetRule {
        name: ".ruff_cache",
        kind: TargetKind::Directory,
        requires_parent_contains: None,
        requires_child_contains: None,
    },
];