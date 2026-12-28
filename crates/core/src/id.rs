//! Strongly-typed domain identifiers for Mise entities.

use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! uuid_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            pub fn parse(raw: &str) -> Result<Self, uuid::Error> {
                Ok(Self(Uuid::parse_str(raw)?))
            }

            pub fn as_uuid(&self) -> Uuid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

uuid_id!(RecipeId);
uuid_id!(IngredientLineId);
uuid_id!(CookStepId);
uuid_id!(CollectionId);
uuid_id!(CookLogId);
uuid_id!(CookSessionId);
uuid_id!(CookingTimerId);
uuid_id!(RecipeDraftId);
uuid_id!(MealPlanEntryId);
uuid_id!(ShoppingListItemId);
uuid_id!(RecipeInboxItemId);

/// Content-addressed SHA-256 hex digest identifying an immutable `MediaAsset`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MediaId(String);

impl MediaId {
    /// Creates a `MediaId` from a validated lowercase 64-character hex SHA-256 string.
    pub fn parse(raw: impl Into<String>) -> Result<Self, crate::MiseError> {
        let s = raw.into();
        if s.len() != 64 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(crate::MiseError::InvalidInput(format!(
                "invalid SHA-256 MediaId: `{s}`"
            )));
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MediaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
