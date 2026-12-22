//! Desktop notifications before events and when tasks are due. They work while opencal runs,
//! including in the background (tray).

use std::collections::HashSet;

use chrono::{Duration, Local, NaiveDateTime, NaiveTime};
use gtk::gio;
use gtk::prelude::*;
use opencal::Kind;

use super::App;

/// When to notify about one occurrence: the entry's own reminders, or the default from the
/// settings. All-day entries count from `day_start` on their day.
fn fire_times(
    o: &opencal::Occurrence,
    alarms: Option<&Vec<i64>>,
    default_lead: i64,
    day_start: NaiveTime,
) -> Vec<NaiveDateTime> {
    let base = if o.all_day {
        o.start.date().and_time(day_start)
    } else {
        o.start
    };
    match alarms {
        Some(list) => list.iter().map(|m| base - Duration::minutes(*m)).collect(),
        None if o.kind == Kind::Event && !o.all_day => vec![base - Duration::minutes(default_lead)],
        None => vec![base],
    }
}

/// "Today, all day", "14:00 – 15:00", "Fri 4 Dec, 14:00", "Due at 17:00", …
fn describe(o: &opencal::Occurrence, now: NaiveDateTime) -> String {
    let today = o.start.date() == now.date();
    let day = if today {
        "Today".to_string()
    } else if o.start.date() == now.date() + Duration::days(1) {
        "Tomorrow".to_string()
    } else {
        o.start.format("%a %-d %b").to_string()
    };
    match (o.kind, o.all_day) {
        (Kind::Event, true) => format!("{day}, all day"),
        (Kind::Event, false) if today => {
            format!("{} – {}", o.start.format("%H:%M"), o.end.format("%H:%M"))
        }
        (Kind::Event, false) => format!("{day}, {}", o.start.format("%H:%M")),
        (Kind::Task, true) => format!("Due {}", day.to_lowercase()),
        (Kind::Task, false) if today => format!("Due at {}", o.start.format("%H:%M")),
        (Kind::Task, false) => format!("Due {day}, {}", o.start.format("%H:%M")),
    }
}

/// Check for reminders due since the previous check. Called every 30 seconds.
pub fn tick(app: &App, last: &mut Option<NaiveDateTime>, sent: &mut HashSet<String>) {
    let now = Local::now().naive_local();
    // The first check only remembers the time: nothing from before the start is announced.
    let Some(prev) = last.replace(now) else {
        return;
    };
    // A long suspend: don't fire a pile of stale reminders.
    let prev = prev.max(now - Duration::minutes(15));
    let cfg = app.config.borrow().clone();
    if !cfg.reminders.events && !cfg.reminders.tasks {
        return;
    }
    let default_lead = cfg.reminders.minutes_before as i64;
    let day_start = NaiveTime::from_hms_opt(cfg.view.day_start_hour.min(23), 0, 0).unwrap();
    let store = app.store.borrow();
    // Look ahead as far as the longest reminder reaches (at most a year).
    let longest = store
        .live_items()
        .filter_map(|i| i.alarms.as_ref()?.iter().max().copied())
        .max()
        .unwrap_or(0)
        .max(default_lead)
        .clamp(0, 366 * 1440);
    let from = (prev - Duration::days(1)).date();
    let to = (now + Duration::minutes(longest) + Duration::days(2)).date();
    let occ = opencal::recur::occurrences(&store, from, to, &app.hidden_calendars());
    let Some(application) = app.window.application() else {
        return;
    };
    for o in occ {
        match o.kind {
            Kind::Event if !cfg.reminders.events => continue,
            Kind::Task if !cfg.reminders.tasks || o.completed => continue,
            _ => {}
        }
        let Some(item) = store.items.get(&o.uid) else {
            continue;
        };
        for fire in fire_times(&o, item.alarms.as_ref(), default_lead, day_start) {
            if fire <= prev || fire > now {
                continue;
            }
            let key = format!(
                "{}@{}@{}",
                o.uid,
                o.start.format("%Y%m%dT%H%M"),
                fire.format("%Y%m%dT%H%M")
            );
            if !sent.insert(key.clone()) {
                continue;
            }
            let body = describe(&o, now);
            let body = if item.location.is_empty() {
                body
            } else {
                format!("{body} · {}", item.location)
            };
            let n = gio::Notification::new(&o.summary);
            n.set_body(Some(&body));
            n.set_icon(&gio::ThemedIcon::new(crate::ICON));
            n.set_default_action_and_target_value("app.open-item", Some(&o.uid.to_variant()));
            if o.kind == Kind::Task {
                n.add_button_with_target_value(
                    "Mark Done",
                    "app.task-done",
                    Some(&o.uid.to_variant()),
                );
            }
            application.send_notification(Some(&key), &n);
        }
    }
    // Forget keys of reminders long past.
    if sent.len() > 500 {
        sent.clear();
    }
}

/// "Next: 14:00 Dentist" for the tray tooltip.
pub fn next_up(app: &App) -> String {
    let now = Local::now().naive_local();
    let occ = opencal::recur::occurrences(
        &app.store.borrow(),
        now.date(),
        now.date() + Duration::days(2),
        &app.hidden_calendars(),
    );
    occ.iter()
        .filter(|o| o.kind == Kind::Event && !o.all_day && o.start >= now)
        .min_by_key(|o| o.start)
        .map(|o| {
            let day = if o.start.date() == now.date() {
                String::new()
            } else {
                "tomorrow ".into()
            };
            format!("Next: {day}{} {}", o.start.format("%H:%M"), o.summary)
        })
        .unwrap_or_else(|| "Nothing else today".into())
}
