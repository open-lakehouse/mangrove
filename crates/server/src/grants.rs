//! Grants: the privileges principals hold on securables, and ownership.
//!
//! Grants live in an [`olai_auth::grants::GrantStore`], as `(subject, privilege,
//! object)` tuples over the Cedar entities of the securables
//! (`UnityCatalog::Table::"main.sales.orders"`), which is what a decision
//! point's entity loader reads to decide. The grants API
//! ([`GrantHandler`](crate::api::GrantHandler)) writes them; the handlers of the
//! securables keep them in step: the creator of a securable owns it (an
//! [`OWNER`] tuple), an owner update moves that tuple, a delete drops the
//! securable's grants and its descendants', and a rename re-keys them.
//!
//! The grants API names principals the way Unity Catalog does (a user's email, a
//! group's name, a service account's name); a [`PrincipalDirectory`] maps those
//! to the store's [`Subject`]s and back.
//!
//! Privileges are the canonical names of the grants API's
//! [`Privilege`] enum
//! (`USE_CATALOG`); the API accepts the OSS spelling with spaces too
//! (`USE CATALOG`) and answers with it. A privilege granted must apply to the
//! type of the securable ([`GRANTABLE_PRIVILEGES`]); one revoked need only be
//! known, so a grant stored before that check can still be revoked.

use std::sync::Arc;

use async_trait::async_trait;
use buffa::Enumeration;
use olai_auth::grants::{GrantChange, GrantError, GrantStore, ObjectRef, Subject};
use unitycatalog_common::models::ObjectLabel;
use unitycatalog_common::models::grants::v1::Privilege;

use crate::api::RequestContext;
use crate::policy::{CEDAR_NAMESPACE, METASTORE_ID, Securable, entity_kind};
use crate::{Error, Result};

/// The privilege of the owner of a securable. Not grantable through the grants
/// API: ownership changes by updating the securable's `owner`.
pub const OWNER: &str = "OWNER";

/// Maps the principals of the grants API (a user's email, a group's or service
/// account's name) to grant subjects, and back.
#[async_trait]
pub trait PrincipalDirectory: Send + Sync + 'static {
    /// The subject `principal` names, or [`Error::InvalidArgument`] when it names
    /// none.
    async fn resolve(&self, principal: &str) -> Result<Subject>;

    /// The principal name of `subject`, as the grants API shows it.
    async fn name(&self, subject: &Subject) -> Result<String>;
}

/// A directory without a user database: a principal is the user of that name,
/// and a subject is shown by its id. Fits deployments without a
/// [`Directory`](crate::directory::Directory), where the caller's name is its
/// identity.
#[derive(Debug, Clone, Copy, Default)]
pub struct IdentityDirectory;

#[async_trait]
impl PrincipalDirectory for IdentityDirectory {
    async fn resolve(&self, principal: &str) -> Result<Subject> {
        if principal.is_empty() {
            return Err(Error::invalid_argument("principal must not be empty"));
        }
        Ok(Subject::user(principal))
    }

    async fn name(&self, subject: &Subject) -> Result<String> {
        Ok(subject.id.clone())
    }
}

/// The grant store and principal directory a handler keeps grants in.
#[derive(Clone)]
pub struct Grants {
    pub(crate) store: Arc<dyn GrantStore>,
    pub(crate) principals: Arc<dyn PrincipalDirectory>,
}

impl Grants {
    /// Grants in `store`, with principals resolved through `principals`.
    pub fn new(store: Arc<dyn GrantStore>, principals: Arc<dyn PrincipalDirectory>) -> Self {
        Self { store, principals }
    }

    /// Grants in memory, principals by name ([`IdentityDirectory`]).
    pub fn in_memory() -> Self {
        Self::new(
            Arc::new(olai_auth::grants::MemoryGrantStore::new()),
            Arc::new(IdentityDirectory),
        )
    }

    /// The store.
    pub fn store(&self) -> &Arc<dyn GrantStore> {
        &self.store
    }

    /// The directory.
    pub fn principals(&self) -> &Arc<dyn PrincipalDirectory> {
        &self.principals
    }

    /// Make the caller of `context` the owner of `securable`, as its creator.
    ///
    /// An anonymous caller owns nothing. Runs after the securable is created: a
    /// failure here leaves a securable without an owner (the store and the grant
    /// store are separate), so it fails the request, and an admin can assign an
    /// owner by updating the securable.
    pub async fn record_owner(
        &self,
        securable: &Securable,
        context: &RequestContext,
    ) -> Result<()> {
        let Some(owner) = caller(context) else {
            return Ok(());
        };
        let object = object_of(securable)?;
        let change = GrantChange {
            subject: owner,
            add: vec![OWNER.to_string()],
            remove: vec![],
        };
        self.store
            .apply(&object, &[change])
            .await
            .map(|_| ())
            .map_err(|e| logged(e, "recording the owner of", &object))
    }

    /// Make `owner` (a principal name) the owner of `securable`, instead of
    /// whoever owned it.
    pub async fn transfer_owner(&self, securable: &Securable, owner: &str) -> Result<()> {
        let object = object_of(securable)?;
        let owner = self.principals.resolve(owner).await?;
        let mut changes: Vec<GrantChange> = self
            .store
            .list(&object)
            .await
            .map_err(grant_error)?
            .into_iter()
            .filter(|g| g.privilege == OWNER && g.subject != owner)
            .map(|g| GrantChange {
                subject: g.subject,
                add: vec![],
                remove: vec![OWNER.to_string()],
            })
            .collect();
        changes.push(GrantChange {
            subject: owner,
            add: vec![OWNER.to_string()],
            remove: vec![],
        });
        self.store
            .apply(&object, &changes)
            .await
            .map(|_| ())
            .map_err(|e| logged(e, "transferring the ownership of", &object))
    }

    /// Drop the grants on `securable` and on everything in it, as it is deleted.
    pub async fn forget(&self, securable: &Securable) -> Result<()> {
        let object = object_of(securable)?;
        let types = descendant_types(securable.label.unwrap_or(ObjectLabel::Catalog));
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        self.store
            .delete_object(&object, &types)
            .await
            .map(|_| ())
            .map_err(|e| logged(e, "dropping the grants of", &object))
    }

    /// Move the grants on `securable` and on everything in it to its new name
    /// (`new_name`, its full name after the rename).
    pub async fn rename(&self, securable: &Securable, new_name: &[String]) -> Result<()> {
        let object = object_of(securable)?;
        let new_id = new_name.join(".");
        if new_id == object.id {
            return Ok(());
        }
        let types = descendant_types(securable.label.unwrap_or(ObjectLabel::Catalog));
        let types: Vec<&str> = types.iter().map(String::as_str).collect();
        self.store
            .rename(&object, &new_id, &types)
            .await
            .map(|_| ())
            .map_err(|e| logged(e, "re-keying the grants of", &object))
    }
}

impl crate::services::ServerHandler<RequestContext> {
    /// Make the caller the owner of `securable`, which it just created.
    pub(crate) async fn own(&self, securable: &Securable, context: &RequestContext) -> Result<()> {
        self.grants().record_owner(securable, context).await
    }

    /// Keep the grants of `securable` in step with an update that renamed it to
    /// `new_name` (its new last name part) and/or gave it to `owner`.
    pub(crate) async fn regrant(
        &self,
        securable: &Securable,
        new_name: Option<&str>,
        owner: Option<&str>,
    ) -> Result<()> {
        let mut current = securable.clone();
        if let Some(new_name) = new_name.filter(|n| !n.is_empty()) {
            let mut name = securable.name.clone();
            if let Some(last) = name.last_mut() {
                *last = new_name.to_string();
            }
            self.grants().rename(securable, &name).await?;
            current.name = name;
        }
        if let Some(owner) = owner.filter(|o| !o.is_empty()) {
            self.grants().transfer_owner(&current, owner).await?;
        }
        Ok(())
    }

    /// Drop the grants of `securable`, which was just deleted, and of
    /// everything in it.
    pub(crate) async fn ungrant(&self, securable: &Securable) -> Result<()> {
        self.grants().forget(securable).await
    }
}

/// The grant subject of the caller of `context`: the verified principal, else
/// the named recipient; none for an anonymous caller.
pub fn caller(context: &RequestContext) -> Option<Subject> {
    #[cfg(feature = "olai-auth")]
    if let Some(principal) = context.verified_principal() {
        return Some(match &principal.kind {
            olai_auth::PrincipalKind::User { sub, .. } => Subject::user(sub.clone()),
            olai_auth::PrincipalKind::ServiceAccount { id, .. } => {
                Subject::service_account(id.clone())
            }
        });
    }
    match context.recipient() {
        crate::policy::Principal::User(name) => Some(Subject::user(name.clone())),
        crate::policy::Principal::Anonymous => None,
    }
}

/// The grant object of `securable`: its Cedar entity, by full name. The
/// service root is the metastore.
pub fn object_of(securable: &Securable) -> Result<ObjectRef> {
    let invalid = || Error::invalid_argument(format!("not a securable: {:?}", securable.name));
    let Some(label) = securable.label else {
        return securable
            .name
            .is_empty()
            .then(|| ObjectRef::new(format!("{CEDAR_NAMESPACE}::Metastore"), METASTORE_ID))
            .ok_or_else(invalid);
    };
    let (kind, containers) = entity_kind(label);
    if securable.name.len() != containers.len() + 1 || securable.name.iter().any(String::is_empty) {
        return Err(invalid());
    }
    Ok(ObjectRef::new(
        format!("{CEDAR_NAMESPACE}::{kind}"),
        securable.name.join("."),
    ))
}

/// The entity types of the securables inside one of `label`, whose grants go
/// with it on a delete or rename.
fn descendant_types(label: ObjectLabel) -> Vec<String> {
    let kinds: &[&str] = match label {
        ObjectLabel::Catalog => &[
            "Schema",
            "Table",
            "Volume",
            "Function",
            "RegisteredModel",
            "ModelVersion",
            "Agent",
            "AgentSkill",
            "StagingTable",
            "Column",
        ],
        ObjectLabel::Schema => &[
            "Table",
            "Volume",
            "Function",
            "RegisteredModel",
            "ModelVersion",
            "Agent",
            "AgentSkill",
            "StagingTable",
            "Column",
        ],
        ObjectLabel::Table => &["Column"],
        ObjectLabel::RegisteredModel => &["ModelVersion"],
        _ => &[],
    };
    kinds
        .iter()
        .map(|kind| format!("{CEDAR_NAMESPACE}::{kind}"))
        .collect()
}

/// The securable of a grants API `securable_type` (the OSS names, lower case)
/// and full name.
pub fn grants_securable(securable_type: &str, full_name: &str) -> Result<Securable> {
    let label = match securable_type.to_ascii_lowercase().as_str() {
        "metastore" => return Ok(Securable::root()),
        "catalog" => ObjectLabel::Catalog,
        "schema" => ObjectLabel::Schema,
        "table" => ObjectLabel::Table,
        "function" => ObjectLabel::Function,
        "volume" => ObjectLabel::Volume,
        "registered_model" => ObjectLabel::RegisteredModel,
        "external_location" => ObjectLabel::ExternalLocation,
        "credential" => ObjectLabel::Credential,
        other => {
            return Err(Error::invalid_argument(format!(
                "unsupported securable_type '{other}'"
            )));
        }
    };
    let securable = Securable::new(label, full_name.split('.').map(str::to_string).collect());
    object_of(&securable)?;
    Ok(securable)
}

/// The privileges that apply to each securable type of the grants API, after
/// Databricks' Unity Catalog privilege types by securable
/// (<https://docs.databricks.com/en/data-governance/unity-catalog/manage-privileges/privileges.html>),
/// restricted to the privileges of [`Privilege`].
///
/// Privileges inherit down the hierarchy, so a container lists its own
/// privileges plus those of the objects it contains: `SELECT` on a schema covers
/// its tables. The metastore's privileges don't inherit, except `READ_METADATA`,
/// which reaches every object in the metastore; it takes no `ALL PRIVILEGES` or
/// `MANAGE`. A `credential` takes a storage credential's privileges.
///
/// The single source of truth: the grants API refuses to grant a privilege that
/// isn't listed for the securable's type (a revoke isn't checked against it),
/// and the UI's `GRANTABLE_PRIVILEGES` is
/// generated from this table (see [`GRANTABLE_PRIVILEGES_JSON`]).
pub const GRANTABLE_PRIVILEGES: &[(&str, &[Privilege])] = {
    use Privilege::*;
    &[
        (
            "metastore",
            &[
                CREATE_CATALOG,
                CREATE_EXTERNAL_LOCATION,
                CREATE_STORAGE_CREDENTIAL,
                CREATE_SHARE,
                CREATE_RECIPIENT,
                CREATE_PROVIDER,
                USE_SHARE,
                USE_RECIPIENT,
                USE_PROVIDER,
                SET_SHARE_PERMISSION,
                READ_METADATA,
            ],
        ),
        (
            "catalog",
            &[
                ALL_PRIVILEGES,
                BROWSE,
                USE_CATALOG,
                CREATE_SCHEMA,
                USE_SCHEMA,
                CREATE_TABLE,
                CREATE_FUNCTION,
                CREATE_VOLUME,
                CREATE_MODEL,
                SELECT,
                MODIFY,
                EXECUTE,
                READ_VOLUME,
                WRITE_VOLUME,
                READ_METADATA,
                EXTERNAL_USE_SCHEMA,
                APPLY_TAG,
                MANAGE,
            ],
        ),
        (
            "schema",
            &[
                ALL_PRIVILEGES,
                USE_SCHEMA,
                CREATE_TABLE,
                CREATE_FUNCTION,
                CREATE_VOLUME,
                CREATE_MODEL,
                SELECT,
                MODIFY,
                EXECUTE,
                READ_VOLUME,
                WRITE_VOLUME,
                READ_METADATA,
                EXTERNAL_USE_SCHEMA,
                APPLY_TAG,
                MANAGE,
            ],
        ),
        (
            "table",
            &[
                ALL_PRIVILEGES,
                SELECT,
                MODIFY,
                READ_METADATA,
                APPLY_TAG,
                MANAGE,
            ],
        ),
        (
            "function",
            &[ALL_PRIVILEGES, EXECUTE, READ_METADATA, MANAGE],
        ),
        (
            "volume",
            &[
                ALL_PRIVILEGES,
                READ_VOLUME,
                WRITE_VOLUME,
                READ_METADATA,
                APPLY_TAG,
                MANAGE,
            ],
        ),
        (
            "registered_model",
            &[
                ALL_PRIVILEGES,
                EXECUTE,
                CREATE_MODEL_VERSION,
                READ_METADATA,
                APPLY_TAG,
                MANAGE,
            ],
        ),
        (
            "external_location",
            &[
                ALL_PRIVILEGES,
                BROWSE,
                READ_FILES,
                WRITE_FILES,
                CREATE_EXTERNAL_TABLE,
                CREATE_EXTERNAL_VOLUME,
                CREATE_MANAGED_STORAGE,
                EXTERNAL_USE_LOCATION,
                READ_METADATA,
                MANAGE,
            ],
        ),
        (
            "credential",
            &[
                ALL_PRIVILEGES,
                CREATE_EXTERNAL_LOCATION,
                CREATE_EXTERNAL_TABLE,
                READ_FILES,
                WRITE_FILES,
                READ_METADATA,
                MANAGE,
            ],
        ),
    ]
};

/// Where [`GRANTABLE_PRIVILEGES`] is written for the UI, relative to the
/// repository root. Regenerate it with
/// `UPDATE_GRANTABLE_PRIVILEGES=1 cargo test -p olai-uc-server --lib grants::tests::the_ui_table_is_the_servers`;
/// that test fails while it is out of date.
pub const GRANTABLE_PRIVILEGES_JSON: &str =
    "node/unity-catalog-client/src/grantable-privileges.json";

/// The privileges that apply to a securable of `securable_type` (a grants API
/// type, any case), none for an unknown type.
pub fn grantable_privileges(securable_type: &str) -> Option<&'static [Privilege]> {
    GRANTABLE_PRIVILEGES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(securable_type))
        .map(|(_, privileges)| *privileges)
}

/// The canonical name of a privilege (see [`parse_privilege`]) that applies to
/// a securable of `securable_type`; [`Error::InvalidArgument`] naming both when
/// it doesn't.
pub fn parse_grantable(securable_type: &str, raw: &str) -> Result<String> {
    let name = parse_privilege(raw)?;
    let applies = grantable_privileges(securable_type)
        .is_some_and(|privileges| privileges.iter().any(|p| p.proto_name() == name));
    if !applies {
        return Err(Error::invalid_argument(format!(
            "privilege '{name}' does not apply to securable type '{}'",
            securable_type.to_ascii_lowercase()
        )));
    }
    Ok(name)
}

/// The canonical name of a grantable privilege, in either spelling (`USE
/// CATALOG`, `USE_CATALOG`, any case). [`OWNER`] and unknown names are refused.
pub fn parse_privilege(raw: &str) -> Result<String> {
    let name = raw.trim().to_ascii_uppercase().replace(' ', "_");
    match Privilege::from_proto_name(&name) {
        Some(Privilege::PRIVILEGE_UNSPECIFIED) | None => Err(Error::invalid_argument(format!(
            "unknown privilege '{raw}'"
        ))),
        Some(privilege) => Ok(privilege.proto_name().to_string()),
    }
}

/// The OSS spelling of the canonical privilege `name`: `USE_CATALOG` is `USE
/// CATALOG`.
pub fn oss_privilege(name: &str) -> String {
    name.replace('_', " ")
}

pub(crate) fn grant_error(e: GrantError) -> Error {
    match e {
        GrantError::InvalidPrivilege(_)
        | GrantError::InvalidObject(_)
        | GrantError::InvalidRename { .. } => Error::invalid_argument(e.to_string()),
        other => Error::Generic(other.to_string()),
    }
}

fn logged(e: GrantError, what: &str, object: &ObjectRef) -> Error {
    tracing::error!(%object, error = %e, "{what} {object} failed");
    grant_error(e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privileges_parse_in_both_spellings() {
        assert_eq!(parse_privilege("USE CATALOG").unwrap(), "USE_CATALOG");
        assert_eq!(parse_privilege("use_catalog").unwrap(), "USE_CATALOG");
        assert_eq!(
            parse_privilege("EXTERNAL USE SCHEMA").unwrap(),
            "EXTERNAL_USE_SCHEMA"
        );
        assert_eq!(oss_privilege("EXTERNAL_USE_SCHEMA"), "EXTERNAL USE SCHEMA");
        for refused in ["OWNER", "PRIVILEGE_UNSPECIFIED", "FLY", ""] {
            assert!(parse_privilege(refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn securables_name_their_grant_objects() {
        let table = grants_securable("table", "main.sales.orders").unwrap();
        assert_eq!(
            object_of(&table).unwrap(),
            ObjectRef::new("UnityCatalog::Table", "main.sales.orders")
        );
        assert_eq!(
            object_of(&grants_securable("METASTORE", "").unwrap()).unwrap(),
            ObjectRef::new("UnityCatalog::Metastore", "metastore")
        );
        assert!(grants_securable("table", "main.sales").is_err());
        assert!(grants_securable("share", "s").is_err());
        assert!(grants_securable("catalog", "").is_err());
    }

    /// [`GRANTABLE_PRIVILEGES`] as the JSON the UI reads.
    fn grantable_privileges_json() -> String {
        let types: Vec<String> = GRANTABLE_PRIVILEGES
            .iter()
            .map(|(name, privileges)| {
                let privileges: Vec<String> = privileges
                    .iter()
                    .map(|p| format!("      \"{}\"", p.proto_name()))
                    .collect();
                format!("    \"{name}\": [\n{}\n    ]", privileges.join(",\n"))
            })
            .collect();
        format!(
            "{{\n  \"@generated\": \"From GRANTABLE_PRIVILEGES in crates/server/src/grants.rs. Do not edit: regenerate with `UPDATE_GRANTABLE_PRIVILEGES=1 cargo test -p olai-uc-server --lib grants::tests::the_ui_table_is_the_servers`.\",\n  \"privileges\": {{\n{}\n  }}\n}}\n",
            types.join(",\n")
        )
    }

    /// The reason of an [`Error::InvalidArgument`].
    fn reason(result: Result<String>) -> String {
        match result {
            Err(Error::InvalidArgument(message)) => message,
            other => panic!("not an invalid argument: {other:?}"),
        }
    }

    #[test]
    fn every_type_and_privilege_is_in_the_table() {
        for (securable_type, privileges) in GRANTABLE_PRIVILEGES {
            let name = if *securable_type == "metastore" {
                ""
            } else {
                "a.b.c"
            };
            // A type of the table is one of the grants API (the full name may
            // not fit it, the type must).
            if let Err(e) = grants_securable(securable_type, name).map(|_| String::new()) {
                let message = reason(Err(e));
                assert!(!message.contains("securable_type"), "{message}");
            }
            let unique: std::collections::HashSet<_> = privileges.iter().collect();
            assert_eq!(unique.len(), privileges.len(), "{securable_type}");
            assert!(!privileges.contains(&Privilege::PRIVILEGE_UNSPECIFIED));
        }
        // Every privilege applies somewhere: a new one must be placed.
        for privilege in Privilege::values() {
            if *privilege == Privilege::PRIVILEGE_UNSPECIFIED {
                continue;
            }
            assert!(
                GRANTABLE_PRIVILEGES
                    .iter()
                    .any(|(_, privileges)| privileges.contains(privilege)),
                "{privilege:?} applies to no securable type"
            );
        }
    }

    #[rstest::rstest]
    #[case::metastore("metastore", "CREATE CATALOG", "SELECT")]
    #[case::catalog("catalog", "USE CATALOG", "CREATE_MODEL_VERSION")]
    #[case::schema("schema", "EXTERNAL USE SCHEMA", "USE_CATALOG")]
    #[case::table("table", "SELECT", "USE_CATALOG")]
    #[case::function("function", "EXECUTE", "APPLY_TAG")]
    #[case::volume("volume", "READ VOLUME", "SELECT")]
    #[case::registered_model("registered_model", "CREATE_MODEL_VERSION", "MODIFY")]
    #[case::external_location("external_location", "READ_FILES", "CREATE_EXTERNAL_LOCATION")]
    #[case::credential("CREDENTIAL", "CREATE_EXTERNAL_LOCATION", "EXTERNAL_USE_LOCATION")]
    fn privileges_apply_by_securable_type(
        #[case] securable_type: &str,
        #[case] accepted: &str,
        #[case] refused: &str,
    ) {
        assert_eq!(
            parse_grantable(securable_type, accepted).unwrap(),
            accepted.replace(' ', "_")
        );
        let message = reason(parse_grantable(securable_type, refused));
        assert!(message.contains(refused), "{message}");
        assert!(
            message.contains(&securable_type.to_ascii_lowercase()),
            "{message}"
        );
        // Ownership and unknown names stay refused as such.
        for unknown in ["OWNER", "FLY"] {
            let message = reason(parse_grantable(securable_type, unknown));
            assert!(message.contains("unknown privilege"), "{message}");
        }
    }

    /// The UI's table (`GRANTABLE_PRIVILEGES` in
    /// node/unity-catalog-client/src/grants.ts) is generated from the server's.
    #[test]
    fn the_ui_table_is_the_servers() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(GRANTABLE_PRIVILEGES_JSON);
        let expected = grantable_privileges_json();
        if std::env::var_os("UPDATE_GRANTABLE_PRIVILEGES").is_some() {
            std::fs::write(&path, &expected).unwrap();
            return;
        }
        let actual = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            actual == expected,
            "{GRANTABLE_PRIVILEGES_JSON} is out of date with GRANTABLE_PRIVILEGES; regenerate it \
             with `UPDATE_GRANTABLE_PRIVILEGES=1 cargo test -p olai-uc-server --lib \
             grants::tests::the_ui_table_is_the_servers`"
        );
        // And it is JSON.
        let parsed: serde_json::Value = serde_json::from_str(&actual).unwrap();
        assert_eq!(
            parsed["privileges"].as_object().unwrap().len(),
            GRANTABLE_PRIVILEGES.len()
        );
    }
}
