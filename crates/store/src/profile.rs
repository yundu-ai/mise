//! SQLite persistence for singleton `KitchenProfile` (ADR-0008).

use mise_core::{CookingRole, KITCHEN_PROFILE_ENTITY_ID, KitchenProfile, MiseError};
use rusqlite::{OptionalExtension, params};

use crate::{MiseStore, storage_err};

impl MiseStore {
    /// Reads the persisted `KitchenProfile`, returning `None` if onboarding has never saved one.
    pub fn get_kitchen_profile(&self) -> Result<Option<KitchenProfile>, MiseError> {
        let row = self
            .conn()
            .query_row(
                "SELECT role, household_size, dietary_tags_json, appliances_json,
                        onboarding_completed, developer_mode_enabled, updated_at_ms
                 FROM kitchen_profile WHERE id = ?1",
                params![KITCHEN_PROFILE_ENTITY_ID],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, i64>(5)?,
                        r.get::<_, i64>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)?;

        let Some((role_raw, size, tags_json, appliances_json, onboarded, dev_mode, updated_at_ms)) =
            row
        else {
            return Ok(None);
        };

        let role = CookingRole::parse(&role_raw)?;
        let household_size = u8::try_from(size)
            .map_err(|_| MiseError::Storage(format!("invalid household_size `{size}`")))?;
        let dietary_tags: Vec<String> = serde_json::from_str(&tags_json).map_err(storage_err)?;
        let appliances: Vec<String> =
            serde_json::from_str(&appliances_json).map_err(storage_err)?;

        Ok(Some(KitchenProfile {
            role,
            household_size,
            dietary_tags,
            appliances,
            onboarding_completed: onboarded != 0,
            developer_mode_enabled: dev_mode != 0,
            updated_at_ms,
        }))
    }

    /// Returns the persisted `KitchenProfile` or the default uncompleted C1 profile.
    pub fn get_kitchen_profile_or_default(&self) -> Result<KitchenProfile, MiseError> {
        Ok(self.get_kitchen_profile()?.unwrap_or_default())
    }

    /// Atomically persists the singleton `KitchenProfile`.
    pub fn upsert_kitchen_profile(&self, profile: &KitchenProfile) -> Result<(), MiseError> {
        let normalized = profile.clone().normalized()?;
        let tags_json = serde_json::to_string(&normalized.dietary_tags).map_err(storage_err)?;
        let appliances_json = serde_json::to_string(&normalized.appliances).map_err(storage_err)?;
        self.conn()
            .execute(
                "INSERT INTO kitchen_profile (
                    id, role, household_size, dietary_tags_json, appliances_json,
                    onboarding_completed, developer_mode_enabled, updated_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                    role = excluded.role,
                    household_size = excluded.household_size,
                    dietary_tags_json = excluded.dietary_tags_json,
                    appliances_json = excluded.appliances_json,
                    onboarding_completed = excluded.onboarding_completed,
                    developer_mode_enabled = excluded.developer_mode_enabled,
                    updated_at_ms = excluded.updated_at_ms",
                params![
                    KITCHEN_PROFILE_ENTITY_ID,
                    normalized.role.as_str(),
                    i64::from(normalized.household_size),
                    tags_json,
                    appliances_json,
                    i64::from(normalized.onboarding_completed),
                    i64::from(normalized.developer_mode_enabled),
                    normalized.updated_at_ms,
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }
}
