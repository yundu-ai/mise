use super::MiseUiState;
use mise_core::ShoppingListItemId;
use mise_runtime::CommandReceipt;

impl MiseUiState {
    fn refresh_shopping(&mut self, receipt: CommandReceipt) {
        if receipt.applied
            && let Some(rt) = self.runtime.as_ref()
            && let Ok(items) = rt.shopping_items()
        {
            self.shopping_list = items;
            self.status_banner = None;
            self.last_purchase = None;
            return;
        }
        self.status_banner = Some(self.i18n.t("write-failed-retry"));
    }

    pub fn set_shopping_alias(&mut self, name: &str, merge: bool) {
        if let Some(rt) = self.runtime.as_ref() {
            self.refresh_shopping(rt.set_shopping_alias(name, merge));
        }
    }

    pub fn set_pantry_staple(&mut self, name: &str, in_pantry: bool, once: bool) {
        if let Some(rt) = self.runtime.as_ref() {
            self.refresh_shopping(rt.set_pantry_staple(name, in_pantry, once));
        }
    }

    /// Update only the affected row once the persistent write succeeds.
    pub fn toggle_shopping_item(&mut self, item_id: ShoppingListItemId, checked: bool) {
        let Some(target) = self.shopping_list.iter_mut().find(|i| i.id == item_id) else {
            self.status_banner = Some(self.i18n.t("write-failed-retry"));
            return;
        };
        let previous = target.checked;
        if let Some(rt) = self.runtime.as_ref() {
            let receipt = rt.toggle_shopping_item(item_id, checked);
            if !receipt.applied {
                self.status_banner = Some(self.i18n.t("write-failed-retry"));
                return;
            }
            rt.trigger_haptic("selection");
        }
        target.checked = checked;
        self.status_banner = None;
        self.last_purchase = Some((item_id, previous));
    }

    pub fn undo_shopping_check(&mut self) {
        if let Some((id, previous)) = self.last_purchase {
            if self
                .shopping_list
                .iter()
                .any(|i| i.id == id && i.checked != previous && !i.in_pantry)
            {
                self.toggle_shopping_item(id, previous);
                if self.status_banner.is_some() {
                    return;
                }
            }
            self.last_purchase = None;
        }
    }
}
