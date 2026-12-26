//! Progressive verification and transient feedback surfaces.

mod verification_sheet;

#[cfg(test)]
mod tests;

pub use verification_sheet::{
    CheckStatus, VerificationCheck, VerificationSheet, check_badge_vector, is_all_settled,
    is_all_verified, progress_summary,
};
