//! Native macOS top menu bar (`NSMenu`) integration for Dithr.
//! Builds native AppKit menus (`Playback`, `Visuals`, `View`) with zero extra crate dependencies
//! and dispatches selected menu actions into a lock-free queue polled by the main event loop.

use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    PlayPause,
    PrevTrack,
    NextTrack,
    OpenTrack,
    ToggleLiveAudio,
    Export1080p,
    ExportSquare,
    ExportVertical,
    ExportAlphaProRes,
    Export4k,
    NextVisual,
    PrevVisual,
    NextMask,
    SetMask(u32),
    ShufflePalette,
    ToggleAutoChoreo,
    ToggleControlsHud,
    ToggleShellMode,
    ToggleAlwaysOnTop,
    ToggleLyrics,
    ToggleDiagnostics,
    ToggleFullscreen,
}

static ACTION_QUEUE: OnceLock<Mutex<Vec<MenuAction>>> = OnceLock::new();

fn push_action(act: MenuAction) {
    let q = ACTION_QUEUE.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut guard) = q.lock() {
        guard.push(act);
    }
}

pub fn drain_menu_actions() -> Vec<MenuAction> {
    let q = ACTION_QUEUE.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut guard) = q.lock() {
        std::mem::take(&mut *guard)
    } else {
        Vec::new()
    }
}

#[cfg(not(target_os = "macos"))]
pub fn install_macos_menu_bar() {}

#[cfg(target_os = "macos")]
mod objc_ffi {
    use std::ffi::{c_char, c_void, CStr, CString};

    pub type Id = *mut c_void;
    pub type Sel = *mut c_void;
    pub type Class = *mut c_void;

    #[link(name = "objc")]
    #[link(name = "AppKit", kind = "framework")]
    extern "C" {
        pub fn objc_getClass(name: *const c_char) -> Class;
        pub fn sel_registerName(name: *const c_char) -> Sel;
        pub fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra_bytes: usize) -> Class;
        pub fn class_addMethod(cls: Class, name: Sel, imp: *const c_void, types: *const c_char) -> bool;
        pub fn objc_registerClassPair(cls: Class);
        pub fn objc_msgSend();
        pub fn objc_autoreleasePoolPush() -> *mut c_void;
        pub fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    pub unsafe fn sel(s: &str) -> Sel {
        let cs = CString::new(s).unwrap();
        sel_registerName(cs.as_ptr())
    }

    pub unsafe fn cls(s: &str) -> Class {
        let cs = CString::new(s).unwrap();
        objc_getClass(cs.as_ptr())
    }

    pub unsafe fn msg0(obj: Id, s: &str) -> Id {
        let f: extern "C" fn(Id, Sel) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    pub unsafe fn msg0_isize(obj: Id, s: &str) -> isize {
        let f: extern "C" fn(Id, Sel) -> isize = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    pub unsafe fn msg0_cstr(obj: Id, s: &str) -> *const c_char {
        let f: extern "C" fn(Id, Sel) -> *const c_char = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s))
    }

    pub unsafe fn msg1_id(obj: Id, s: &str, a1: Id) -> Id {
        let f: extern "C" fn(Id, Sel, Id) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s), a1)
    }

    pub unsafe fn msg1_isize(obj: Id, s: &str, a1: isize) -> Id {
        let f: extern "C" fn(Id, Sel, isize) -> Id = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s), a1)
    }

    pub unsafe fn msg1_bool(obj: Id, s: &str, a1: bool) {
        let f: extern "C" fn(Id, Sel, bool) = std::mem::transmute(objc_msgSend as *const ());
        f(obj, sel(s), a1);
    }

    pub unsafe fn nsstring(text: &str) -> Id {
        let cs = CString::new(text).unwrap_or_else(|_| CString::new("").unwrap());
        let f: extern "C" fn(Class, Sel, *const c_char) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        f(cls("NSString"), sel("stringWithUTF8String:"), cs.as_ptr())
    }

    pub unsafe fn panel_url_path(panel: Id) -> Option<String> {
        let url = msg0(panel, "URL");
        if url.is_null() {
            return None;
        }
        let path_ns = msg0(url, "path");
        if path_ns.is_null() {
            return None;
        }
        let cstr = msg0_cstr(path_ns, "UTF8String");
        if cstr.is_null() {
            return None;
        }
        let s = CStr::from_ptr(cstr).to_string_lossy().into_owned();
        if s.is_empty() { None } else { Some(s) }
    }
}

#[cfg(target_os = "macos")]
pub fn install_macos_menu_bar() {
    use objc_ffi::*;
    use std::ffi::{c_void, CString};

    extern "C" fn on_menu_item(_this: Id, _cmd: Sel, sender: Id) {
        let tag = unsafe { msg0_isize(sender, "tag") };
        let act = match tag {
            1 => Some(MenuAction::PlayPause),
            2 => Some(MenuAction::PrevTrack),
            3 => Some(MenuAction::NextTrack),
            4 => Some(MenuAction::OpenTrack),
            5 => Some(MenuAction::NextVisual),
            6 => Some(MenuAction::PrevVisual),
            7 => Some(MenuAction::NextMask),
            8 => Some(MenuAction::ShufflePalette),
            9 => Some(MenuAction::ToggleControlsHud),
            10 => Some(MenuAction::ToggleShellMode),
            11 => Some(MenuAction::ToggleDiagnostics),
            12 => Some(MenuAction::ToggleFullscreen),
            13 => Some(MenuAction::Export1080p),
            14 => Some(MenuAction::Export4k),
            15 => Some(MenuAction::ToggleLiveAudio),
            16 => Some(MenuAction::ExportSquare),
            17 => Some(MenuAction::ExportVertical),
            18 => Some(MenuAction::ExportAlphaProRes),
            19 => Some(MenuAction::ToggleAutoChoreo),
            20 => Some(MenuAction::ToggleAlwaysOnTop),
            21 => Some(MenuAction::ToggleLyrics),
            100..=110 => Some(MenuAction::SetMask((tag - 100) as u32)),
            _ => None,
        };
        if let Some(a) = act {
            push_action(a);
        }
    }

    unsafe fn add_item(menu: Id, target: Id, title: &str, key: &str, tag: isize) {
        let item = msg0(cls("NSMenuItem"), "alloc");
        let f: extern "C" fn(Id, Sel, Id, Sel, Id) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        let item = f(item, sel("initWithTitle:action:keyEquivalent:"), nsstring(title), sel("dithrAction:"), nsstring(key));
        msg1_id(item, "setTarget:", target);
        msg1_isize(item, "setTag:", tag);
        msg1_id(menu, "addItem:", item);
    }

    unsafe fn add_sep(menu: Id) {
        let sep = msg0(cls("NSMenuItem"), "separatorItem");
        msg1_id(menu, "addItem:", sep);
    }

    unsafe fn make_submenu(main_menu: Id, title: &str) -> Id {
        let holder = msg0(msg0(cls("NSMenuItem"), "alloc"), "init");
        let sub = msg0(cls("NSMenu"), "alloc");
        let sub = msg1_id(sub, "initWithTitle:", nsstring(title));
        msg1_id(holder, "setSubmenu:", sub);
        msg1_id(main_menu, "addItem:", holder);
        sub
    }

    static INSTALLED: OnceLock<()> = OnceLock::new();
    INSTALLED.get_or_init(|| unsafe {
        // Register tiny Objective-C target class once
        let cname = CString::new("DithrMenuTarget").unwrap();
        let mut tcls = objc_getClass(cname.as_ptr());
        if tcls.is_null() {
            tcls = objc_allocateClassPair(cls("NSObject"), cname.as_ptr(), 0);
            let sig = CString::new("v@:@").unwrap();
            class_addMethod(tcls, sel("dithrAction:"), on_menu_item as *const c_void, sig.as_ptr());
            objc_registerClassPair(tcls);
        }
        let target = msg0(msg0(tcls, "alloc"), "init");

        let app = msg0(cls("NSApplication"), "sharedApplication");
        let mut main_menu = msg0(app, "mainMenu");
        if main_menu.is_null() {
            main_menu = msg0(msg0(cls("NSMenu"), "alloc"), "init");
            msg1_id(app, "setMainMenu:", main_menu);
        }

        // Playback Menu (avoid Cmd+Space which macOS reserves for Spotlight)
        let playback = make_submenu(main_menu, "Playback");
        add_item(playback, target, "Play / Pause", "\r", 1);
        add_item(playback, target, "Previous Track", "[", 2);
        add_item(playback, target, "Next Track", "]", 3);
        add_sep(playback);
        add_item(playback, target, "Open Audio Track…", "o", 4);
        add_item(playback, target, "Live System Audio (Spotify / Music)", "l", 15);
        add_sep(playback);
        add_item(playback, target, "Export 1080p60 MP4…", "e", 13);
        add_item(playback, target, "Export Square 1:1 MP4…", "", 16);
        add_item(playback, target, "Export Vertical 9:16 MP4…", "", 17);
        add_item(playback, target, "Export Transparent Alpha (ProRes 4444)…", "E", 18);
        add_item(playback, target, "Export 4K60 MP4…", "", 14);

        // Visuals Menu
        let visuals = make_submenu(main_menu, "Visuals");
        add_item(visuals, target, "Next Visual", "", 5);
        add_item(visuals, target, "Previous Visual", "", 6);
        add_item(visuals, target, "Shuffle Palette", "", 8);
        add_sep(visuals);
        add_item(visuals, target, "Cycle Shape Mask", "m", 7);
        add_item(visuals, target, "Auto Shape Choreography", "c", 19);
        add_sep(visuals);
        add_item(visuals, target, "Shape: Liquid Spill", "", 100);
        add_item(visuals, target, "Shape: Shattered Prism", "", 101);
        add_item(visuals, target, "Shape: Cymatic Bloom", "", 102);
        add_item(visuals, target, "Shape: Kinetic Louvers", "", 103);
        add_item(visuals, target, "Shape: Gravity Swarm", "", 104);
        add_item(visuals, target, "Shape: Vinyl / CD Disc", "", 105);
        add_item(visuals, target, "Shape: Cassette Shell", "", 106);
        add_sep(visuals);
        add_item(visuals, target, "Shape: Torn Strata", "", 107);
        add_item(visuals, target, "Shape: Entropy Blocks", "", 108);
        add_item(visuals, target, "Shape: Seismic Rift", "", 109);
        add_item(visuals, target, "Shape: Pixel Erosion", "", 110);

        // View Menu
        let view = make_submenu(main_menu, "View");
        add_item(view, target, "Toggle Controls Overlay", "k", 9);
        add_item(view, target, "Switch Player / Studio", "p", 10);
        add_item(view, target, "Always on Top (Pin)", "t", 20);
        add_item(view, target, "Show Synced Lyrics", "y", 21);
        add_sep(view);
        add_item(view, target, "Show Diagnostics", "i", 11);
        add_item(view, target, "Toggle Fullscreen", "f", 12);
    });
}

#[cfg(not(target_os = "macos"))]
pub fn show_save_panel(_title: &str, _default_name: &str) -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn show_open_audio_panel() -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
pub fn show_save_panel(title: &str, default_name: &str) -> Option<String> {
    use objc_ffi::*;
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let app = msg0(cls("NSApplication"), "sharedApplication");
        msg1_bool(app, "activateIgnoringOtherApps:", true);

        let panel = msg0(cls("NSSavePanel"), "savePanel");
        let chosen = if !panel.is_null() {
            msg1_id(panel, "setTitle:", nsstring(title));
            msg1_id(panel, "setNameFieldStringValue:", nsstring(default_name));
            msg1_bool(panel, "setCanCreateDirectories:", true);
            if msg0_isize(panel, "runModal") == 1 {
                panel_url_path(panel)
            } else {
                None
            }
        } else {
            None
        };
        objc_autoreleasePoolPop(pool);
        chosen
    }
}

#[cfg(target_os = "macos")]
pub fn show_open_audio_panel() -> Option<String> {
    use objc_ffi::*;
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let app = msg0(cls("NSApplication"), "sharedApplication");
        msg1_bool(app, "activateIgnoringOtherApps:", true);

        let panel = msg0(cls("NSOpenPanel"), "openPanel");
        let chosen = if !panel.is_null() {
            msg1_id(panel, "setTitle:", nsstring("Select an audio track for Dithr"));
            msg1_bool(panel, "setCanChooseFiles:", true);
            msg1_bool(panel, "setCanChooseDirectories:", false);
            msg1_bool(panel, "setAllowsMultipleSelection:", false);
            if msg0_isize(panel, "runModal") == 1 {
                panel_url_path(panel)
            } else {
                None
            }
        } else {
            None
        };
        objc_autoreleasePoolPop(pool);
        chosen
    }
}
