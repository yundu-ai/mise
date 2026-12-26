//! `Collection` entity for grouping recipes (many-to-many).

use serde::{Deserialize, Serialize};

use crate::{CollectionId, MiseError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub id: CollectionId,
    pub name: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

impl Collection {
    pub fn new(name: impl Into<String>, now_ms: i64) -> Result<Self, MiseError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(MiseError::InvalidInput(
                "collection name must not be empty".into(),
            ));
        }
        Ok(Self {
            id: CollectionId::new(),
            name,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
        })
    }
}
