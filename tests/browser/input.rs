//! Native WebDriver keyboard, mouse and touchscreen actions.
use crate::Page;
use serde_json::{Value, json};
use std::time::Duration;
use thirtyfour::{
    action_chain::ActionChain,
    common::{
        action::{ActionSource, PointerAction, PointerActionType},
        command::{Actions, Command},
        keys::TypingData,
    },
    prelude::*,
};

impl Page {
    pub fn back(&self) {
        self.rt.block_on(self.driver.back()).unwrap();
    }

    pub fn forward(&self) {
        self.rt.block_on(self.driver.forward()).unwrap();
    }

    pub fn reload(&self) {
        self.rt.block_on(self.driver.refresh()).unwrap();
    }

    pub fn size(&self) -> (u32, u32) {
        serde_json::from_value(self.js("[innerWidth,innerHeight]")).unwrap()
    }

    pub fn actions(&self) -> ActionChain {
        self.driver
            .action_chain_with_delay(None, Some(Duration::ZERO))
    }

    #[track_caller]
    pub fn perform(&self, chain: ActionChain) {
        self.rt.block_on(chain.perform()).unwrap();
    }

    #[track_caller]
    pub fn key(&self, key: impl Into<TypingData>) {
        self.perform(self.actions().send_keys(key));
    }

    pub fn shift_enter(&self) {
        self.perform(
            self.actions()
                .key_down(Key::Shift)
                .send_keys(Key::Enter)
                .key_up(Key::Shift),
        );
    }

    pub fn hover(&self, point: &Value) {
        let (x, y) = coords(point);
        self.perform(self.actions().move_to(x, y));
    }

    pub fn click(&self, point: &Value) {
        let (x, y) = coords(point);
        self.perform(self.actions().move_to(x, y).click());
    }

    #[track_caller]
    pub fn input(&self, actions: Value) {
        self.rt
            .block_on(
                self.driver
                    .cmd(Command::PerformActions(Actions::from(actions))),
            )
            .unwrap();
    }

    #[track_caller]
    pub fn tap(&self, point: &Value) {
        let (x, y) = coords(point);
        let mut finger = ActionSource::<PointerAction>::new(
            "finger",
            PointerActionType::Touch,
            Some(Duration::ZERO),
        );
        finger.move_to(x, y);
        finger.click();
        self.input(json!([finger]));
    }
}

fn coords(point: &Value) -> (i64, i64) {
    let [x, y]: [f64; 2] = serde_json::from_value(point.clone()).unwrap();
    (x.round() as i64, y.round() as i64)
}
