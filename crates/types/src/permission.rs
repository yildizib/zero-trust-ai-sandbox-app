//! Permissions as an explicit set that can only be narrowed.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// One permission, named by the module that checks it, such as `files.read`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Permission(String);

impl Permission {
    /// Wraps a name.
    pub fn new(name: &str) -> Self {
        Self(name.to_owned())
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The permissions of a session.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PermissionSet(BTreeSet<Permission>);

impl PermissionSet {
    /// Whether the set holds the permission.
    pub fn contains(&self, permission: &Permission) -> bool {
        self.0.contains(permission)
    }

    /// Whether the set holds no permission.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The permissions, in a fixed order.
    pub fn iter(&self) -> impl Iterator<Item = &Permission> {
        self.0.iter()
    }

    /// Whether every permission of this set is also in `other`.
    pub fn is_subset_of(&self, other: &Self) -> bool {
        self.0.is_subset(&other.0)
    }

    /// The set for a child session: what it asked for, as far as this set has it. It is the only
    /// way to derive a set, so a child never gets more than its parent.
    pub fn narrow(&self, wanted: &Self) -> Self {
        Self(self.0.intersection(&wanted.0).cloned().collect())
    }
}

impl FromIterator<Permission> for PermissionSet {
    fn from_iter<I: IntoIterator<Item = Permission>>(permissions: I) -> Self {
        Self(permissions.into_iter().collect())
    }
}
