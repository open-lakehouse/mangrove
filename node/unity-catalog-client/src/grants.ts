// Grants vocabulary: the securable types the grants API (`/permissions/{type}/{name}`)
// takes, the privileges that apply to each, and the normalization between the
// two wire spellings of a privilege. Framework-free.
//
// The server answers in the OSS spelling (`USE CATALOG`) and accepts either it
// or the canonical underscore form (`USE_CATALOG`). Compare privileges through
// `normalizePrivilege` and send the canonical form.

import grantable from "./grantable-privileges.json" with { type: "json" };

/** The `securable_type` path segment of the grants API. */
export type GrantSecurableType =
  | "metastore"
  | "catalog"
  | "schema"
  | "table"
  | "function"
  | "volume"
  | "registered_model"
  | "external_location"
  | "credential";

/** The ownership pseudo-privilege. Reported, never granted: ownership moves
 *  through the securable's `owner` field. */
export const OWNER_PRIVILEGE = "OWNER";

/** The canonical (underscore, upper-case) name of a privilege in either spelling. */
export function normalizePrivilege(raw: string): string {
  return raw.trim().toUpperCase().replace(/\s+/g, "_");
}

/** A privilege for display: `USE_CATALOG` is `USE CATALOG`. */
export function displayPrivilege(raw: string): string {
  return normalizePrivilege(raw).replace(/_/g, " ");
}

/** Which privileges can be granted on each securable type. Privileges inherit
 *  down the hierarchy, so a container lists its own privileges plus those of
 *  the objects it contains (granting SELECT on a schema covers its tables).
 *
 *  The server's table (`GRANTABLE_PRIVILEGES` in crates/server/src/grants.rs)
 *  is the source of truth: the grants API refuses to grant a privilege it
 *  doesn't list for the securable's type (revoking one is allowed, so older
 *  grants can still be removed), and `grantable-privileges.json` is generated
 *  from it (a Rust test fails while the JSON is out of date). */
export const GRANTABLE_PRIVILEGES: Record<
  GrantSecurableType,
  readonly string[]
> = grantable.privileges;
