//! Resolve controls again after each interaction. Find, the pin list and
//! the details panel all replace DOM elements as the selection changes.
use crate::driver::Page;
use serde_json::{Value, json};
use thirtyfour::{common::keys::TypingData, prelude::*};

pub struct Controls<'a> {
    page: &'a Page,
    nodes: String,
}

impl Page {
    #[track_caller]
    pub fn check_call(&self, function: &str, arg: Value) {
        assert_eq!(self.call(function, arg), true, "{function}");
    }

    #[track_caller]
    pub fn check(&self, expression: &str) {
        assert_eq!(
            self.js(&format!("Promise.resolve({expression}).then(Boolean)")),
            true,
            "{expression}"
        );
    }

    #[track_caller]
    pub fn run(&self, script: &str) {
        self.js(&format!("(() => {{ {script} }})()"));
    }

    pub fn el(&self, css: &str) -> Controls<'_> {
        Controls {
            page: self,
            nodes: format!("[...document.querySelectorAll({})]", json!(css)),
        }
    }

    pub fn button(&self, name: &str) -> Controls<'_> {
        self.el("button").named(name)
    }

    pub fn search(&self) -> Controls<'_> {
        self.el("input[type=search]").displayed()
    }
}

impl<'a> Controls<'a> {
    fn then(&self, suffix: &str) -> Self {
        Self {
            page: self.page,
            nodes: format!("{}{suffix}", self.nodes),
        }
    }

    pub fn el(&self, css: &str) -> Self {
        self.then(&format!(
            ".flatMap(e => [...e.querySelectorAll({})])",
            json!(css)
        ))
    }

    pub fn named(&self, name: &str) -> Self {
        // Result rows put a kind or a count in a small element after the label.
        self.displayed().then(&format!(
            ".filter(e => (e.ariaLabel || e.querySelector(':scope > span')?.textContent ||
                e.textContent).trim() === {})",
            json!(name)
        ))
    }

    pub fn containing(&self, text: &str) -> Self {
        self.then(&format!(
            ".filter(e => e.textContent.includes({}))",
            json!(text)
        ))
    }

    pub fn displayed(&self) -> Self {
        self.then(".filter(e => e.checkVisibility({visibilityProperty:true}))")
    }

    pub fn at(&self, index: i32) -> Self {
        self.then(&format!(".slice({index}).slice(0,1)"))
    }

    pub fn list(&self) -> &str {
        &self.nodes
    }

    pub fn one(&self) -> String {
        format!("{}[0]", self.nodes)
    }

    #[track_caller]
    fn element(&self) -> WebElement {
        self.count(1);
        WebElement::from_json(self.page.js(&self.one()), self.page.driver.handle().clone()).unwrap()
    }

    #[track_caller]
    pub fn count(&self, n: usize) {
        self.page.expect(&format!("{}.length", self.nodes), n);
    }

    #[track_caller]
    pub fn visible(&self) {
        self.displayed().count(1);
    }

    #[track_caller]
    pub fn hidden(&self) {
        self.displayed().count(0);
    }

    #[track_caller]
    pub fn in_view(&self, ratio: f64) {
        self.visible();
        self.page.wait(&format!(
            r#"new Promise(resolve => {{
            const observer = new IntersectionObserver(([entry]) => {{
                observer.disconnect();
                resolve(entry.isIntersecting && entry.intersectionRatio >= {ratio});
            }});
            observer.observe({});
        }})"#,
            self.one()
        ));
    }

    #[track_caller]
    pub fn focused(&self) {
        self.page
            .wait(&format!("document.activeElement === {}", self.one()));
    }

    #[track_caller]
    pub fn checked(&self, yes: bool) {
        self.page.expect(&format!("{}?.checked", self.one()), yes);
    }

    #[track_caller]
    pub fn enabled(&self, yes: bool) {
        self.page
            .expect(&format!("{}?.matches(':enabled')", self.one()), yes);
    }

    #[track_caller]
    pub fn attr(&self, key: &str, value: &str) {
        self.page.expect(
            &format!("{}?.getAttribute({})", self.one(), json!(key)),
            value,
        );
    }

    #[track_caller]
    pub fn css(&self, key: &str, value: &str) {
        self.count(1);
        self.page.expect(
            &format!(
                "getComputedStyle({}).getPropertyValue({})",
                self.one(),
                json!(key)
            ),
            value,
        );
    }

    #[track_caller]
    pub fn value(&self, expected: &str) {
        self.page
            .expect(&format!("{}?.value", self.one()), expected);
    }

    #[track_caller]
    pub fn texts(&self, expected: &[&str]) {
        self.page.expect(
            &format!(
                r"{}.map(e => e.textContent.trim().replace(/\s+/g, ' '))",
                self.nodes
            ),
            json!(expected),
        );
    }

    #[track_caller]
    pub fn text(&self, expected: &str) {
        self.texts(&[expected]);
    }

    #[track_caller]
    pub fn contains(&self, expected: &str) {
        self.page.wait(&format!(
            r"{}?.textContent.replace(/\s+/g, ' ').includes({})",
            self.one(),
            json!(expected)
        ));
    }

    #[track_caller]
    pub fn content(&self) -> String {
        self.count(1);
        self.page
            .js(&format!(
                r"{}.textContent.trim().replace(/\s+/g, ' ')",
                self.one()
            ))
            .as_str()
            .unwrap()
            .to_owned()
    }

    pub fn rect(&self) -> Value {
        self.page
            .js(&format!("{}.getBoundingClientRect().toJSON()", self.one()))
    }

    #[track_caller]
    pub fn click(&self) {
        self.page.rt.block_on(self.element().click()).unwrap();
    }

    #[track_caller]
    pub fn shift_click(&self) {
        let el = self.element();
        self.page.rt.block_on(el.scroll_into_view()).unwrap();
        self.page.perform(
            self.page
                .actions()
                .key_down(Key::Shift)
                .click_element(&el)
                .key_up(Key::Shift),
        );
    }

    #[track_caller]
    pub fn tap(&self) {
        self.visible();
        let point = self.page.js(&format!(
            "(e => {{
            e.scrollIntoView({{block:'nearest', inline:'nearest', behavior:'instant'}});
            // The centre of a wrapped link's bounding box can be empty space.
            const r = [...e.getClientRects()].sort((a,b) => b.width - a.width)[0];
            return [r.x + r.width/2, r.y + r.height/2]
        }})({})",
            self.one()
        ));
        self.page.tap(&point);
    }

    #[track_caller]
    pub fn focus(&self) {
        self.page.rt.block_on(self.element().focus()).unwrap();
    }

    pub fn hover(&self) {
        self.page
            .perform(self.page.actions().move_to_element_center(&self.element()));
    }

    pub fn scroll(&self) {
        self.page
            .rt
            .block_on(self.element().scroll_into_view())
            .unwrap();
    }

    #[track_caller]
    pub fn press(&self, key: impl Into<TypingData>) {
        self.focus();
        self.page.key(key);
    }

    #[track_caller]
    pub fn shift_enter(&self) {
        self.focus();
        self.page.shift_enter();
    }

    #[track_caller]
    pub fn fill(&self, text: &str) {
        let el = self.element();
        self.page.rt.block_on(el.clear()).unwrap();
        self.page.rt.block_on(el.send_keys(text)).unwrap();
    }

    #[track_caller]
    pub fn select(&self, value: &str) {
        // An option with no explicit value takes its value from the text.
        self.el("option")
            .then(&format!(".filter(e => e.value === {})", json!(value)))
            .click();
    }

    #[track_caller]
    pub fn check(&self, yes: bool) {
        if self.page.js(&format!("{}.checked", self.one())) != yes {
            self.click();
        }
        self.checked(yes);
    }
}
