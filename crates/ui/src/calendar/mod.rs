//! Notebook-style calendar components with inline weekly detail drawers.

pub mod notebook;

#[cfg(test)]
mod tests;

pub use notebook::{CalendarEventBadge, NotebookCalendar, NotebookDay, week_row_for_day};
