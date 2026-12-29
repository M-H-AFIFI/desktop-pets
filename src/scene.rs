//! Works out what you're doing from the app in front, so the pets can join
//! in: watch a video with you, chat while Discord is open, play along with a
//! game, paint while you draw, keep quiet while you're in a call. Only the
//! app's name and window title are looked at, on this computer, and nothing
//! is kept.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Scene {
    /// Nothing the pets join in with.
    #[default]
    None,
    /// A video is on: YouTube, Netflix, Twitch or a video player.
    Video,
    /// A chat app: Discord, WhatsApp, Telegram, Slack, Teams and friends.
    Chat,
    /// A game.
    Game,
    /// A music app.
    Music,
    /// A code editor or a terminal.
    Code,
    /// A drawing or design app: Photoshop, Krita, Figma, Blender.
    Draw,
    /// Writing: Word, Google Docs, Notion, Obsidian, a plain text editor.
    Write,
    /// Reading a PDF or an ebook.
    Read,
    /// In a call or a meeting. The pets keep quiet.
    Meeting,
    /// Email: Outlook, Thunderbird, Apple Mail, Gmail.
    Mail,
    /// A spreadsheet: Excel, Google Sheets, Numbers, LibreOffice Calc.
    Sheets,
    /// Learning something: Duolingo, Khan Academy, Coursera, Anki.
    Learn,
    /// Photos: Lightroom, the Photos app, Google Photos, Instagram.
    Photo,
    /// Shopping online: Amazon, eBay, AliExpress, Noon.
    Shop,
    /// Making music: FL Studio, Ableton, GarageBand, Audacity, BandLab.
    Studio,
    /// Editing a video: Premiere, DaVinci Resolve, CapCut, OBS.
    Film,
    /// A calendar or a to-do list: Google Calendar, Todoist, Trello.
    Plan,
    /// Maps and trips: Google Maps, Booking.com, Airbnb, Skyscanner.
    Travel,
    /// Looking at a recipe.
    Cook,
    /// Reading the news.
    News,
    /// Modelling in 3D or making a game: Blender, Unity, Godot, SketchUp.
    Build,
    /// A podcast or an audiobook.
    Listen,
    /// Checking the forecast.
    Weather,
    /// Following the scores: ESPN, FotMob, BBC Sport.
    Sports,
    /// Anime: Crunchyroll, HIDIVE, MyAnimeList.
    Anime,
    /// Scrolling through a feed: Reddit, X, Instagram, TikTok.
    Social,
    /// Tidying up: File Explorer, Finder, 7-Zip.
    Files,
    /// Looking after the computer: Task Manager, Settings, Disk Utility.
    System,
}

impl Scene {
    pub const ALL: [Scene; 29] = [
        Scene::None,
        Scene::Video,
        Scene::Chat,
        Scene::Game,
        Scene::Music,
        Scene::Code,
        Scene::Draw,
        Scene::Write,
        Scene::Read,
        Scene::Meeting,
        Scene::Mail,
        Scene::Sheets,
        Scene::Learn,
        Scene::Photo,
        Scene::Shop,
        Scene::Studio,
        Scene::Film,
        Scene::Plan,
        Scene::Travel,
        Scene::Cook,
        Scene::News,
        Scene::Build,
        Scene::Listen,
        Scene::Weather,
        Scene::Sports,
        Scene::Anime,
        Scene::Social,
        Scene::Files,
        Scene::System,
    ];

    /// By its name in lower case, as the pet files write it.
    pub fn from_key(key: &str) -> Option<Scene> {
        Scene::ALL.into_iter().find(|s| format!("{s:?}").eq_ignore_ascii_case(key))
    }
}

const BROWSERS: &[&str] = &[
    "chrome",
    "msedge",
    "firefox",
    "brave",
    "opera",
    "vivaldi",
    "arc",
    "zen",
    "librewolf",
    "waterfox",
    "chromium",
    "floorp",
    "google-chrome",
    "google-chrome-stable",
    "chromium-browser",
    "firefox-esr",
    "firefox-bin",
    "microsoft-edge",
    "brave-browser",
    "google chrome",
    "microsoft edge",
    "brave browser",
    "safari",
];

// Checked in this order against a browser tab's title, so YouTube Music
// counts as music before plain YouTube counts as a video.
const MUSIC_SITES: &[&str] = &["youtube music", "spotify", "soundcloud", "deezer", "apple music", "anghami", "tidal", "bandcamp"];
const VIDEO_SITES: &[&str] =
    &["youtube", "netflix", "twitch", "prime video", "disney+", "hulu", "shahid", "vimeo", "watch it", "osn+", "dailymotion"];
// Checked before the video sites, so an episode on YouTube counts too
const ANIME_SITES: &[&str] = &["crunchyroll", "hidive", "anime", "myanimelist", "anilist"];
const SOCIAL_SITES: &[&str] = &[
    "reddit",
    "facebook",
    "instagram",
    "tiktok",
    "home / x",
    " on x: ",
    "twitter",
    "threads",
    "bluesky",
    "mastodon",
    "tumblr",
    "linkedin",
    "snapchat",
    "quora",
];
const CHAT_SITES: &[&str] = &["discord", "whatsapp", "telegram", "messenger", "slack", "microsoft teams", "google chat"];
const GAME_SITES: &[&str] = &["poki", "crazygames", "chess.com"];
const MEETING_SITES: &[&str] = &["google meet", "meet - ", "meet \u{2013} ", "zoom meeting", "whereby", "jitsi meet"];
const DRAW_SITES: &[&str] = &["figma", "canva", "photopea", "excalidraw", "tldraw", "pixlr", "kleki"];
const WRITE_SITES: &[&str] = &["google docs", "microsoft word", ".docx", "dropbox paper", "hackmd", "overleaf", "notion"];
const READ_SITES: &[&str] = &[".pdf", "wikipedia", "wattpad", "kindle", "archive of our own", "royal road", "webtoon"];
const MAIL_SITES: &[&str] = &["gmail", " - outlook", "proton mail", "yahoo mail", "fastmail", "zoho mail", "tuta mail"];
const SHEET_SITES: &[&str] = &["google sheets", "microsoft excel", ".xlsx", ".csv", "airtable", "smartsheet"];
const LEARN_SITES: &[&str] = &[
    "duolingo",
    "khan academy",
    "coursera",
    "udemy",
    "edx",
    "quizlet",
    "brilliant.org",
    "memrise",
    "codecademy",
    "freecodecamp",
    "leetcode",
    "babbel",
    "desmos",
    "google classroom",
    "moodle",
];
const PHOTO_SITES: &[&str] = &["google photos", "icloud photos", "flickr", "pinterest", "unsplash", "500px"];
// "noon" alone would match every afternoon
const SHOP_SITES: &[&str] =
    &["amazon.", "ebay", "aliexpress", "etsy", "shein", "temu", "noon.com", "jumia", "walmart", "best buy", "ikea", "zalando"];
// Making music in the browser. "bandcamp" is listening, so it stays music.
const STUDIO_SITES: &[&str] = &["bandlab", "soundtrap", "audiotool", "beepbox", "flat.io", "noteflight", "musescore"];
// Checked before the video sites, so YouTube Studio is editing, not watching
const FILM_SITES: &[&str] = &["youtube studio", "capcut", "clipchamp", "kapwing", "veed", "wevideo", "descript", "flexclip"];
// Checked before the mail sites, so Outlook's calendar is a calendar
const PLAN_SITES: &[&str] = &[
    "google calendar",
    "calendar - ",
    "trello",
    "todoist",
    "ticktick",
    "asana",
    "clickup",
    "monday.com",
    "jira",
    "basecamp",
    "any.do",
    "microsoft to do",
    "calendly",
];
const TRAVEL_SITES: &[&str] = &[
    "google maps",
    "openstreetmap",
    "booking.com",
    "airbnb",
    "expedia",
    "skyscanner",
    "tripadvisor",
    "kayak",
    "hotels.com",
    "agoda",
    "trivago",
    "google flights",
];
const COOK_SITES: &[&str] =
    &["recipe", "allrecipes", "bbc good food", "food network", "cookpad", "serious eats", "epicurious", "nyt cooking"];
const NEWS_SITES: &[&str] = &[
    "bbc news",
    "| cnn",
    "- cnn",
    "al jazeera",
    "reuters",
    "the guardian",
    "new york times",
    "washington post",
    "ap news",
    "bloomberg",
    "sky news",
    "hacker news",
    "google news",
    "the verge",
    "techcrunch",
    "ars technica",
];
// 3D and game making in the browser
const BUILD_SITES: &[&str] = &["tinkercad", "onshape", "sketchup", "spline", "vectary", "roblox studio", "playcanvas", "makecode arcade"];
// Checked before the music sites, so a podcast on Spotify counts as a podcast
const LISTEN_SITES: &[&str] = &["podcast", "pocket casts", "audible", "audiobook", "libro.fm", "storytel", "everand"];
const WEATHER_SITES: &[&str] =
    &["weather", "accuweather", "forecast", "met office", "windy.com", "ventusky", "meteo", "yr.no", "wunderground"];
const SPORTS_SITES: &[&str] = &[
    "espn",
    "fotmob",
    "sofascore",
    "flashscore",
    "livescore",
    "bbc sport",
    "sky sports",
    "premier league",
    "uefa",
    "nba.com",
    "kooora",
    "yallakora",
    "filgoal",
    "onefootball",
    "the athletic",
    "transfermarkt",
    "cricbuzz",
    "formula 1",
];
// A chat app's window or tab with one of these in its title is a call
const CALL_WORDS: &[&str] =
    &["meeting", "webinar", "huddle", "call with", "calling", "in a call", "on a call", "video call", "voice call", "voice connected"];

const MUSIC_APPS: &[&str] = &[
    "spotify",
    "phosphor",
    "applemusic",
    "itunes",
    "foobar2000",
    "aimp",
    "musicbee",
    "deezer",
    "tidal",
    "anghami",
    "winamp",
    "music",
    "youtube music",
    "ytmdesktop",
    "cider",
    "plexamp",
    "qobuz",
    "rhythmbox",
    "lollypop",
    "elisa",
    "amarok",
    "clementine",
    "strawberry",
    "audacious",
];
const VIDEO_APPS: &[&str] = &[
    "vlc",
    "mpc-hc",
    "mpc-hc64",
    "mpc-be",
    "mpc-be64",
    "potplayer",
    "potplayer64",
    "potplayermini",
    "potplayermini64",
    "mpv",
    "video.ui",
    "microsoft.media.player",
    "stremio",
    "plex",
    "kodi",
    "jellyfinmediaplayer",
    "netflix",
    "tv",
    "quicktime player",
    "iina",
    "celluloid",
    "totem",
    "smplayer",
    "haruna",
    "mplayer",
];
const CHAT_APPS: &[&str] = &[
    "discord",
    "discordptb",
    "discordcanary",
    "telegram",
    "whatsapp",
    "whatsapp.root",
    "slack",
    "ms-teams",
    "teams",
    "zoom",
    "signal",
    "element",
    "skype",
    "viber",
    "wechat",
    "line",
    "beeper",
    "zulip",
    "mattermost",
    "messenger",
    "zoom.us",
    "microsoft teams",
    "signal-desktop",
    "whatsapp-for-linux",
];
const CODE_APPS: &[&str] = &[
    "code",
    "code - insiders",
    "cursor",
    "windsurf",
    "antigravity",
    "zed",
    "fleet",
    "vscodium",
    "codium",
    "emacs",
    "neovide",
    "phpstorm64",
    "datagrip64",
    "devenv",
    "idea64",
    "pycharm64",
    "webstorm64",
    "rider64",
    "clion64",
    "goland64",
    "rustrover64",
    "studio64",
    "sublime_text",
    "notepad++",
    "windowsterminal",
    "wezterm-gui",
    "alacritty",
    "matlab",
    "nvim-qt",
    "visual studio code",
    "terminal",
    "iterm2",
    "ghostty",
    "gnome-terminal-server",
    "konsole",
    "kitty",
    "xterm",
    "tilix",
    "xfce4-terminal",
    "sublime text",
    "warp",
];
const MEETING_APPS: &[&str] = &["webex", "ciscowebexstart", "facetime", "gotomeeting", "g2mstart", "ringcentral"];
// Matched anywhere in the program's name, so "Adobe Photoshop 2025" and
// "gimp-2.10" count too
const DRAW_APPS: &[&str] = &[
    "photoshop",
    "illustrator",
    "krita",
    "gimp",
    "inkscape",
    "aseprite",
    "libresprite",
    "pixelorama",
    "clipstudio",
    "clip studio",
    "affinity",
    "figma",
    "pixelmator",
    "mspaint",
    "paintdotnet",
    "medibang",
    "firealpaca",
    "mypaint",
    "opentoonz",
    "tvpaint",
    "artrage",
    "rebelle",
    "coreldraw",
    "pinta",
];
// These are too short or too common to look for inside other names
const DRAW_APPS_EXACT: &[&str] = &["sketch", "freeform", "sai", "sai2", "paint"];
const WRITE_APPS: &[&str] = &[
    "winword",
    "microsoft word",
    "obsidian",
    "notion",
    "typora",
    "scrivener",
    "onenote",
    "joplin",
    "logseq",
    "zettlr",
    "ulysses",
    "ia writer",
    "evernote",
    "simplenote",
    "marktext",
    "ghostwriter",
    "focuswriter",
    "wordpad",
    "gnome-text-editor",
];
const WRITE_APPS_EXACT: &[&str] = &["notepad", "pages", "textedit", "gedit", "mousepad", "xed", "pluma", "bear", "writer"];
const READ_APPS: &[&str] = &[
    "acrobat",
    "acrord32",
    "sumatrapdf",
    "foxit",
    "pdf",
    "okular",
    "zathura",
    "evince",
    "atril",
    "xreader",
    "calibre",
    "ebook-viewer",
    "kindle",
    "foliate",
    "thorium",
];
const READ_APPS_EXACT: &[&str] = &["preview", "books", "skim", "papers"];
const MAIL_APPS: &[&str] =
    &["outlook", "thunderbird", "betterbird", "mailspring", "geary", "kmail", "airmail", "mailclient", "spark desktop"];
// "olk" is the new Outlook, "mail" the one on a Mac
const MAIL_APPS_EXACT: &[&str] = &["olk", "mail", "evolution", "spark", "mimestream"];
const SHEET_APPS: &[&str] = &["excel", "gnumeric", "calligrasheets"];
const SHEET_APPS_EXACT: &[&str] = &["numbers"];
const LEARN_APPS: &[&str] = &["anki", "geogebra", "mnemosyne", "duolingo"];
const PHOTO_APPS: &[&str] = &[
    "lightroom",
    "darktable",
    "rawtherapee",
    "digikam",
    "shotwell",
    "captureone",
    "capture one",
    "microsoft.photos",
    "photoscape",
    "luminar",
    "gthumb",
    "nomacs",
    "xnview",
    "i_view",
];
const PHOTO_APPS_EXACT: &[&str] = &["photos", "eog", "loupe", "image capture"];
const STUDIO_APPS: &[&str] = &[
    "fl studio",
    "ableton",
    "bitwig",
    "audacity",
    "lmms",
    "cubase",
    "studio one",
    "logic pro",
    "garageband",
    "ardour",
    "musescore",
    "mixcraft",
    "renoise",
    "pro tools",
    "protools",
    "cakewalk",
];
// FL Studio's program is just "FL64"
const STUDIO_APPS_EXACT: &[&str] = &["fl64", "fl", "reaper", "reason"];
const FILM_APPS: &[&str] = &[
    "davinci",
    "resolve",
    "premiere",
    "afterfx",
    "after effects",
    "capcut",
    "kdenlive",
    "shotcut",
    "openshot",
    "filmora",
    "hitfilm",
    "lightworks",
    "clipchamp",
    "imovie",
    "final cut",
    "vegas",
    "olive-editor",
    "pitivi",
    "flowblade",
];
const FILM_APPS_EXACT: &[&str] = &["obs", "obs64"];
const PLAN_APPS: &[&str] =
    &["todoist", "ticktick", "trello", "fantastical", "gnome-calendar", "korganizer", "asana", "clickup", "microsoft.todos"];
const PLAN_APPS_EXACT: &[&str] = &["calendar", "reminders", "things", "things3"];
const TRAVEL_APPS: &[&str] = &["gnome-maps", "marble", "googleearth", "google earth"];
const TRAVEL_APPS_EXACT: &[&str] = &["maps"];
const COOK_APPS: &[&str] = &["paprika"];
const COOK_APPS_EXACT: &[&str] = &["mela", "crouton"];
// Blender used to count as drawing; it fits better here
const BUILD_APPS: &[&str] = &[
    "blender",
    "unity",
    "unrealeditor",
    "godot",
    "sketchup",
    "fusion360",
    "freecad",
    "3dsmax",
    "cinema 4d",
    "zbrush",
    "robloxstudio",
    "magicavoxel",
    "bambu studio",
    "bambustudio",
    "prusaslicer",
    "orcaslicer",
    "ultimaker-cura",
    "sldworks",
    "houdini",
    "gamemaker",
    "construct",
    "defold",
];
const BUILD_APPS_EXACT: &[&str] = &["maya", "rhino", "cura", "solidworks"];
const LISTEN_APPS: &[&str] = &["podcast", "pocket casts", "audible", "audiobookshelf", "gpodder", "kasts", "castro"];
const WEATHER_APPS: &[&str] = &["weather"];
const SPORTS_APPS: &[&str] = &["fotmob", "onefootball", "sofascore", "espn"];
const NEWS_APPS: &[&str] = &["netnewswire", "reeder", "feedly", "newsflash", "akregator", "liferea", "quiterss", "fluent reader"];
const NEWS_APPS_EXACT: &[&str] = &["news"];
// "threads" and "x" are too common as program names to go by
const SOCIAL_APPS: &[&str] = &["instagram", "tiktok", "facebook", "reddit", "linkedin", "bluesky", "tweeten"];
const FILE_APPS_EXACT: &[&str] = &[
    "explorer",
    "files",
    "finder",
    "nautilus",
    "org.gnome.nautilus",
    "dolphin",
    "thunar",
    "nemo",
    "caja",
    "pcmanfm",
    "pcmanfm-qt",
    "doublecmd",
    "totalcmd",
    "totalcmd64",
    "onecommander",
    "forklift",
    "7zfm",
    "winrar",
    "peazip",
    "file-roller",
    "ark",
    "treesize",
    "windirstat",
];
const SYSTEM_APPS_EXACT: &[&str] = &[
    "taskmgr",
    "systemsettings",
    "mmc",
    "regedit",
    "control",
    "msconfig",
    "perfmon",
    "resmon",
    "procexp",
    "procexp64",
    "hwinfo64",
    "cpuz",
    "gpu-z",
    "msiafterburner",
    "system settings",
    "system preferences",
    "activity monitor",
    "disk utility",
    "gnome-control-center",
    "gnome-system-monitor",
    "plasma-systemmonitor",
    "ksysguard",
    "gparted",
];
const GAME_APPS: &[&str] =
    &["robloxplayerbeta", "minecraft.windows", "minecraftlauncher", "javaw", "osu!", "terraria", "minecraft", "steam_osx"];
// Games installed by a store live in one of these folders.
const GAME_FOLDERS: &[&str] = &[
    "\\steamapps\\common\\",
    "\\epic games\\",
    "\\riot games\\",
    "\\gog galaxy\\games\\",
    "\\xboxgames\\",
    "\\ea games\\",
    "\\ubisoft game launcher\\games\\",
    "\\battle.net\\",
];

/// The file name of `path` without `.exe`, in lower case.
fn exe_name(path: &str) -> String {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path).to_lowercase();
    name.strip_suffix(".exe").map(str::to_string).unwrap_or(name)
}

fn any_in(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

/// A program in `inside` somewhere in its name, or exactly one of `exact`.
fn app_in(exe: &str, inside: &[&str], exact: &[&str]) -> bool {
    any_in(exe, inside) || exact.contains(&exe)
}

/// What the app at `path` with this window `title` is for.
pub fn classify(path: &str, title: &str) -> Scene {
    let exe = exe_name(path);
    let title = title.to_lowercase();
    // Linux and macOS paths use /, the folder list uses \
    let folder = path.to_lowercase().replace('/', "\\");

    if BROWSERS.contains(&exe.as_str()) {
        return if any_in(&title, STUDIO_SITES) {
            Scene::Studio
        } else if any_in(&title, LISTEN_SITES) {
            Scene::Listen
        } else if any_in(&title, MUSIC_SITES) {
            Scene::Music
        } else if any_in(&title, FILM_SITES) {
            Scene::Film
        } else if any_in(&title, ANIME_SITES) {
            Scene::Anime
        } else if any_in(&title, VIDEO_SITES) {
            Scene::Video
        } else if any_in(&title, MEETING_SITES) {
            Scene::Meeting
        } else if any_in(&title, PLAN_SITES) {
            Scene::Plan
        } else if any_in(&title, MAIL_SITES) {
            Scene::Mail
        } else if any_in(&title, SHEET_SITES) {
            Scene::Sheets
        } else if any_in(&title, LEARN_SITES) {
            Scene::Learn
        } else if any_in(&title, CHAT_SITES) {
            if any_in(&title, CALL_WORDS) {
                Scene::Meeting
            } else {
                Scene::Chat
            }
        } else if any_in(&title, SOCIAL_SITES) {
            Scene::Social
        } else if any_in(&title, GAME_SITES) {
            Scene::Game
        } else if any_in(&title, DRAW_SITES) {
            Scene::Draw
        } else if any_in(&title, WRITE_SITES) {
            Scene::Write
        } else if any_in(&title, READ_SITES) {
            Scene::Read
        } else if any_in(&title, SHOP_SITES) {
            Scene::Shop
        } else if any_in(&title, PHOTO_SITES) {
            Scene::Photo
        } else if any_in(&title, COOK_SITES) {
            Scene::Cook
        } else if any_in(&title, TRAVEL_SITES) {
            Scene::Travel
        } else if any_in(&title, SPORTS_SITES) {
            Scene::Sports
        } else if any_in(&title, WEATHER_SITES) {
            Scene::Weather
        } else if any_in(&title, BUILD_SITES) {
            Scene::Build
        } else if any_in(&title, NEWS_SITES) {
            Scene::News
        } else {
            Scene::None
        };
    }
    if app_in(&exe, LISTEN_APPS, &[]) {
        return Scene::Listen;
    }
    if MUSIC_APPS.contains(&exe.as_str()) {
        return Scene::Music;
    }
    if VIDEO_APPS.contains(&exe.as_str()) {
        return Scene::Video;
    }
    if MEETING_APPS.contains(&exe.as_str()) {
        return Scene::Meeting;
    }
    if CHAT_APPS.contains(&exe.as_str()) {
        // Zoom, Teams and friends are chat apps until a call starts
        return if any_in(&title, CALL_WORDS) { Scene::Meeting } else { Scene::Chat };
    }
    if CODE_APPS.contains(&exe.as_str()) {
        return Scene::Code;
    }
    if app_in(&exe, STUDIO_APPS, STUDIO_APPS_EXACT) {
        return Scene::Studio;
    }
    if app_in(&exe, FILM_APPS, FILM_APPS_EXACT) {
        return Scene::Film;
    }
    if app_in(&exe, PLAN_APPS, PLAN_APPS_EXACT) {
        return Scene::Plan;
    }
    // LibreOffice is one program for everything, so look at the window
    if exe.starts_with("soffice") || exe.starts_with("libreoffice") {
        return if title.contains("writer") {
            Scene::Write
        } else if title.contains("draw") {
            Scene::Draw
        } else if title.contains("calc") {
            Scene::Sheets
        } else {
            Scene::None
        };
    }
    if app_in(&exe, BUILD_APPS, BUILD_APPS_EXACT) {
        return Scene::Build;
    }
    if app_in(&exe, DRAW_APPS, DRAW_APPS_EXACT) {
        return Scene::Draw;
    }
    if app_in(&exe, WRITE_APPS, WRITE_APPS_EXACT) {
        return Scene::Write;
    }
    if app_in(&exe, READ_APPS, READ_APPS_EXACT) {
        return Scene::Read;
    }
    if app_in(&exe, MAIL_APPS, MAIL_APPS_EXACT) {
        // Outlook and Thunderbird have the calendar in the same window
        return if title.starts_with("calendar") { Scene::Plan } else { Scene::Mail };
    }
    if app_in(&exe, SHEET_APPS, SHEET_APPS_EXACT) {
        return Scene::Sheets;
    }
    if app_in(&exe, LEARN_APPS, &[]) {
        return Scene::Learn;
    }
    if app_in(&exe, PHOTO_APPS, PHOTO_APPS_EXACT) {
        return Scene::Photo;
    }
    if app_in(&exe, TRAVEL_APPS, TRAVEL_APPS_EXACT) {
        return Scene::Travel;
    }
    if app_in(&exe, COOK_APPS, COOK_APPS_EXACT) {
        return Scene::Cook;
    }
    if app_in(&exe, NEWS_APPS, NEWS_APPS_EXACT) {
        return Scene::News;
    }
    if app_in(&exe, SPORTS_APPS, &[]) {
        return Scene::Sports;
    }
    if app_in(&exe, SOCIAL_APPS, &[]) {
        return Scene::Social;
    }
    if FILE_APPS_EXACT.contains(&exe.as_str()) {
        // Dolphin is KDE's file manager, and also plays GameCube discs
        if exe == "dolphin" && title.starts_with("dolphin") {
            return Scene::Game;
        }
        // Explorer also draws the desktop and the taskbar, which have no title
        // of their own
        let desktop = title.is_empty() || title == "program manager";
        return if exe == "explorer" && desktop { Scene::None } else { Scene::Files };
    }
    if SYSTEM_APPS_EXACT.contains(&exe.as_str()) || (exe == "applicationframehost" && title == "settings") {
        return Scene::System;
    }
    // the Weather app on Windows runs inside a host program, so its title
    // is all there is to go on
    if app_in(&exe, WEATHER_APPS, &[]) || title == "weather" {
        return Scene::Weather;
    }
    // Java runs lots of things, but a window called Minecraft is a game
    if exe == "javaw" {
        return if title.contains("minecraft") { Scene::Game } else { Scene::None };
    }
    if GAME_APPS.contains(&exe.as_str()) || any_in(&folder, GAME_FOLDERS) {
        return Scene::Game;
    }
    Scene::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_and_mac_apps() {
        assert_eq!(classify("/opt/google/chrome/chrome", "Lofi beats - YouTube - Google Chrome"), Scene::Video);
        assert_eq!(classify("/usr/lib/firefox/firefox", "Discord | Friends"), Scene::Chat);
        assert_eq!(classify("/home/me/.local/share/Steam/steamapps/common/Celeste/Celeste", "Celeste"), Scene::Game);
        assert_eq!(classify("/usr/libexec/gnome-terminal-server", "~"), Scene::Code);
        assert_eq!(classify("/Applications/Discord.app/Discord", ""), Scene::Chat);
        assert_eq!(classify("/System/Applications/Music.app/Music", ""), Scene::Music);
        assert_eq!(classify("/Applications/Safari.app/Safari", ""), Scene::None);
    }

    #[test]
    fn videos_in_a_browser() {
        let chrome = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe";
        assert_eq!(classify(chrome, "Lofi beats - YouTube - Google Chrome"), Scene::Video);
        assert_eq!(classify("C:\\x\\msedge.exe", "Netflix - Microsoft Edge"), Scene::Video);
        assert_eq!(classify(chrome, "New tab - Google Chrome"), Scene::None);
    }

    #[test]
    fn youtube_music_is_music_not_a_video() {
        let chrome = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe";
        assert_eq!(classify(chrome, "Song - YouTube Music - Google Chrome"), Scene::Music);
    }

    #[test]
    fn chat_apps_and_chat_tabs() {
        assert_eq!(classify("C:\\Users\\a\\AppData\\Local\\Discord\\app-1.0\\Discord.exe", "#general - Discord"), Scene::Chat);
        assert_eq!(classify("C:\\x\\firefox.exe", "Discord | Friends — Mozilla Firefox"), Scene::Chat);
        assert_eq!(classify("C:\\x\\Telegram.exe", "Telegram"), Scene::Chat);
    }

    #[test]
    fn games_by_name_or_by_folder() {
        assert_eq!(classify("D:\\Steam\\steamapps\\common\\Hades\\Hades.exe", "Hades"), Scene::Game);
        assert_eq!(classify("C:\\x\\RobloxPlayerBeta.exe", "Roblox"), Scene::Game);
        assert_eq!(classify("C:\\x\\javaw.exe", "Minecraft 1.21"), Scene::Game);
        assert_eq!(classify("C:\\x\\javaw.exe", "Some tool"), Scene::None);
    }

    #[test]
    fn music_and_code_apps() {
        assert_eq!(classify("C:\\x\\Spotify.exe", "Spotify Premium"), Scene::Music);
        assert_eq!(classify("C:\\x\\Code.exe", "main.rs - desktop-pets - Visual Studio Code"), Scene::Code);
        assert_eq!(classify("C:\\x\\WindowsTerminal.exe", "PowerShell"), Scene::Code);
        assert_eq!(classify("C:\\x\\vlc.exe", "movie.mkv - VLC media player"), Scene::Video);
    }

    #[test]
    fn drawing_apps() {
        assert_eq!(classify("C:\\Program Files\\Adobe\\Adobe Photoshop 2025\\Photoshop.exe", "cat.psd @ 100%"), Scene::Draw);
        assert_eq!(classify("C:\\Program Files\\Krita (x64)\\bin\\krita.exe", "Untitled"), Scene::Draw);
        assert_eq!(classify("C:\\x\\gimp-2.10.exe", "GNU Image Manipulation Program"), Scene::Draw);
        assert_eq!(classify("/Applications/Aseprite.app/Contents/MacOS/aseprite", "sprite.ase"), Scene::Draw);
        assert_eq!(classify("/usr/bin/inkscape", "drawing.svg - Inkscape"), Scene::Draw);
        assert_eq!(classify("C:\\x\\chrome.exe", "Landing page \u{2013} Figma"), Scene::Draw);
    }

    #[test]
    fn writing_apps() {
        assert_eq!(classify("C:\\x\\WINWORD.EXE", "Essay.docx - Word"), Scene::Write);
        assert_eq!(classify("/Applications/Microsoft Word.app/Contents/MacOS/Microsoft Word", "Essay"), Scene::Write);
        assert_eq!(classify("C:\\x\\Obsidian.exe", "Daily note - Vault - Obsidian"), Scene::Write);
        assert_eq!(classify("C:\\Windows\\notepad.exe", "todo.txt - Notepad"), Scene::Write);
        assert_eq!(classify("/usr/lib/libreoffice/program/soffice.bin", "Letter.odt - LibreOffice Writer"), Scene::Write);
        assert_eq!(classify("C:\\x\\firefox.exe", "Thesis - Google Docs \u{2014} Mozilla Firefox"), Scene::Write);
        // notepad++ is still a code editor
        assert_eq!(classify("C:\\x\\notepad++.exe", "main.c"), Scene::Code);
    }

    #[test]
    fn reading_apps() {
        assert_eq!(classify("C:\\x\\SumatraPDF.exe", "book.pdf"), Scene::Read);
        assert_eq!(classify("C:\\x\\Acrobat.exe", "form.pdf - Adobe Acrobat"), Scene::Read);
        assert_eq!(classify("/usr/bin/okular", "paper.pdf"), Scene::Read);
        assert_eq!(classify("/System/Applications/Preview.app/Contents/MacOS/Preview", "notes.pdf"), Scene::Read);
        assert_eq!(classify("C:\\x\\msedge.exe", "paper.pdf and 2 more pages - Microsoft Edge"), Scene::Read);
        assert_eq!(classify("C:\\x\\chrome.exe", "Wolf - Wikipedia - Google Chrome"), Scene::Read);
    }

    #[test]
    fn calls_and_meetings() {
        assert_eq!(classify("C:\\x\\Zoom.exe", "Zoom Meeting"), Scene::Meeting);
        assert_eq!(classify("C:\\x\\Zoom.exe", "Zoom Workplace"), Scene::Chat);
        assert_eq!(classify("/Applications/zoom.us.app/Contents/MacOS/zoom.us", "Zoom Meeting"), Scene::Meeting);
        assert_eq!(classify("C:\\x\\ms-teams.exe", "Meeting with Sara | Microsoft Teams"), Scene::Meeting);
        assert_eq!(classify("C:\\x\\chrome.exe", "Meet - abc-defg-hij - Google Chrome"), Scene::Meeting);
        assert_eq!(classify("C:\\x\\chrome.exe", "Slack | Huddle with Omar | Team"), Scene::Meeting);
        assert_eq!(classify("/System/Applications/FaceTime.app/Contents/MacOS/FaceTime", "FaceTime"), Scene::Meeting);
    }

    #[test]
    fn mail_apps_and_inboxes() {
        assert_eq!(classify("C:\\x\\OUTLOOK.EXE", "Inbox - me@work.com - Outlook"), Scene::Mail);
        assert_eq!(classify("C:\\x\\olk.exe", "Outlook"), Scene::Mail);
        assert_eq!(classify("/usr/lib/thunderbird/thunderbird", "Inbox - Mozilla Thunderbird"), Scene::Mail);
        assert_eq!(classify("/System/Applications/Mail.app/Contents/MacOS/Mail", "Inbox"), Scene::Mail);
        assert_eq!(classify("C:\\x\\chrome.exe", "Inbox (3) - me@gmail.com - Gmail - Google Chrome"), Scene::Mail);
        assert_eq!(classify("C:\\x\\msedge.exe", "Mail - Sara - Outlook - Microsoft Edge"), Scene::Mail);
    }

    #[test]
    fn spreadsheets() {
        assert_eq!(classify("C:\\x\\EXCEL.EXE", "Budget.xlsx - Excel"), Scene::Sheets);
        assert_eq!(classify("/Applications/Numbers.app/Contents/MacOS/Numbers", "Budget"), Scene::Sheets);
        assert_eq!(classify("/usr/lib/libreoffice/program/soffice.bin", "Budget.ods - LibreOffice Calc"), Scene::Sheets);
        assert_eq!(classify("C:\\x\\firefox.exe", "Budget - Google Sheets \u{2014} Mozilla Firefox"), Scene::Sheets);
    }

    #[test]
    fn learning_photos_and_shopping() {
        assert_eq!(classify("C:\\x\\chrome.exe", "Duolingo - The world's best way to learn a language"), Scene::Learn);
        assert_eq!(classify("C:\\x\\anki.exe", "User 1 - Anki"), Scene::Learn);
        assert_eq!(classify("C:\\x\\Lightroom.exe", "Lightroom Classic"), Scene::Photo);
        assert_eq!(classify("/System/Applications/Photos.app/Contents/MacOS/Photos", "Library"), Scene::Photo);
        assert_eq!(classify("/usr/bin/darktable", "darktable"), Scene::Photo);
        assert_eq!(classify("C:\\x\\chrome.exe", "Your Pinterest boards - Google Chrome"), Scene::Photo);
        assert_eq!(classify("C:\\x\\chrome.exe", "Amazon.eg : headphones - Google Chrome"), Scene::Shop);
        assert_eq!(classify("C:\\x\\firefox.exe", "noon.com: Online Shopping \u{2014} Mozilla Firefox"), Scene::Shop);
        // Photoshop is still drawing, and an afternoon isn't a shop
        assert_eq!(classify("C:\\x\\Photoshop.exe", "photo.psd"), Scene::Draw);
        assert_eq!(classify("C:\\x\\chrome.exe", "Plans for the afternoon - Google Chrome"), Scene::None);
    }

    #[test]
    fn anime_and_feeds() {
        assert_eq!(classify("C:\\x\\chrome.exe", "Watch Frieren - Crunchyroll - Google Chrome"), Scene::Anime);
        assert_eq!(classify("C:\\x\\msedge.exe", "Best anime openings - YouTube - Microsoft Edge"), Scene::Anime);
        assert_eq!(classify("C:\\x\\chrome.exe", "How animation works - YouTube - Google Chrome"), Scene::Video);
        assert_eq!(classify("C:\\x\\chrome.exe", "r/aww - Reddit - Google Chrome"), Scene::Social);
        assert_eq!(classify("C:\\x\\firefox.exe", "(3) Home / X \u{2014} Mozilla Firefox"), Scene::Social);
        assert_eq!(classify("C:\\x\\chrome.exe", "Instagram - Google Chrome"), Scene::Social);
        assert_eq!(classify("C:\\x\\chrome.exe", "Messenger | Facebook - Google Chrome"), Scene::Chat);
    }

    #[test]
    fn tidying_up_and_looking_after_the_computer() {
        assert_eq!(classify("C:\\Windows\\explorer.exe", "Downloads - File Explorer"), Scene::Files);
        assert_eq!(classify("C:\\Windows\\explorer.exe", ""), Scene::None);
        assert_eq!(classify("C:\\Windows\\explorer.exe", "Program Manager"), Scene::None);
        assert_eq!(classify("/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder", "Documents"), Scene::Files);
        assert_eq!(classify("/usr/bin/dolphin", "Home \u{2014} Dolphin"), Scene::Files);
        assert_eq!(classify("C:\\x\\Dolphin.exe", "Dolphin 5.0"), Scene::Game);
        assert_eq!(classify("C:\\Windows\\System32\\Taskmgr.exe", "Task Manager"), Scene::System);
        assert_eq!(classify("C:\\Windows\\System32\\ApplicationFrameHost.exe", "Settings"), Scene::System);
        assert_eq!(classify("C:\\Windows\\System32\\ApplicationFrameHost.exe", "Calculator"), Scene::None);
    }

    #[test]
    fn making_music_and_editing_video() {
        assert_eq!(classify("C:\\Program Files\\Image-Line\\FL Studio 2024\\FL64.exe", "Song.flp - FL Studio"), Scene::Studio);
        assert_eq!(classify("C:\\ProgramData\\Ableton\\Live 12 Suite\\Program\\Ableton Live 12 Suite.exe", "Set"), Scene::Studio);
        assert_eq!(classify("/usr/bin/audacity", "Voice memo"), Scene::Studio);
        assert_eq!(classify("/Applications/GarageBand.app/Contents/MacOS/GarageBand", "Beat"), Scene::Studio);
        assert_eq!(classify("C:\\x\\chrome.exe", "My track | BandLab - Google Chrome"), Scene::Studio);
        assert_eq!(classify("C:\\x\\Resolve.exe", "DaVinci Resolve - Vlog"), Scene::Film);
        assert_eq!(classify("C:\\x\\Adobe Premiere Pro.exe", "Edit"), Scene::Film);
        assert_eq!(classify("C:\\x\\obs64.exe", "OBS 30.2"), Scene::Film);
        assert_eq!(classify("/usr/bin/kdenlive", "trip.kdenlive"), Scene::Film);
        // editing your own channel isn't watching it
        assert_eq!(classify("C:\\x\\chrome.exe", "Channel content - YouTube Studio - Google Chrome"), Scene::Film);
        assert_eq!(classify("C:\\x\\chrome.exe", "Lofi beats - YouTube - Google Chrome"), Scene::Video);
        // Android Studio is still code
        assert_eq!(classify("C:\\x\\studio64.exe", "MainActivity.kt"), Scene::Code);
    }

    #[test]
    fn calendars_and_to_do_lists() {
        assert_eq!(classify("C:\\x\\chrome.exe", "Google Calendar - Week of 14 December - Google Chrome"), Scene::Plan);
        assert_eq!(classify("C:\\x\\msedge.exe", "Calendar - Sara - Outlook - Microsoft Edge"), Scene::Plan);
        assert_eq!(classify("C:\\x\\OUTLOOK.EXE", "Calendar - me@work.com - Outlook"), Scene::Plan);
        assert_eq!(classify("C:\\x\\firefox.exe", "Sprint board - Trello \u{2014} Mozilla Firefox"), Scene::Plan);
        assert_eq!(classify("C:\\x\\Todoist.exe", "Today: Todoist"), Scene::Plan);
        assert_eq!(classify("/System/Applications/Calendar.app/Contents/MacOS/Calendar", "Calendar"), Scene::Plan);
        // the inbox is still mail
        assert_eq!(classify("C:\\x\\OUTLOOK.EXE", "Inbox - me@work.com - Outlook"), Scene::Mail);
    }

    #[test]
    fn trips_recipes_and_news() {
        assert_eq!(classify("C:\\x\\chrome.exe", "Cairo Tower - Google Maps - Google Chrome"), Scene::Travel);
        assert_eq!(classify("C:\\x\\chrome.exe", "Hotels in Dahab | Booking.com - Google Chrome"), Scene::Travel);
        assert_eq!(classify("/System/Applications/Maps.app/Contents/MacOS/Maps", "Maps"), Scene::Travel);
        assert_eq!(classify("C:\\x\\chrome.exe", "Easy koshari recipe - Google Chrome"), Scene::Cook);
        assert_eq!(classify("C:\\x\\firefox.exe", "Lentil Soup - NYT Cooking \u{2014} Mozilla Firefox"), Scene::Cook);
        assert_eq!(classify("C:\\x\\chrome.exe", "Home - BBC News - Google Chrome"), Scene::News);
        assert_eq!(classify("C:\\x\\chrome.exe", "Hacker News - Google Chrome"), Scene::News);
        assert_eq!(classify("/usr/bin/liferea", "Liferea"), Scene::News);
        assert_eq!(classify("C:\\Program Files\\Blender Foundation\\Blender 4.2\\blender.exe", "Blender"), Scene::Build);
        assert_eq!(classify("C:\\x\\Godot_v4.3-stable_win64.exe", "Godot Engine"), Scene::Build);
        assert_eq!(classify("C:\\x\\chrome.exe", "Tinkercad - Google Chrome"), Scene::Build);
        assert_eq!(classify("C:\\x\\chrome.exe", "Ep. 12 - The Show | Podcast on Spotify - Google Chrome"), Scene::Listen);
        assert_eq!(classify("C:\\x\\chrome.exe", "Spotify - Web Player - Google Chrome"), Scene::Music);
        assert_eq!(classify("/Applications/Audible.app/Audible", "Audible"), Scene::Listen);
        assert_eq!(classify("C:\\x\\msedge.exe", "Cairo, Egypt 10-Day Weather Forecast - Microsoft Edge"), Scene::Weather);
        assert_eq!(classify("C:\\Windows\\System32\\ApplicationFrameHost.exe", "Weather"), Scene::Weather);
        assert_eq!(classify("C:\\x\\chrome.exe", "Liverpool vs Arsenal - Live - FotMob - Google Chrome"), Scene::Sports);
        assert_eq!(classify("C:\\x\\chrome.exe", "BBC Sport - Football - Google Chrome"), Scene::Sports);
        // a cooking video is still a video
        assert_eq!(classify("C:\\x\\chrome.exe", "Pasta recipe - YouTube - Google Chrome"), Scene::Video);
    }

    #[test]
    fn everything_else_is_nothing() {
        assert_eq!(classify("C:\\Windows\\System32\\calc.exe", "Calculator"), Scene::None);
        assert_eq!(classify("", ""), Scene::None);
    }
}
