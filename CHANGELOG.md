# Changelog

## 0.2.0

- Added: search in titles, locations and notes (<kbd>Ctrl</kbd>+<kbd>F</kbd>).
- Added: undo for the last 30 changes (<kbd>Ctrl</kbd>+<kbd>Z</kbd>, also in the menu).
- Added: a reminder time for each event and task (default, none, at the start, 5 minutes to 1 week before),
  stored as a standard `VALARM`. Alarms from imported files now give notifications too.
- Added: one occurrence of a repeating event can be edited or dragged on its own ("Only This Occurrence").
  It becomes a separate event and is removed from the series.
- Added: changed and cancelled occurrences (`RECURRENCE-ID`) in imported files are imported instead of skipped.
- Added: week numbers in the month view and the sidebar calendar (Settings → Calendar).
- Added: bash, zsh and fish completions.
- Changed: opencal now looks like other GTK 4 apps. Windows have a header bar, and corners, menus and colours
  come from your GTK theme instead of being forced square and flat.
- Changed: the window class is `opencal` and the application id is `io.github.theelevatedone.opencal`. The
  desktop file is `opencal.desktop` and the icon `opencal`. A "start at login" entry from 0.1.0 keeps working
  and is renamed the next time you save the settings.
- Changed: reminders for all-day events and tasks on another day say which day they are for.
- Changed: `--agenda` rejects a day count that is not a number.
- Fixed: double-clicking the hour grid ignored the "length of a new event" setting.
- Fixed: moving a repeating event as a whole brought back occurrences that had been deleted from it.
- Library: items have an `alarms` field (minutes before; `null` = default, `[]` = none) and the Rust crate has
  `Item::occurrence_copy` and `Item::exclude_occurrence`.

## 0.1.0

First release.

- Added: GTK 4 calendar with Day, Week, Month, Agenda and Tasks views, a month calendar and the list of
  calendars in the sidebar.
- Added: several calendars with colours; events (timed, all-day, multi-day, repeating) and tasks (due date,
  priority, completion).
- Added: drag in the day and week views to create, move and resize events; double-click to create one.
- Added: the calendar is stored in one iCalendar file (`~/.local/share/opencal/calendar.ics`) that keeps
  deletions and completion times, so two copies can be merged.
- Added: sync with your own pull and push commands, with `$CAL_DB`, `$CAL_DB_PULL`, `$CAL_SYNC_REPORT` and
  other variables, on demand, at start-up or every N minutes. The result lists the changes both ways.
- Added: example sync scripts for rclone, git, scp and WebDAV.
- Added: import and export of `.ics` files, and merging another opencal file.
- Added: command line: `--sync`, `--merge`, `--import`, `--export`, `--agenda`, `--add-task`, `--path`.
- Added: `libopencal.so` with a C header and pkg-config file, and the `opencal` Rust crate.
- Added: Settings window (General, Calendar, Reminders, Sync, Storage).
- Added: running in the background with a tray icon, start at login (`--background`), and a single instance:
  starting opencal again shows the running window.
- Added: reminder notifications before events and when tasks are due.
- Added: automatic sync after changes, besides at start and every N minutes.
- Added: right-click menus on days, hours and entries; the sidebar can be resized.
- Added: menus are painted with the GTK theme's colours.
