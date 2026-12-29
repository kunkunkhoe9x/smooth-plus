//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(Alignment { Center, Left, Right });
choice!(BarShape { Islands, Joined, Divided });
choice!(Priority { Normal, Keep, Fold, Overflow });
choice!(Vertical { Center, Top, Bottom });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity, Used }
);
choice!(Gauge { Auto, Text, Ring, Chart, Combined });
choice!(Rate { Auto, Kilobytes, Megabits });
choice!(DayLabel { System, Short, Weekday, Iso, None });
choice!(StatusItem { Weather, Privacy, Keyboard, Language, Network, Volume, Battery, Clock, Bell, Screenshot, Settings, TaskManager, Desktop });
impl StatusItem {
    pub fn key(self) -> &'static str {
        match self {
            StatusItem::Weather => "weather",
            StatusItem::Privacy => "privacy",
            StatusItem::Keyboard => "keyboard",
            StatusItem::Language => "language",
            StatusItem::Network => "network",
            StatusItem::Volume => "volume",
            StatusItem::Battery => "battery",
            StatusItem::Clock => "clock",
            StatusItem::Bell => "bell",
            StatusItem::Screenshot => "screenshot",
            StatusItem::Settings => "settings",
            StatusItem::TaskManager => "task-manager",
            StatusItem::Desktop => "desktop",
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|item| item.key() == key)
    }
}
choice!(WidgetAction { Panel, Settings, TaskManager });
choice!(GroupMode { Legacy, App, Profile, Window });
choice!(ClickAction { Cycle, Recent, List });
choice!(Indicator { Line, Dot, Highlight, Outline, Off });
choice!(HomeMode { Greeting, Icon, Activity, Hidden });
choice!(HomeIdle { Greeting, Date, Clock, Custom });
choice!(Popups { Tray, Center, Off });
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl, Vi });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Media,
    Timer,
    Wallpaper,
    Tray,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Media,
        Island::Timer,
        Island::Tray,
    ];
    pub fn system(self) -> bool {
        matches!(self, Island::Tray | Island::Status)
    }
    /// The bar itself and the status controls are always present.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

/// Settings format version, for one-time migrations of saved settings.
const CONFIG_VERSION: u8 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Format version of the saved settings. Missing in files written before 1.0.19.
    pub schema: u8,
    pub general: General,
    pub context: crate::context::Rules,
    pub presets: BTreeMap<String, crate::preset::Preset>,
    pub look: Look,
    pub bar: Bar,
    pub tray: SystemTray,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            schema: CONFIG_VERSION,
            general: General::default(),
            context: Default::default(),
            presets: Default::default(),
            look: Look::default(),
            bar: Bar::default(),
            tray: SystemTray::default(),
            home: Home::default(),
            weather: WeatherCfg::default(),
            search: SearchCfg::default(),
            alerts: Alerts::default(),
            games: Games::default(),
            feeds: Feeds::default(),
            ai: Ai::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    pub surfaces: crate::appearance::Surfaces,
    pub recent: Vec<String>,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    /// Zero follows the motion speed preset.
    pub panel_ms: u16,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub alignment: Alignment,
    /// Use the centre of Start and the app buttons as the anchor when there is room.
    pub center_apps: bool,
    pub spacing: u8,
    pub geometry: Geometry,
    pub widgets: Widgets,
    pub home_tile: HomeTile,
    pub grouping: Grouping,
    pub buttons: AppButtons,
    pub compact_widgets: bool,
    pub lock_order: bool,
    /// Includes widgets switched off after arranging them, so they return to their slots.
    pub order: Vec<Island>,
    pub hidden_widgets: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    /// The search box right of Start on the bar.
    pub search_box: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geometry {
    pub shape: BarShape,
    pub stretch: bool,
    pub wrap_widgets: bool,
    pub height: u8,
    pub margin: u8,
    pub padding: u8,
    pub icon_gap: u8,
    pub start_size: u8,
    pub vertical: Vertical,
    pub offset: i16,
    pub width: u8,
    pub locked: Vec<Island>,
    pub priority: BTreeMap<Island, Priority>,
    pub anchors: BTreeMap<Island, Alignment>,
    pub min_width: BTreeMap<Island, u16>,
    pub max_width: BTreeMap<Island, u16>,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            shape: BarShape::Divided,
            stretch: false,
            wrap_widgets: false,
            height: 40,
            margin: 8,
            padding: 5,
            icon_gap: 14,
            start_size: 26,
            vertical: Vertical::Center,
            offset: 0,
            width: 100,
            locked: vec![],
            priority: BTreeMap::new(),
            anchors: BTreeMap::new(),
            min_width: BTreeMap::new(),
            max_width: BTreeMap::new(),
        }
    }
}

impl Geometry {
    pub fn repair(&mut self) {
        self.height = self.height.clamp(32, 72);
        self.margin = self.margin.min(40);
        self.padding = self.padding.min(24);
        self.icon_gap = self.icon_gap.clamp(2, 32);
        self.start_size = self.start_size.clamp(14, 40);
        self.offset = self.offset.clamp(-500, 500);
        self.width = self.width.clamp(35, 100);
        for w in self.min_width.values_mut().chain(self.max_width.values_mut()) {
            *w = (*w).min(600);
        }
        self.locked.sort_unstable();
        self.locked.dedup();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Widgets {
    pub rate: Rate,
    pub adapter: String,
    pub up: String,
    pub down: String,
    pub stacked: bool,
    pub fixed_width: bool,
    pub average: u8,
    pub quiet_kb: u16,
    pub interval: u8,
    pub cpu: Gauge,
    pub memory: Gauge,
    pub cpu_threshold: u8,
    pub memory_threshold: u8,
    pub drive: String,
    pub drive_letter: bool,
    pub hide_absent: bool,
    pub low_space: u16,
    pub space_gb: bool,
    pub hide_ai: bool,
    pub reset_time: bool,
    pub cover: bool,
    pub progress: bool,
    pub transport: bool,
    pub remaining: bool,
    pub keep_timer: bool,
    pub keep_paused: bool,
    pub actions: BTreeMap<Island, WidgetAction>,
}
impl Default for Widgets {
    fn default() -> Self {
        Self {
            rate: Rate::Auto,
            adapter: String::new(),
            up: String::new(),
            down: String::new(),
            stacked: false,
            fixed_width: false,
            average: 1,
            quiet_kb: 0,
            interval: 2,
            cpu: Gauge::Auto,
            memory: Gauge::Auto,
            cpu_threshold: 80,
            memory_threshold: 80,
            drive: String::new(),
            drive_letter: false,
            hide_absent: false,
            low_space: 10,
            space_gb: false,
            hide_ai: false,
            reset_time: false,
            cover: true,
            progress: true,
            transport: true,
            remaining: false,
            keep_timer: false,
            keep_paused: true,
            actions: BTreeMap::new(),
        }
    }
}

/// Shell shortcuts are launch targets. Presentation choices are keyed by persistent group ids.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Grouping {
    pub chrome: GroupMode,
    pub edge: GroupMode,
    pub brave: GroupMode,
    pub separate_windows: bool,
    pub overrides: BTreeMap<String, GroupMode>,
    pub aliases: BTreeMap<String, String>,
    /// Persistent app or profile key to the user's local icon folder.
    pub folders: BTreeMap<String, String>,
    pub colors: BTreeMap<String, String>,
    pub links: BTreeMap<String, String>,
    pub order: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppButtons {
    pub badges: bool,
    pub counts: bool,
    pub click: ClickAction,
    pub minimize_active: bool,
    pub wheel: bool,
    pub middle_disabled: bool,
    pub middle_current: bool,
    pub indicator: Indicator,
    pub active_color: String,
    pub open_color: String,
    pub minimized_color: String,
    pub alert_color: String,
    pub indicator_width: u8,
    pub indicator_height: u8,
    pub hover_ms: u16,
    pub zoom: u8,
    pub reach: u16,
    pub indicator_gap: u8,
    pub previews: bool,
    pub thumbnail_size: u16,
}

impl Default for AppButtons {
    fn default() -> Self {
        Self {
            badges: true,
            counts: false,
            click: ClickAction::Cycle,
            minimize_active: true,
            wheel: false,
            middle_disabled: false,
            middle_current: false,
            indicator: Indicator::Line,
            active_color: String::new(),
            open_color: String::new(),
            minimized_color: String::new(),
            alert_color: String::new(),
            indicator_width: 16,
            indicator_height: 3,
            hover_ms: 450,
            zoom: 40,
            reach: 92,
            indicator_gap: 2,
            previews: true,
            thumbnail_size: 230,
        }
    }
}

/// Home stays in the saved order even when its button is absent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeTile {
    pub mode: HomeMode,
    pub previous: HomeMode,
    pub idle: HomeIdle,
    pub text: String,
    pub show_name: bool,
    pub panel_name: bool,
    pub transient: Popups,
    pub volume_ms: u16,
    pub player: bool,
    pub paused: bool,
    pub timer: bool,
    pub events: bool,
    pub agents: bool,
}
impl Default for HomeTile {
    fn default() -> Self {
        Self {
            mode: HomeMode::Hidden,
            previous: HomeMode::Icon,
            idle: HomeIdle::Greeting,
            text: String::new(),
            show_name: true,
            panel_name: true,
            transient: Popups::Tray,
            volume_ms: 1500,
            player: true,
            paused: true,
            timer: true,
            events: true,
            agents: true,
        }
    }
}
impl HomeTile {
    pub fn select(&mut self, mode: HomeMode) {
        if self.mode != HomeMode::Hidden {
            self.previous = self.mode;
        }
        self.mode = mode;
    }
    pub fn toggle(&mut self) {
        self.select(if self.mode != HomeMode::Hidden {
            HomeMode::Hidden
        } else if self.previous == HomeMode::Hidden {
            HomeMode::Greeting
        } else {
            self.previous
        });
    }
}

impl Bar {
    pub const SPACING_MIN: u8 = 2;
    pub const SPACING_MAX: u8 = 20;
    /// Room kept for the search box right of Start.
    pub const SEARCH_SLOT: f32 = 158.0;

    pub fn height(&self) -> f32 {
        (self.geometry.height as f32).max(self.icon_size + 8.0).max(self.geometry.start_size as f32 + 6.0)
    }
    pub fn home_height(&self) -> f32 {
        self.height() + if self.geometry.shape == BarShape::Islands { 6.0 } else { 0.0 }
    }
    pub fn app_slot(&self) -> f32 {
        (self.icon_size.max(28.0) + self.geometry.icon_gap as f32).max(32.0)
    }
    pub fn start_slot(&self) -> f32 {
        self.app_slot().max(self.geometry.start_size as f32 + 6.0)
    }
    pub fn app_pad(&self) -> f32 {
        2.0 * self.geometry.padding as f32 + self.start_slot()
    }
    /// The search box is switched on and has room; on a narrow bar it gives way to apps and widgets.
    pub fn search_shown(&self, width: f32) -> bool {
        self.search_box && width >= 1024.0
    }
    pub fn locked(&self, i: Island) -> bool {
        self.geometry.locked.contains(&i)
    }

    pub fn shows(&self, i: Island) -> bool {
        self.order.contains(&i) && !self.hidden_widgets.contains(&i)
    }

    pub fn toggle_widget(&mut self, i: Island) {
        if i.fixed() || i.system() {
            return;
        }
        if self.shows(i) {
            self.hidden_widgets.push(i);
        } else if self.order.contains(&i) {
            self.hidden_widgets.retain(|w| *w != i);
        } else {
            // Keep a trailing clock and tray together when enabling a widget for the first time.
            let at = self.order.iter().rposition(|w| !w.system()).map_or(0, |p| p + 1);
            self.order.insert(at, i);
        }
    }

    /// The same order is used by the bar, the drag preview and Settings.
    pub fn arranged(&self, pin_tray: bool) -> Vec<Island> {
        let mut order: Vec<_> = self.order.iter().copied().filter(|i| !self.hidden_widgets.contains(i)).collect();
        if pin_tray {
            order.retain(|i| !i.system());
            order.extend([Island::Tray, Island::Status]);
        } else if !order.contains(&Island::Tray) {
            let at = order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            order.insert(at, Island::Tray);
        }
        order
    }

    /// Move by identity, even if a smaller monitor has omitted some widgets.
    pub fn move_to(&mut self, item: Island, target: Island) {
        if item == target || self.locked(item) {
            return;
        }
        self.ensure_tray();
        let index = |i| self.order.iter().position(|o| *o == i);
        let (Some(from), Some(to)) = (index(item), index(target)) else { return };
        // A locked tile stays in its slot. Moving across it swaps the nearest
        // movable slots, in either direction, including moves via the keyboard.
        let slots: Vec<_> = self.order.iter().enumerate().filter_map(|(n, &i)| (!self.locked(i)).then_some(n)).collect();
        let Some(start) = slots.iter().position(|&n| n == from) else { return };
        let end = if from < to { slots.iter().position(|&n| n >= to) } else { slots.iter().rposition(|&n| n <= to) };
        let Some(end) = end else { return };
        if start < end {
            for i in start..end {
                self.order.swap(slots[i], slots[i + 1]);
            }
        } else {
            for i in (end..start).rev() {
                self.order.swap(slots[i], slots[i + 1]);
            }
        }
    }

    /// Restore relative positions without changing which widgets the user enabled.
    pub fn reset_order(&mut self) {
        use Island::*;
        let default = [Disk, Network, Memory, Cpu, Github, ScreenTime, Wallpaper, Media, Timer, Pill, Apps, Ai, Tray, Status];
        self.order.sort_by_key(|i| default.iter().position(|d| d == i));
    }

    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            self.ensure_tray();
        }
    }
    fn ensure_tray(&mut self) {
        if !self.order.contains(&Island::Tray) {
            let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
            self.order.insert(at, Island::Tray);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemTray {
    pub icon_size: u8,
    pub icon_gap: u8,
    pub rows: u8,
    pub arrow_last: bool,
    pub attention: Vec<String>,
    pub attention_seconds: u8,
    pub max_pins: u8,
    pub volume_step: u8,
    pub corner: u8,
    pub date: DayLabel,
    pub second_zone: bool,
    pub utc_offset: i8,
    pub buttons: Vec<StatusItem>,
    /// Status buttons moved off the dock into the hidden-icons panel.
    pub hidden_buttons: Vec<StatusItem>,
    pub align_right: bool,
    pub chevron: bool,
    pub columns: usize,
    /// Saved order in the overflow, including apps which are temporarily closed.
    pub order: Vec<String>,
    pub language: bool,
    pub touch_keyboard: bool,
    pub network: bool,
    pub volume: bool,
    pub battery: bool,
    pub battery_percent: bool,
    pub privacy: bool,
    pub clock: bool,
    pub two_rows: bool,
    pub seconds: bool,
    pub bell: bool,
    pub show_desktop: bool,
}

impl SystemTray {
    pub fn cell(&self) -> f32 {
        (self.icon_size + self.icon_gap).max(24) as f32
    }
}
impl Default for SystemTray {
    fn default() -> Self {
        Self {
            icon_size: 16,
            icon_gap: 16,
            rows: 6,
            arrow_last: false,
            attention: vec![],
            attention_seconds: 15,
            max_pins: 0,
            volume_step: 2,
            corner: 8,
            date: DayLabel::System,
            second_zone: false,
            utc_offset: 0,
            buttons: StatusItem::ALL.to_vec(),
            hidden_buttons: vec![],
            align_right: false,
            chevron: true,
            columns: 6,
            order: vec![],
            language: true,
            touch_keyboard: false,
            network: true,
            volume: true,
            battery: true,
            battery_percent: true,
            privacy: true,
            clock: true,
            two_rows: true,
            seconds: true,
            bell: true,
            show_desktop: true,
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Vi,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        use crate::appearance::{Finish, Paint, Surfaces};
        let surfaces = Surfaces {
            all: Finish {
                material: Some(Glass::Wallpaper),
                paint: Some(Paint::Custom),
                color: Some("#131820".into()),
                gradient: Some(false),
                border: Some(1),
                border_color: Some("#FFFFFF".into()),
                border_opacity: Some(12),
                highlight: Some(0),
                ..Default::default()
            },
            taskbar: Finish { wallpaper_fallback: Some(true), paint: Some(Paint::Custom), color: Some("#131820".into()), opacity: Some(56), ..Default::default() },
            panels: Finish { opacity: Some(82), ..Default::default() },
            ..Default::default()
        };
        Self {
            theme: Theme::Light,
            glass: Glass::Live,
            surfaces,
            recent: vec!["#131820".into(), "#112039".into(), "#101c32".into(), "#f3f6fc".into()],
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            panel_ms: 0,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            alignment: Alignment::Center,
            center_apps: false,
            spacing: 8,
            geometry: Geometry::default(),
            widgets: Default::default(),
            home_tile: HomeTile::default(),
            grouping: Grouping::default(),
            buttons: AppButtons::default(),
            compact_widgets: false,
            lock_order: true,
            order: vec![Disk, Memory, Cpu, Pill, Apps, Ai, Wallpaper, ScreenTime, Media, Status, Tray],
            hidden_widgets: vec![Disk, Ai, Cpu, Memory, ScreenTime, Wallpaper, Media],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Covered,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            search_box: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Validate smaller subtrees when a single nested setting is broken.
            fn recover<T: for<'a> Deserialize<'a>>(root: &mut toml::Value, path: &mut Vec<String>, source: &toml::Table) {
                for (key, value) in source {
                    let destination = path.iter().fold(&mut *root, |v, k| v.get_mut(k).unwrap());
                    destination.as_table_mut().unwrap().insert(key.clone(), value.clone());
                    if root.clone().try_into::<T>().is_ok() {
                        continue;
                    }
                    let destination = path.iter().fold(&mut *root, |v, k| v.get_mut(k).unwrap()).as_table_mut().unwrap();
                    destination.remove(key);
                    if let Some(children) = value.as_table().filter(|_| path.len() < 8) {
                        destination.insert(key.clone(), toml::Value::Table(toml::Table::new()));
                        if root.clone().try_into::<T>().is_ok() {
                            path.push(key.clone());
                            recover::<T>(root, path, children);
                            path.pop();
                        } else {
                            path.iter().fold(&mut *root, |v, k| v.get_mut(k).unwrap()).as_table_mut().unwrap().remove(key);
                        }
                    }
                }
            }
            let mut good = toml::Value::Table(toml::Table::new());
            if let Some(table) = v.as_table() {
                recover::<T>(&mut good, &mut Vec::new(), table);
            }
            good.try_into().unwrap_or_default()
        }
        let schema = t.get("schema").and_then(|v| v.as_integer()).unwrap_or(0);
        let mut c = Config {
            schema: CONFIG_VERSION,
            general: section(&t, "general"),
            context: section(&t, "context"),
            presets: section(&t, "presets"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            tray: section(&t, "tray"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        c.repair();
        // 0.5.0 pinned the tray by default, overriding its (often first) saved position.
        // Centre that same visible sequence as a unit on the first load of an older bar.
        if c.tray.align_right && t.get("bar").is_some_and(|b| b.get("order").is_some() && b.get("alignment").is_none()) {
            c.bar.order.retain(|i| !i.system());
            c.bar.order.extend([Island::Tray, Island::Status]);
            c.tray.align_right = false;
        }
        // 1.0.19 made seconds on by default; older files still carry the old default off.
        if schema < 1 {
            c.tray.seconds = true;
        }
        c
    }
    pub fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        seen.clear();
        self.bar.hidden_widgets.retain(|i| !i.fixed() && !i.system() && self.bar.order.contains(i) && seen.insert(*i));
        self.bar.geometry.repair();
        self.bar.home_tile.volume_ms = self.bar.home_tile.volume_ms.clamp(500, 8000);
        self.look.panel_ms = self.look.panel_ms.min(800);
        self.context.repair();
        let w = &mut self.bar.widgets;
        w.interval = w.interval.clamp(1, 10);
        w.average = w.average.clamp(1, 15);
        w.quiet_kb = w.quiet_kb.min(1024);
        w.cpu_threshold = w.cpu_threshold.clamp(10, 100);
        w.memory_threshold = w.memory_threshold.clamp(10, 100);
        w.low_space = w.low_space.min(if w.space_gb { 500 } else { 100 });
        w.drive = w.drive.chars().filter(char::is_ascii_alphabetic).take(1).collect::<String>().to_ascii_uppercase();
        let buttons = &mut self.bar.buttons;
        buttons.indicator_width = buttons.indicator_width.clamp(4, 28);
        buttons.indicator_height = buttons.indicator_height.clamp(1, 6);
        buttons.hover_ms = buttons.hover_ms.clamp(80, 1500);
        buttons.zoom = buttons.zoom.clamp(5, 90);
        buttons.reach = buttons.reach.clamp(30, 200);
        buttons.indicator_gap = buttons.indicator_gap.min(10);
        buttons.thumbnail_size = buttons.thumbnail_size.clamp(144, 320);
        self.bar.grouping.folders.retain(|key, name| !name.trim().is_empty() && !key.starts_with("window:") && !key.starts_with("unknown:"));
        self.bar.grouping.order.retain(|id| !id.is_empty() && !id.starts_with("window:"));
        self.bar.spacing = self.bar.spacing.clamp(Bar::SPACING_MIN, Bar::SPACING_MAX);
        self.tray.columns = self.tray.columns.clamp(3, 8);
        let tray = &mut self.tray;
        tray.attention_seconds = tray.attention_seconds.clamp(3, 60);
        tray.attention.retain(|key| !key.is_empty() && !self.bar.tray_pins.contains(key));
        tray.attention.sort_unstable();
        tray.attention.dedup();
        tray.max_pins = tray.max_pins.min(24);
        tray.icon_size = tray.icon_size.clamp(12, 28);
        tray.icon_gap = tray.icon_gap.clamp(4, 22);
        tray.rows = tray.rows.clamp(1, 12);
        tray.volume_step = tray.volume_step.clamp(1, 10);
        tray.corner = tray.corner.clamp(3, 24);
        tray.utc_offset = tray.utc_offset.clamp(-12, 14);
        let had_task_manager = tray.buttons.contains(&StatusItem::TaskManager);
        let had_screenshot = tray.buttons.contains(&StatusItem::Screenshot);
        let had_settings = tray.buttons.contains(&StatusItem::Settings);
        let mut buttons = vec![];
        for &button in tray.buttons.iter().chain(StatusItem::ALL) {
            if !buttons.contains(&button) {
                buttons.push(button);
            }
        }
        if !had_task_manager {
            if let (Some(task), Some(desk)) = (buttons.iter().position(|b| *b == StatusItem::TaskManager), buttons.iter().position(|b| *b == StatusItem::Desktop)) {
                if task > desk {
                    let task = buttons.remove(task);
                    buttons.insert(desk, task);
                }
            }
        }
        if !had_screenshot {
            if let (Some(shot), Some(task)) = (buttons.iter().position(|b| *b == StatusItem::Screenshot), buttons.iter().position(|b| *b == StatusItem::TaskManager)) {
                if shot > task {
                    let shot = buttons.remove(shot);
                    buttons.insert(task, shot);
                }
            }
        }
        if !had_settings {
            if let (Some(settings), Some(task)) = (buttons.iter().position(|b| *b == StatusItem::Settings), buttons.iter().position(|b| *b == StatusItem::TaskManager)) {
                if settings > task {
                    let settings = buttons.remove(settings);
                    buttons.insert(task, settings);
                }
            }
        }
        tray.buttons = buttons;
        let mut hidden = vec![];
        for &button in &tray.hidden_buttons {
            if tray.buttons.contains(&button) && !hidden.contains(&button) {
                hidden.push(button);
            }
        }
        tray.hidden_buttons = hidden;
        for list in [&mut self.bar.tray_pins, &mut self.tray.order] {
            let mut seen = std::collections::HashSet::new();
            list.retain(|key| !key.is_empty() && seen.insert(key.clone()));
        }
        if !self.bar.tray_pins.is_empty() {
            self.bar.ensure_tray();
        }
        self.look.surfaces.repair();
        self.look.recent.retain(|h| Color::parse(h).is_some());
        self.look.recent.truncate(8);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        // Make a one-time rollback copy before replacing a pre-0.6 configuration.
        if path.file_name() == Some(std::ffi::OsStr::new("config.toml")) && path.exists() {
            let backup = path.with_file_name("backups").join("config-before-0.6.toml");
            if !backup.exists() {
                let original = std::fs::read(path)?;
                let legacy = std::str::from_utf8(&original)
                    .ok()
                    .and_then(|v| v.trim_start_matches('\u{feff}').parse::<toml::Table>().ok())
                    .is_some_and(|t| t.get("bar").is_some_and(|b| b.get("home_tile").is_none()));
                if legacy {
                    crate::store::write_atomic(&backup, &original)?;
                }
            }
        }
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_over_a_locked_tile_works_in_both_directions() {
        use Island::*;
        let mut c = Config::default();
        c.bar.order = vec![Pill, Apps, Disk, Network, Cpu, Tray, Status];
        c.bar.geometry.locked = vec![Network];
        c.bar.move_to(Cpu, Network);
        assert_eq!(c.bar.order, [Pill, Apps, Cpu, Network, Disk, Tray, Status]);
        c.bar.move_to(Cpu, Network);
        assert_eq!(c.bar.order, [Pill, Apps, Disk, Network, Cpu, Tray, Status]);
        c.bar.move_to(Disk, Cpu);
        c.bar.home_tile.select(HomeMode::Hidden);
        c.bar.grouping.folders.insert("Code".into(), "Dev".into());
        c.bar.geometry.wrap_widgets = true;
        c.repair();
        let restored = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(restored, c);
        assert_eq!(restored.bar.order, [Pill, Apps, Cpu, Network, Disk, Tray, Status]);
    }
    #[test]
    fn bad_nested_values_are_repaired_in_isolation() {
        let cfg = Config::parse(
            r#"
        [bar.home_tile]
        mode="hidden"
        show_name="oops"
        [bar.widgets]
        cpu="chart"
        average=true
        [look.surfaces.taskbar]
        opacity=56
        color=77
        "#,
        );
        assert_eq!(cfg.bar.home_tile.mode, HomeMode::Hidden);
        assert_eq!(cfg.bar.widgets.cpu, Gauge::Chart);
        assert_eq!(cfg.bar.widgets.average, 1);
        assert_eq!(cfg.look.surfaces.taskbar.opacity, Some(56));
    }

    #[test]
    fn old_configs_get_clock_seconds_once_and_keep_the_new_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false\n[tray]\nseconds = false\n");
        assert!(c.tray.seconds && c.schema == CONFIG_VERSION);
        c.tray.seconds = false;
        let again = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(!again.tray.seconds);
    }

    #[test]
    fn the_search_box_can_be_switched_off_and_stays_off() {
        let mut c = Config::default();
        assert!(c.bar.search_box && c.bar.search_shown(1920.0));
        c.bar.search_box = false;
        assert!(!c.bar.search_shown(1920.0));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        assert!(!Config::parse("[bar]\nsearch_box = false").bar.search_box);
        // Old files without the field keep showing it, and a narrow bar still hides it.
        assert!(Config::parse("[bar]\nmagnify = true").bar.search_box);
        assert!(!c.bar.search_shown(1024.0) && !Config::default().bar.search_shown(900.0));
    }

    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn the_legacy_pinned_row_stays_in_visual_order_when_centred() {
        use Island::*;
        let mut c = Config::parse(
            r#"
            [general]
            language = "en"
            size = "small"
            [bar]
            order = ["tray", "status", "pill", "apps", "disk", "network", "cpu", "memory", "ai"]
            hidden_widgets = []
            icon_size = 24.0
            [tray]
            align_right = true
        "#,
        );
        assert_eq!(c.bar.alignment, Alignment::Center);
        assert!(!c.tray.align_right);
        assert_eq!(c.bar.arranged(false), [Pill, Apps, Disk, Network, Cpu, Memory, Ai, Tray, Status]);
        assert_eq!((c.general.language, c.general.size, c.bar.icon_size), (Lang::En, Size::Small, 24.0));
        c.bar.move_to(Cpu, Disk);
        c.bar.toggle_widget(Network);
        c.tray.align_right = true;
        c.general.language = Lang::Vi;
        c.bar.spacing = 16;
        c.bar.alignment = Alignment::Right;
        let mut read = Config::parse(&toml::to_string(&c).unwrap());
        assert_eq!(read, c);
        assert_eq!(read.bar.arranged(true), [Pill, Apps, Cpu, Disk, Memory, Ai, Tray, Status]);
        read.bar.toggle_widget(Network);
        assert_eq!(read.bar.arranged(false), [Pill, Apps, Cpu, Disk, Network, Memory, Ai, Tray, Status]);
    }

    #[test]
    fn hidden_tiles_and_a_docked_tray_restore_their_places() {
        use Island::*;
        let mut c = Config::parse(
            r#"
            [bar]
            alignment = "left"
            spacing = 88
            order = ["status", "pill", "apps", "disk", "cpu"]
            hidden_widgets = ["status", "apps", "cpu", "cpu", "network"]
            [tray]
            align_right = true
        "#,
        );
        assert_eq!(c.bar.spacing, Bar::SPACING_MAX);
        assert_eq!(c.bar.hidden_widgets, [Cpu]);
        assert_eq!(c.bar.arranged(true), [Pill, Apps, Disk, Tray, Status]);
        c.bar.move_to(Disk, Pill);
        assert_eq!(c.bar.arranged(false), [Tray, Status, Disk, Pill, Apps]);
        c.bar.move_to(Tray, Apps);
        assert_eq!(c.bar.arranged(false), [Status, Disk, Pill, Apps, Tray]);
        c.bar.reset_order();
        assert_eq!(c.bar.arranged(false), [Disk, Pill, Apps, Tray, Status]);
        c.bar.toggle_widget(Cpu);
        c.bar.toggle_widget(Network);
        assert_eq!(c.bar.arranged(false), [Disk, Cpu, Pill, Apps, Network, Tray, Status]);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn status_settings_button_is_migrated_before_task_manager() {
        let c = Config::parse("[tray]\nbuttons = [\"clock\", \"screenshot\", \"task-manager\", \"desktop\"]\n");
        let pos = |item| c.tray.buttons.iter().position(|b| *b == item).unwrap();
        assert_eq!(pos(StatusItem::Settings) + 1, pos(StatusItem::TaskManager));
        let round = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(round.tray.buttons, c.tray.buttons);
        let mut custom = c;
        custom.tray.buttons.retain(|b| *b != StatusItem::Settings);
        custom.tray.buttons.push(StatusItem::Settings);
        let saved = Config::parse(&toml::to_string_pretty(&custom).unwrap());
        assert_eq!(saved.tray.buttons.last(), Some(&StatusItem::Settings));
    }
}
