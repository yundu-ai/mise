//! SQLite schema migrations for Mise (lossless incremental v1 -> v2 -> v3).

use mise_core::MiseError;
use rusqlite::Connection;

use crate::storage_err;

const SCHEMA_V1: &str = "
CREATE TABLE IF NOT EXISTS recipes (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    subtitle TEXT,
    base_servings REAL NOT NULL,
    cover_media_id TEXT,
    visibility TEXT NOT NULL DEFAULT 'private',
    origin_json TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS ingredient_lines (
    id TEXT PRIMARY KEY NOT NULL,
    recipe_id TEXT NOT NULL,
    group_name TEXT,
    name TEXT NOT NULL,
    quantity REAL,
    unit TEXT,
    note TEXT,
    position REAL NOT NULL,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS cook_steps (
    id TEXT PRIMARY KEY NOT NULL,
    recipe_id TEXT NOT NULL,
    instruction TEXT NOT NULL,
    position REAL NOT NULL,
    media_id TEXT,
    ingredient_ids_json TEXT NOT NULL DEFAULT '[]',
    suggested_duration_secs INTEGER,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS collections (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS recipe_collections (
    recipe_id TEXT NOT NULL,
    collection_id TEXT NOT NULL,
    PRIMARY KEY (recipe_id, collection_id),
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE,
    FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS cook_logs (
    id TEXT PRIMARY KEY NOT NULL,
    recipe_id TEXT NOT NULL,
    cooked_at_ms INTEGER NOT NULL,
    rating INTEGER,
    notes TEXT NOT NULL DEFAULT '',
    media_ids_json TEXT NOT NULL DEFAULT '[]',
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS media_assets (
    id TEXT PRIMARY KEY NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    mime_type TEXT NOT NULL,
    byte_len INTEGER NOT NULL,
    placeholder_hex TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS sync_field_state (
    entity_kind TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    parent_id TEXT,
    field TEXT NOT NULL,
    value_json TEXT NOT NULL,
    hlc_physical INTEGER NOT NULL,
    hlc_logical INTEGER NOT NULL,
    hlc_node_id TEXT NOT NULL,
    PRIMARY KEY (entity_kind, entity_id, field)
);

CREATE TABLE IF NOT EXISTS sync_outbox (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_kind TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    parent_id TEXT,
    field TEXT NOT NULL,
    value_json TEXT NOT NULL,
    hlc_physical INTEGER NOT NULL,
    hlc_logical INTEGER NOT NULL,
    hlc_node_id TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sync_meta (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_meta (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_recipes_updated ON recipes(updated_at_ms DESC);
CREATE INDEX IF NOT EXISTS idx_ingredients_recipe ON ingredient_lines(recipe_id, position ASC);
CREATE INDEX IF NOT EXISTS idx_steps_recipe ON cook_steps(recipe_id, position ASC);
CREATE INDEX IF NOT EXISTS idx_recipe_collections_collection ON recipe_collections(collection_id);
CREATE INDEX IF NOT EXISTS idx_cook_logs_recipe ON cook_logs(recipe_id, cooked_at_ms DESC);
";

const V2_RECIPE_COLUMNS: &[(&str, &str)] = &[
    ("nutrition_json", "TEXT"),
    ("prep_duration_secs", "INTEGER"),
    ("cook_duration_secs", "INTEGER"),
    ("total_duration_secs", "INTEGER"),
    ("source_label", "TEXT"),
    ("source_recipe_id", "TEXT"),
    ("source_content_hash", "TEXT"),
    ("locally_modified", "INTEGER NOT NULL DEFAULT 0"),
];

const SCHEMA_V3: &str = "
CREATE TABLE IF NOT EXISTS kitchen_profile (
    id TEXT PRIMARY KEY NOT NULL,
    role TEXT NOT NULL,
    household_size INTEGER NOT NULL,
    dietary_tags_json TEXT NOT NULL DEFAULT '[]',
    appliances_json TEXT NOT NULL DEFAULT '[]',
    onboarding_completed INTEGER NOT NULL DEFAULT 0,
    developer_mode_enabled INTEGER NOT NULL DEFAULT 0,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS meal_plan_entries (
    id TEXT PRIMARY KEY NOT NULL,
    plan_date TEXT NOT NULL,
    slot TEXT NOT NULL,
    recipe_id TEXT NOT NULL,
    servings REAL NOT NULL,
    position REAL NOT NULL,
    note TEXT,
    updated_at_ms INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_meal_plan_date ON meal_plan_entries(plan_date ASC, slot ASC, position ASC);

CREATE TABLE IF NOT EXISTS shopping_list_items (
    id TEXT PRIMARY KEY NOT NULL,
    ingredient_name TEXT NOT NULL,
    aisle TEXT NOT NULL,
    amounts_json TEXT NOT NULL DEFAULT '[]',
    checked INTEGER NOT NULL DEFAULT 0,
    in_pantry INTEGER NOT NULL DEFAULT 0,
    is_manual INTEGER NOT NULL DEFAULT 0,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS pantry_staples (
    ingredient_key TEXT PRIMARY KEY NOT NULL,
    ingredient_name TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS recipe_inbox_items (
    id TEXT PRIMARY KEY NOT NULL,
    source_kind TEXT NOT NULL,
    raw_payload TEXT NOT NULL,
    source_url TEXT,
    status_json TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
";

pub(crate) fn apply_migrations(conn: &Connection) -> Result<(), MiseError> {
    conn.execute_batch(SCHEMA_V1).map_err(storage_err)?;
    migrate_recipes_v2(conn)?;
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_recipes_source ON recipes(source_label, source_recipe_id);",
    )
    .map_err(storage_err)?;
    conn.execute_batch(SCHEMA_V3).map_err(storage_err)?;
    Ok(())
}

fn migrate_recipes_v2(conn: &Connection) -> Result<(), MiseError> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(recipes)")
        .map_err(storage_err)?;
    let existing: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(storage_err)?
        .collect::<Result<_, _>>()
        .map_err(storage_err)?;

    for &(col_name, col_type) in V2_RECIPE_COLUMNS {
        if !existing.iter().any(|c| c == col_name) {
            let sql = format!("ALTER TABLE recipes ADD COLUMN {col_name} {col_type}");
            conn.execute(&sql, []).map_err(storage_err)?;
        }
    }
    Ok(())
}
