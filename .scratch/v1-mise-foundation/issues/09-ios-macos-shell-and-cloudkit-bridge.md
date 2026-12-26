# 09: iOS/macOS editorial shell, .native() edit forms & CloudKit/OS bridges

**What to build:** Ship the runnable iOS and macOS native Mise application shell with a warm editorial magazine aesthetic (adaptive Light Mode and Warm Charcoal Dark Mode), GPU-rendered browsing and `CookSession` views, Ironside `.native()` forms for editing, a persistent global timer tray, `RecipeDraft` review UX, Ironside OS capability bridges (photo/file picker, keep-awake, scheduled local notifications), and a thin Swift CloudKit Private DB `SyncTransport` adapter.

**Blocked by:** 04: Content-addressed MediaAsset store & reachability GC; 05: Multi-session CookSession & concurrent CookingTimer engine; 06: Field-level HLC-LWW incremental sync & mock SyncTransport; 07: Approval-gated AI RecipeDraft guard & MCP-ready actions; 08: Portable RecipeBundle (.mise) & Markdown import/export

**Status:** ready-for-agent

- [ ] Browse library, magazine detail, and active `CookSession` views render via Ironside GPU surfaces in adaptive Light Mode and Warm Charcoal Dark Mode with zero WebView/DOM dependencies.
- [ ] Recipe edit forms use Ironside's 6 unified `.native()` controls (`TextInput`, `NumberInput`, `TextArea`, `DatePicker`, `Select`, `Switch`) with native keyboard/IME behavior.
- [ ] The global persistent timer tray remains visible across navigation whenever any `CookingTimer` is running or paused.
- [ ] Screen keep-awake activates during foreground `CookSession` views and active `CookingTimer`s schedule native OS local notifications when backgrounded (via Ironside reusable OS capabilities).
- [ ] iOS/macOS photo/file picking ingests images into the content-addressed `MediaAsset` store, and the thin Swift CloudKit Private DB adapter implements `SyncTransport` for metadata and lazy `CKAsset` binary sync.
