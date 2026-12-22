//! Search results: the events and tasks whose title, location or notes contain the words typed
//! in the search bar. Coming entries first, then tasks without a date, then past ones.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use chrono::{Duration, NaiveDateTime, NaiveTime};
use gtk::prelude::*;
use opencal::{Kind, Store};

use super::{App, today, widgets};

#[derive(Clone, Debug)]
pub struct Found {
    pub uid: String,
    pub kind: Kind,
    pub calendar: String,
    pub summary: String,
    pub location: String,
    /// The start (for a repeating event: of the next occurrence) or the due time.
    pub when: Option<NaiveDateTime>,
    pub all_day: bool,
    pub recurring: bool,
    pub completed: bool,
}

/// The entries containing every word of `text` (case is ignored).
pub fn find(store: &Store, hidden: &HashSet<String>, text: &str) -> Vec<Found> {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let now = today().and_time(NaiveTime::MIN);
    let mut found: Vec<Found> = store
        .live_items()
        .filter_map(|item| {
            let calendar = store.calendar_of(item)?.uid.clone();
            if hidden.contains(&calendar) {
                return None;
            }
            let hay =
                format!("{}\n{}\n{}", item.summary, item.location, item.description).to_lowercase();
            if !words.iter().all(|w| hay.contains(w)) {
                return None;
            }
            let when = match item.kind {
                Kind::Task => item.due.map(|d| d.naive()),
                Kind::Event => {
                    let next = item.rrule.as_ref().and_then(|_| {
                        let from = now - Duration::seconds(1);
                        opencal::recur::expand(item, from, now + Duration::days(366 * 5), 1)?
                            .into_iter()
                            .next()
                    });
                    next.or(item.start.map(|s| s.naive()))
                }
            };
            Some(Found {
                uid: item.uid.clone(),
                kind: item.kind,
                calendar,
                summary: item.summary.clone(),
                location: item.location.clone(),
                when,
                all_day: item.is_all_day(),
                recurring: item.rrule.is_some(),
                completed: item.is_completed(),
            })
        })
        .collect();
    found.sort_by_key(|f| {
        let (group, order) = match f.when {
            Some(w) if w >= now => (0, (w - now).num_seconds()),
            None => (1, 0),
            Some(w) => (2, (now - w).num_seconds()),
        };
        (group, order, f.summary.to_lowercase())
    });
    found
}

pub struct SearchView {
    pub widget: gtk::ScrolledWindow,
    heading: gtk::Label,
    list: gtk::ListBox,
    rows: Rc<RefCell<Vec<Found>>>,
}

impl SearchView {
    pub fn new(app: &Rc<App>) -> Self {
        let list = gtk::ListBox::new();
        list.add_css_class("panel");
        list.set_selection_mode(gtk::SelectionMode::None);
        let rows: Rc<RefCell<Vec<Found>>> = Rc::default();
        let (r, a) = (rows.clone(), app.weak());
        list.connect_row_activated(move |_, row| {
            let entry = r.borrow().get(row.index() as usize).cloned();
            if let (Some(f), Some(app)) = (entry, a.upgrade()) {
                if let Some(when) = f.when {
                    app.go_to(when.date());
                }
                app.open_item(&f.uid, f.when);
            }
        });
        let menu_click = gtk::GestureClick::builder().button(3).build();
        let (r, a, l) = (rows.clone(), app.weak(), list.clone());
        menu_click.connect_pressed(move |_, _, x, y| {
            let Some(row) = l.row_at_y(y as i32) else {
                return;
            };
            let entry = r.borrow().get(row.index() as usize).cloned();
            if let (Some(f), Some(app)) = (entry, a.upgrade()) {
                super::popup_menu(&l, &app.item_menu(&f.uid, f.when), x, y);
            }
        });
        list.add_controller(menu_click);
        let heading = widgets::label("");
        heading.add_css_class("section-title");
        let page = gtk::Box::new(gtk::Orientation::Vertical, 8);
        page.add_css_class("page");
        page.append(&heading);
        page.append(&list);
        let widget = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&page)
            .vexpand(true)
            .build();
        SearchView {
            widget,
            heading,
            list,
            rows,
        }
    }

    /// Show the entries matching `text`; returns their UIDs.
    pub fn refresh(&self, app: &App, text: &str) -> Vec<String> {
        while let Some(c) = self.list.first_child() {
            self.list.remove(&c);
        }
        let found = find(&app.store.borrow(), &app.hidden_calendars(), text);
        self.heading.set_label(&match found.len() {
            0 => format!("Nothing found for \u{201c}{text}\u{201d}"),
            1 => format!("1 entry for \u{201c}{text}\u{201d}"),
            n => format!("{n} entries for \u{201c}{text}\u{201d}"),
        });
        self.list.set_visible(!found.is_empty());
        let now = today().and_time(NaiveTime::MIN);
        for f in &found {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            line.append(&widgets::swatch(&app.color_class(&f.calendar)));
            let when = match (f.kind, f.when) {
                (Kind::Task, None) => "No due date".to_string(),
                (Kind::Task, Some(w)) if f.all_day => format!("Due {}", w.format("%a %-d %b %Y")),
                (Kind::Task, Some(w)) => format!("Due {}", w.format("%a %-d %b %Y, %H:%M")),
                (Kind::Event, Some(w)) if f.all_day => w.format("%a %-d %b %Y").to_string(),
                (Kind::Event, Some(w)) => w.format("%a %-d %b %Y, %H:%M").to_string(),
                (Kind::Event, None) => String::new(),
            };
            let time = widgets::dim_label(&when);
            time.set_width_chars(24);
            line.append(&time);
            let summary = if f.kind == Kind::Task {
                format!("{} {}", if f.completed { "☑" } else { "☐" }, f.summary)
            } else {
                f.summary.clone()
            };
            let s = widgets::label(&summary);
            s.set_ellipsize(gtk::pango::EllipsizeMode::End);
            if f.completed {
                s.add_css_class("done");
            } else if f.when.is_some_and(|w| w < now) {
                s.add_css_class("dim-label");
            }
            line.append(&s);
            if !f.location.is_empty() {
                let l = widgets::dim_label(&f.location);
                l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                line.append(&l);
            }
            if f.recurring {
                let icon = gtk::Image::from_icon_name("media-playlist-repeat-symbolic");
                icon.set_tooltip_text(Some("Repeats; this is the next time"));
                line.append(&icon);
            }
            self.list
                .append(&gtk::ListBoxRow::builder().child(&line).build());
        }
        let uids = found.iter().map(|f| f.uid.clone()).collect();
        *self.rows.borrow_mut() = found;
        uids
    }
}
