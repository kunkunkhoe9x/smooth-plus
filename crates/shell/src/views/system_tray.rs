//! Individual system buttons share the glass, but have their own hit areas and menus.
use super::bar::{battery_glyph, degrees, net_glyph, percent, sky_glyph, volume_glyph, Flow};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::config::{DayLabel, StatusItem};
use smooth_core::date::{minutes, span};
use smooth_core::i18n::{long_date, tr};
use smooth_core::{rect, Rect};

fn clock_panel(item: StatusItem) -> What {
    match item {
        StatusItem::Clock => What::Calendar,
        StatusItem::Bell => What::Notifications,
        _ => unreachable!("only the clock and bell open these panels"),
    }
}

pub(crate) const STATUS_DRAG: &str = "status:";

pub(crate) fn status_drag(item: StatusItem) -> String {
    format!("{STATUS_DRAG}{}", item.key())
}

pub(crate) fn status_from_drag(key: &str) -> Option<StatusItem> {
    StatusItem::from_key(key.strip_prefix(STATUS_DRAG)?)
}

/// Whether a system button has something to show on this computer right now.
pub(super) fn status_avail(st: &State, item: StatusItem) -> bool {
    let cfg = &st.cfg.tray;
    match item {
        StatusItem::Weather => st.weather.is_some(),
        StatusItem::Privacy => cfg.privacy && [&st.in_use.microphone, &st.in_use.camera, &st.in_use.location].iter().any(|v| !v.is_empty()),
        StatusItem::Keyboard => cfg.touch_keyboard,
        StatusItem::Language => cfg.language && st.keyboards.selected().is_some(),
        StatusItem::Network => cfg.network,
        StatusItem::Volume => cfg.volume,
        StatusItem::Battery => cfg.battery && st.battery.is_some(),
        StatusItem::Clock => cfg.clock,
        StatusItem::Bell => cfg.bell,
        StatusItem::Screenshot => true,
        StatusItem::Settings => true,
        StatusItem::TaskManager => true,
        StatusItem::Desktop => cfg.show_desktop,
    }
}

pub(super) fn hidden_status(st: &State) -> Vec<StatusItem> {
    st.cfg.tray.hidden_buttons.iter().copied().filter(|&item| status_avail(st, item)).collect()
}

/// A hidden system button shown in the hidden-icons panel, with the same click and drag as on the bar.
pub(super) fn status_cell(ui: &mut Ui, item: StatusItem, q: Rect) {
    let st = ui.st;
    let quick = || Act::Toggle(What::Quick(Quick::Main));
    let (name, detail, act, menu): (&str, String, Act, Menu) = match item {
        StatusItem::Weather => (tr("Weather"), st.weather.as_ref().map(|w| degrees(st, w.temp)).unwrap_or_default(), Act::Toggle(What::Weather), Menu::Bar),
        StatusItem::Privacy => (tr("Privacy indicators"), String::new(), quick(), Menu::Bar),
        StatusItem::Keyboard => (tr("Touch keyboard"), String::new(), Act::TouchKeyboard, Menu::Bar),
        StatusItem::Language => {
            let label = st.keyboards.selected().map(|k| format!("{} \u{00b7} {}", k.language, k.name)).unwrap_or_default();
            (tr("Keyboard layout"), label, Act::Toggle(What::Keyboard), Menu::Bar)
        }
        StatusItem::Network => {
            let name = if st.net.name.is_empty() { tr("Not connected").to_owned() } else { st.net.name.clone() };
            let label = if st.net.wireless { "Wi-Fi".to_owned() } else { tr("Network").to_owned() };
            (if st.net.wireless { "Wi-Fi" } else { tr("Network") }, format!("{label} \u{00b7} {name}"), quick(), Menu::Network)
        }
        StatusItem::Volume => {
            let level = if st.sound.muted { tr("Muted").to_owned() } else { percent(st.sound.volume) };
            (tr("Volume"), level, quick(), Menu::Volume)
        }
        StatusItem::Battery => {
            let label = st.battery.as_ref().map(|b| format!("{}%", b.percent)).unwrap_or_default();
            (tr("Battery"), label, quick(), Menu::Battery)
        }
        StatusItem::Clock => (tr("Calendar and time"), String::new(), Act::Toggle(clock_panel(item)), Menu::Clock),
        StatusItem::Bell => {
            let quiet = st.quiet();
            (tr("Notifications"), if quiet { tr("Quiet").to_owned() } else { st.unread().to_string() }, Act::Toggle(clock_panel(item)), Menu::Clock)
        }
        StatusItem::Screenshot => (tr("Screenshot"), String::new(), Act::Screenshot, Menu::Bar),
        StatusItem::Settings => (tr("Smooth Plus settings"), String::new(), Act::Open(What::Settings(Page::Bar)), Menu::Bar),
        StatusItem::TaskManager => (tr("Task Manager"), String::new(), Act::Url("taskmgr.exe".into()), Menu::Bar),
        StatusItem::Desktop => (tr("Show desktop"), String::new(), Act::Desktop, Menu::Bar),
    };
    let (s, q) = button(ui, q, name, &detail, act, menu);
    s.drag = Some(status_drag(item));
    let c = ui.c;
    match item {
        StatusItem::Weather => {
            if let Some(w) = st.weather.as_ref() {
                ui.center(sky_glyph(w.sky, w.day), q, 14.0, 400, c.text);
            }
        }
        StatusItem::Privacy => ui.p.icon(g::SHIELD, q, 15.0, c.text),
        StatusItem::Keyboard => ui.p.icon(g::KEYBOARD, q, 15.0, c.text),
        StatusItem::Language => {
            if let Some(k) = st.keyboards.selected() {
                ui.center(&k.code, q, 10.5, 600, c.text);
            }
        }
        StatusItem::Network => ui.p.icon(net_glyph(st), q, 15.0, if st.net.online { c.text } else { c.dim }),
        StatusItem::Volume => ui.p.icon(volume_glyph(st), q, 15.0, if st.sound.muted { c.dim } else { c.text }),
        StatusItem::Battery => {
            if let Some(b) = st.battery.as_ref() {
                ui.p.icon(battery_glyph(b), q, 16.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
            }
        }
        StatusItem::Clock => ui.p.icon(g::CLOCK, q, 15.0, c.text),
        StatusItem::Bell => ui.p.icon(if st.quiet() { g::MOON } else { g::BELL }, q, 14.0, c.text),
        StatusItem::Screenshot => ui.p.icon(g::PICTURE, q, 15.0, c.text),
        StatusItem::Settings => ui.p.icon(g::SETTINGS, q, 15.0, c.text),
        StatusItem::TaskManager => ui.p.icon(g::TASK_MANAGER, q, 15.0, c.text),
        StatusItem::Desktop => ui.p.icon(g::HOME, q, 15.0, c.text),
    }
}

/// The hit area stays still. Content is drawn on its own moving visual by `content`.
fn button<'a>(ui: &'a mut Ui, r: Rect, name: &str, detail: &str, act: Act, menu: Menu) -> (&'a mut Spot, Rect) {
    let s = ui.spot(r.center(r.w, 34.0), name, 10.0, act);
    s.alt = Act::Open(What::Menu(menu));
    s.detail = detail.into();
    s.tip = Some(if detail.is_empty() { name.to_owned() } else { format!("{name} · {detail}") });
    (s, r)
}

/// Keep each button's picture alive across hover changes, just like app icons. Only its
/// compositor position changes; text, badges and hit areas do not jump or get repainted in place.
fn content(ui: &mut Ui, r: Rect, parts: Vec<(Rect, Drawn)>) {
    let index = ui.out.spots.len() - 1;
    let spot = &ui.out.spots[index];
    let key = format!("status-button:{}", spot.label);
    let draw = Drawn::group(r, parts);
    ui.out.sprites.push(Sprite { key, r: ui.lifted(index, r), draw, magnify: false });
}

fn glyph(ui: &mut Ui, r: Rect, glyph: char, size: f32, color: smooth_core::color::Color) {
    content(ui, r, vec![(r, Drawn::Glyph(glyph, size, color))]);
}

fn text(label: &str, size: f32, weight: u16, color: smooth_core::color::Color, align: Align) -> Drawn {
    Drawn::Text(label.into(), Ui::style(size, weight, color, align))
}

fn time(st: &State) -> String {
    if st.cfg.general.clock == smooth_core::config::Clock::Auto {
        if let Some(label) = smooth_platform::util::local_time_label(st.now, st.cfg.tray.seconds) {
            return label;
        }
    }
    let mut label = st.clock(minutes(st.now));
    if st.cfg.tray.seconds {
        let end = label.find(' ').unwrap_or(label.len());
        label.insert_str(end, &format!(":{:02}", st.now.rem_euclid(60)));
    }
    label
}

pub(crate) fn labels(st: &State) -> (String, String) {
    let day = st.today();
    let tray = &st.cfg.tray;
    let mut date = match tray.date {
        DayLabel::System => smooth_platform::util::short_date(day),
        DayLabel::Short => format!("{:02}/{:02}", day.d, day.m),
        DayLabel::Weekday => format!("{} {:02}/{:02}", smooth_core::i18n::weekday_short(day.weekday()), day.d, day.m),
        DayLabel::Iso => day.key(),
        DayLabel::None => String::new(),
    };
    if tray.second_zone {
        let offset = tray.utc_offset;
        let t = smooth_platform::util::now() + i64::from(offset) * 3600;
        if !date.is_empty() {
            date += " · ";
        }
        date.push_str(&format!("{} UTC{offset:+}", st.clock(minutes(t))));
    }
    (time(st), date)
}

fn clock(f: &mut Flow, st: &State, compact: bool) {
    let day = st.today();
    let (time, mut date) = labels(st);
    if compact && st.cfg.tray.second_zone {
        date = format!("{:02}/{:02}", day.d, day.m);
    }
    let like = if st.cfg.tray.seconds { "22:58:58" } else { "22:58" };
    let like = if st.h24() { like.into() } else { format!("{like} PM") };
    let width = |s: &str| f.sh.measure(s, 12.0, 600, None).0.ceil();
    let t = width(&time).max(width(&like));
    let d = width(&date);
    let stacked = !date.is_empty() && (st.cfg.tray.two_rows || compact);
    let w = if date.is_empty() {
        t
    } else if stacked {
        t.max(d)
    } else {
        t + d + 8.0
    };
    f.add(w + 14.0, |ui, r| {
        let c = ui.c;
        let (s, r) = button(ui, r, tr("Calendar and time"), &format!("{}, {time}", long_date(day)), Act::Toggle(clock_panel(StatusItem::Clock)), Menu::Clock);
        s.drag = Some(status_drag(StatusItem::Clock));
        let mut a = r.inset(7.0, 0.0);
        let mut parts = vec![];
        if date.is_empty() {
            parts.push((a, text(&time, 12.0, 600, c.text, Align::Center)));
        } else if stacked {
            a = a.center(a.w, 32.0);
            parts.push((a.cut_top(16.0), text(&time, 12.0, 600, c.text, Align::Center)));
            parts.push((a, text(&date, 11.5, 400, c.dim, Align::Center)));
        } else {
            parts.push((a.cut_left(d), text(&date, 12.0, 400, c.dim, Align::Center)));
            a.cut_left(8.0);
            parts.push((a, text(&time, 12.0, 500, c.text, Align::Center)));
        }
        content(ui, r, parts);
    });
}

pub(super) fn bar(f: &mut Flow, st: &State, ctx: Ctx) {
    let cfg = &st.cfg.tray;
    let compact = ctx.w < 940.0;
    let small = ctx.w < 660.0;
    let cell = if compact { 25.0 } else { 30.0 };
    let quick = || Act::Toggle(What::Quick(Quick::Main));
    f.gap(6.0);
    let battery = st.battery.as_ref().filter(|_| cfg.battery);
    // The hidden-icons button opens the box, ahead of the status buttons (unless Arrow position is Right).
    let arrow = super::tray::arrow(st, ctx);
    if arrow && !cfg.arrow_last {
        super::tray::chevron(f, st, ctx);
    }
    for &item in &cfg.buttons {
        if cfg.hidden_buttons.contains(&item) {
            continue;
        }
        if let Some(w) = st.weather.as_ref().filter(|_| item == StatusItem::Weather && !compact) {
            let temp = degrees(st, w.temp);
            let width = f.sh.measure(&temp, 13.0, 600, None).0.ceil() + 35.0;
            f.add(width, |ui, r| {
                let (s, r) = button(ui, r, tr("Weather"), &temp, Act::Toggle(What::Weather), Menu::Bar);
                s.drag = Some(status_drag(StatusItem::Weather));
                let mut a = r.inset(6.0, 0.0);
                let icon = a.cut_left(19.0);
                content(ui, r, vec![(icon, text(sky_glyph(w.sky, w.day), 14.0, 400, ui.c.text, Align::Center)), (a, text(&temp, 13.0, 600, ui.c.text, Align::Right))]);
            });
        }
        if item == StatusItem::Privacy && cfg.privacy {
            for (apps, glyph, label, url) in [
                (&st.in_use.microphone, g::MIC, tr("Microphone"), "ms-settings:privacy-microphone"),
                (&st.in_use.camera, g::CAMERA, tr("Camera"), "ms-settings:privacy-webcam"),
                (&st.in_use.location, g::PLACE, tr("Location"), "ms-settings:privacy-location"),
            ] {
                if !apps.is_empty() {
                    f.add(cell, |ui, r| {
                        let names = apps.iter().map(|a| st.app_name(a)).collect::<Vec<_>>().join(", ");
                        let (s, r) = button(ui, r, label, &names, Act::Url(url.into()), Menu::Bar);
                        s.drag = Some(status_drag(StatusItem::Privacy));
                        self::glyph(ui, r, glyph, 14.0, ui.c.warn);
                    });
                }
            }
        }
        if item == StatusItem::Keyboard && cfg.touch_keyboard && !small {
            f.add(cell, |ui, r| {
                let (s, r) = button(ui, r, tr("Touch keyboard"), "", Act::TouchKeyboard, Menu::Bar);
                s.drag = Some(status_drag(StatusItem::Keyboard));
                glyph(ui, r, g::KEYBOARD, 16.0, ui.c.text);
            });
        }
        if let Some(layout) = st.keyboards.selected().filter(|_| item == StatusItem::Language && cfg.language) {
            f.add(if compact { 34.0 } else { 40.0 }, |ui, r| {
                let label = format!("{} · {}", layout.language, layout.name);
                let (s, r) = button(ui, r, tr("Keyboard layout"), &label, Act::Toggle(What::Keyboard), Menu::Bar);
                s.drag = Some(status_drag(StatusItem::Language));
                s.alt = Act::Url("ms-settings:regionlanguage".into());
                let mut a = r.inset(1.0, 5.0);
                let single = layout.region.is_empty() || layout.region == layout.code;
                let mut parts = vec![(if single { a } else { a.cut_top(15.0) }, text(&layout.code, 11.0, 600, ui.c.text, Align::Center))];
                if !single {
                    parts.push((a, text(&layout.region, 10.5, 500, ui.c.dim, Align::Center)));
                }
                content(ui, r, parts);
            });
        }
        // The network button lives in the hidden-icons panel behind the chevron. Only without that
        // panel (chevron turned off) does it stay on the bar.
        if item == StatusItem::Network && cfg.network && !super::tray::network_in_panel(st) {
            f.add(cell, |ui, r| {
                let name = if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name };
                let label = if st.net.wireless { "Wi-Fi" } else { tr("Network") };
                let (s, r) = button(ui, r, label, name, quick(), Menu::Network);
                s.drag = Some(status_drag(StatusItem::Network));
                glyph(ui, r, net_glyph(st), 16.0, if st.net.online { ui.c.text } else { ui.c.dim });
            });
        }
        if item == StatusItem::Volume && cfg.volume {
            f.add(cell, |ui, r| {
                let level = if st.sound.muted { tr("Muted").to_owned() } else { percent(st.sound.volume) };
                let device = st.sound.devices.iter().find(|d| d.id == st.sound.device);
                let detail = device.map_or_else(|| level.clone(), |d| format!("{} · {level}", d.name));
                let (s, r) = button(ui, r, tr("Volume"), &detail, quick(), Menu::Volume);
                s.drag = Some(status_drag(StatusItem::Volume));
                glyph(ui, r, volume_glyph(st), 16.0, if st.sound.muted { ui.c.dim } else { ui.c.text });
            });
        }
        if let Some(b) = battery.filter(|_| item == StatusItem::Battery) {
            let number = cfg.battery_percent && !compact;
            f.add(cell + if number { 34.0 } else { 0.0 }, |ui, r| {
                let label = format!("{}%", b.percent);
                let state = if b.plugged { tr("Plugged in") } else { tr("On battery") };
                let mut info = format!("{label} · {state}");
                if let Some(m) = b.minutes.filter(|_| !b.plugged) {
                    info += &format!(" · {} {}", span(m as i64 * 60), tr("left"));
                }
                let (s, r) = button(ui, r, tr("Battery"), &info, quick(), Menu::Battery);
                s.drag = Some(status_drag(StatusItem::Battery));
                let mut a = r;
                let mut parts = vec![(a.cut_left(cell), Drawn::Glyph(battery_glyph(b), 18.0, if b.percent <= 10 && !b.plugged { ui.c.bad } else { ui.c.text }))];
                if number {
                    parts.push((a, text(&label, 12.0, 500, ui.c.dim, Align::Left)));
                }
                content(ui, r, parts);
            });
        }
        if item == StatusItem::Volume && !cfg.volume && !cfg.network && battery.is_none() {
            f.add(cell, |ui, r| {
                let (_, r) = button(ui, r, tr("Quick settings"), "", quick(), Menu::Bar);
                glyph(ui, r, g::SETTINGS, 15.0, ui.c.text);
            });
        }
        if item == StatusItem::Clock && cfg.clock {
            clock(f, st, compact);
        }
        if item == StatusItem::Bell && cfg.bell && !(small && cfg.clock) {
            f.add(cell, |ui, r| {
                let quiet = st.quiet();
                let detail = if quiet { tr("Quiet").to_owned() } else { st.unread().to_string() };
                let (s, r) = button(ui, r, tr("Notifications"), &detail, Act::Toggle(clock_panel(StatusItem::Bell)), Menu::Clock);
                s.drag = Some(status_drag(StatusItem::Bell));
                let mut parts = vec![(r, Drawn::Glyph(if quiet { g::MOON } else { g::BELL }, 15.0, ui.c.text))];
                if st.unread() > 0 && !quiet {
                    parts.push((rect(r.cx() + 3.0, r.cy() - 9.0, 6.0, 6.0), Drawn::Dot(ui.c.accent)));
                }
                content(ui, r, parts);
            });
        }
        if item == StatusItem::Screenshot {
            f.add(cell, |ui, r| {
                let (s, r) = button(ui, r, tr("Screenshot"), "", Act::Screenshot, Menu::Bar);
                s.drag = Some(status_drag(StatusItem::Screenshot));
                glyph(ui, r, g::PICTURE, 16.0, ui.c.text);
            });
        }
        if item == StatusItem::Settings && !small {
            f.add(cell, |ui, r| {
                let (s, r) = button(ui, r, tr("Smooth Plus settings"), "", Act::Open(What::Settings(Page::Bar)), Menu::Bar);
                s.drag = Some(status_drag(StatusItem::Settings));
                glyph(ui, r, g::SETTINGS, 16.0, ui.c.text);
            });
        }
        if matches!(item, StatusItem::TaskManager | StatusItem::Desktop) {
            continue;
        }
    }
    // Pinned tray icons share this box, then Task Manager, with a Home button at the end.
    super::tray::pins(f, st, ctx);
    if arrow && cfg.arrow_last {
        super::tray::chevron(f, st, ctx);
    }
    if !cfg.hidden_buttons.contains(&StatusItem::TaskManager) {
        f.add(cell, |ui, r| {
            let (s, r) = button(ui, r, tr("Task Manager"), "", Act::Url("taskmgr.exe".into()), Menu::Bar);
            s.drag = Some(status_drag(StatusItem::TaskManager));
            glyph(ui, r, g::TASK_MANAGER, 16.0, ui.c.text);
        });
    }
    if cfg.show_desktop && !cfg.hidden_buttons.contains(&StatusItem::Desktop) {
        f.add(cell + 2.0, |ui, r| {
            let (s, r) = button(ui, r, tr("Show desktop"), "", Act::Desktop, Menu::Bar);
            s.drag = Some(status_drag(StatusItem::Desktop));
            glyph(ui, r, g::HOME, 16.0, ui.c.text);
        });
    }
    f.gap(6.0);
}

#[test]
fn tray_time_keeps_seconds_before_the_day_period() {
    use smooth_core::config::Clock;
    let mut st = State::new(Default::default(), smooth_platform::util::system_look());
    st.cfg.general.clock = Clock::H12;
    st.cfg.tray.seconds = true;
    st.now = 5;
    assert_eq!(time(&st), "12:00:05 AM");
    st.now += 12 * 3600;
    assert_eq!(time(&st), "12:00:05 PM");
    st.cfg.general.clock = Clock::H24;
    st.now = 86399;
    assert_eq!(time(&st), "23:59:59");
    st.cfg.tray.seconds = false;
    assert_eq!(time(&st), "23:59");
    st.cfg.general.clock = Clock::Auto;
    assert_eq!(time(&st), smooth_platform::util::local_time_label(86399, false).unwrap());
}

#[test]
fn clock_and_bell_open_separate_panels() {
    assert_eq!(clock_panel(StatusItem::Clock), What::Calendar);
    assert_eq!(clock_panel(StatusItem::Bell), What::Notifications);
}

const ROW: f32 = 52.0;
pub fn keyboard_size(st: &State, ctx: Ctx) -> (f32, f32) {
    (350.0_f32.min(ctx.w - 16.0), (104.0 + st.keyboards.layouts.len() as f32 * ROW).min(450.0).min(ctx.h - 100.0))
}

pub fn keyboard(ui: &mut Ui) {
    let mut a = ui.p.area().inset(16.0, 14.0);
    let mut head = a.cut_top(36.0);
    ui.right("Win + Space", head.cut_right(100.0), 12.0, 400, ui.c.dim);
    ui.text(tr("Keyboard layout"), head, 15.0, 600, ui.c.text);
    let foot = a.cut_bottom(40.0);
    ui.button(foot.inset(0.0, 3.0), Some(g::SETTINGS), tr("Language settings"), Kind::Normal, Act::Url("ms-settings:regionlanguage".into()));
    ui.out.body = Some((a, ROW * ui.st.keyboards.layouts.len() as f32));
}

pub fn layouts(ui: &mut Ui) {
    let mut a = ui.p.area();
    let c = ui.c;
    for (i, k) in ui.st.keyboards.layouts.iter().enumerate() {
        let on = i == ui.st.keyboards.active;
        let mut row = a.cut_top(ROW).inset(0.0, 2.0);
        if on {
            ui.p.fill(row, 12.0, c.card);
            ui.p.icon(g::CHECK, row.cut_right(30.0), 14.0, c.accent);
        }
        let hit = rect(a.x, row.y, a.w, row.h);
        ui.spot(hit, &format!("{} · {}", k.language, k.name), 12.0, Act::Keyboard(k.profile)).role = Role::Radio(on);
        ui.center(&k.code, row.cut_left(50.0), 12.0, 600, c.dim);
        row.cut_right(5.0);
        row = row.inset(0.0, 4.0);
        ui.text(&k.language, row.cut_top(22.0), 13.5, 600, c.text);
        ui.text(&k.name, row, 12.0, 400, c.dim);
    }
}
