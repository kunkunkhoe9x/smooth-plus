//! The mouse and the keyboard.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::overlay::{Cargo, Panel, Side, Slot};
use crate::state::*;
use crate::surface::{Place, Poke};
use crate::ui::Role;
use crate::uia::Ask;
use crate::views::topic;
use crate::win::{self, Button, Ev};
use smooth_core::config::{Bar, Island};
use smooth_core::edit::{Move, TextBox};
use smooth_core::i18n::tr;
use smooth_core::layout::{drop_index, move_item, IslandDrag};
use smooth_core::{rect, Rect};
use smooth_platform::{audio, clipboard, keys, util, wins};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// What the held mouse button is doing. Screens are given by their input window.
pub enum Grab {
    None,
    /// Pressed on a place; it counts when released on the same one.
    Press {
        win: isize,
        slot: Slot,
        place: Place,
        label: String,
        button: Button,
        x: f32,
        y: f32,
        drag: Option<String>,
        take: Option<u64>,
    },
    /// The physical corner stays usable when the status island has grown into a panel.
    Desktop,
    /// The slider and its box, and whether it is one of the thick ones.
    Slide(Slide, Rect, bool),
    /// Holding the volume button and dragging sideways: left is quieter, right is louder.
    Volume {
        win: isize,
        slot: Slot,
        place: Place,
        x: f32,
        y: f32,
        start: f32,
        moved: bool,
    },
    Text(Field, Slot),
    /// An app being moved along the bar.
    App {
        id: String,
        win: isize,
        initial: Vec<String>,
        from_menu: bool,
    },
    Island,
    /// Moving a whole tile by its row in Settings.
    Row(Island, isize),
    Tray {
        key: String,
        opened: bool,
    },
    /// A window hanging on the pointer by its picture.
    Window,
    /// Moving the persistent Settings window by its chrome.
    Settings {
        win: isize,
        offset: (f32, f32),
    },
}

/// Pointer travel that turns a click into a drag.
const APP_DRAG: f32 = 5.0;
const ISLAND_DRAG: f32 = 9.0;
/// Sideways travel on the volume button: a few pixels before it counts as a drag, and the full range in pixels.
const VOLUME_DRAG_START: f32 = 4.0;
const VOLUME_DRAG_RANGE: f32 = 200.0;
const TAKE_DRAG: f32 = 6.0;
/// A click on a preview may be a hurried one.
const WINDOW_DRAG: f32 = 14.0;
/// How far one notch of the wheel scrolls.
const NOTCH: f32 = 92.0;

impl App {
    fn index(&self, win: isize) -> Option<usize> {
        self.screens.iter().position(|s| s.input == win)
    }

    pub fn input(&mut self, e: Ev) {
        match e {
            Ev::Move(h, x, y) => self.moved(h, x, y),
            Ev::Leave(h) => {
                // Automatic checks only pretend to have a pointer, so Windows says it is not here.
                if matches!(self.grab, Grab::None) && !self.run.hands_off {
                    if let Some(n) = self.index(h) {
                        self.point(n, None);
                    }
                }
            }
            Ev::Press(h, b, x, y) => self.press(h, b, x, y),
            Ev::Release(h, b, x, y) => self.release(h, b, x, y),
            // Letting go ourselves also reports this, perhaps after the next press.
            Ev::Lost if !win::captured() => self.let_go(),
            Ev::Wheel(h, d, x, y) => self.wheel(h, d, x, y),
            Ev::Key(k) => self.key_down(k),
            Ev::Char(c) => self.typed(c),
            Ev::Ime(ime) => self.ime(ime),
            _ => {}
        }
    }

    // The mouse.

    /// The pointer moved on screen `n`; if the bar is away, see whether it is being called.
    fn at_the_edge(&mut self, n: usize) {
        // A full-screen game or app keeps the edge to itself. Only over a movie does the edge bring the dock out.
        if self.screens[n].side == Side::Here || self.waiting(Tick::Reveal) || !self.edge_ok(self.screens[n].m.id) {
            return;
        }
        let x = self.screens[n].point(self.last.0 - self.screens[n].m.x, 0).0;
        self.screens[n].touched(&self.st, self.motion, x);
        self.after(Tick::Reveal, 30);
    }
    fn moved(&mut self, h: isize, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        let pos = (self.screens[n].m.x + x, self.screens[n].m.y + y);
        self.last = pos;
        if self.switch_cursor.is_some() && pointer_moved(&mut self.switch_cursor, pos) && matches!(self.hover, Some((_, Slot::Sheet, _))) {
            // Re-evaluate hover if a synthetic move already cached the spot under the still cursor.
            self.hover = None;
        }
        if matches!(self.grab, Grab::Window) {
            return self.haul();
        }
        self.at_the_edge(n);
        let (x, y) = self.screens[n].point(x, y);
        match &self.grab {
            Grab::None => {
                self.point(n, Some((x, y)));
                self.point_clip();
            }
            Grab::Press { slot, place, x: px, y: py, take: Some(id), button: Button::Left, .. } => {
                if (x - px).hypot(y - py) > TAKE_DRAG {
                    let (id, slot, place, scale) = (*id, *slot, *place, self.screens[n].scale);
                    self.grab = Grab::None;
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                    self.point(n, None);
                    self.take_out(id, scale);
                }
            }
            Grab::Press { slot, place, x: px, y: py, drag, button, .. } => {
                let far = (x - px).hypot(y - py);
                if *button != Button::Left {
                    return;
                }
                match (slot, drag.clone()) {
                    (Slot::Pop, Some(key)) if far > APP_DRAG && self.panel() == Some(&What::Widget(Island::Apps)) => {
                        let place = *place;
                        self.feel(n, Slot::Pop, place, None);
                        self.hide_tip();
                        self.grab = Grab::App { id: key, win: h, initial: self.st.order.clone(), from_menu: true };
                    }
                    (Slot::Bar(Island::Status) | Slot::Pop, Some(key)) if far > APP_DRAG => {
                        let (slot, place) = (*slot, *place);
                        self.hide_tip();
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        let opened = slot == Slot::Bar(Island::Status) && self.panel() != Some(&What::Overflow);
                        if opened {
                            self.open(What::Overflow, Some(self.screens[n].m.id), None);
                        }
                        self.grab = Grab::Tray { key, opened };
                        self.drag_tray(n, x, y);
                    }
                    (Slot::Bar(Island::Apps), Some(key)) if far > APP_DRAG => {
                        let place = *place;
                        self.hide_tip();
                        self.feel(n, Slot::Bar(Island::Apps), place, None);
                        self.grab = Grab::App { id: key, win: h, initial: self.st.order.clone(), from_menu: false };
                        self.drag_app(n, x);
                    }
                    (Slot::Settings, None) if far > APP_DRAG => {
                        let place = *place;
                        let Some(Act::Arrange(item)) = self.screens[n].spot(Slot::Settings, place).map(|s| &s.0.act) else { return };
                        let item = *item;
                        self.hide_tip();
                        self.feel(n, Slot::Settings, place, None);
                        self.grab = Grab::Row(item, h);
                        self.drag_row(n, item, x, y);
                    }
                    (Slot::Bar(i), None) if far > ISLAND_DRAG && self.pressed_tile() == Some(h) => {
                        let (slot, place) = (*slot, *place);
                        let screen = &self.screens[n];
                        let second = screen.ctx.second_row(*i);
                        let row = screen.bar.iter().filter(|(kind, _)| screen.ctx.second_row(*kind) == second && (*kind != Island::Pill || self.st.home_in_row())).map(|(kind, s)| (*kind, s.rect));
                        let Some(mut drag) = IslandDrag::new(*i, row, *px, self.st.tray_right(self.screens[n].m.id)) else { return };
                        drag.move_pointer(x);
                        self.st.arranging = None;
                        self.shown.held = Some((screen.m.id, drag));
                        self.hide_tip();
                        self.squeeze(n, slot, false);
                        self.feel(n, slot, place, None);
                        if self.soft {
                            self.close(false);
                        }
                        self.grab = Grab::Island;
                        self.dirty |= topic::VIEW;
                    }
                    (Slot::Pop, None) if far > WINDOW_DRAG && matches!(self.panel(), Some(What::Windows(_))) => {
                        let (place, px, py) = (*place, *px, *py);
                        let Some((Act::Window(win), r)) = self.screens[n].spot(Slot::Pop, place).map(|(s, r)| (s.act.clone(), r)) else { return };
                        let home = self.screens[n].nest(&self.st).unwrap_or_default();
                        self.feel(n, Slot::Pop, place, None);
                        self.close(false);
                        self.point(n, None);
                        // An earlier press does not count.
                        util::pressed(VK_ESCAPE);
                        self.grab = Grab::Window;
                        self.shown.cargo = Some(Cargo { win, at: self.last, grip: (px - r.x, py - r.y), home, to: None });
                        self.haul();
                    }
                    _ => {}
                }
            }
            Grab::Slide(s, r, thick) => {
                let (s, r, thick) = (s.clone(), *r, *thick);
                self.slide(&s, r, thick, x);
            }
            Grab::Volume { .. } => {
                let (win, px, py, start, moved) = match &self.grab {
                    Grab::Volume { win, x, y, start, moved, .. } => (*win, *x, *y, *start, *moved),
                    _ => return,
                };
                if win != h {
                    return;
                }
                let (dx, dy) = (x - px, y - py);
                // Dragging straight up moves the volume button into the hidden-icons panel; sideways still sets volume.
                if !moved && dy < -14.0 && dy.abs() > dx.abs() {
                    self.hide_tip();
                    let key = crate::views::system_tray::status_drag(smooth_core::config::StatusItem::Volume);
                    if self.panel() != Some(&What::Overflow) {
                        self.open(What::Overflow, Some(self.screens[n].m.id), None);
                    }
                    self.grab = Grab::Tray { key, opened: true };
                    self.drag_tray(n, x, y);
                    return;
                }
                if !moved && dx.abs() < VOLUME_DRAG_START {
                    return;
                }
                if let Grab::Volume { moved: m, .. } = &mut self.grab {
                    *m = true;
                }
                // Relative to where the press started: left from there is quieter, right is louder.
                let v = (((start + dx / VOLUME_DRAG_RANGE).clamp(0.0, 1.0)) * 100.0).round() / 100.0;
                if (v - self.st.sound.volume).abs() > 0.004 || (v > 0.0 && self.st.sound.muted) {
                    self.slide_to(&Slide::Volume, v);
                    self.volume_shown();
                }
            }
            Grab::Text(f, slot) => {
                let (f, slot) = (*f, *slot);
                self.place_caret(n, slot, f, x, true);
            }
            Grab::Tray { .. } => self.drag_tray(n, x, y),
            Grab::App { from_menu: true, .. } => {
                if self.screens[n].island(Island::Apps).is_some_and(|r| r.contains(x, y)) {
                    self.drag_app(n, x);
                }
            }
            Grab::App { .. } => self.drag_app(n, x),
            Grab::Row(item, _) => self.drag_row(n, *item, x, y),
            Grab::Island => {
                if util::pressed(VK_ESCAPE) {
                    win::capture(None);
                    return self.let_go();
                }
                if let Some((_, drag)) = self.shown.held.as_mut() {
                    drag.move_pointer(x);
                    self.dirty |= topic::VIEW;
                }
            }
            Grab::Settings { win, offset } => {
                if *win != h {
                    return;
                }
                let offset = *offset;
                let target_mon = util::monitor_at(pos.0, pos.1);
                let dst = self.screens.iter().position(|s| s.m.id == target_mon).unwrap_or(n);
                let (lx, ly) = self.screens[dst].point(pos.0 - self.screens[dst].m.x, pos.1 - self.screens[dst].m.y);
                let dst_id = self.screens[dst].m.id;
                let dst_ctx = self.screens[dst].ctx;
                if let Some(sp) = self.shown.settings.as_mut() {
                    let sz = crate::views::size(&self.st, &self.gfx.shared, dst_ctx, &What::Settings(sp.page));
                    let r = crate::layout::clamped(dst_ctx, lx - offset.0, ly - offset.1, sz);
                    let moved_screen = sp.monitor != dst_id;
                    sp.monitor = dst_id;
                    sp.pos = Some((r.x, r.y));
                    self.st.monitor = dst_id;
                    self.dirty |= if moved_screen { topic::VIEW } else { topic::MOVE };
                }
            }
            Grab::Window | Grab::Desktop => {}
        }
    }

    fn pressed_tile(&self) -> Option<isize> {
        let Grab::Press { win, slot: slot @ Slot::Bar(i), button: Button::Left, drag: None, take: None, .. } = self.grab else { return None };
        if self.st.cfg.bar.lock_order || self.st.cfg.bar.locked(i) || (i.system() && self.index(win).is_some_and(|n| self.st.tray_right(self.screens[n].m.id))) {
            return None;
        }
        self.is_island(self.index(win)?, slot).then_some(win)
    }

    /// A non-activating bar can miss mouse messages in a gap even before the first move.
    pub fn track_tile_drag(&mut self) {
        if let Grab::Row(item, win) = self.grab {
            return self.scroll_rows(item, win);
        }
        let win = match &self.shown.held {
            Some((id, _)) => self.screen(*id).map(|s| s.input),
            None => self.pressed_tile(),
        };
        let Some(win) = win else { return };
        let Some(n) = self.index(win) else { return self.let_go() };
        let screen = &self.screens[n];
        let (x, y) = self.pointer();
        let (dx, dy) = (x - screen.m.x, y - screen.m.y);
        if util::pressed(VK_ESCAPE) {
            win::capture(None);
            self.let_go();
        } else if !win::primary_down() {
            self.release(win, Button::Left, dx, dy);
        } else {
            if self.last != (x, y) {
                self.moved(win, dx, dy);
            }
            self.after(Tick::TileDrag, 32);
        }
    }

    /// The full width of a row is a drop target, including its arrows and switch.
    /// Only scroll as far as the first or last movable row.
    fn row_at(&self, n: usize, x: f32, y: f32) -> Option<(Island, f32)> {
        let s = self.screens[n].surface(Slot::Settings)?;
        let (area, _) = s.page.out.body?;
        let (x, y) = (x - s.rect.x, y - s.rect.y);
        if s.what != What::Settings(Page::Bar) || !area.contains(x, y) {
            return None;
        }
        let mut target = None;
        let mut by = 0.0;
        for p in s.page.order() {
            let Act::Arrange(item) = s.page.spot(p)?.act else { continue };
            let row = s.page.place(p)?;
            if row.contains(row.cx(), y) {
                target = Some(item);
            }
            if y < area.y + 24.0 && row.cy() < area.y {
                by = -12.0;
            } else if y > area.bottom() - 24.0 && row.cy() > area.bottom() {
                by = 12.0;
            }
        }
        target.map(|i| (i, by))
    }

    fn drag_row(&mut self, n: usize, item: Island, x: f32, y: f32) {
        let (target, by) = self.row_at(n, x, y).unwrap_or((item, 0.0));
        if by != 0.0 {
            self.after(Tick::TileDrag, 60);
        } else {
            self.cancel(Tick::TileDrag);
        }
        if self.st.arranging != Some((item, target)) {
            self.st.arranging = Some((item, target));
            self.dirty |= topic::VIEW;
        }
    }

    fn scroll_rows(&mut self, item: Island, win: isize) {
        let Some(n) = self.index(win) else { return self.let_go() };
        let screen = &self.screens[n];
        let (x, y) = screen.point(self.last.0 - screen.m.x, self.last.1 - screen.m.y);
        let Some((_, by)) = self.row_at(n, x, y) else { return };
        if by != 0.0 {
            let _ = self.screens[n].with(&self.st, self.motion, Slot::Settings, |cx, s| s.page.scroll(cx, &s.what, by));
            self.drag_row(n, item, x, y);
        }
    }

    /// The window on the pointer follows it, and where it would go is marked.
    pub fn haul(&mut self) {
        let Some(mut c) = self.shown.cargo else { return };
        // The keyboard belongs to another program, so nobody tells us about its keys.
        self.later(Tick::Haul, 60);
        if util::pressed(VK_ESCAPE) || !wins::exists(c.win) {
            win::capture(None);
            return self.let_go();
        }
        c.at = self.last;
        let (x, y) = c.at;
        let glass = |s: &crate::overlay::Overlay| {
            let (x, y) = s.point(x - s.m.x, y - s.m.y);
            s.hit(&self.st, x, y).is_some()
        };
        let back = c.home.contains(x as f32, y as f32) || self.screens.iter().any(glass);
        c.to = if back { None } else { wins::landing(c.win, x, y) };
        self.shown.cargo = Some(c);
        if self.dirty == 0 {
            // Nothing else has changed, so there is no need to look at everything.
            self.aside();
            for s in &mut self.screens {
                if s.haul(&self.st, self.motion, Some(&c), 0).is_err() {
                    self.dirty |= topic::VIEW;
                }
            }
        }
    }
    fn drop_window(&mut self) {
        self.dirty |= topic::VIEW;
        let Some((win, to)) = self.shown.cargo.take().and_then(|c| Some((c.win, c.to?))) else { return };
        if wins::move_to(win, &to) {
            if !self.run.hands_off {
                wins::front(win);
            }
            self.after(Tick::Windows, 200);
        } else {
            self.say(tr("This window stays where it is"), tr("It runs as administrator, so Windows does not let others move it."));
        }
    }

    /// The pointer is at a point of screen `n`, or has left it.
    pub fn point(&mut self, n: usize, at: Option<(f32, f32)>) {
        let win = self.screens[n].input;
        let hit = at.and_then(|(x, y)| self.screens[n].hit(&self.st, x, y)).map(|(s, p)| (win, s, p));
        self.pointer = at.map(|(x, y)| (win, x, y));
        let over_apps = matches!(hit, Some((_, Slot::Bar(Island::Apps), _)));
        if hit == self.hover {
            if let (true, Some((x, _))) = (over_apps, at) {
                self.screens[n].lens_to(x);
            }
            return;
        }
        let was = std::mem::replace(&mut self.hover, hit);
        let spot = hit.and_then(|(_, s, p)| self.screens[n].spot(s, p?)).map(|(s, _)| s.clone());
        // Pointing at a window thumbnail switches to that window, so moving across the previews switches between them.
        if let Some(hwnd) = preview_switch(self.panel(), hit, spot.as_ref().map(|s| &s.act)) {
            if hwnd != self.st.active && wins::exists(hwnd) {
                wins::activate(hwnd);
                self.st.active = hwnd;
                self.dirty |= topic::APPS;
                self.after(Tick::Windows, 80);
            }
        }
        // The shared status box paints the pointed-at button lifted, so hovering between its buttons repaints it.
        let shared = |h: &Option<(isize, Slot, Option<Place>)>| matches!(h, Some((_, Slot::Bar(Island::Status | Island::Tray), _)));
        if shared(&was) || shared(&hit) {
            self.dirty |= topic::VIEW;
        }
        // Another surface than before: that one loses its highlight.
        if let Some((w, slot, _)) = was.filter(|w| hit.is_none_or(|h| (h.0, h.1) != (w.0, w.1))) {
            if let Some(k) = self.index(w) {
                let _ = self.screens[k].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, None));
                if let Slot::Bar(i) = slot {
                    self.screens[k].lift(&self.st, i, false, self.motion);
                }
                if slot == Slot::Bar(Island::Apps) {
                    self.screens[k].magnify(None, self.motion);
                }
            }
        }
        if let Some((_, slot, place)) = hit {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
            if let (Slot::Bar(i), true) = (slot, was.is_none_or(|w| (w.0, w.1) != (win, slot))) {
                self.screens[n].lift(&self.st, i, true, self.motion);
            }
            if over_apps && !matches!(was, Some((w, Slot::Bar(Island::Apps), _)) if w == win) {
                self.screens[n].magnify(at.map(|a| a.0), self.motion);
            }
        }
        win::text_cursor(spot.as_ref().is_some_and(|s| s.role == Role::Field));
        // Pointing chooses in the switcher only after the cursor has moved.
        if let (Some(What::Switcher), Some(Act::Window(w))) = (self.panel(), spot.as_ref().map(|s| &s.act)) {
            if self.switch_cursor.is_none() {
                if let Some(i) = self.st.switch.iter().position(|x| x == w).filter(|i| *i != self.st.selected) {
                    self.st.selected = i;
                    self.dirty |= topic::VIEW;
                }
            }
        }
        self.previews(hit, spot.map(|s| (s.act, s.tip)));
    }

    /// Tooltips, and pictures of an app's windows when pointing at it.
    fn previews(&mut self, hit: Option<(isize, Slot, Option<Place>)>, spot: Option<(Act, Option<String>)>) {
        self.hide_tip();
        // Whoever has just called the bar is still looking for something, not pointing at it.
        let calling = self.revealed.is_some() && self.screens.iter().any(|s| self.at_edge(s));
        let rest = if calling {
            1000
        } else if matches!(spot, Some((Act::App(_), _))) {
            self.st.cfg.bar.buttons.hover_ms as u64
        } else {
            450
        };
        let windows = match &spot {
            Some((Act::App(id), _)) if matches!(hit, Some((_, Slot::Bar(_), _))) => self.st.tasks.iter().find(|t| t.id == *id).filter(|t| !t.windows.is_empty()).map(|t| t.id.clone()),
            _ => None,
        };
        if self.soft {
            let over_it = matches!(hit, Some((_, s, _)) if s == Slot::Pop || matches!(s, Slot::Bar(i) if self.panel().and_then(crate::overlay::panel_owner) == Some(i)));
            match (&windows, self.panel()) {
                (Some(a), Some(What::Windows(b))) if a == b => self.cancel(Tick::Unhover),
                // From one app to the next without waiting.
                (Some(_), Some(What::Windows(_))) => {
                    self.cancel(Tick::Unhover);
                    self.after(Tick::Tip, 60);
                }
                _ if over_it => self.cancel(Tick::Unhover),
                _ => self.after(Tick::Unhover, 260),
            }
            if windows.is_none() && spot.as_ref().is_some_and(|s| s.1.is_some()) {
                self.after(Tick::Tip, rest);
            }
        } else if self.shown.panel.is_none() && matches!(spot, Some((Act::Open(What::Shot), _))) {
            // Long enough for a pointer that only passes by.
            self.after(Tick::Tip, 140);
        } else if windows.is_some() && self.shown.panel.is_none() || windows.is_none() && spot.is_some_and(|s| s.1.is_some()) {
            self.after(Tick::Tip, rest);
        }
    }
    fn hide_tip(&mut self) {
        self.cancel(Tick::Tip);
        if self.shown.tip.take().is_some() {
            self.dirty |= topic::VIEW;
        }
    }
    /// The pointer has rested on something long enough.
    pub fn show_tip(&mut self) {
        let Some((win, slot, Some(place))) = self.hover else { return };
        let Some(n) = self.index(win) else { return };
        if !matches!(self.grab, Grab::None) || self.shown.menu.is_some() {
            return;
        }
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        let mon = self.screens[n].m.id;
        if let (Act::App(id), Slot::Bar(_)) = (&s.act, slot) {
            if !self.st.cfg.context.presentation && self.st.cfg.bar.buttons.previews && !self.st.windows_on(id, mon).is_empty() {
                if self.soft || self.shown.panel.is_none() {
                    self.open_soft(What::Windows(id.clone()), mon, r);
                }
                return;
            }
        }
        if matches!(s.act, Act::Open(What::Shot)) && self.shown.panel.is_none() {
            return self.open_soft(What::Shot, mon, r);
        }
        if let Some(t) = s.tip.filter(|t| !t.is_empty()) {
            if self.soft {
                self.close(false);
            }
            self.shown.tip = Some(Panel { what: What::Tip(t), monitor: mon, from: r });
            self.dirty |= topic::VIEW;
        }
    }

    fn press(&mut self, h: isize, button: Button, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        if matches!(self.grab, Grab::Window | Grab::Island | Grab::Row(..) | Grab::Settings { .. }) {
            // Any other button means "never mind".
            win::capture(None);
            return self.let_go();
        }
        self.cancel(Tick::TileDrag);
        let (x, y) = self.screens[n].point(x, y);
        self.point(n, Some((x, y)));
        self.hide_tip();
        self.show_focus(None);
        let hit = self.screens[n].hit(&self.st, x, y);
        if self.shown.menu.is_some() && !matches!(hit, Some((Slot::Menu, _))) {
            self.close_menu();
            // The menu was in the way of whatever is under it: this click only closed it.
            return;
        }
        if hit.is_none() && self.screens[n].desktop_corner(&self.st).is_some_and(|r| r.contains(x, y)) {
            if button == Button::Left {
                win::capture(Some(h));
                self.grab = Grab::Desktop;
            } else if button == Button::Right {
                self.open_menu(What::Menu(Menu::Bar), self.screens[n].m.id, x, y);
            }
            return;
        }
        let Some((slot, place)) = hit else { return };
        if slot == Slot::Settings && !self.run.hands_off {
            let front = wins::foreground();
            if front != h {
                if !self.screens.iter().any(|s| s.input == front) {
                    self.before = front;
                }
                win::focus(h);
            }
        }
        let Some((spot, r)) = place.and_then(|p| self.screens[n].spot(slot, p)).map(|(s, r)| (s.clone(), r)) else {
            if slot == Slot::Settings && button == Button::Left {
                self.set_field(None);
                if let Some(s) = self.screens[n].surface(Slot::Settings) {
                    let offset = (x - s.rect.x, y - s.rect.y);
                    win::capture(Some(h));
                    self.shown.dragging_settings = true;
                    self.grab = Grab::Settings { win: h, offset };
                }
            } else if self.is_island(n, slot) && button == Button::Right {
                // On an empty part of the bar the right button still means the bar's menu.
                self.open_menu(What::Menu(Menu::Bar), self.screens[n].m.id, x, y);
            } else {
                self.set_field(self.home_field());
            }
            return;
        };
        let place = place.unwrap();
        // A tray right-click hands focus over on release, after the click is confirmed.
        if button != Button::Right || !matches!(spot.alt, Act::TrayMenu(_)) {
            self.resume_tray_input(h);
        }
        // Using a panel that opened by itself makes it stay, and gives it the keyboard.
        if self.soft && button == Button::Left && matches!(spot.act, Act::Field(_)) {
            self.keep_open(h);
        }
        win::capture(Some(h));
        self.grab = match (&spot.act, button) {
            // The volume button on the bar can be held and dragged left or right to change the volume.
            (_, Button::Left) if slot == Slot::Bar(Island::Status) && matches!(spot.alt, Act::Open(What::Menu(Menu::Volume))) => {
                self.squeeze(n, slot, true);
                self.feel(n, slot, place, Some((x, y)));
                Grab::Volume { win: h, slot, place, x, y, start: self.st.sound.volume, moved: false }
            }
            (Act::Slide(s), Button::Left) => {
                self.set_field(None);
                let thick = spot.r.h > 26.0;
                self.slide(s, r, thick, x);
                self.st.editor.sliding = true;
                Grab::Slide(s.clone(), r, thick)
            }
            (Act::Field(f), Button::Left) => {
                self.set_field(Some(*f));
                self.place_caret(n, slot, *f, x, win::held(VK_SHIFT));
                Grab::Text(*f, slot)
            }
            _ => {
                if button == Button::Left && self.is_island(n, slot) {
                    let screen = &self.screens[n];
                    let places = screen.bar.iter().filter(|(i, _)| *i != Island::Pill || self.st.home_in_row()).map(|(i, s)| (*i, s.rect)).collect();
                    self.shown.pressed_row = Some((screen.m.id, places));
                    self.squeeze(n, slot, true);
                }
                self.feel(n, slot, place, Some((x, y)));
                Grab::Press { win: h, slot, place, label: spot.label.clone(), button, x, y, drag: spot.drag.clone(), take: spot.take }
            }
        };
        if self.pressed_tile().is_some() {
            util::pressed(VK_ESCAPE);
            if !self.run.hands_off {
                self.after(Tick::TileDrag, 32);
            }
        }
    }
    /// What was pressed gives way and lights up at that point; `None` when it is let go.
    fn feel(&mut self, n: usize, slot: Slot, place: Place, at: Option<(f32, f32)>) {
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            s.page.press(cx, place, at.map(|(x, y)| (x - s.rect.x, y - s.rect.y)))?;
            match s.page.spot(place).and_then(|p| p.pic.as_ref()) {
                Some(key) => s.page.poke(cx, key, if at.is_some() { Poke::Down } else { Poke::Up }),
                None => Ok(()),
            }
        });
    }
    /// A panel that has grown out of an island takes its place, but is not the bar.
    fn is_island(&self, n: usize, slot: Slot) -> bool {
        matches!(slot, Slot::Bar(_)) && matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(_)))
    }
    /// The glass gives way a little under the finger.
    fn squeeze(&mut self, n: usize, slot: Slot, down: bool) {
        // The status box shares one glass between many buttons; the pressed button gives way on its own in the page.
        if matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(Island::Status | Island::Tray))) {
            return;
        }
        let on = if down { self.motion.feedback() } else { self.motion.bounce() };
        let island = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(i)) if *i != Island::Apps);
        // Letting go always counts, whatever the island has become since.
        if !down || island && !self.motion.reduced {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |_, s| s.glass.press(down, on));
        }
    }

    fn release(&mut self, h: isize, button: Button, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        // A fast drag may arrive as a press and a release without a mouse move in between.
        if matches!(self.grab, Grab::Window) || (button == Button::Left && self.pressed_tile() == Some(h)) {
            self.moved(h, x, y);
        }
        self.cancel(Tick::TileDrag);
        let (x, y) = self.screens[n].point(x, y);
        let monitor = self.screens[n].m.id;
        if self.shown.pressed_row.take().is_some() {
            self.dirty |= topic::VIEW;
        }
        let grab = std::mem::replace(&mut self.grab, Grab::None);
        win::capture(None);
        match grab {
            Grab::Press { win, slot, place, label, button: b, drag, .. } if win == h && b == button => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
                let hit = self.screens[n].hit(&self.st, x, y);
                let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
                // The page may have changed in the meantime; then this is a different button.
                if hit != Some((slot, Some(place))) || spot.drag != drag || (drag.is_none() && spot.label != label) {
                    return;
                }
                let at = At { monitor, slot, from, x, y };
                match button {
                    Button::Left => self.act(spot.act, at),
                    Button::Right => {
                        // The menu is about this one, so the card next to the results should be too.
                        if let Act::Result(i) = spot.act {
                            self.st.selected = i;
                            self.dirty |= topic::SEARCH;
                        }
                        let act = match (&spot.alt, slot) {
                            (Act::None, _) if self.is_island(n, slot) => Act::Open(What::Menu(Menu::Bar)),
                            (Act::TrayMenu(i), _) if win::held(VK_SHIFT) => {
                                let Some(icon) = self.st.tray.get(*i) else { return };
                                let pid = smooth_platform::tray::owner_pid(icon);
                                let end = (pid != 0 && !wins::is_shell(pid)).then_some(pid);
                                Act::Open(What::Menu(Menu::Tray(end, icon.pin_key.clone())))
                            }
                            _ => spot.alt,
                        };
                        self.act(act, at);
                    }
                    Button::Middle => match spot.act {
                        Act::App(_) if self.st.cfg.bar.buttons.middle_disabled => {}
                        Act::App(id) if self.st.cfg.bar.buttons.middle_current => {
                            let win = self.st.windows_on(&id, at.monitor).first().map(|w| w.hwnd);
                            if let Some(h) = win {
                                self.act(Act::CloseWindow(h), at);
                            }
                        }
                        Act::App(id) if slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.middle_click_closes => self.act(Act::CloseApp(id), at),
                        Act::App(id) => self.act(Act::NewWindow(id), at),
                        Act::Window(w) => self.act(Act::CloseWindow(w), at),
                        Act::Tray(i) => self.tray_icon(i, at, smooth_platform::tray::Click::Middle),
                        _ if matches!(spot.alt, Act::Open(What::Menu(Menu::Volume))) => self.act(Act::Mute, at),
                        _ => {}
                    },
                }
            }
            Grab::Press { slot, place, .. } => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::Volume { win, slot, place, moved, .. } => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
                // A plain click without dragging still opens Quick settings as before.
                if win == h && button == Button::Left && !moved && self.screens[n].hit(&self.st, x, y) == Some((slot, Some(place))) {
                    if let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) {
                        let at = At { monitor, slot, from, x, y };
                        self.act(spot.act, at);
                    }
                }
            }
            Grab::App { id, win, initial, from_menu } => {
                let valid = button == Button::Left && win == h && self.screens[n].island(Island::Apps).is_some_and(|r| r.inset(-8.0, -14.0).contains(x, y));
                if valid {
                    self.drop_app(n, &id);
                    if from_menu {
                        self.close(true);
                    }
                } else {
                    self.cancel_app_drag(win, initial);
                }
            }
            Grab::Desktop if button == Button::Left => {
                if let Some(from) = self.screens[n].desktop_corner(&self.st).filter(|r| r.contains(x, y)) {
                    self.act(Act::Desktop, At { monitor, slot: Slot::Bar(Island::Status), from, x, y });
                }
            }
            Grab::Tray { key, opened } => {
                if button == Button::Left {
                    self.drop_tray(n, x, y, &key);
                }
                self.end_tray_drag(opened);
            }
            Grab::Row(item, win) => {
                self.st.arranging = None;
                if button == Button::Left && win == h {
                    if let Some((target, _)) = self.row_at(n, x, y) {
                        self.set(|c| c.bar.move_to(item, target));
                    }
                }
                self.dirty |= topic::VIEW;
            }
            Grab::Island => {
                if let Some((source, mut drag)) = self.shown.held.take() {
                    if button == Button::Left && source == monitor && !util::pressed(VK_ESCAPE) && !self.st.cfg.bar.lock_order {
                        drag.move_pointer(x);
                        let (item, target) = (drag.item(), drag.target());
                        if item != target {
                            self.set(|c| c.bar.move_to(item, target));
                        }
                    }
                }
                self.dirty |= topic::VIEW;
            }
            Grab::Window => self.drop_window(),
            Grab::Settings { .. } => {
                self.shown.dragging_settings = false;
            }
            _ => {}
        }
        // What was pressed may have taken the bar off this screen.
        if let Some(n) = self.screens.iter().position(|s| s.m.id == monitor) {
            self.point(n, Some((x, y)));
        }
    }
    /// The button was released where we could not see it.
    pub fn let_go(&mut self) {
        if self.shown.pressed_row.take().is_some() {
            self.dirty |= topic::VIEW;
        }
        self.cancel(Tick::TileDrag);
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::None | Grab::Desktop => {}
            Grab::Press { win, slot, place, .. } => {
                if let Some(n) = self.index(win) {
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                }
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::Volume { win, slot, place, .. } => {
                if let Some(n) = self.index(win) {
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                }
            }
            Grab::Tray { opened, .. } => self.end_tray_drag(opened),
            Grab::App { win, initial, .. } => self.cancel_app_drag(win, initial),
            Grab::Row(..) => {
                self.st.arranging = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Island => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Window => {
                self.shown.cargo = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Settings { .. } => {
                self.shown.dragging_settings = false;
            }
            Grab::Text(..) => {}
        }
    }

    fn slide(&mut self, s: &Slide, r: Rect, thick: bool, x: f32) {
        let v = if thick { (x - r.x - r.h / 2.0) / (r.w - r.h) } else { (x - r.x) / r.w };
        self.slide_to(s, v.clamp(0.0, 1.0));
    }
    pub fn slide_to(&mut self, s: &Slide, v: f32) {
        match s {
            Slide::Volume => {
                if self.st.sound.muted && v > 0.0 {
                    let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                }
                (self.st.sound.volume, self.st.sound.muted) = (v, false);
                let _ = self.to.audio.send(audio::Cmd::Volume(v));
                self.dirty |= topic::SOUND;
            }
            Slide::App(exe) => {
                for x in self.st.sound.sessions.iter_mut().filter(|x| x.exe == *exe) {
                    x.volume = v;
                }
                let _ = self.to.audio.send(audio::Cmd::Session(exe.clone(), v));
                self.dirty |= topic::SOUND;
            }
            Slide::Brightness(m) => {
                for x in self.st.screens.iter_mut().filter(|x| x.monitor == *m) {
                    x.level = v;
                }
                let _ = self.to.light.send(smooth_platform::power::Cmd::Set(*m, v));
                self.dirty |= topic::SOUND;
            }
            Slide::Seek => {
                if let Some(t) = &mut self.st.track {
                    (t.position, t.at) = (t.duration * v as f64, Instant::now());
                    self.dirty |= topic::MEDIA;
                }
            }
            Slide::HoverDelay => self.set(|c| c.bar.buttons.hover_ms = (80.0 + 1420.0 * v).round() as u16),
            Slide::IndicatorWidth => self.set(|c| c.bar.buttons.indicator_width = (4.0 + 24.0 * v).round() as u8),
            Slide::IndicatorHeight => self.set(|c| c.bar.buttons.indicator_height = (1.0 + 5.0 * v).round() as u8),
            Slide::Thumbnail => self.set(|c| c.bar.buttons.thumbnail_size = (144.0 + 176.0 * v).round() as u16),
            Slide::Adjust(k) => {
                let (lo, hi) = k.bounds();
                let value = lo + ((hi - lo) as f32 * v).round() as i32;
                self.set(k.assign(&self.st, Some(value)));
            }
            Slide::Spacing => self.set(|c| c.bar.spacing = Bar::SPACING_MIN + ((Bar::SPACING_MAX - Bar::SPACING_MIN) as f32 * v).round() as u8),
            Slide::IconSize => self.set(|c| c.bar.icon_size = (Bar::ICON_SIZE_MIN + (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN) * v).round()),
        }
    }
    fn slide_end(&mut self, s: &Slide) {
        self.st.editor.sliding = false;
        // A song is moved once, when the finger lifts.
        if let (Slide::Seek, Some(t)) = (s, &self.st.track) {
            let _ = self.to.media.send(smooth_platform::media::Cmd::Seek(t.position));
        }
    }

    fn drag_tray(&mut self, n: usize, x: f32, y: f32) {
        let Grab::Tray { key, .. } = &self.grab else { return };
        if crate::views::system_tray::status_from_drag(key).is_none() {
            if let Some(i) = self.st.tray.iter().position(|t| t.pin_key == *key && t.available()) {
                if let Some(bitmap) = self.st.icon(&format!("tray:{i}")) {
                    for s in &mut self.screens {
                        let _ = s.hold(self.motion, &bitmap, (24.0, 24.0), self.last, 0.0);
                    }
                }
            }
        }
        self.point(n, Some((x, y)));
        self.hide_tip();
    }

    fn end_tray_drag(&mut self, opened: bool) {
        for s in &mut self.screens {
            s.let_go(self.motion, true);
        }
        let empty = self.screen(self.st.monitor).is_none_or(|s| crate::views::tray::count(&self.st, s.ctx) == 0);
        if (opened || empty) && self.panel() == Some(&What::Overflow) {
            self.close(true);
        }
        self.dirty |= topic::TRAY;
    }

    fn drop_tray(&mut self, n: usize, x: f32, y: f32, key: &str) {
        // Captured coordinates belong to the source monitor. A second screen can have a different DPI.
        let source = &self.screens[n];
        let px = source.m.x + (x * source.scale).round() as i32;
        let py = source.m.y + (y * source.scale).round() as i32;
        let Some(screen) = self.screen(util::monitor_at(px, py)) else { return };
        let (x, y) = screen.point(px - screen.m.x, py - screen.m.y);
        let hit = screen.hit(&self.st, x, y);
        let on_bar = match self.st.edge(screen.ctx.monitor) {
            smooth_core::config::Edge::Top => (0.0..crate::layout::strip(&self.st, screen.ctx)).contains(&y),
            smooth_core::config::Edge::Bottom => (screen.ctx.h - crate::layout::strip(&self.st, screen.ctx)..screen.ctx.h).contains(&y),
        };
        if let Some(item) = crate::views::system_tray::status_from_drag(key) {
            let into_panel = matches!(hit, Some((Slot::Pop, _))) && self.panel() == Some(&What::Overflow);
            let onto_bar = on_bar || matches!(hit, Some((Slot::Bar(_), _)));
            if !into_panel && !onto_bar {
                return;
            }
            let target = match hit {
                Some((slot, Some(place))) => screen.spot(slot, place).and_then(|(s, r)| {
                    let item = crate::views::system_tray::status_from_drag(s.drag.as_deref()?)?;
                    Some((item, x > r.cx()))
                }),
                _ => None,
            };
            self.set(|cfg| {
                let t = &mut cfg.tray;
                if into_panel {
                    t.hidden_buttons.retain(|b| *b != item);
                    let pos = target
                        .filter(|(other, _)| *other != item)
                        .and_then(|(other, after)| t.hidden_buttons.iter().position(|b| *b == other).map(|i| i + usize::from(after)))
                        .unwrap_or(t.hidden_buttons.len());
                    t.hidden_buttons.insert(pos.min(t.hidden_buttons.len()), item);
                } else {
                    t.hidden_buttons.retain(|b| *b != item);
                    if let Some((other, after)) = target.filter(|(other, _)| *other != item) {
                        if let Some(at) = t.buttons.iter().position(|b| *b == other) {
                            t.buttons.retain(|b| *b != item);
                            let at = at.min(t.buttons.len());
                            t.buttons.insert((at + usize::from(after)).min(t.buttons.len()), item);
                        }
                    }
                }
            });
            return;
        }
        let pinned = match hit {
            Some((Slot::Pop, _)) if self.panel() == Some(&What::Overflow) => false,
            Some((Slot::Bar(i), _)) if screen.surface(Slot::Bar(i)).is_some_and(|s| matches!(s.what, What::Island(_))) => true,
            None if on_bar && (0.0..screen.ctx.w).contains(&x) => true,
            _ => return,
        };
        if !self.st.tray.iter().any(|t| t.available() && t.pin_key == key) {
            return;
        }
        let icons = self.st.tray_icons(screen.ctx.w);
        let group = if pinned { &icons.visible } else { &icons.overflow };
        let live: Vec<_> = group.iter().map(|i| self.st.tray[*i].pin_key.clone()).collect();
        let mut before = None;
        if let Some((slot, Some(place))) = hit {
            let Some((s, r)) = screen.spot(slot, place) else { return };
            if let Act::Tray(i) = s.act {
                let Some(at) = group.iter().position(|&id| id == i) else { return };
                before = live.get(at + usize::from(x > r.cx()));
            } else if slot == Slot::Bar(Island::Status) {
                before = live.first();
            }
        }
        self.set(|cfg| smooth_core::tray::place(cfg, key, pinned, &live, before.map(String::as_str)));
    }

    fn drag_app(&mut self, n: usize, x: f32) {
        let Grab::App { id, from_menu, .. } = &self.grab else { return };
        let id = id.clone();
        let scale = self.screens[n].scale;
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| {
            s.page.held = Some(id.clone());
            s.page.carry(&id, x - s.rect.x, scale)
        });
        // The others make room.
        let Some(s) = self.screens[n].surface(Slot::Bar(Island::Apps)) else { return };
        let centres: Vec<(String, f32)> = s.page.out.spots.iter().filter_map(|p| Some((p.drag.clone()?, p.r.cx() + s.rect.x))).collect();
        let from = centres.iter().position(|c| c.0 == id);
        if from.is_none() && *from_menu {
            if let Some(target) = centres.iter().find(|c| x <= c.1).or_else(|| centres.last()) {
                let at = |key: &str| self.st.order.iter().position(|o| o == key);
                if let (Some(from), Some(to)) = (at(&id), at(&target.0)) {
                    move_item(&mut self.st.order, from, to);
                    self.reproject();
                }
            }
            return;
        }
        let Some(from) = from else { return };
        let to = drop_index(&centres.iter().map(|c| c.1).collect::<Vec<_>>(), from, x);
        if to != from {
            let place = |st: &State, k: &str| st.order.iter().position(|o| o == k);
            if let (Some(a), Some(b)) = (place(&self.st, &id), place(&self.st, &centres[to].0)) {
                move_item(&mut self.st.order, a, b);
                self.reproject();
            }
        }
    }
    fn cancel_app_drag(&mut self, win: isize, initial: Vec<String>) {
        if let Some(n) = self.index(win) {
            let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| s.page.held = None);
        }
        self.st.order = initial;
        self.reproject();
        self.dirty |= topic::APPS;
    }
    fn drop_app(&mut self, n: usize, _id: &str) {
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| s.page.held = None);
        self.dirty |= topic::APPS;
        let pins = self.st.groups.saved_pins(&self.st.order);
        let order = self.st.groups.saved_order(&self.st.order, &self.st.cfg.bar.grouping.order);
        let pins_changed = pins != self.st.pins();
        self.set(|c| {
            if pins_changed {
                c.bar.pins = Some(pins);
            }
            c.bar.grouping.order = order;
        });
    }
    fn wheel(&mut self, h: isize, delta: i32, x: i32, y: i32) {
        let Some(n) = self.index(h) else { return };
        let (x, y) = self.screens[n].point(x, y);
        let Some((slot, place)) = self.screens[n].hit(&self.st, x, y) else { return };
        if slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.buttons.wheel {
            if let Some((spot, _)) = place.and_then(|p| self.screens[n].spot(slot, p)) {
                if let Act::App(id) = &spot.act {
                    let windows = self.st.windows_on(id, self.screens[n].m.id);
                    if !windows.is_empty() {
                        let active = windows[0].hwnd == self.st.active;
                        let next = if !active {
                            0
                        } else if delta > 0 {
                            windows.len() - 1
                        } else {
                            1 % windows.len()
                        };
                        let hwnd = windows[next].hwnd;
                        self.act(Act::Window(hwnd), self.keyboard());
                        return;
                    }
                }
            }
        }
        let bar = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(Island::Pill | Island::Status)));
        if bar {
            // Fine wheels send many small steps.
            self.turned += delta * self.st.cfg.tray.volume_step as i32;
            let steps = self.turned / 120;
            if steps != 0 {
                self.turned -= steps * 120;
                self.volume(steps);
            }
            return;
        }
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            let what = s.what.clone();
            s.page.scroll(cx, &what, -delta as f32 / 120.0 * NOTCH)
        });
        if let Grab::Row(item, win) = self.grab {
            if win == h {
                self.drag_row(n, item, x, y);
            }
            return;
        }
        self.hover = None;
        self.point(n, Some((x, y)));
        self.point_clip();
    }
    /// Louder or quieter, and show how much.
    pub fn volume(&mut self, steps: i32) {
        let _ = self.to.audio.send(audio::Cmd::Step(steps));
        self.st.sound.volume = (self.st.sound.volume + steps as f32 / 100.0).clamp(0.0, 1.0);
        if steps > 0 {
            self.st.sound.muted = false;
        }
        self.volume_shown();
    }
    fn volume_shown(&mut self) {
        self.st.volume_until = Some(Instant::now() + Duration::from_millis(self.st.cfg.bar.home_tile.volume_ms.into()));
        self.dirty |= topic::SOUND | topic::PILL;
    }

    // Text.

    /// The field that has the caret when nothing else does.
    fn home_field(&self) -> Option<Field> {
        match self.panel()? {
            What::Start => Some(Field::Search),
            What::Widget(Island::Apps) => Some(Field::FindApp),
            What::Clips => Some(Field::Clips),
            _ => None,
        }
    }
    fn composing(&self) -> bool {
        self.st.field.and_then(|f| self.st.drafts.get(&f)).is_some_and(TextBox::composing)
    }
    fn cancel_ime(&mut self) {
        if let Some(f) = self.st.field {
            if let Some(t) = self.st.drafts.get_mut(&f) {
                if t.preedit.take().is_some() {
                    self.dirty |= topic::EDIT;
                }
            }
        }
        if let Some((n, _)) = self.front() {
            win::cancel_ime(self.screens[n].input);
        }
    }
    pub fn set_field(&mut self, f: Option<Field>) {
        if self.st.field == f {
            return;
        }
        self.cancel_ime();
        self.commit_field();
        self.st.field = f;
        if let Some(f) = f {
            if let Field::DisplayColor(id) = f {
                let color = self.st.display(id).and_then(|d| d.finish.color.as_deref()).unwrap_or_default();
                self.st.drafts.insert(f, smooth_core::edit::TextBox::new(color));
            } else {
                self.st.drafts.entry(f).or_default();
            }
        }
        self.dirty |= topic::EDIT;
    }
    fn place_caret(&mut self, n: usize, slot: Slot, f: Field, x: f32, select: bool) {
        if self.composing() {
            self.cancel_ime();
        }
        let Some((left, size)) = self.screens[n].surface(slot).and_then(|s| s.page.edit(f).map(|(r, q)| (r.x + s.rect.x, q))) else { return };
        let sh = self.gfx.shared.clone();
        let Some(t) = self.st.drafts.get_mut(&f) else { return };
        let shown = if f == Field::WifiPassword { "•".repeat(t.len()) } else { t.text.clone() };
        t.place(sh.char_at(&shown, size, 400, x - left), select);
        self.dirty |= topic::EDIT;
    }
    /// Typing into a field; `true` when it changed the text.
    fn edit_key(&mut self, f: Field, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        let host = self.link_host();
        let t = self.st.drafts.entry(f).or_default();
        let before = t.text.clone();
        match k {
            VK_LEFT => t.go(if ctrl { Move::WordLeft } else { Move::Left }, shift),
            VK_RIGHT => t.go(if ctrl { Move::WordRight } else { Move::Right }, shift),
            VK_HOME => t.go(Move::Start, shift),
            VK_END => t.go(Move::End, shift),
            VK_BACK => t.delete(if ctrl { Move::WordLeft } else { Move::Left }),
            VK_DELETE => t.delete(if ctrl { Move::WordRight } else { Move::Right }),
            VK_A if ctrl => t.select_all(),
            VK_C | VK_X | VK_INSERT if ctrl => {
                let s = t.selected();
                // A password is never copied out.
                if !s.is_empty() && f != Field::WifiPassword {
                    clipboard::write(host, &clipboard::Clip::Text(s));
                    if k == VK_X {
                        t.insert("");
                    }
                }
            }
            VK_V if ctrl => {
                if let Some(clipboard::Clip::Text(s)) = clipboard::read(host) {
                    t.insert(&s);
                }
            }
            _ => return false,
        }
        self.dirty |= topic::EDIT;
        self.st.drafts[&f].text != before
    }
    pub fn ime(&mut self, ime: win::Ime) {
        if self.shown.menu.is_some() {
            return;
        }
        if self.st.field.is_none() {
            self.set_field(self.home_field());
        }
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        match ime {
            win::Ime::Preedit(s, cursor) => {
                self.st.drafts.entry(f).or_default().set_preedit(&s, cursor);
                self.dirty |= topic::EDIT;
                // Suggestions follow what is being composed, as if it were already in the field.
                if f == Field::Search {
                    self.edited(f);
                }
            }
            win::Ime::Commit(s) => {
                let changed = !s.is_empty();
                self.st.drafts.entry(f).or_default().commit_preedit(&s);
                self.dirty |= topic::EDIT;
                if changed || f == Field::Search {
                    self.edited(f);
                }
            }
            win::Ime::End => {
                let had = self.st.drafts.get_mut(&f).is_some_and(|t| t.preedit.take().is_some());
                if had {
                    self.dirty |= topic::EDIT;
                    if f == Field::Search {
                        self.edited(f);
                    }
                }
            }
        }
    }
    pub fn typed(&mut self, c: char) {
        if c.is_control() || win::held(VK_CONTROL) && !win::held(VK_MENU) {
            return;
        }
        if self.shown.menu.is_some() {
            return;
        }
        if self.st.field.is_none() {
            self.set_field(self.home_field());
        }
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        self.st.drafts.entry(f).or_default().insert(c.encode_utf8(&mut [0; 4]));
        self.dirty |= topic::EDIT;
        self.edited(f);
    }
    /// The text of a field is different now.
    pub fn edited(&mut self, f: Field) {
        match f {
            Field::Search => {
                let q = self.st.shown_draft(f);
                (self.st.results, self.st.selected) = (crate::search::results(&self.st, &q), 0);
                self.later(Tick::Files, 120);
                self.dirty |= topic::SEARCH;
                self.sync_bar_search();
            }
            Field::Town => self.later(Tick::Towns, 350),
            Field::Filter => self.filter_switcher(),
            Field::Clips => self.first_clip(),
            _ => {}
        }
    }
    /// Show the results panel above the bar while its search field has text.
    fn sync_bar_search(&mut self) {
        if !self.st.bar_search {
            return;
        }
        // While an input method is composing, the letters are still in its preedit.
        if self.st.shown_draft(Field::Search).trim().is_empty() {
            self.hide_search_panel();
        } else if self.panel() != Some(&What::Start) && self.shown.menu.is_none() {
            let monitor = self.st.monitor;
            self.bar_search_open = true;
            self.open(What::Start, Some(monitor), None);
        }
    }

    // The keyboard.

    fn key_down(&mut self, k: u16) {
        let k = VIRTUAL_KEY(k);
        if self.composing() {
            return;
        }
        if k == VK_ESCAPE && (matches!(self.grab, Grab::App { .. } | Grab::Tray { .. } | Grab::Island | Grab::Row(..) | Grab::Settings { .. }) || self.pressed_tile().is_some()) {
            win::capture(None);
            return self.let_go();
        }
        if k == VK_ESCAPE && self.st.arranging.take().is_some() {
            self.dirty |= topic::VIEW;
            return;
        }
        let (ctrl, shift) = (win::held(VK_CONTROL), win::held(VK_SHIFT));
        let bar = self.st.bar_search;
        if self.shown.panel.is_none() && self.shown.menu.is_none() && self.shown.settings.is_none() && !bar {
            return;
        }
        let menu = self.shown.menu.is_some();
        let searching = (self.panel() == Some(&What::Start) || bar) && !self.st.draft(Field::Search).trim().is_empty();
        match k {
            VK_ESCAPE if bar => {
                if self.st.draft(Field::Search).is_empty() {
                    self.end_bar_search(true);
                } else {
                    self.st.drafts.insert(Field::Search, TextBox::default());
                    self.edited(Field::Search);
                }
                return;
            }
            VK_ESCAPE if menu => return self.close_menu(),
            VK_F if ctrl && self.shown.panel.is_none() && self.settings_page().is_some() => {
                self.show_focus(None);
                self.set_field(Some(Field::FindSetting));
                self.st.drafts.entry(Field::FindSetting).or_default().select_all();
                self.dirty |= topic::EDIT;
                return;
            }
            VK_ESCAPE if self.st.field == Some(Field::FindSetting) => {
                self.st.drafts.remove(&Field::FindSetting);
                self.set_field(None);
                return;
            }
            VK_ESCAPE if self.st.editor.previewing() => return self.cancel_design(),
            VK_Z if ctrl && self.st.field.is_none() && self.shown.panel.is_none() && self.settings_page().is_some() => return self.design(crate::editor::Command::Undo, self.st.monitor),
            VK_ESCAPE => {
                match self.st.field {
                    Some(f) if !self.st.draft(f).is_empty() && matches!(f, Field::FindApp | Field::Search | Field::Filter | Field::Clips) => {
                        self.st.drafts.insert(f, TextBox::default());
                        self.dirty |= topic::EDIT;
                        self.edited(f);
                    }
                    Some(Field::WifiPassword) => {
                        self.set_field(None);
                        self.forget_password();
                        self.dirty |= topic::VIEW;
                    }
                    _ if self.shown.panel.is_some() => self.close(true),
                    _ if self.st.field.is_some() => self.set_field(None),
                    _ => {}
                }
                return;
            }
            _ if self.clips_key(k, ctrl) => return,
            VK_TAB if bar => return,
            VK_TAB => return self.step(if shift { -1 } else { 1 }),
            VK_UP | VK_DOWN if menu => return self.step(if k == VK_UP { -1 } else { 1 }),
            VK_UP | VK_DOWN if searching && self.focus.is_none() => {
                let n = self.st.results.len().min(crate::views::start::ROWS);
                if n > 0 {
                    self.st.selected = (self.st.selected + if k == VK_UP { n - 1 } else { 1 }) % n;
                    self.dirty |= topic::SEARCH;
                }
                return;
            }
            VK_RETURN if self.focus.is_none() => {
                if searching {
                    let hit = self.st.results.get(self.st.selected).cloned();
                    if let Some(h) = hit {
                        let admin = h.more.iter().find(|m| ctrl && matches!(m.2, Act::Admin(_))).map(|m| m.2.clone());
                        self.act(admin.unwrap_or(h.act), self.keyboard());
                    }
                } else if let Some(f) = self.st.field {
                    self.submit(f);
                } else if let Some(What::Welcome(n)) = self.panel() {
                    let next = if *n < 2 { Act::Open(What::Welcome(n + 1)) } else { Act::Close };
                    self.act(next, self.keyboard());
                }
                return;
            }
            VK_RETURN | VK_SPACE if self.focus.is_some() => return self.press_focus(false),
            VK_APPS | VK_F10 if (k == VK_APPS || shift) && !menu => return self.press_focus(true),
            _ => {}
        }
        if let (Some(f), None) = (self.st.field, self.focus) {
            if self.edit_key(f, k, ctrl, shift) {
                self.edited(f);
            }
            if !matches!(k, VK_UP | VK_DOWN) {
                return;
            }
        }
        match k {
            VK_LEFT | VK_RIGHT if self.nudge(if k == VK_LEFT { -0.05 } else { 0.05 }) => {}
            VK_LEFT => self.go(-1.0, 0.0),
            VK_RIGHT => self.go(1.0, 0.0),
            VK_UP => self.go(0.0, -1.0),
            VK_DOWN => self.go(0.0, 1.0),
            _ => {}
        }
    }
    /// An action started from the keyboard happens on the open panel.
    pub fn keyboard(&self) -> At {
        let monitor = self.shown.panel.as_ref().map(|p| p.monitor).or_else(|| self.shown.settings.as_ref().map(|s| s.monitor)).unwrap_or(self.st.monitor);
        let slot = if self.shown.panel.is_some() {
            Slot::Pop
        } else if self.shown.settings.is_some() {
            Slot::Settings
        } else {
            Slot::Pop
        };
        let r = self.screens.iter().find(|s| s.m.id == monitor).and_then(|s| s.island(Island::Pill)).unwrap_or_default();
        At { monitor, slot, from: r, x: r.cx(), y: r.y }
    }
    /// The surface that has the keyboard.
    pub fn front(&self) -> Option<(usize, Slot)> {
        if self.st.bar_search {
            if let Some(n) = self.screens.iter().position(|s| s.m.id == self.st.monitor) {
                if self.screens[n].surface(Slot::Bar(Island::Apps)).is_some() {
                    return Some((n, Slot::Bar(Island::Apps)));
                }
            }
        }
        if let Some(p) = self.shown.menu.as_ref().or(self.shown.panel.as_ref()) {
            let n = self.screens.iter().position(|s| s.m.id == p.monitor)?;
            let slot = [Slot::Menu, Slot::Sheet, Slot::Pop].into_iter().find(|s| self.screens[n].surface(*s).is_some());
            return Some((n, slot.or_else(|| crate::overlay::grows_from(&self.st, &p.what).map(Slot::Bar))?));
        }
        let s = self.shown.settings.as_ref()?;
        let n = self.screens.iter().position(|o| o.m.id == s.monitor)?;
        self.screens[n].surface(Slot::Settings).map(|_| (n, Slot::Settings))
    }
    /// Move the focus along the reading order.
    fn step(&mut self, by: isize) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all = s.page.order();
        if all.is_empty() {
            return;
        }
        let now = self.focus.filter(|f| f.1 == slot).and_then(|f| all.iter().position(|p| *p == f.2));
        let next = match now {
            Some(i) => (i as isize + by).rem_euclid(all.len() as isize) as usize,
            None if by < 0 => all.len() - 1,
            // From a field to what comes after it.
            None => {
                let field = self.st.field.and_then(|f| all.iter().position(|p| matches!(s.page.spot(*p).map(|s| &s.act), Some(Act::Field(g)) if *g == f)));
                field.map_or(0, |i| (i + 1) % all.len())
            }
        };
        self.focus_on(n, slot, all[next]);
    }
    /// Move the focus to the nearest place in a direction.
    fn go(&mut self, dx: f32, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all: Vec<(Place, Rect)> = s.page.order().into_iter().filter_map(|p| Some((p, s.page.place(p)?))).collect();
        let here = match self.focus.filter(|f| f.1 == slot).and_then(|f| s.page.place(f.2)) {
            Some(r) => r,
            None => match self.st.field.and_then(|f| s.page.edit(f)) {
                Some((r, _)) => r,
                None => return self.step(1),
            },
        };
        let best = all
            .into_iter()
            .filter_map(|(p, r)| {
                let (ox, oy) = (r.cx() - here.cx(), r.cy() - here.cy());
                let (along, across) = if dx != 0.0 { (ox * dx, (oy.abs() - (r.h + here.h) / 2.0).max(0.0)) } else { (oy * dy, (ox.abs() - (r.w + here.w) / 2.0).max(0.0)) };
                let edge = if dx != 0.0 { along - (r.w + here.w) / 2.0 } else { along - (r.h + here.h) / 2.0 };
                (edge > -4.0 && along > 1.0).then(|| (p, edge.max(0.0) + across * 3.0 + if dx != 0.0 { oy.abs() } else { ox.abs() } * 0.2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = best {
            self.focus_on(n, slot, p);
        }
    }
    fn focus_on(&mut self, n: usize, slot: Slot, p: Place) {
        let act = self.screens[n].spot(slot, p).map(|s| s.0.act.clone());
        if let Some(Act::Field(f)) = act {
            // A field shows its own caret.
            self.show_focus(None);
            self.set_field(Some(f));
            return;
        }
        if self.st.field.is_some() && self.st.field != self.home_field() {
            self.set_field(None);
        }
        self.show_focus(Some((self.screens[n].input, slot, p)));
    }
    pub fn show_focus(&mut self, f: Option<(isize, Slot, Place)>) {
        if f.is_none() && self.focus.is_none() {
            return;
        }
        if let Some((w, slot, _)) = self.focus.filter(|o| f.is_none_or(|n| (n.0, n.1) != (o.0, o.1))) {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), None));
            }
        }
        self.focus = f;
        if let Some((w, slot, p)) = f {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), Some(p)));
                self.focus_name = self.screens[n].spot(slot, p).map(|s| s.0.label.clone()).unwrap_or_default();
            }
        }
        crate::uia::focused(self);
    }
    fn press_focus(&mut self, menu: bool) {
        let Some((w, slot, p)) = self.focus else { return };
        let Some(n) = self.index(w) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, p).map(|(s, r)| (s.clone(), r)) else { return };
        // Shift+F10 opens the normal menu, never the Shift+right click action (End task).
        let act = if menu { s.alt } else { s.act };
        let (x, y) = if matches!(act, Act::Tray(_) | Act::TrayMenu(_)) { r.center_point() } else { (r.x, r.bottom()) };
        self.act(act, At { monitor: self.screens[n].m.id, slot, from: r, x, y });
    }
    /// Arrow keys on a slider change it.
    fn nudge(&mut self, by: f32) -> bool {
        let Some((w, slot, p)) = self.focus else { return false };
        let Some(n) = self.index(w) else { return false };
        let Some((Act::Slide(s), v)) = self.screens[n].spot(slot, p).map(|(s, _)| (s.act.clone(), s.value)) else { return false };
        let step = match s {
            Slide::Adjust(k) => {
                let (min, max) = k.bounds();
                by.signum() / (max - min) as f32
            }
            Slide::IconSize => by.signum() / (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN),
            Slide::Spacing => by.signum() / (Bar::SPACING_MAX - Bar::SPACING_MIN) as f32,
            _ => by,
        };
        self.slide_to(&s, (v + step).clamp(0.0, 1.0));
        self.slide_end(&s);
        true
    }
    /// After repainting: places have new numbers or are gone, and pages may be new.
    pub fn check_focus(&mut self) {
        // A list changed under its chrome: a place kept by number would be another control.
        let swapped: Vec<(isize, Slot)> = self.screens.iter_mut().flat_map(|s| s.swapped().into_iter().map(move |slot| (s.input, slot))).collect();
        if let Some((w, slot, p)) = self.focus.filter(|f| swapped.contains(&(f.0, f.1))) {
            // The tab that was pressed is still there, and the keyboard goes on from it.
            let name = self.index(w).and_then(|n| self.screens[n].spot(slot, p)).map(|s| s.0.label.as_str());
            if name != Some(self.focus_name.as_str()) {
                self.show_focus(None);
            }
        }
        if self.hover.is_some_and(|h| swapped.contains(&(h.0, h.1))) {
            self.hover = None;
        }
        if std::mem::take(&mut self.focus_tray) && matches!(self.panel(), Some(What::Quick(Quick::Main) | What::Overflow)) && self.shown.menu.is_none() {
            if let Some((n, slot)) = self.front() {
                let p = self.screens[n].surface(slot).and_then(|s| first_tray(s.page.order().into_iter().filter_map(|p| Some((p, &s.page.spot(p)?.act)))));
                if let Some(p) = p {
                    self.focus_on(n, slot, p);
                }
            }
        } else if let Some((w, slot, p)) = self.focus {
            let there = self.index(w).is_some_and(|n| self.screens[n].spot(slot, p).is_some());
            self.show_focus(there.then_some((w, slot, p)));
        }
        if let (Some((w, x, y)), Grab::None) = (self.pointer, &self.grab) {
            if let Some(n) = self.index(w) {
                let over = self.hover;
                let hit = self.screens[n].hit(&self.st, x, y).map(|(s, p)| (w, s, p));
                if hit == over {
                    if let Some((_, slot, place)) = over {
                        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
                    }
                } else {
                    self.point(n, Some((x, y)));
                }
            }
        }
        if self.st.field.is_some() {
            if let Some((n, slot)) = self.front() {
                let s = &self.screens[n];
                if let Some(r) = s.surface(slot).and_then(|f| Some(f.page.caret()?.offset(f.rect.x, f.rect.y))) {
                    let r = crate::surface::px(r, s.scale);
                    win::caret(s.input, r.x as i32, r.y as i32, r.h as i32);
                }
            }
        }
    }

    // Keys pressed anywhere, from the hook.

    pub fn key(&mut self, k: keys::Key) {
        use keys::Key;
        let toggle = |a: &mut App, w: What| {
            if a.panel() == Some(&w) && !a.soft {
                a.close(true)
            } else {
                a.open(w, Some(a.here()), None)
            }
        };
        match k {
            Key::Win => {
                if self.shown.panel.is_some() && !self.soft && self.panel() != Some(&What::Start) {
                    self.close(true)
                } else {
                    toggle(self, What::Start)
                }
            }
            Key::Search => toggle(self, What::Start),
            Key::Clips => toggle(self, What::Clips),
            Key::Sound => toggle(self, What::Quick(Quick::Sound)),
            Key::Quick => toggle(self, What::Quick(Quick::Main)),
            Key::Calendar => toggle(self, What::Notifications),
            Key::LayoutChanged => self.later(Tick::InputLanguage, 80),
            Key::Tray => {
                let monitor = self.here();
                let overflow = self.screen(monitor).is_some_and(|s| !self.st.tray_icons(s.ctx.w).overflow.is_empty());
                let panel = if overflow { What::Overflow } else { What::Quick(Quick::Main) };
                self.open(panel, Some(monitor), None);
                // The grid is available once its surface has been painted.
                self.focus_tray = true;
            }
            Key::App(n, new) => {
                let at = At { monitor: self.here(), ..self.keyboard() };
                if let Some(id) = self.st.tasks_on(at.monitor).get(n).map(|t| t.id.clone()) {
                    self.act(if new { Act::NewWindow(id) } else { Act::App(id) }, at);
                }
            }
            Key::VolumeUp => self.volume(2),
            Key::VolumeDown => self.volume(-2),
            Key::Mute => {
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.st.sound.muted ^= true;
                self.volume_shown();
            }
            Key::Switch(back) => {
                if self.st.switch.is_empty() {
                    self.windows();
                    self.switch_all = self.st.wins.iter().map(|w| w.hwnd).collect();
                    let raw_fg = wins::foreground();
                    let fg = wins::root_owner(raw_fg);
                    let ours = self.screens.iter().any(|s| s.input == raw_fg || s.show == raw_fg || s.input == fg || s.show == fg);
                    let current = if ours { self.st.active } else { fg };
                    if let Some(i) = self.switch_all.iter().position(|&h| h == current) {
                        if i > 0 {
                            let h = self.switch_all.remove(i);
                            self.switch_all.insert(0, h);
                        }
                    }
                    self.st.switch = self.switch_all.clone();
                    self.st.selected = 0;
                    self.st.drafts.remove(&Field::Filter);
                    // A quick press switches at once, without showing anything.
                    self.after(Tick::Switcher, 90);
                }
                self.choose(if back { -1 } else { 1 });
            }
            Key::SwitchKey(k) => self.switch_key(VIRTUAL_KEY(k)),
            Key::SwitchDone => {
                let to = self.st.switch.get(self.st.selected).copied();
                self.end_switch();
                if let Some(h) = to {
                    wins::activate(h);
                    self.st.active = h;
                    self.dirty |= topic::APPS;
                    self.after(Tick::Windows, 80);
                }
            }
        }
    }
    fn choose(&mut self, by: isize) {
        let n = self.st.switch.len();
        if n > 0 {
            self.st.selected = (self.st.selected as isize + by).rem_euclid(n as isize) as usize;
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_switcher(&mut self) {
        if keys::SWITCHING.load(Relaxed) && !self.switch_all.is_empty() {
            self.open(What::Switcher, Some(self.here()), None);
        }
    }
    pub fn end_switch(&mut self) {
        self.cancel(Tick::Switcher);
        keys::SWITCHING.store(false, Relaxed);
        self.st.switch.clear();
        self.switch_all.clear();
        if self.panel() == Some(&What::Switcher) {
            self.close(false);
        }
    }
    fn switch_key(&mut self, k: VIRTUAL_KEY) {
        let filter = !self.st.draft(Field::Filter).is_empty();
        match k {
            VK_ESCAPE => return self.end_switch(),
            VK_LEFT => return self.choose(-1),
            VK_RIGHT => return self.choose(1),
            VK_UP | VK_DOWN => return self.go_switcher(if k == VK_UP { -1.0 } else { 1.0 }),
            VK_DELETE => {
                if let Some(h) = self.st.switch.get(self.st.selected).copied() {
                    wins::close(h);
                    self.st.switch.retain(|x| *x != h);
                    self.switch_all.retain(|x| *x != h);
                    self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                    self.dirty |= topic::VIEW;
                }
                return;
            }
            VK_RETURN => return self.key(keys::Key::SwitchDone),
            VIRTUAL_KEY(0x31..=0x39) if !filter => {
                let i = (k.0 - VK_1.0) as usize;
                if i < self.st.switch.len() {
                    self.st.selected = i;
                    self.key(keys::Key::SwitchDone);
                }
                return;
            }
            VK_BACK => self.st.drafts.entry(Field::Filter).or_default().delete(Move::Left),
            _ => {
                let c = unsafe { char::from_u32(MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_CHAR) & 0xffff) };
                let Some(c) = c.filter(|c| c.is_alphanumeric() || *c == ' ') else { return };
                self.st.drafts.entry(Field::Filter).or_default().insert(&c.to_lowercase().to_string());
            }
        }
        self.filter_switcher();
    }
    /// One row up or down.
    fn go_switcher(&mut self, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let Some(here) = s.page.out.spots.get(self.st.selected).map(|s| s.r) else { return };
        let best = s.page.out.spots.iter().enumerate().filter(|(_, s)| (s.r.y - here.y) * dy > 1.0).min_by(|a, b| {
            let d = |r: &Rect| (r.y - here.y).abs() * 10.0 + (r.cx() - here.cx()).abs();
            d(&a.1.r).total_cmp(&d(&b.1.r))
        });
        if let Some((i, _)) = best {
            self.st.selected = i;
            self.dirty |= topic::VIEW;
        }
    }
    fn filter_switcher(&mut self) {
        let q = self.st.draft(Field::Filter).trim().to_string();
        let st = &self.st;
        let fits = |h: &isize| {
            let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) else { return false };
            let app = st.owner.get(h).map(|o| st.app_name(o)).unwrap_or_default();
            q.is_empty() || smooth_core::search::score(&q, &app).max(smooth_core::search::score(&q, &w.title)).is_some()
        };
        let v: Vec<isize> = self.switch_all.iter().filter(|h| fits(h)).copied().collect();
        self.st.switch = v;
        self.st.selected = 0;
        self.dirty |= topic::VIEW | topic::EDIT;
        if self.waiting(Tick::Switcher) {
            self.later(Tick::Switcher, 0);
        }
    }

    /// Put a panel that opened by itself under the user's control.
    fn keep_open(&mut self, h: isize) {
        self.soft = false;
        self.cancel(Tick::Unhover);
        if !self.run.hands_off {
            win::focus(h);
        }
    }

    // Dragging from other programs.

    /// The app button on the bar under a point of screen `n`.
    fn app_under(&self, n: usize, x: f32, y: f32) -> Option<String> {
        let (slot, place) = self.screens[n].hit(&self.st, x, y)?;
        if slot != Slot::Bar(Island::Apps) {
            return None;
        }
        let (spot, _) = self.screens[n].spot(slot, place?)?;
        match &spot.act {
            Act::App(id) if !id.starts_with("folder:") => Some(id.clone()),
            _ => None,
        }
    }
    pub fn dragged(&mut self, h: isize, at: Option<(i32, i32)>) {
        let Some(n) = self.index(h) else { return };
        match at {
            Some((x, y)) => {
                self.at_the_edge(n);
                let (x, y) = self.screens[n].point(x, y);
                let monitor = self.screens[n].m.id;
                // Resting on an app on the bar brings its window forward, like the Windows taskbar,
                // so the file can be dropped onto the window.
                let target = self.app_under(n, x, y).map(|id| (id, monitor));
                if self.drag_raised.as_ref() != target.as_ref() {
                    self.drag_raised = None;
                }
                match &target {
                    Some(t) if self.drag_raised.is_none() => {
                        if self.drag_app.as_ref() != Some(t) {
                            self.drag_app = Some(t.clone());
                            self.later(Tick::DragApp, 250);
                        }
                    }
                    _ => {
                        self.drag_app = None;
                        self.cancel(Tick::DragApp);
                    }
                }
                let on_pill = matches!(self.screens[n].hit(&self.st, x, y), Some((Slot::Bar(Island::Pill), _)));
                if on_pill && self.shown.panel.is_none() && self.st.cfg.home.stash {
                    (self.st.tab, self.st.day) = (Tab::Stash, self.st.today());
                    if let (m, Some(r)) = (self.screens[n].m.id, self.screens[n].island(Island::Pill)) {
                        self.open_soft(What::Home, m, r);
                    }
                }
                self.cancel(Tick::Unhover);
            }
            None => {
                self.drag_app = None;
                self.drag_raised = None;
                self.cancel(Tick::DragApp);
                self.after(Tick::Unhover, 350);
            }
        }
    }
    pub fn dropped(&mut self, _h: isize, files: Vec<String>, text: Option<String>) {
        use smooth_core::stash::StashKind;
        self.drag_app = None;
        self.drag_raised = None;
        self.cancel(Tick::DragApp);
        if !files.is_empty() {
            // A drop straight on an app button opens the files with that app; they also stay in the stash.
            let (cx, cy) = util::cursor();
            let monitor = util::monitor_at(cx, cy);
            let app = self.screens.iter().position(|s| s.m.id == monitor).and_then(|n| {
                let (x, y) = self.screens[n].point(cx - self.screens[n].m.x, cy - self.screens[n].m.y);
                self.app_under(n, x, y)
            });
            if let Some(id) = app {
                if let Some(hwnd) = crate::app::app_window(&self.st.windows_on(&id, monitor), self.st.active) {
                    wins::activate(hwnd);
                    self.st.active = hwnd;
                    self.dirty |= topic::APPS;
                    self.after(Tick::Windows, 80);
                }
                if let Some(target) = self.st.app(&id).map(|a| a.target.clone()).filter(|t| !t.is_empty()) {
                    let args = files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(" ");
                    util::thread("launch", move || {
                        util::run(&target, &args, false);
                    });
                }
            }
            self.keep(StashKind::Files(files));
        } else if let Some(t) = text.filter(|t| !t.trim().is_empty()) {
            self.keep(StashKind::Text(t));
        }
        self.after(Tick::Unhover, 1200);
    }
    /// Asked for by a screen reader.
    pub fn asked(&mut self, h: isize, id: usize, what: Ask) {
        let Some((slot, place)) = crate::uia::decode(id) else { return };
        let Some(n) = self.index(h) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        match (what, &s.act) {
            (Ask::Focus, _) => self.focus_on(n, slot, place),
            (Ask::Value(v), Act::Slide(x)) => {
                self.slide_to(x, v);
                self.slide_end(x);
            }
            (Ask::Text(t), Act::Field(f)) => {
                self.set_field(Some(*f));
                self.st.drafts.insert(*f, TextBox::new(&t));
                self.dirty |= topic::EDIT;
                self.edited(*f);
            }
            _ => self.act(s.act, At { monitor: self.screens[n].m.id, slot, from: r, x: r.x, y: r.bottom() }),
        }
    }

    /// Beside the pointer, far enough for its shadow not to change the colour being picked.
    pub fn cursor_tip(&mut self, text: String, x: i32, y: i32) {
        let id = util::monitor_at(x, y);
        let Some(s) = self.screens.iter().find(|s| s.m.id == id) else { return };
        let (ux, uy) = s.point(x - s.m.x, y - s.m.y);
        let side = if ux + 180.0 > s.ctx.w { -90.0 } else { 90.0 };
        self.shown.picker = Some(Panel { what: What::Tip(text), monitor: id, from: rect(ux + side - 20.0, uy + 10.0, 40.0, 20.0) });
        self.dirty |= topic::VIEW;
    }
}

fn first_tray<'a>(mut spots: impl Iterator<Item = (Place, &'a Act)>) -> Option<Place> {
    spots.find_map(|(p, a)| matches!(a, Act::Tray(_)).then_some(p))
}

/// A window preview the pointer has landed on: only the previews of an app switch windows on hover.
fn preview_switch(panel: Option<&What>, hit: Option<(isize, Slot, Option<Place>)>, act: Option<&Act>) -> Option<isize> {
    match (panel, hit, act) {
        (Some(What::Windows(_)), Some((_, Slot::Pop, Some(_))), Some(Act::Window(h))) => Some(*h),
        _ => None,
    }
}

fn pointer_moved(origin: &mut Option<(i32, i32)>, at: (i32, i32)) -> bool {
    match *origin {
        Some(start) if (at.0 - start.0).abs().max((at.1 - start.1).abs()) <= 4 => false,
        Some(_) => {
            *origin = None;
            true
        }
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win_b_skips_controls_and_hidden_icons() {
        let controls = [(Place::Chrome(0), &Act::Wifi(true))];
        assert_eq!(first_tray(controls.into_iter()), None);
        let icons = [(Place::Chrome(1), &Act::Tray(3)), (Place::Chrome(2), &Act::Tray(6))];
        assert_eq!(first_tray(controls.into_iter().chain(icons)), Some(Place::Chrome(1)));
    }

    #[test]
    fn pointing_at_a_window_preview_switches_to_it() {
        let windows = Some(What::Windows("chrome".into()));
        let hit = Some((1, Slot::Pop, Some(Place::Chrome(0))));
        assert_eq!(preview_switch(windows.as_ref(), hit, Some(&Act::Window(42))), Some(42));
        // The Alt+Tab switcher and the close button do not switch on hover.
        assert_eq!(preview_switch(Some(&What::Switcher), hit, Some(&Act::Window(42))), None);
        assert_eq!(preview_switch(windows.as_ref(), hit, Some(&Act::CloseWindow(42))), None);
        assert_eq!(preview_switch(windows.as_ref(), Some((1, Slot::Pop, None)), Some(&Act::Window(42))), None);
    }

    #[test]
    fn switcher_ignores_still_cursor_until_it_moves() {
        let mut origin = Some((500, 300));
        assert!(!pointer_moved(&mut origin, (500, 300)));
        assert!(!pointer_moved(&mut origin, (504, 297)));
        assert_eq!(origin, Some((500, 300)));
        assert!(pointer_moved(&mut origin, (505, 300)));
        assert_eq!(origin, None);
        assert!(pointer_moved(&mut origin, (500, 300)));
    }
}
