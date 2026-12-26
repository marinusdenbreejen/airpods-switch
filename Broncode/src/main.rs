#![windows_subsystem = "windows"]
mod audio;
mod battery;
mod recovery;
const REPAIR_SENT: u32 = WM_APP + 12;
use std::{
    cell::RefCell,
    fs,
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::*, Registry::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};
const TRAY: u32 = WM_APP + 10;
const DONE: u32 = WM_APP + 11;
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("AirPods Switch");
const CLASS: PCWSTR = w!("AirPodsSwitch.Native.1");
fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("AirPodsSwitch")
}
fn setting() -> PathBuf {
    folder().join("voorkeuren.txt")
}
unsafe fn startup() -> bool {
    RegGetValueW(
        HKEY_CURRENT_USER,
        RUN,
        NAME,
        RRF_RT_REG_SZ,
        None,
        None,
        Some(&mut 0),
    )
    .is_ok()
}
unsafe fn toggle_start() -> Result<()> {
    if startup() {
        return RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME).ok();
    }
    let s = HSTRING::from(format!(
        "\"{}\"",
        std::env::current_exe().unwrap().display()
    ));
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        RUN,
        NAME,
        REG_SZ.0,
        Some(s.as_ptr().cast()),
        ((s.len() + 1) * 2) as u32,
    )
    .ok()
}
fn put<const N: usize>(dst: &mut [u16; N], s: &str) {
    for (a, b) in dst[..N - 1].iter_mut().zip(s.encode_utf16()) {
        *a = b
    }
}
#[derive(Default)]
struct App {
    hwnd: HWND,
    icons: Vec<HICON>,
    devices: audio::Devices,
    id: String,
    auto: bool,
    tips: bool,
    busy: bool,
    error: Option<Instant>,
    previous: String,
    routed: String,
    drawn: String,
    restart: u32,
    repair: recovery::Monitor,
    watcher: Option<windows::Devices::Bluetooth::Advertisement::BluetoothLEAdvertisementWatcher>,
}
thread_local! {static APP:RefCell<App>=RefCell::new(App::default());}
fn open(uri: &str) {
    unsafe {
        let _ = ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(uri),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}
impl App {
    fn save(&self) {
        let _ = fs::write(
            setting(),
            format!(
                "{}\n{}\n{}\n{}",
                self.id, self.auto, self.tips, self.repair.enabled
            ),
        );
    }
    fn active(&self) -> String {
        self.devices
            .get(&self.id)
            .map(|d| d.active.clone())
            .unwrap_or_default()
    }
    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            ..Default::default()
        }
    }
    unsafe fn notice(&self, s: &str, important: bool) {
        if !self.tips && !important {
            return;
        }
        let mut n = self.data();
        n.uFlags = NIF_INFO;
        n.dwInfoFlags = if important { NIIF_WARNING } else { NIIF_INFO };
        put(&mut n.szInfoTitle, "AirPods Switch");
        put(&mut n.szInfo, s);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &n);
    }
    fn status(&self) -> (usize, &str) {
        self.status_with(battery::connected())
    }
    fn status_with(&self, connected: bool) -> (usize, &str) {
        if self.repair.waiting {
            (2, "Bluetooth herstellen…")
        } else if self.repair.failed {
            (3, "Bluetooth-herstel niet gelukt")
        } else if self.busy {
            (2, "Bezig…")
        } else if self.error.is_some() {
            (3, "Actie mislukt")
        } else if !self.devices.contains_key(&self.id) {
            (0, "Kies een apparaat")
        } else if self.active().is_empty() {
            if connected && self.devices[&self.id].pro3 {
                (4, "Verbonden met ander apparaat")
            } else {
                (0, "Niet verbonden")
            }
        } else {
            (1, "Verbonden met Windows")
        }
    }
    unsafe fn draw(&mut self, add: bool) {
        let (i, label) = self.status();
        let mut tip = format!(
            "{}\n{}",
            self.devices
                .get(&self.id)
                .map(|d| d.name.as_str())
                .unwrap_or("AirPods Switch"),
            label
        );
        if self.devices.get(&self.id).is_some_and(|d| d.pro3) {
            let line = battery::line();
            if tip.encode_utf16().count() + line.encode_utf16().count() > 125 {
                tip = format!("AirPods Pro 3\n{label}")
            }
            tip.push_str("\n");
            tip.push_str(&line);
        }
        if !add && self.drawn == tip {
            return;
        }
        let mut n = self.data();
        n.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        n.hIcon = self.icons[i];
        n.uCallbackMessage = TRAY;
        put(&mut n.szTip, &tip);
        if Shell_NotifyIconW(
            if add || self.drawn.is_empty() {
                NIM_ADD
            } else {
                NIM_MODIFY
            },
            &n,
        )
        .as_bool()
        {
            self.drawn = tip
        } else {
            self.drawn.clear()
        }
    }
    unsafe fn check_adapter(&mut self) {
        use recovery::Event;
        match self.repair.tick() {
            Event::Start => {
                self.notice(
                    "Foutcode 43. De MediaTek Bluetooth-adapter wordt opnieuw gestart.",
                    false,
                );
                let hwnd = self.hwnd.0 as usize;
                std::thread::spawn(move || {
                    let ok = recovery::request();
                    let _ =
                        PostMessageW(HWND(hwnd as _), REPAIR_SENT, WPARAM(ok as usize), LPARAM(0));
                });
            }
            Event::Recovered => {
                self.error = None;
                if let Some(old) = self.watcher.take() {
                    let _ = old.Stop();
                }
                battery::forget_connection();
                self.watcher = battery::start().ok();
                self.notice("De Bluetooth-adapter werkt weer.", false);
            }
            Event::Failed => self.notice(
                "Bluetooth werkt nog niet. Controleer de MediaTek-adapter in Apparaatbeheer.",
                true,
            ),
            Event::None => {}
        }
    }
    unsafe fn refresh(&mut self) {
        self.check_adapter();
        if self.repair.waiting {
            self.draw(false);
            return;
        }
        if self.busy {
            return;
        }
        if self
            .error
            .is_some_and(|t| t.elapsed() > Duration::from_secs(12))
        {
            self.error = None
        }
        if let Ok(devices) = audio::scan() {
            self.devices = devices;
            if self.id.is_empty() {
                let mut choices = self
                    .devices
                    .iter()
                    .filter(|(_, d)| d.name.to_lowercase().contains("airpods"));
                if let Some((id, _)) = choices.next() {
                    if choices.next().is_none() {
                        self.id = id.clone();
                        self.save()
                    }
                }
            }
            if !self.routed.is_empty()
                && !self.active().is_empty()
                && audio::output().is_ok_and(|s| s != self.routed)
            {
                self.previous.clear();
                self.routed.clear();
            }
            if !self.routed.is_empty() && self.active().is_empty() {
                {
                    let _ = self.restore();
                }
                self.previous.clear();
                self.routed.clear();
            }
        }
        self.draw(false)
    }
    unsafe fn restore(&mut self) -> bool {
        let old = std::mem::take(&mut self.previous);
        self.routed.clear();
        old.is_empty() || audio::output().ok().as_ref() == Some(&old) || audio::route(&old).is_ok()
    }
    unsafe fn begin(&mut self, action: usize) {
        if self.busy {
            return;
        }
        self.refresh();
        if self.repair.waiting {
            return;
        }
        if !self.devices.contains_key(&self.id) {
            open("ms-settings:bluetooth");
            return;
        }
        let active = self.active();
        let action = if action == 0 {
            if active.is_empty() {
                1
            } else {
                2
            }
        } else {
            action
        };
        if active.is_empty() && self.auto {
            self.previous = audio::output().unwrap_or_default()
        }
        if !active.is_empty() && audio::output().is_ok_and(|s| s != active) {
            self.previous.clear();
            self.routed.clear()
        }
        self.busy = true;
        self.error = None;
        self.draw(false);
        let id = self.id.clone();
        let hwnd = self.hwnd.0 as usize;
        std::thread::spawn(move || {
            let init = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let ok = init
                && match action {
                    1 => audio::switch(&id, true),
                    2 => audio::switch(&id, false),
                    _ => audio::switch(&id, false) && audio::switch(&id, true),
                };
            if init {
                CoUninitialize()
            }
            let _ = PostMessageW(HWND(hwnd as _), DONE, WPARAM(action), LPARAM(ok as isize));
        });
    }
    unsafe fn finish(&mut self, action: usize, ok: bool) {
        self.busy = false;
        if let Ok(list) = audio::scan() {
            self.devices = list
        }
        let active = self.active();
        if !ok {
            if active.is_empty() {
                self.restore();
            }
            self.fail(if action==2{"Verbreek de verbinding via Bluetooth-instellingen."}else{"Doe je AirPods in. Verbreek zo nodig eerst de verbinding op je Mac of iPhone en klik opnieuw."});
        } else if action == 2 {
            battery::forget_connection();
            if self.restore() {
                self.notice(
                    "Verbinding verbroken. Kies je AirPods op je Apple-apparaat.",
                    false,
                )
            } else {
                self.fail("Verbinding verbroken. Kies je geluidsuitvoer met Win + Ctrl + V.")
            }
        } else if self.auto && audio::route(&active).is_err() {
            self.fail("Verbonden. Kies de AirPods als uitvoer met Win + Ctrl + V.");
        } else {
            if self.auto {
                self.routed = active
            }
            self.notice("Verbonden met Windows.", false)
        }
        self.draw(false);
    }
    unsafe fn fail(&mut self, msg: &str) {
        self.error = Some(Instant::now());
        self.notice(msg, true)
    }
    unsafe fn menu(&self) -> Result<(HMENU, Vec<String>)> {
        let m = CreatePopupMenu()?;
        let line = |i: usize, t: &str, enabled: bool, checked: bool| {
            AppendMenuW(
                m,
                if !enabled {
                    MF_GRAYED
                } else if checked {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                i,
                &HSTRING::from(t.replace('&', "&&")),
            )
        };
        let sep = || AppendMenuW(m, MF_SEPARATOR, 0, None);
        let ready = !self.busy && !self.repair.waiting && self.devices.contains_key(&self.id);
        let on = !self.active().is_empty();
        line(
            0,
            self.devices
                .get(&self.id)
                .map(|d| d.name.as_str())
                .unwrap_or("AirPods Switch"),
            false,
            false,
        )?;
        line(0, self.status().1, false, false)?;
        sep()?;
        line(1, "Verbinden", ready && !on, false)?;
        line(2, "Verbinding verbreken", ready && on, false)?;
        line(3, "Opnieuw verbinden", ready, false)?;
        sep()?;
        let sub = CreatePopupMenu()?;
        let mut ids = vec![];
        for (id, d) in &self.devices {
            AppendMenuW(
                sub,
                if *id == self.id {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                100 + ids.len(),
                &HSTRING::from(d.name.replace('&', "&&")),
            )?;
            ids.push(id.clone());
        }
        AppendMenuW(
            m,
            MF_POPUP
                | if ids.is_empty() || self.busy {
                    MF_GRAYED
                } else {
                    MF_STRING
                },
            sub.0 as usize,
            w!("AirPods selecteren"),
        )?;
        line(4, "Bluetooth-instellingen", true, false)?;
        line(5, "Wisselen naar Mac, iPhone of iPad", true, false)?;
        sep()?;
        line(6, "Starten met Windows", true, startup())?;
        line(7, "Automatisch audio omschakelen", !self.busy, self.auto)?;
        line(8, "Meldingen weergeven", true, self.tips)?;
        line(
            10,
            "Bluetooth automatisch herstellen (code 43)",
            self.repair.id.is_some() && !self.repair.waiting,
            self.repair.enabled && self.repair.id.is_some(),
        )?;
        sep()?;
        line(9, "Afsluiten", !self.busy, false)?;
        Ok((m, ids))
    }
    unsafe fn choose(&mut self, i: usize, ids: Vec<String>) {
        match i {
            1..=3 => self.begin(i),
            4 => open("ms-settings:bluetooth"),
            5 => {
                let _ = Command::new("notepad.exe")
                    .arg(
                        std::env::current_exe()
                            .unwrap()
                            .with_file_name("Handleiding.md"),
                    )
                    .spawn();
            }
            6 => {
                if toggle_start().is_err() {
                    self.fail("Starten met Windows kon niet worden aangepast.")
                }
            }
            7 => {
                self.auto = !self.auto;
                self.previous.clear();
                self.routed.clear();
                self.save()
            }
            8 => {
                self.tips = !self.tips;
                self.save()
            }
            9 => {
                let _ = PostMessageW(self.hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            10 => {
                self.repair.enabled = !self.repair.enabled;
                self.save();
                self.refresh();
            }
            100.. => {
                if let Some(id) = ids.get(i - 100) {
                    self.id = id.clone();
                    self.previous.clear();
                    self.routed.clear();
                    self.error = None;
                    self.save();
                    self.refresh()
                }
            }
            _ => {}
        }
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == TRAY && lp.0 as u32 == WM_RBUTTONUP {
        let menu = APP.with(|a| a.try_borrow().ok()?.menu().ok());
        if let Some((m, ids)) = menu {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(h);
            let i = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h, None).0;
            let _ = DestroyMenu(m);
            if i > 0 {
                APP.with(|a| a.borrow_mut().choose(i as usize, ids))
            }
        }
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        let _ = DestroyWindow(h);
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        APP.with(|a| {
            if let Ok(a) = a.try_borrow() {
                let _ = Shell_NotifyIconW(NIM_DELETE, &a.data());
            }
        });
        PostQuitMessage(0);
        return LRESULT(0);
    }
    let handled = APP.with(|a| {
        let Ok(mut a) = a.try_borrow_mut() else {
            return false;
        };
        if a.icons.is_empty() {
            return false;
        }
        match msg {
            TRAY if lp.0 as u32 == WM_LBUTTONUP => a.begin(0),
            DONE => a.finish(wp.0, lp.0 != 0),
            REPAIR_SENT => {
                if wp.0 == 0 && a.repair.waiting {
                    a.repair.waiting = false;
                    a.repair.failed = true;
                    a.notice(
                        "Hersteltaak niet bereikbaar. Controleer BluetoothHerstel.ps1.",
                        true,
                    );
                    a.draw(false)
                }
            }
            WM_TIMER => a.refresh(),
            _ if msg == a.restart => a.draw(true),
            _ => return false,
        }
        true
    });
    if handled {
        LRESULT(0)
    } else {
        DefWindowProcW(h, msg, wp, lp)
    }
}
unsafe fn run() -> Result<()> {
    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    if std::env::args().nth(1).as_deref() == Some("--diagnose") {
        println!("MediaTek: {}", recovery::diagnostic());
        println!("{}", audio::diagnose());
        return Ok(());
    }
    if FindWindowW(CLASS, NAME).is_ok() {
        return Ok(());
    }
    let instance = GetModuleHandleW(None)?;
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance.into(),
        lpszClassName: CLASS,
        ..Default::default()
    };
    RegisterClassW(&wc);
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        CLASS,
        NAME,
        WS_POPUP,
        0,
        0,
        0,
        0,
        None,
        None,
        instance,
        None,
    )?;
    let _ = fs::create_dir_all(folder());
    let conf = fs::read_to_string(setting()).unwrap_or_default();
    let mut lines = conf.lines();
    let mut app = App {
        hwnd: h,
        id: lines.next().unwrap_or("").into(),
        auto: lines.next() != Some("false"),
        tips: lines.next() != Some("false"),
        restart: RegisterWindowMessageW(w!("TaskbarCreated")),
        ..Default::default()
    };
    for bytes in [
        include_bytes!("e2e8f0.png").as_slice(),
        include_bytes!("36e49a.png"),
        include_bytes!("ffbc44.png"),
        include_bytes!("ff6262.png"),
        include_bytes!("409aff.png"),
    ] {
        app.icons.push(CreateIconFromResourceEx(
            bytes,
            true,
            0x30000,
            32,
            32,
            LR_DEFAULTCOLOR,
        )?);
    }
    app.repair.id = recovery::adapter();
    app.repair.enabled = lines.next() != Some("false");
    app.watcher = battery::start().ok();
    app.refresh();
    APP.with(|a| a.replace(app));
    SetTimer(h, 1, 1500, None);
    let mut m = MSG::default();
    while GetMessageW(&mut m, None, 0, 0).0 > 0 {
        let _ = TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    CoUninitialize();
    Ok(())
}
fn main() {
    unsafe {
        if let Err(e) = run() {
            let _ = MessageBoxW(None, &HSTRING::from(e.to_string()), NAME, MB_ICONERROR);
        }
    }
}

#[test]
fn takeover_colors() {
    let mut a = App::default();
    a.id = "test".into();
    a.devices.insert(a.id.clone(), audio::Buds::default());
    assert_eq!(a.status_with(true).0, 0);
    a.devices.get_mut("test").unwrap().pro3 = true;
    assert_eq!(a.status_with(false).0, 0);
    a.devices.get_mut("test").unwrap().active = "Windows".into();
    assert_eq!(a.status_with(true).0, 1);
    a.devices.get_mut("test").unwrap().active.clear();
    assert_eq!(a.status_with(true).0, 4);
    a.busy = true;
    assert_eq!(a.status_with(true).0, 2);
    a.busy = false;
    a.error = Some(Instant::now());
    assert_eq!(a.status_with(true).0, 3);
}
#[test]
#[ignore = "Live handoff to another device"]
fn live_handoff() {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
        let _watcher = battery::start().unwrap();
        let mut a = App::default();
        a.devices = audio::scan().unwrap();
        a.id = a.devices.iter().find(|(_, d)| d.pro3).unwrap().0.clone();
        for _ in 0..12 {
            std::thread::sleep(Duration::from_secs(1));
            a.devices = audio::scan().unwrap();
            if a.status().0 == 4 {
                break;
            }
        }
        println!("{:?}", a.status());
        assert_eq!(a.status().0, 4);
    }
}
