// SPDX-License-Identifier: GPL-3.0-or-later
//! What GTK asks of the widget.
#![allow(missing_docs)]

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;

use beonux_preview_core::ask::Look;
use beonux_preview_core::info::Fact;
use beonux_preview_core::link::Link;
use beonux_preview_core::search::Search;
use beonux_preview_core::sight::{Sight, Zoom};
use beonux_preview_core::text::Text;
use beonux_preview_core::view::{Part, Size};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};

use super::letters::Chosen;
use super::paper::Paper;
use super::{News, Shown, drawing};
use crate::book::Book;

type Tell = Box<dyn Fn(News)>;

#[derive(Default, glib::Properties)]
#[properties(wrapper_type = super::Sheet)]
pub struct Sheet {
    #[property(get, set = Self::set_across, nullable, override_interface = gtk::Scrollable)]
    hadjustment: RefCell<Option<gtk::Adjustment>>,
    #[property(get, set = Self::set_down, nullable, override_interface = gtk::Scrollable)]
    vadjustment: RefCell<Option<gtk::Adjustment>>,
    #[property(get = Self::policy, set = Self::set_policy, override_interface = gtk::Scrollable)]
    hscroll_policy: PhantomData<gtk::ScrollablePolicy>,
    #[property(get = Self::policy, set = Self::set_policy, override_interface = gtk::Scrollable)]
    vscroll_policy: PhantomData<gtk::ScrollablePolicy>,
    /// The bars are being moved to what is seen, so they do not ask for a scroll.
    moving: Cell<bool>,
    pub(super) tell: RefCell<Option<Tell>>,
    /// Counts the files, so that nothing of the last one is heard.
    pub(super) visit: Cell<u64>,
    pub(super) book: RefCell<Option<Book>>,
    pub(super) count: Cell<usize>,
    pub(super) sizes: RefCell<Vec<Size>>,
    pub(super) sight: RefCell<Option<Sight>>,
    pub(super) shown: RefCell<Vec<Shown>>,
    pub(super) asked: RefCell<Option<(Look, Vec<Part>)>>,
    /// Parts that are still to come.
    pub(super) waiting: Cell<usize>,
    /// The page whose letters are still to come, and those that are here already.
    pub(super) letters: Cell<Option<usize>>,
    pub(super) text: RefCell<Text>,
    /// The letters of some pages.
    pub(super) texts: RefCell<Vec<(usize, Text)>>,
    /// A page with letters was seen.
    pub(super) lettered: Cell<bool>,
    pub(super) search: RefCell<Option<Search>>,
    pub(super) chosen: Cell<Option<Chosen>>,
    /// A finger rested, and chooses letters until it is lifted.
    pub(super) resting: Cell<bool>,
    /// What the file says about itself.
    pub(super) facts: RefCell<Vec<(Fact, String)>>,
    /// The links of the pages whose letters are here.
    pub(super) links: RefCell<Vec<(usize, Vec<Link>)>>,
    /// The link that was pressed, and its page.
    pub(super) pointed: RefCell<Option<(usize, Link)>>,
    /// A PDF for a printer is being written.
    pub(super) paper: RefCell<Option<Paper>>,
}

#[glib::object_subclass]
impl ObjectSubclass for Sheet {
    const NAME: &'static str = "BeonuxPreviewSheet";
    type Type = super::Sheet;
    type ParentType = gtk::Widget;
    type Interfaces = (gtk::Scrollable,);
}

#[glib::derived_properties]
impl ObjectImpl for Sheet {
    fn constructed(&self) {
        self.parent_constructed();
        self.pinch();
        self.wheel();
        self.pointer();
    }

    fn dispose(&self) {
        self.book.take();
    }
}

impl WidgetImpl for Sheet {
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);
        self.obj().fit_in();
    }

    fn snapshot(&self, snapshot: &gtk::Snapshot) {
        let (shown, scale) = (self.shown.borrow(), self.obj().scale());
        let sight = self.sight.borrow();
        sight
            .iter()
            .for_each(|sight| drawing::draw(snapshot, sight, &shown, scale, |page| self.obj().marks(page)));
    }
}

impl ScrollableImpl for Sheet {}

impl Sheet {
    fn set_across(&self, bar: Option<gtk::Adjustment>) {
        self.listen_to(bar.as_ref());
        self.hadjustment.replace(bar);
    }

    fn set_down(&self, bar: Option<gtk::Adjustment>) {
        self.listen_to(bar.as_ref());
        self.vadjustment.replace(bar);
    }

    /// It says how much room a widget wants. The pages take what they get.
    fn policy(&self) -> gtk::ScrollablePolicy {
        gtk::ScrollablePolicy::Minimum
    }

    fn set_policy(&self, _: gtk::ScrollablePolicy) {}

    fn listen_to(&self, bar: Option<&gtk::Adjustment>) {
        let Some(bar) = bar else { return };
        let sheet = self.obj().downgrade();
        bar.connect_value_changed(move |_| {
            sheet.upgrade().iter().for_each(|sheet| sheet.imp().scrolled());
        });
    }

    /// A person has moved a bar, by wheel, finger or key.
    fn scrolled(&self) {
        if self.moving.get() {
            return;
        }
        let scale = self.obj().scale();
        let far = |bar: &RefCell<Option<gtk::Adjustment>>| bar.borrow().as_ref().map_or(0.0, |bar| bar.value() * scale);
        let (left, top) = (far(&self.hadjustment), far(&self.vadjustment));
        self.obj().change(|sight| sight.scroll(left as u32, top as u64));
    }

    /// Put the bars where the pages are.
    pub(super) fn move_bars(&self, [across, down]: [[f64; 3]; 2]) {
        let scale = self.obj().scale();
        self.moving.set(true);
        for (bar, sides) in [(&self.hadjustment, across), (&self.vadjustment, down)] {
            let [value, whole, seen] = sides.map(|side| side / scale);
            // A copy, as what listens to the bar may ask for it.
            let bar = bar.borrow().clone();
            bar.iter()
                .for_each(|bar| bar.configure(value, 0.0, whole.max(seen), seen * 0.1, seen * 0.9, seen));
        }
        self.moving.set(false);
    }

    /// Two fingers make it larger and smaller, on a screen or a touchpad.
    fn pinch(&self) {
        let pinch = gtk::GestureZoom::new();
        let first = std::rc::Rc::new(Cell::new(0));
        let sheet = self.obj().downgrade();
        let dots = std::rc::Rc::clone(&first);
        pinch.connect_begin(move |_, _| {
            let sight = sheet
                .upgrade()
                .and_then(|sheet| Some(sheet.imp().sight.borrow().as_ref()?.look().dots));
            dots.set(sight.unwrap_or_default());
        });
        let sheet = self.obj().downgrade();
        pinch.connect_scale_changed(move |pinch, grown| {
            let (x, y) = pinch.bounding_box_center().unwrap_or_default();
            let dots = (f64::from(first.get()) * grown) as u32;
            sheet.upgrade().iter().for_each(|sheet| {
                let [x, y] = [x, y].map(|side| (side * sheet.scale()) as u32);
                sheet.change(|sight| sight.zoom(Zoom::Dots(dots), x, y));
            });
        });
        self.obj().add_controller(pinch);
    }

    /// A mouse and a finger choose letters. What they mean is in [`super::letters`].
    fn pointer(&self) {
        let drag = gtk::GestureDrag::new();
        let sheet = self.obj().downgrade();
        drag.connect_drag_begin(move |drag, x, y| {
            let further = drag.current_event_state().contains(gdk::ModifierType::SHIFT_MASK);
            let sheet = sheet.upgrade();
            sheet
                .iter()
                .for_each(|sheet| sheet.press(is_finger(drag), further, (x, y)));
        });
        let sheet = self.obj().downgrade();
        drag.connect_drag_update(move |drag, x, y| {
            let start = drag.start_point().unwrap_or_default();
            let to = (start.0 + x, start.1 + y);
            sheet
                .upgrade()
                .iter()
                .for_each(|sheet| sheet.move_on(is_finger(drag), to));
        });
        let click = gtk::GestureClick::new();
        let sheet = self.obj().downgrade();
        click.connect_released(move |click, times, x, y| {
            let sheet = sheet.upgrade();
            sheet
                .iter()
                .for_each(|sheet| sheet.release(is_finger(click), times, (x, y)));
        });
        let rest = gtk::GestureLongPress::builder().touch_only(true).build();
        let sheet = self.obj().downgrade();
        let moving = drag.clone();
        rest.connect_pressed(move |_, x, y| {
            // From here on the finger belongs to the letters, and the page does not scroll.
            moving.set_state(gtk::EventSequenceState::Claimed);
            sheet.upgrade().iter().for_each(|sheet| sheet.rest((x, y)));
        });
        self.obj().add_controller(click);
        self.obj().add_controller(drag);
        self.obj().add_controller(rest);
    }

    /// The wheel with Ctrl makes it larger and smaller, around the pointer.
    fn wheel(&self) {
        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
        let sheet = self.obj().downgrade();
        let at = std::rc::Rc::new(Cell::new(None));
        let pointer = gtk::EventControllerMotion::new();
        let place = std::rc::Rc::clone(&at);
        let over = sheet.clone();
        pointer.connect_motion(move |_, x, y| {
            place.set(Some((x, y)));
            over.upgrade().iter().for_each(|sheet| sheet.hover((x, y)));
        });
        wheel.connect_scroll(move |wheel, _, turned| {
            let held = wheel.current_event_state().contains(gdk::ModifierType::CONTROL_MASK);
            let sheet = sheet.upgrade();
            sheet.map_or(glib::Propagation::Proceed, |sheet| {
                sheet.turn_wheel(held, turned, at.get())
            })
        });
        self.obj().add_controller(pointer);
        self.obj().add_controller(wheel);
    }
}

/// Whether a finger made this, and not a mouse.
fn is_finger(gesture: &impl IsA<gtk::EventController>) -> bool {
    let device = gesture.current_event_device();
    device.is_some_and(|device| device.source() == gdk::InputSource::Touchscreen)
}

/// Where each bar is, how long the whole is, and how much of it is seen.
pub(super) fn bars(sight: &Sight) -> [[f64; 3]; 2] {
    let (column, frame) = (sight.column(), sight.frame());
    [
        [frame.left.into(), column.width().into(), frame.width.into()],
        [frame.top as f64, column.height() as f64, frame.height.into()],
    ]
}
