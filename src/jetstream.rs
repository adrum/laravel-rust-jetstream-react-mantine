//! The team roles and API token permissions that Jetstream's service provider defines.

use laravel::validation::{Field, RuleError, ValidationRule};
use serde::Serialize;

/// A role that a team member may have, with the permissions it grants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Role {
    pub key: &'static str,
    pub name: &'static str,
    pub permissions: &'static [&'static str],
    pub description: &'static str,
}

pub const ROLES: &[Role] = &[
    Role {
        key: "admin",
        name: "Administrator",
        permissions: &["create", "read", "update", "delete"],
        description: "Administrator users can perform any action.",
    },
    Role {
        key: "editor",
        name: "Editor",
        permissions: &["read", "create", "update"],
        description: "Editor users have the ability to read, create, and update.",
    },
];

/// Every permission a role grants, which API tokens may also be given.
pub const PERMISSIONS: &[&str] = &["create", "delete", "read", "update"];

// @chisel-api
/// The permissions new API tokens start with.
pub const DEFAULT_PERMISSIONS: &[&str] = &["read"];

/// The permissions from the list that exist, in the list's order.
pub fn valid_permissions(permissions: &[String]) -> Vec<String> {
    permissions
        .iter()
        .filter(|permission| PERMISSIONS.contains(&permission.as_str()))
        .cloned()
        .collect()
}
// @end-chisel-api

pub fn find_role(key: &str) -> Option<&'static Role> {
    ROLES.iter().find(|role| role.key == key)
}

/// Passes when the value is the key of one of the [`ROLES`].
pub struct ValidRole;

impl ValidationRule for ValidRole {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(key) if find_role(key).is_some() => Ok(()),
            _ => Err(field.reject("The :attribute must be a valid role.")),
        }
    }
}
