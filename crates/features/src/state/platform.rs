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

    pub fn platform_event(&mut self, event: &Value) {
        let key = match event["event"].as_str() {
            Some("pair-code") => {
                self.qr = event["image"].as_u64().map(ironside_core::scene::ImageId);
                "pair-wait"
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
                if event["ok"] == true {
                    "export-done"
                } else {
                    "export-failed"
                }
            }
            Some("share-error") => "share-error",
            Some("copied") => "share-copied",
            Some("notification-error") => "notification-error",
            Some("ocr-error") => "ocr-error",
            _ => return,
        };
        self.status_banner = Some(self.i18n.t(key));
    }
}
