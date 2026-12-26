# 01: Bootstrap Mise workspace & Recipe core round-trip

**What to build:** Establish the independent Mise Rust workspace referencing local Ironside crates via path dependencies, and deliver the first end-to-end vertical slice: a headless `KernelApp` backed by local SQLite that lets a user create, read, update, delete, organize into `Collection`s, and search `Recipe` records offline through typed `Action`s.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The Mise Cargo workspace builds and passes formatting, Clippy, and headless unit tests with zero GPU, network, or WebView dependency.
- [ ] A user can create, read, update, and delete a `Recipe` (title, base servings, `Visibility` defaulting to Private, and `Collection` memberships) via typed `KernelApp` actions.
- [ ] A `Recipe` can belong to multiple `Collection`s simultaneously, and offline search filters `Recipe`s by title, ingredient name, or `Collection`.
- [ ] All mutations persist durably to a local SQLite database and reload identically across fresh `KernelApp` instances in temporary/in-memory DB tests.
- [ ] All hand-written production Rust files follow the repo modularization and `<= 500` line rules.
