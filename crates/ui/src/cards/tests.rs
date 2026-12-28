//! Unit and headless `UiTestHarness` interaction tests for `mise_ui::cards`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ironside_core::component::{
    BuildContext, Component, Event, Key, Modifiers, ScrollDelta, WheelEvent, WidgetNode,
};
use ironside_core::geometry::{Point, Size};
use ironside_core::semantic::{SemanticKey, VectorPrimitive};
use ironside_core::style::Color;
use ironside_core::types::WidgetId;
use ironside_reactivity::Signal;
use ironside_widget::UiTestHarness;

use super::{
    CatalogItemCard, DateStepperWidget, ExtractedField, ExtractedLineItem, FilterPillBar,
    GenerationRevealCard, HabitHeatmapWidget, LedgerRow, MicroWidgetCard, QuantityStepper,
    QuickLedgerWidget, RevealPhase, RolodexCardDeck, RolodexEntry, ScanExtractCard, ScanMode,
    StickyNoteWidget, TimelineBlock, TimelineStripWidget, TrackerBarWidget, build_aurora_vector,
    build_dissolve_vector, build_ring_vector, rolodex_key_next, rolodex_step,
};

struct NodeHost(RefCell<Option<WidgetNode>>);

impl NodeHost {
    fn new(node: WidgetNode) -> Self {
        Self(RefCell::new(Some(node)))
    }
}

impl Component for NodeHost {
    fn build(&self, _ctx: &mut BuildContext) -> WidgetNode {
        self.0.borrow_mut().take().unwrap_or_else(WidgetNode::empty)
    }
}

fn find_widget_by_semantic_key(harness: &UiTestHarness, key: &str) -> WidgetId {
    let tree = harness.runtime().widget_tree().expect("widget tree");
    let mut stack = vec![tree.root_id()];
    while let Some(id) = stack.pop() {
        if let Some(widget) = tree.get(id) {
            let matched = widget.semantics().is_some_and(|s| s.key.as_str() == key)
                || widget.semantic_key().is_some_and(|k| k.as_str() == key);
            if matched {
                return id;
            }
            stack.extend_from_slice(widget.children());
        }
    }
    panic!("semantic key not found: {key}");
}

fn click_key(harness: &mut UiTestHarness, key: &str) {
    let id = find_widget_by_semantic_key(harness, key);
    let geom = harness.layout().geometry(id).expect("layout geometry");
    let center = Point::new(
        geom.rect.x + geom.rect.width * 0.5,
        geom.rect.y + geom.rect.height * 0.5,
    );
    harness.click_at(center).expect("click_at");
}

#[test]
fn scan_extract_switches_modes_and_confirms() {
    let mode = Signal::new(ScanMode::Scanning);
    let confirmed = Rc::new(Cell::new(false));
    let confirmed_cb = Rc::clone(&confirmed);
    let key = SemanticKey::new("scan/receipt").unwrap();

    let card = ScanExtractCard::new("Nordlit Coffee", mode)
        .subtitle("214 Harbor St")
        .badge("OCR 99%")
        .field(ExtractedField::new("日期", "2026-12-25").highlighted())
        .item(ExtractedLineItem::new("拿铁", "¥28.00").meta("中杯 · 热"))
        .total("实付", "¥28.00")
        .scan_progress(0.62)
        .on_confirm(move || confirmed_cb.set(true))
        .semantic_key(key.clone());

    let mut h = UiTestHarness::mount(card, Size::new(360.0, 520.0));
    let texts = h.rendered_texts();
    assert!(texts.iter().any(|t| t.contains("62%")));
    assert!(texts.iter().any(|t| t.contains("Nordlit Coffee")));
    assert!(!texts.iter().any(|t| t == "确认保存"));

    click_key(&mut h, "scan/receipt/toggle");
    assert_eq!(mode.get(), ScanMode::Extracted);
    let extracted = h.rendered_texts();
    assert!(extracted.iter().any(|t| t == "拿铁"));
    assert!(extracted.iter().any(|t| t == "¥28.00"));
    assert!(extracted.iter().any(|t| t == "确认保存"));

    click_key(&mut h, "scan/receipt/confirm");
    assert!(confirmed.get());

    click_key(&mut h, "scan/receipt/retake");
    assert_eq!(mode.get(), ScanMode::Scanning);
}

#[test]
fn generation_reveal_renders_all_three_phases_and_dissolve_diverges() {
    let processing = GenerationRevealCard::new(RevealPhase::Processing {
        progress: 0.45,
        label: "正在生成食谱封面".into(),
    })
    .size(220.0, 280.0)
    .semantic_key(SemanticKey::new("gen/card").unwrap());

    let h = UiTestHarness::mount(
        NodeHost::new(processing.into_node()),
        Size::new(300.0, 340.0),
    );
    let texts = h.rendered_texts();
    assert!(texts.iter().any(|t| t == "45%"));
    assert!(texts.iter().any(|t| t == "正在生成食谱封面"));
    assert!(
        h.semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("gen/card").unwrap())
            .unwrap()
            .state
            .busy
    );

    let revealed = GenerationRevealCard::new(RevealPhase::Revealed)
        .content(WidgetNode::text("最终成片"))
        .selected(true)
        .semantic_key(SemanticKey::new("gen/done").unwrap());
    let h_done = UiTestHarness::mount(NodeHost::new(revealed.into_node()), Size::new(300.0, 340.0));
    assert!(h_done.rendered_texts().iter().any(|t| t == "最终成片"));
    assert!(
        h_done
            .semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("gen/done").unwrap())
            .unwrap()
            .state
            .selected
    );

    let aurora = build_aurora_vector(220.0, 280.0, 0.25, 7);
    assert!(!aurora.primitives.is_empty());
    let ring = build_ring_vector(56.0, 0.5, Color::white());
    assert_eq!(ring.primitives.len(), 2);

    let early = build_dissolve_vector(200.0, 200.0, 0.0, 99, 40, Color::white());
    let late = build_dissolve_vector(200.0, 200.0, 0.85, 99, 40, Color::white());
    assert_eq!(early.primitives.len(), 40);
    assert_eq!(late.primitives.len(), 40);
    assert_ne!(early.primitives[0], late.primitives[0]);
    if let (VectorPrimitive::Circle { r: r0, .. }, VectorPrimitive::Circle { r: r1, .. }) =
        (&early.primitives[0], &late.primitives[0])
    {
        assert!(r1 < r0);
    }
}

#[test]
fn rolodex_deck_expands_active_and_navigates_with_keys_wheel_and_click() {
    assert_eq!(rolodex_step(0, 3, -1), 0);
    assert_eq!(rolodex_step(2, 3, 1), 2);
    assert_eq!(rolodex_key_next(1, 3, &Key::ArrowDown), Some(2));
    assert_eq!(rolodex_key_next(1, 3, &Key::ArrowUp), Some(0));

    let active = Signal::new(0usize);
    let entries = vec![
        RolodexEntry::new("e1", "备", "备菜清单", "3 项").detail("番茄", "2 个"),
        RolodexEntry::new("e2", "火", "灶台火候", "中火").detail("炖煮", "15 分钟"),
        RolodexEntry::new("e3", "盘", "装盘点缀", "最后一步").detail("罗勒", "少量"),
    ];
    let deck = RolodexCardDeck::new(entries, active)
        .width(320.0)
        .semantic_key(SemanticKey::new("rolodex").unwrap());

    let mut h = UiTestHarness::mount(deck, Size::new(360.0, 480.0));
    let initial = h.rendered_texts();
    assert!(initial.iter().any(|t| t == "番茄"));
    assert!(!initial.iter().any(|t| t == "炖煮"));

    h.press_key(Key::Tab, Modifiers::default()).unwrap();
    h.press_key(Key::ArrowDown, Modifiers::default()).unwrap();
    assert_eq!(active.get(), 1);
    assert!(h.rendered_texts().iter().any(|t| t == "炖煮"));

    // Wheel down advances to index 2.
    let deck_id = find_widget_by_semantic_key(&h, "rolodex");
    h.runtime()
        .dispatch_event(Event::Wheel(WheelEvent {
            widget_id: deck_id,
            delta: ScrollDelta::Lines(0.0, 1.0),
            position: (120.0, 120.0),
            modifiers: Modifiers::default(),
        }))
        .unwrap();
    h.update();
    assert_eq!(active.get(), 2);
    assert!(h.rendered_texts().iter().any(|t| t == "罗勒"));

    // Clicking collapsed card 0 jumps back to index 0.
    click_key(&mut h, "rolodex/0");
    assert_eq!(active.get(), 0);
}

#[test]
fn micro_widgets_share_frame_and_handle_interactions() {
    let base = MicroWidgetCard::new("概览", WidgetNode::text("内容"))
        .badge("实时")
        .semantic_key(SemanticKey::new("micro/base").unwrap());
    let hb = UiTestHarness::mount(NodeHost::new(base.into_node()), Size::new(220.0, 140.0));
    assert!(hb.rendered_texts().iter().any(|t| t == "实时"));

    let water = Signal::new(3u32);
    let mut hw = UiTestHarness::mount(
        TrackerBarWidget::new("饮水打卡", water, 4)
            .unit("杯")
            .semantic_key(SemanticKey::new("micro/water").unwrap()),
        Size::new(220.0, 160.0),
    );
    assert!(hw.rendered_texts().iter().any(|t| t == "3/4 杯"));
    click_key(&mut hw, "micro/water/inc");
    assert_eq!(water.get(), 4);
    click_key(&mut hw, "micro/water/inc");
    assert_eq!(water.get(), 4); // clamped at goal

    let day = Signal::new(15u32);
    let mut hd = UiTestHarness::mount(
        DateStepperWidget::new("日期", day, 31)
            .month_label("12月")
            .semantic_key(SemanticKey::new("micro/date").unwrap()),
        Size::new(220.0, 160.0),
    );
    click_key(&mut hd, "micro/date/next");
    assert_eq!(day.get(), 16);
    click_key(&mut hd, "micro/date/prev");
    assert_eq!(day.get(), 15);

    let ledger_hits = Rc::new(Cell::new(0u32));
    let lh = Rc::clone(&ledger_hits);
    let mut hl = UiTestHarness::mount(
        QuickLedgerWidget::new("小账本", "¥1,280.00")
            .rows(vec![LedgerRow::new("午餐", "-¥36.00", false)])
            .action("记一笔", move || lh.set(lh.get() + 1))
            .semantic_key(SemanticKey::new("micro/ledger").unwrap()),
        Size::new(240.0, 200.0),
    );
    assert!(hl.rendered_texts().iter().any(|t| t == "¥1,280.00"));
    click_key(&mut hl, "micro/ledger/action");
    assert_eq!(ledger_hits.get(), 1);

    let heatmap = HabitHeatmapWidget::new("习惯热力", vec![0, 1, 2, 3, 4, 2, 1]).streak("7 天");
    assert_eq!(heatmap.cell_count(), 7);
    let hh = UiTestHarness::mount(heatmap, Size::new(240.0, 160.0));
    assert!(hh.rendered_texts().iter().any(|t| t == "7 天"));

    let timeline =
        TimelineStripWidget::new("今日安排", vec![TimelineBlock::new(0.1, 0.4, "晨会")], 0.55);
    let vg =
        timeline.build_strip_vector(220.0, Color::black(), Color::white(), Color::rgb(255, 0, 0));
    assert_eq!(vg.primitives.len(), 3); // track + 1 block + now marker
    let ht = UiTestHarness::mount(timeline, Size::new(260.0, 160.0));
    assert!(ht.rendered_texts().iter().any(|t| t == "09:00"));

    let hn = UiTestHarness::mount(
        StickyNoteWidget::new("备忘", "买海盐和柠檬", "10:15"),
        Size::new(220.0, 160.0),
    );
    let nt = hn.rendered_texts();
    assert!(nt.iter().any(|t| t == "买海盐和柠檬"));
    assert!(nt.iter().any(|t| t == "10:15"));
}

#[test]
fn catalog_item_stepper_and_filter_pills_behave_properly() {
    let qty = Signal::new(0u32);
    let added = Rc::new(Cell::new(0u32));
    let changed = Rc::new(Cell::new(0u32));
    let added_cb = Rc::clone(&added);
    let changed_cb = Rc::clone(&changed);

    let mut h = UiTestHarness::mount(
        CatalogItemCard::new("冷萃咖啡", "250ml · 无糖", "¥22", qty)
            .icon_tag("☕")
            .badge("热卖")
            .on_add(move |v| added_cb.set(v))
            .on_change(move |v| changed_cb.set(v))
            .semantic_key(SemanticKey::new("catalog/item").unwrap()),
        Size::new(220.0, 260.0),
    );
    assert!(!h.rendered_texts().iter().any(|t| t == "−"));

    click_key(&mut h, "catalog/item/qty/inc");
    assert_eq!(qty.get(), 1);
    assert_eq!(added.get(), 1);
    assert_eq!(changed.get(), 1);
    assert!(h.rendered_texts().iter().any(|t| t == "−"));

    click_key(&mut h, "catalog/item/qty/inc");
    assert_eq!(qty.get(), 2);
    assert_eq!(added.get(), 2);

    click_key(&mut h, "catalog/item/qty/dec");
    assert_eq!(qty.get(), 1);
    assert_eq!(changed.get(), 1);
    assert_eq!(added.get(), 2); // decrement must not trigger on_add

    let standalone = Signal::new(0u32);
    let hs = UiTestHarness::mount(
        QuantityStepper::new(standalone).semantic_key(SemanticKey::new("qty/solo").unwrap()),
        Size::new(160.0, 60.0),
    );
    assert!(
        hs.semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("qty/solo").unwrap())
            .is_some()
    );

    let selected = Signal::new(0usize);
    let mut hp = UiTestHarness::mount(
        FilterPillBar::new(vec!["全部".into(), "饮品".into(), "烘焙".into()], selected)
            .semantic_key(SemanticKey::new("filter/bar").unwrap()),
        Size::new(320.0, 60.0),
    );
    click_key(&mut hp, "filter/bar/1");
    assert_eq!(selected.get(), 1);
    hp.press_key(Key::ArrowRight, Modifiers::default()).unwrap();
    assert_eq!(selected.get(), 2);
}

fn has_cjk(s: &str) -> bool {
    s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
}

#[test]
fn card_widgets_isolate_en_and_zh_contexts() {
    use mise_i18n::{AppLocale, I18nContext};

    let en = I18nContext::new(AppLocale::EnUs);
    let zh = I18nContext::new(AppLocale::ZhCn);

    let d_en = UiTestHarness::mount(
        DateStepperWidget::new("Date", Signal::new(1), 31).locale(&en),
        Size::new(220.0, 160.0),
    );
    let d_zh = UiTestHarness::mount(
        DateStepperWidget::new("日期", Signal::new(1), 31).locale(&zh),
        Size::new(220.0, 160.0),
    );
    assert!(d_en.rendered_texts().iter().any(|t| t == "December · Mon"));
    assert!(d_en.rendered_texts().iter().all(|t| !has_cjk(t)));
    assert!(d_zh.rendered_texts().iter().any(|t| t == "12月 · 周一"));
    assert!(d_zh.rendered_texts().iter().any(|t| t == "日"));

    let hm_en = UiTestHarness::mount(
        HabitHeatmapWidget::new("Habits", vec![0, 1, 2, 3, 4, 2, 1]).locale(&en),
        Size::new(240.0, 160.0),
    );
    assert!(hm_en.rendered_texts().iter().any(|t| t == "Mo"));
    assert!(hm_en.rendered_texts().iter().all(|t| !has_cjk(t)));

    let lg_en = UiTestHarness::mount(
        QuickLedgerWidget::new("Ledger", "$12.00").locale(&en),
        Size::new(240.0, 160.0),
    );
    let lg_zh = UiTestHarness::mount(
        QuickLedgerWidget::new("账本", "¥12.00").locale(&zh),
        Size::new(240.0, 160.0),
    );
    assert!(lg_en.rendered_texts().iter().any(|t| t == "Add entry"));
    assert!(lg_en.rendered_texts().iter().all(|t| !has_cjk(t)));
    assert!(lg_zh.rendered_texts().iter().any(|t| t == "记一笔"));

    let bar_en = UiTestHarness::mount(
        FilterPillBar::new(vec!["All".into(), "Tea".into()], Signal::new(0))
            .locale(&en)
            .semantic_key(SemanticKey::new("bar/en").unwrap()),
        Size::new(240.0, 60.0),
    );
    assert_eq!(
        bar_en
            .semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("bar/en").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Filter bar")
    );

    let qty_en = UiTestHarness::mount(
        QuantityStepper::new(Signal::new(1))
            .locale(&en)
            .semantic_key(SemanticKey::new("qty/en").unwrap()),
        Size::new(180.0, 60.0),
    );
    let qs = qty_en.semantic_tree().unwrap();
    assert_eq!(
        qs.get_by_key(&SemanticKey::new("qty/en").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Quantity")
    );
    assert_eq!(
        qs.get_by_key(&SemanticKey::new("qty/en/inc").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Increase quantity")
    );
    assert_eq!(
        qs.get_by_key(&SemanticKey::new("qty/en/dec").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Decrease quantity")
    );

    let scan_en_s = UiTestHarness::mount(
        ScanExtractCard::new("Receipt", Signal::new(ScanMode::Scanning))
            .locale(&en)
            .scan_progress(0.5)
            .semantic_key(SemanticKey::new("scan/en").unwrap()),
        Size::new(360.0, 420.0),
    );
    let scan_s_texts = scan_en_s.rendered_texts();
    assert!(scan_s_texts.iter().any(|t| t == "Reading fields…"));
    assert!(
        scan_s_texts
            .iter()
            .any(|t| t == "Tap preview for structured fields")
    );
    assert!(scan_s_texts.iter().all(|t| !has_cjk(t)));
    assert_eq!(
        scan_en_s
            .semantic_tree()
            .unwrap()
            .get_by_key(&SemanticKey::new("scan/en/toggle").unwrap())
            .unwrap()
            .label
            .as_deref(),
        Some("Switch to result (50%)")
    );

    let scan_en_e = UiTestHarness::mount(
        ScanExtractCard::new("Receipt", Signal::new(ScanMode::Extracted))
            .locale(&en)
            .item(ExtractedLineItem::new("Latte", "$4.50"))
            .semantic_key(SemanticKey::new("scan/en2").unwrap()),
        Size::new(360.0, 420.0),
    );
    let scan_e_texts = scan_en_e.rendered_texts();
    assert!(scan_e_texts.iter().any(|t| t == "Retake"));
    assert!(scan_e_texts.iter().any(|t| t == "Confirm"));
    assert!(scan_e_texts.iter().all(|t| !has_cjk(t)));
}
