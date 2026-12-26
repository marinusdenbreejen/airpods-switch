use std::{
    os::windows::process::CommandExt,
    process::Command,
    time::{Duration, Instant},
};
use windows::{core::HSTRING, Win32::Devices::DeviceAndDriverInstallation::*};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum State {
    Healthy,
    Failed43,
    Other,
}

fn probe(id: &str) -> State {
    let (mut node, mut flags, mut code) = (0, CM_DEVNODE_STATUS_FLAGS(0), CM_PROB(0));
    unsafe {
        if CM_Locate_DevNodeW(&mut node, &HSTRING::from(id), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS
            || CM_Get_DevNode_Status(&mut flags, &mut code, node, 0) != CR_SUCCESS
        {
            return State::Other;
        }
    }
    if code == CM_PROB_FAILED_POST_START {
        State::Failed43
    } else if code.0 == 0 && flags.0 & DN_STARTED.0 != 0 {
        State::Healthy
    } else {
        State::Other
    }
}
pub fn adapter() -> Option<String> {
    let id = std::fs::read_to_string(super::folder().join("herstel.txt"))
        .ok()?
        .trim()
        .to_owned();
    let suffix = id.strip_prefix(r"USB\VID_0489&PID_E0E2&MI_00\")?;
    if suffix.is_empty()
        || suffix.len() > 80
        || !suffix.bytes().all(|c| c.is_ascii_hexdigit() || c == b'&')
    {
        return None;
    }
    Some(id)
}
pub fn diagnostic() -> String {
    adapter()
        .map(|id| format!("{:?}", probe(&id)))
        .unwrap_or_else(|| "Niet ingesteld".into())
}
#[derive(Default)]
pub struct Monitor {
    pub id: Option<String>,
    pub enabled: bool,
    failed_since: Option<Instant>,
    healthy_since: Option<Instant>,
    attempted: Option<Instant>,
    locked: bool,
    pub waiting: bool,
    pub failed: bool,
}
#[derive(Debug, PartialEq)]
pub enum Event {
    None,
    Start,
    Recovered,
    Failed,
}
impl Monitor {
    pub fn tick(&mut self) -> Event {
        if !self.enabled && !self.waiting {
            self.failed = false;
            self.failed_since = None;
            return Event::None;
        }
        let Some(id) = &self.id else {
            return Event::None;
        };
        self.observe(probe(id), Instant::now())
    }
    fn observe(&mut self, state: State, now: Instant) -> Event {
        let since_attempt = self
            .attempted
            .map(|t| now.duration_since(t).as_secs())
            .unwrap_or(u64::MAX);
        if state == State::Healthy {
            self.failed_since = None;
            let good_for = now.duration_since(*self.healthy_since.get_or_insert(now));
            if good_for.as_secs() >= 30 {
                self.locked = false
            }
            if (self.waiting || self.failed) && good_for.as_secs() >= 5 {
                self.waiting = false;
                self.failed = false;
                return Event::Recovered;
            }
        } else {
            self.healthy_since = None
        }
        if self.waiting {
            if since_attempt >= 50 {
                self.waiting = false;
                self.failed = true;
                return Event::Failed;
            }
            return Event::None;
        }
        if state != State::Failed43 {
            self.failed_since = None;
            if state == State::Other {
                self.failed = false
            }
            return Event::None;
        }
        let duration = now.duration_since(*self.failed_since.get_or_insert(now));
        if duration < Duration::from_secs(6) {
            return Event::None;
        }
        if self.locked || since_attempt < 600 {
            if !self.failed {
                self.failed = true;
                return Event::Failed;
            }
            return Event::None;
        }
        self.locked = true;
        self.attempted = Some(now);
        self.waiting = true;
        self.failed = false;
        Event::Start
    }
}
// No user arguments, device IDs or script paths are passed to the elevated task.
pub fn request() -> bool {
    let Some(root) = std::env::var_os("SystemRoot") else {
        return false;
    };
    Command::new(std::path::PathBuf::from(root).join(r"System32\schtasks.exe"))
        .args(["/Run", "/TN", r"\AirPodsSwitch-MediaTek43"])
        .creation_flags(0x08000000)
        .status()
        .is_ok_and(|s| s.success())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn at(t: Instant, s: u64) -> Instant {
        t + Duration::from_secs(s)
    }
    #[test]
    fn persistent_43_is_repaired_once() {
        let mut m = Monitor::default();
        let t = Instant::now();
        assert_eq!(m.observe(State::Failed43, t), Event::None);
        assert_eq!(m.observe(State::Failed43, at(t, 6)), Event::Start);
        assert_eq!(m.observe(State::Other, at(t, 8)), Event::None);
        assert_eq!(m.observe(State::Healthy, at(t, 12)), Event::None);
        assert_eq!(m.observe(State::Healthy, at(t, 18)), Event::Recovered);
        m.observe(State::Healthy, at(t, 45));
        m.observe(State::Failed43, at(t, 50));
        assert_eq!(m.observe(State::Failed43, at(t, 60)), Event::Failed);
        assert_eq!(m.observe(State::Failed43, at(t, 607)), Event::Start);
    }
    #[test]
    fn no_restart_loop() {
        let mut m = Monitor::default();
        let t = Instant::now();
        m.observe(State::Failed43, t);
        m.observe(State::Failed43, at(t, 7));
        assert_eq!(m.observe(State::Failed43, at(t, 58)), Event::Failed);
        assert_eq!(m.observe(State::Failed43, at(t, 7200)), Event::None);
    }
    #[test]
    fn other_and_transient_errors_are_ignored() {
        let mut m = Monitor::default();
        let t = Instant::now();
        for (i, s) in [
            State::Healthy,
            State::Other,
            State::Failed43,
            State::Other,
            State::Failed43,
            State::Healthy,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(m.observe(s, at(t, i as u64 * 4)), Event::None);
        }
        assert!(m.attempted.is_none());
    }
}
