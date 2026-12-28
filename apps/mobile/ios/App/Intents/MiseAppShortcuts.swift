// AppShortcutsProvider registering Mise's core voice & Spotlight shortcuts.
// Every phrase includes `\(.applicationName)`, every AppShortcut uses the non-deprecated
// initializer with `shortTitle` and a compile-time SF Symbol `systemImageName`, and total count <= 10.

import AppIntents

@available(iOS 17.0, macOS 14.0, *)
public struct MiseAppShortcuts: AppShortcutsProvider {
    public static var shortcutTileColor: ShortcutTileColor { .orange }

    public static var appShortcuts: [AppShortcut] {
        let tonightMealShortcut: AppShortcut
        if #available(iOS 26.0, macOS 26.0, *) {
            tonightMealShortcut = AppShortcut(
                intent: ShowTonightMealIntent(),
                phrases: [
                    "What's for dinner in \(.applicationName)",
                    "Show tonight's meal in \(.applicationName)",
                ],
                shortTitle: "Tonight's Meal",
                systemImageName: "fork.knife"
            )
        } else {
            tonightMealShortcut = AppShortcut(
                intent: ShowTonightMealLegacyIntent(),
                phrases: [
                    "What's for dinner in \(.applicationName)",
                    "Show tonight's meal in \(.applicationName)",
                ],
                shortTitle: "Tonight's Meal",
                systemImageName: "fork.knife"
            )
        }

        return [
            tonightMealShortcut,
            AppShortcut(
                intent: ToggleShoppingItemIntent(),
                phrases: [
                    "Check off \(\.$item) in \(.applicationName)",
                    "Toggle shopping item in \(.applicationName)",
                ],
                shortTitle: "Shopping Item",
                systemImageName: "checklist"
            ),
            AppShortcut(
                intent: StartCookingIntent(),
                phrases: [
                    "Start cooking \(\.$recipe) in \(.applicationName)",
                    "Cook with \(.applicationName)",
                ],
                shortTitle: "Start Cooking",
                systemImageName: "flame"
            ),
            AppShortcut(
                intent: CaptureRecipeToInboxIntent(),
                phrases: [
                    "Save recipe to inbox in \(.applicationName)",
                    "Capture recipe in \(.applicationName)",
                ],
                shortTitle: "Capture Recipe",
                systemImageName: "tray.and.arrow.down"
            ),
            AppShortcut(
                intent: ControlCookingTimerIntent(),
                phrases: [
                    "\(\.$action) cooking timer in \(.applicationName)",
                    "Check cooking timer in \(.applicationName)",
                ],
                shortTitle: "Cooking Timer",
                systemImageName: "timer"
            ),
        ]
    }

    /// Call after recipes, meal plan entries, or shopping items change so Siri refreshes dynamic phrase parameters.
    public static func refreshDynamicParameters() {
        updateAppShortcutParameters()
    }
}
