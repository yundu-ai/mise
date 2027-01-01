use super::{MiseScreen, MiseUiState};
use mise_core::EntitlementTier;
use serde_json::Value;

impl MiseUiState {
    pub fn storage_error(width: f32) -> Self {
        let mut s = Self {
            viewport_width: width,
            screen: MiseScreen::Library,
            ..Default::default()
        };
        s.status_banner = Some(s.i18n.t("store-read-error"));
        s.storage_failed = true;
        s
    }

    pub fn export_recipe(&mut self, id: mise_core::RecipeId, format: mise_runtime::RecipeExport) {
        if self.recipe_export_pending.is_some() {
            return;
        }
        let requested = self
            .runtime
            .as_ref()
            .is_some_and(|rt| rt.request_recipe_export(id, format));
        self.recipe_export_pending = requested.then_some(format);
        self.status_banner = Some(self.i18n.t(if requested {
            "recipe-export-pending"
        } else {
            "recipe-export-error"
        }));
    }

    pub fn share_copy(&mut self) {
        let requested = self
            .runtime
            .as_ref()
            .is_some_and(|rt| rt.share_shopping_list());
        self.status_banner = Some(self.i18n.t(if requested {
            "share-pending"
        } else {
            "share-error"
        }));
    }

    pub fn export_reminders(&mut self) {
        if self.export_pending {
            return;
        }
        if let Some(rt) = self.runtime.as_ref() {
            self.export_pending = rt.export_shopping_list_to_reminders("").applied;
            self.status_banner = Some(self.i18n.t(if self.export_pending {
                "export-pending"
            } else {
                "export-failed"
            }));
        }
    }

    pub fn exit_cooking(&mut self) {
        if let Some(rt) = self.runtime.clone() {
            if let Some(id) = self.cooking_id
                && !self
                    .tray_timers
                    .iter()
                    .any(|timer| timer.session_id == Some(id))
                && !self.apply(rt.close_cooking(id, true))
            {
                return;
            }
            rt.set_screen_keep_awake(false);
        }
        self.cooking_id = None;
        self.screen = MiseScreen::RecipeDetail;
    }

    pub fn open_timer(&mut self, id: mise_core::CookingTimerId) {
        let Some(timer) = self.tray_timers.iter().find(|t| t.id == id) else {
            return;
        };
        let Some(session) = self
            .active_sessions
            .iter()
            .find(|s| Some(s.id) == timer.session_id)
            .cloned()
        else {
            return;
        };
        let step = timer.step_id;
        if !self.recipes.iter().any(|r| r.id == session.recipe_id) {
            return;
        }
        if let Some(rt) = self.runtime.clone() {
            if !self.apply(rt.switch_cooking(session.id)) {
                return;
            }
            rt.set_screen_keep_awake(self.edit_form.keep_awake);
        }
        self.select_recipe(session.recipe_id);
        self.cooking_id = Some(session.id);
        self.detail_servings = session.target_servings;
        self.active_cook_step = self
            .selected_recipe()
            .and_then(|r| r.steps.iter().position(|s| Some(s.id) == step))
            .unwrap_or(0);
        self.screen = MiseScreen::Cooking;
    }

    pub fn cancel_timer(&mut self, id: mise_core::CookingTimerId) {
        if let Some(rt) = self.runtime.clone() {
            if !rt.control_timer(id, "cancel", None).applied {
                self.status_banner = Some(self.i18n.t("write-failed-retry"));
                return;
            }
            self.tray_timers = rt.visible_timers();
        } else {
            self.tray_timers.retain(|t| t.id != id);
        }
    }

    pub fn platform_event(&mut self, event: &Value) {
        let key = match event["event"].as_str() {
            Some("timer-open") => {
                if let Ok(id) = serde_json::from_value(event["timer_id"].clone()) {
                    self.open_timer(id);
                }
                return;
            }
            Some("pair-code") => {
                self.qr = event["image"].as_u64().map(ironside_core::scene::ImageId);
                "pair-wait"
            }
            Some("cloud-sync") => {
                let Some(seq) = self.cloud_pending.take() else {
                    return;
                };
                if self
                    .runtime
                    .as_ref()
                    .is_some_and(|rt| rt.finish_cloud_sync(seq, event))
                {
                    self.sync_from_runtime();
                    "cloud-done"
                } else {
                    "cloud-failed"
                }
            }
            Some("paired") => {
                self.qr = None;
                self.pairing = false;
                if event["ok"] == true {
                    self.sync_from_runtime();
                    "pair-done"
                } else {
                    "pair-failed"
                }
            }
            Some("catalog") => {
                self.annual_price = event["annual"].as_str().map(str::to_owned);
                self.lifetime_price = event["lifetime"].as_str().map(str::to_owned);
                self.trial = event["trial"].as_str().map(str::to_owned);
                if self.annual_price.is_none() {
                    self.pro_billing_annual = false;
                } else if self.lifetime_price.is_none() {
                    self.pro_billing_annual = true;
                }
                return;
            }
            Some("entitlement" | "purchase" | "restore") => {
                let pro = event["pro"] == true;
                self.set_entitlement(if pro {
                    EntitlementTier::Pro {
                        family_shared: event["family"] == true,
                    }
                } else {
                    EntitlementTier::Free
                });
                if event["event"] == "entitlement" {
                    return;
                }
                self.purchase_pending = false;
                if pro {
                    self.screen = MiseScreen::Library;
                    "paywall-unlocked-banner"
                } else if event["event"] == "restore" {
                    "store-empty"
                } else {
                    "store-incomplete"
                }
            }
            Some("store-error") => {
                self.purchase_pending = false;
                "store-error"
            }
            Some("reminders") => {
                self.export_pending = false;
                if event["denied"] == true {
                    "export-denied"
                } else if event["ok"] == true {
                    "export-done"
                } else {
                    "export-failed"
                }
            }
            Some(key @ ("recipe-exported" | "recipe-export-cancelled" | "recipe-export-error")) => {
                match (key, self.recipe_export_pending.take()) {
                    ("recipe-export-error", Some(mise_runtime::RecipeExport::Bundle)) => {
                        "recipe-export-bundle-error"
                    }
                    _ => key,
                }
            }
            Some("share-cancelled") => "share-cancelled",
            Some("share-handed-off") => "share-handed-off",
            Some("share-error") => "share-error",
            Some("copied") => "share-copied",
            Some("notification-error") => "notification-error",
            Some("ocr-error") => "ocr-error",
            _ => return,
        };
        self.status_banner = Some(self.i18n.t(key));
    }
}
