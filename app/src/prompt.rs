use crate::ui::{AppWindow, Prompt};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::VecDeque;

pub const INFO: &str = "ℹ";
pub const QUESTION: &str = "?";

type Then = Box<dyn FnOnce(&AppWindow, usize)>;

pub struct Ask {
    pub icon: &'static str,
    pub title: String,
    pub text: String,
    pub buttons: Vec<String>,
    pub then: Then,
}

thread_local! {
    static QUEUE: RefCell<VecDeque<Ask>> = const { RefCell::new(VecDeque::new()) };
    static CURRENT: RefCell<Option<Then>> = const { RefCell::new(None) };
}

pub fn setup(window: &AppWindow) {
    let weak = window.as_weak();
    window.global::<Prompt>().on_answered(move |i| {
        if let Some(w) = weak.upgrade() {
            answered(&w, i.max(0) as usize);
        }
    });
}

pub fn ask(
    window: &AppWindow,
    icon: &'static str,
    title: String,
    text: String,
    buttons: Vec<String>,
    then: impl FnOnce(&AppWindow, usize) + 'static,
) {
    QUEUE.with(|q| q.borrow_mut().push_back(Ask { icon, title, text, buttons, then: Box::new(then) }));
    if !window.global::<Prompt>().get_open() {
        next(window);
    }
}

fn next(window: &AppWindow) {
    let p = window.global::<Prompt>();
    let Some(ask) = QUEUE.with(|q| q.borrow_mut().pop_front()) else {
        p.set_open(false);
        return;
    };
    let mut buttons = ask.buttons.into_iter();
    p.set_icon(ask.icon.into());
    p.set_title(ask.title.into());
    p.set_text(ask.text.into());
    p.set_main_button(buttons.next().unwrap_or_else(|| "OK".into()).into());
    let others: Vec<SharedString> = buttons.map(SharedString::from).collect();
    p.set_other_buttons(ModelRc::new(VecModel::from(others)));
    CURRENT.with(|c| *c.borrow_mut() = Some(ask.then));
    p.set_open(true);
}

pub fn answered(window: &AppWindow, index: usize) {
    window.global::<Prompt>().set_open(false);
    if let Some(then) = CURRENT.with(|c| c.borrow_mut().take()) {
        then(window, index);
    }
    if !window.global::<Prompt>().get_open() {
        next(window);
    }
}

#[cfg(test)]
pub fn clear() {
    QUEUE.with(|q| q.borrow_mut().clear());
    CURRENT.with(|c| *c.borrow_mut() = None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn queue_answers_in_order() {
        let w = crate::shots::app_window("de", "dark");
        clear();
        let got = Rc::new(Cell::new(0));
        let g = got.clone();
        ask(&w, INFO, "A".into(), "a".into(), vec!["x".into(), "y".into()], move |_, i| g.set(g.get() * 10 + i + 1));
        let g = got.clone();
        ask(&w, QUESTION, "B".into(), "b".into(), vec!["z".into()], move |_, i| g.set(g.get() * 10 + i + 1));
        let p = w.global::<Prompt>();
        assert!(p.get_open() && p.get_title() == "A" && p.get_main_button() == "x");
        p.invoke_answered(1);
        assert!(p.get_open() && p.get_title() == "B");
        p.invoke_answered(0);
        assert!(!p.get_open());
        assert_eq!(got.get(), 21);
        w.hide().ok();
    }
}
