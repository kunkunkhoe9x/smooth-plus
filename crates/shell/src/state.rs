//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, HomeMode, Island, Popups};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Overflow,
    Keyboard,
    Calendar,
    Notifications,
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    Group(String),
    Folder(String),
    PutInFolder(String),
    StartApp(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    Tile(Island),
    Network,
    Volume,
    Battery,
    Clock,
    Power,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Apps,
    Widgets,
    Context,
    SystemTray,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 15] = [
        Page::General,
        Page::Look,
        Page::Bar,
        Page::Apps,
        Page::Widgets,
        Page::SystemTray,
        Page::Context,
        Page::Home,
        Page::Search,
        Page::Alerts,
        Page::Keys,
        Page::Ai,
        Page::Feeds,
        Page::Privacy,
        Page::About,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Hex(crate::editor::Swatch),
    Number(crate::editor::Control),
    PresetName,
    FindSetting,
    FindApp,
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    HomeText,
    Alias,
    BadgeColor,
    FolderName,
    DisplayColor(isize),
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Adjust(crate::editor::Control),
    HoverDelay,
    IndicatorWidth,
    IndicatorHeight,
    Thumbnail,
    IconSize,
    Spacing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    Design(crate::editor::Command),
    None,
    Open(What),
    Toggle(What),
    Close,
    CloseSettings,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    EditButton(String),
    LinkProfile(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    /// Type into the search box on the bar.
    SearchBar,
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Keyboard(os::keyboard::Profile),
    TouchKeyboard,
    Desktop,
    /// Press Caps Lock + Ctrl + Alt + S for the screenshot tool.
    Screenshot,
    WindowsNotifications,
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    /// Pick up a row in the taskbar settings or choose its destination.
    Arrange(Island),
    BalanceApps,
    Set(Change),
    Autostart(bool),
    ClaudeSetup,
    /// Ask for a new version now.
    LookForUpdate,
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Update,
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    Next(usize),
    Idle,
}

pub struct State {
    pub editor: crate::editor::Editor,
    pub displays: Vec<crate::context::DisplayInfo>,
    pub maximized: HashSet<isize>,
    pub pending_max: HashSet<isize>,
    pub scheduled: Option<bool>,
    pub missed_keys: Vec<u8>,
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    /// The fixed order of each app's window previews, so switching between them does not move them under the pointer.
    pub preview_order: HashMap<String, Vec<isize>>,
    /// The last picture of each window while it was visible, shown when it is minimized.
    pub snapshots: RefCell<HashMap<isize, Rc<Bitmap>>>,
    pub groups: smooth_core::groups::Groups,
    pub editing_button: Option<String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,
    pub keyboards: os::keyboard::Keyboards,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub ram: VecDeque<f32>,
    pub cpu_hot: bool,
    pub ram_hot: bool,
    pub adapters: Vec<(u32, String)>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,
    pub tray_alerts: HashMap<String, Instant>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    /// Apps opened through Smooth, newest first: app id and time in seconds since 1970.
    pub recent_apps: Vec<(String, i64)>,
    /// What Windows remembers opening (UserAssist), read when Start opens.
    pub opened_apps: Vec<(String, i64)>,
    /// The search box on the bar has the keyboard.
    pub bar_search: bool,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub calendar_month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    /// The source and current destination of a move in Settings. Only a drop changes the file.
    pub arranging: Option<(Island, Island)>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub claude_ready: bool,
    pub autostart: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            editor: Default::default(),
            displays: vec![],
            maximized: HashSet::new(),
            pending_max: HashSet::new(),
            scheduled: None,
            missed_keys: vec![],
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            preview_order: Default::default(),
            snapshots: Default::default(),
            groups: Default::default(),
            editing_button: None,
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            keyboards: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            ram: Default::default(),
            cpu_hot: false,
            ram_hot: false,
            adapters: vec![],
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            tray: vec![],
            tray_alerts: HashMap::new(),
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            recent_apps: vec![],
            opened_apps: vec![],
            bar_search: false,
            timer: None,
            tab: Tab::Stash,
            day: Date::of(now),
            month: false,
            calendar_month: true,
            drafts: Default::default(),
            field: None,
            arranging: None,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            claude_ready: false,
            autostart: false,
        }
    }
    pub fn tray_icons(&self, width: f32) -> smooth_core::tray::Icons {
        // The arrow always has its own slot. A narrower screen must still reach every pin.
        let cell = self.cfg.tray.cell();
        let limit = self.cfg.tray.max_pins;
        let capacity = ((width * 0.18 / cell) as usize).saturating_sub(1).min(((width - 620.0) / cell) as usize);
        let capacity = if limit > 0 { capacity.min(limit as usize) } else { capacity };
        let live = self.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(n, i)| (n, i.pin_key.as_str()));
        let now = Instant::now();
        smooth_core::tray::Icons::with_attention(&self.cfg, live, capacity, |k| self.tray_alerts.get(k).is_some_and(|&t| t > now))
    }
    pub fn quiet(&self) -> bool {
        self.cfg.alerts.do_not_disturb || self.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none())
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    /// Remember that an app from the list of all apps was opened just now.
    pub fn touch_app(&mut self, id: &str) {
        if id.is_empty() || !self.apps.iter().any(|a| a.id == id) {
            return;
        }
        let now = os::util::now();
        self.recent_apps.retain(|(k, _)| k != id);
        self.recent_apps.insert(0, (id.to_string(), now));
        self.recent_apps.truncate(32);
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// The text a field shows, including what an input method is still composing.
    pub fn shown_draft(&self, f: Field) -> String {
        self.drafts.get(&f).map_or(String::new(), |t| t.display_text())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let key = self.groups.buttons.get(key).map_or(key, |button| {
            if self.cfg.context.presentation {
                if let Some(browser) = button.browser {
                    // Keep profile avatars out of the taskbar and the window switcher.
                    return match browser {
                        smooth_core::groups::Browser::Chrome => "Chrome",
                        smooth_core::groups::Browser::Edge => "MSEdge",
                        smooth_core::groups::Browser::Brave => "Brave",
                    };
                }
            }
            self.cfg.bar.icons.get(&button.key).unwrap_or(&button.icon)
        });
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        if !id.is_empty() {
            let mut matches = self.wins.iter().filter(|w| w.aumid.eq_ignore_ascii_case(id)).filter_map(|w| self.owner.get(&w.hwnd));
            if let Some(first) = matches.next() {
                if matches.all(|other| other == first) {
                    return first.clone();
                }
            }
        }
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn button_key<'a>(&'a self, id: &'a str) -> &'a str {
        self.groups.buttons.get(id).map_or(id, |b| &b.key)
    }
    pub fn can_end(&self, id: &str, monitor: isize) -> bool {
        let local = self.own_only(monitor);
        let owns = |w: &os::wins::Win| (!local || w.monitor == monitor) && self.owner.get(&w.hwnd).is_some_and(|o| o == id);
        !self.wins.iter().filter(|w| owns(w)).any(|w| self.wins.iter().any(|other| other.pid == w.pid && !owns(other)))
            && !self.groups.buttons.get(id).is_some_and(|b| b.browser.is_some() || b.profile)
    }
    pub fn target(&self, id: &str) -> Option<String> {
        if let Some(b) = self.groups.buttons.get(id) {
            return b.launch.clone();
        }
        if ["window:", "hosted:", "unknown:", "browser:", "profile:", "folder:"].iter().any(|p| id.starts_with(p)) {
            return None;
        }
        Some(id.to_string())
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(name) = id.strip_prefix("folder:") {
            return if self.cfg.context.presentation { smooth_core::i18n::tr("Icon folder").into() } else { name.into() };
        }
        let key = self.button_key(id);
        if self.cfg.context.presentation {
            if let Some(browser) = self.groups.buttons.get(id).and_then(|b| b.browser) {
                return browser.name().into();
            }
        } else if let Some(name) = self.cfg.bar.grouping.aliases.get(key) {
            return name.clone();
        }
        let mut id = id;
        if let Some(button) = self.groups.buttons.get(id) {
            if let Some(browser) = button.browser {
                if !button.badge.is_empty() {
                    return format!("{} · {} {}", browser.name(), smooth_core::i18n::tr("Profile"), button.badge);
                }
                if button.key.starts_with("browser:") {
                    return browser.name().into();
                }
            }
            id = &button.icon;
        }
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && self.display(monitor).and_then(|d| d.local_apps).unwrap_or(b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen, before collapsing user-created folders.
    pub fn members_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    pub fn folder_on(&self, name: &str, monitor: isize) -> Vec<Task> {
        let folders = &self.cfg.bar.grouping.folders;
        self.members_on(monitor).into_iter().filter(|t| folders.get(self.button_key(&t.id)).is_some_and(|v| v == name)).collect()
    }
    /// A folder occupies the first member's position without changing the pin order.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        let tasks = self.members_on(monitor);
        let folders = &self.cfg.bar.grouping.folders;
        if folders.is_empty() {
            return tasks;
        }
        let mut result: Vec<Task> = Vec::with_capacity(tasks.len());
        for mut task in tasks {
            if let Some(name) = folders.get(self.button_key(&task.id)) {
                task.id = format!("folder:{name}");
                if let Some(folder) = result.iter_mut().find(|b| b.id == task.id) {
                    folder.windows.append(&mut task.windows);
                    folder.pinned |= task.pinned;
                    continue;
                }
            }
            result.push(task);
        }
        result
    }
    /// The same membership as members_on, in front-to-back order. A local pin with no
    /// windows must never close or minimize an instance on another monitor.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let local = self.own_only(monitor);
        self.wins.iter().filter(|w| (!local || w.monitor == monitor) && self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect()
    }
    /// The windows of an app in the fixed order its previews keep while the pointer switches between them.
    pub fn preview_windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let mut list = self.windows_on(id, monitor);
        if let Some(order) = self.preview_order.get(id) {
            let rank = |h: isize| order.iter().position(|x| *x == h).unwrap_or(usize::MAX);
            list.sort_by_key(|w| rank(w.hwnd));
        }
        list
    }
    pub fn disk(&self) -> Option<&os::stats::Disk> {
        match self.cfg.bar.widgets.drive.chars().next() {
            None => self.stats.disks.first(),
            Some(letter) => self.stats.disks.iter().find(|d| d.letter == letter),
        }
    }

    pub fn network_rate(&self) -> (f64, f64) {
        let samples = (self.cfg.bar.widgets.average as usize).min(self.traffic.len());
        if samples < 2 {
            return (self.stats.down, self.stats.up);
        }
        let down = self.traffic.iter().rev().take(samples).map(|v| v.0 as f64).sum::<f64>();
        let up = self.traffic.iter().rev().take(samples).map(|v| v.1 as f64).sum::<f64>();
        (down / samples as f64, up / samples as f64)
    }

    pub fn widget_ready(&self, i: Island) -> bool {
        let prefs = &self.cfg.bar.widgets;
        match i {
            Island::Media => !self.cfg.context.presentation && self.track.as_ref().is_some_and(|t| t.playing || prefs.keep_paused),
            Island::Timer => self.timer.is_some() || prefs.keep_timer,
            Island::Disk => !prefs.hide_absent || self.disk().is_some(),
            Island::Ai => !prefs.hide_ai || crate::views::bar::on_bar(self).next().is_some(),
            Island::Network if prefs.quiet_kb > 0 => self.traffic.len() < 3 || self.traffic.iter().rev().take(3).any(|(a, b)| a + b >= prefs.quiet_kb as f32 * 1024.0),
            _ => true,
        }
    }
    pub fn home_in_row(&self) -> bool {
        match self.cfg.bar.home_tile.mode {
            HomeMode::Greeting | HomeMode::Icon => true,
            HomeMode::Activity => !matches!(self.pill(), Pill::Idle | Pill::Toast | Pill::Volume | Pill::Shot | Pill::Code),
            HomeMode::Hidden => false,
        }
    }
    pub fn home_popup(&self) -> bool {
        !self.home_in_row() && self.cfg.bar.home_tile.transient != Popups::Off && matches!(self.pill(), Pill::Toast | Pill::Volume | Pill::Shot | Pill::Code)
    }
    pub fn pill(&self) -> Pill {
        let tile = &self.cfg.bar.home_tile;
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if self.cfg.context.presentation {
            if tile.timer && !self.cfg.bar.shows(Island::Timer) && self.timer.is_some() {
                Pill::Timer
            } else {
                Pill::Idle
            }
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if tile.timer && !self.cfg.bar.shows(Island::Timer) && self.timer.is_some() {
            Pill::Timer
        } else if tile.player && !self.cfg.bar.shows(Island::Media) && self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some(i) = self.next_event().filter(|_| tile.events) {
            Pill::Next(i)
        } else if tile.agents && !self.busy_agents().is_empty() {
            Pill::Agents
        } else if tile.player && !self.cfg.bar.shows(Island::Media) && tile.paused && self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// An event starting within the hour.
    fn next_event(&self) -> Option<usize> {
        self.events.iter().position(|e| !e.all_day && e.start >= self.now - 300 && e.start <= self.now + 3600)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_previews_keep_their_order_when_switching_between_them() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        for hwnd in [30, 10, 20, 99] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: "chrome".into(), exe: String::new(), pid: 1, minimized: false, monitor: 1 });
            st.owner.insert(hwnd, "chrome".into());
        }
        st.preview_order.insert("chrome".into(), vec![10, 20, 30]);
        let order = |st: &State| st.preview_windows_on("chrome", 1).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!(order(&st), [10, 20, 30, 99]);
        // Activating another window brings it to the front of z-order; the previews stay put.
        st.wins.reverse();
        assert_eq!(order(&st), [10, 20, 30, 99]);
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert!(windows(&st, "b", 2).is_empty(), "a screen-local action cannot affect a different monitor");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        st.cfg.bar.grouping.folders.insert("a".into(), "Desk".into());
        st.cfg.bar.grouping.folders.insert("b".into(), "Desk".into());
        assert_eq!(shown(&st, 1), "pin0 folder:Desk2");
        assert_eq!(shown(&st, 2), "folder:Desk1");
        assert_eq!(st.folder_on("Desk", 1).len(), 2);
        assert_eq!(st.folder_on("Desk", 2)[0].windows, [11]);
        assert!(st.target("folder:Desk").is_none());
        assert_eq!(windows(&st, "a", 1), [10]);
        st.cfg.bar.grouping.folders.clear();
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
}
