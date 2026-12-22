use std::{sync::Mutex, time::Instant};
use windows::{
    core::Result, Devices::Bluetooth::Advertisement::*, Foundation::TypedEventHandler,
    Storage::Streams::DataReader,
};

#[derive(Default)]
struct Reading {
    source: u64,
    seen: Option<Instant>,
    case_charging: bool,
    case_missing: bool,
    connection: u8,
    cells: [Option<(u8, Instant)>; 3],
}
static DATA: Mutex<Reading> = Mutex::new(Reading {
    source: 0,
    seen: None,
    case_charging: false,
    case_missing: false,
    connection: 0,
    cells: [None; 3],
});

// Apple proximity pairing, manufacturer 0x004c, AirPods Pro 3 product 0x2027.
// Only the public eleven-byte header is read.
fn decode(b: &[u8]) -> Option<[u8; 3]> {
    if b.len() < 8 || b[0] != 7 || b[1] != 25 || b[3..5] != [0x27, 0x20] {
        return None;
    }
    let mut levels = [b[6] >> 4, b[6] & 15, b[7] & 15];
    if b[5] & 32 != 0 {
        levels.swap(0, 1)
    }
    Some(levels)
}
impl Reading {
    fn update(&mut self, source: u64, levels: [u8; 3], charging: bool, connection: u8) {
        let now = Instant::now();
        let has_case = levels[2] <= 10;
        if self.source != source {
            // Prefer a complete report when the case opens and the address rotates.
            if self.seen.is_some_and(|t| t.elapsed().as_secs() < 4)
                && !(has_case && (self.case_missing || self.cells[2].is_none()))
            {
                return;
            }
            self.source = source;
        }
        self.seen = Some(now);
        self.connection = connection;
        self.case_missing = !has_case;
        if has_case {
            self.case_charging = charging
        }
        for (cell, n) in self.cells.iter_mut().zip(levels) {
            if n <= 10 {
                *cell = Some((n * 10, now))
            }
        }
    }
    fn connected(&self) -> bool {
        // Proximity state 4 idle, 5 media, 6 call, 7 ringing.
        matches!(self.connection, 4..=7) && self.seen.is_some_and(|t| t.elapsed().as_secs() < 15)
    }
    fn line(&self) -> String {
        let [l, r, c] = std::array::from_fn(|i| {
            let Some((pct, t)) = self.cells[i] else {
                return "—".to_string();
            };
            let age = t.elapsed().as_secs();
            if age >= 86400 {
                return "—".into();
            }
            if age >= 90 || (i == 2 && self.case_missing) {
                let time = match age {
                    0..60 => "<1m".into(),
                    60..3600 => format!("{}m", age / 60),
                    _ => format!("{}u", age / 3600),
                };
                return format!("{pct}% ({time} geleden)");
            }
            if i == 2 && self.case_charging {
                format!("{pct}% ⚡")
            } else {
                format!("{pct}%")
            }
        });
        if c == "—" {
            format!("Links {l}   Rechts {r}\nDoosje — open het klepje")
        } else {
            format!("Links {l}   Rechts {r}\nDoosje {c}")
        }
    }
}
pub fn connected() -> bool {
    DATA.lock().unwrap().connected()
}
pub fn forget_connection() {
    DATA.lock().unwrap().connection = 0;
}
pub fn line() -> String {
    DATA.lock().unwrap().line()
}
pub fn start() -> Result<BluetoothLEAdvertisementWatcher> {
    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    watcher.Received(&TypedEventHandler::new(
        |_, args: &Option<BluetoothLEAdvertisementReceivedEventArgs>| {
            if let Some(evt) = args {
                if evt.RawSignalStrengthInDBm()? < -80 {
                    return Ok(());
                }
                let parts = evt.Advertisement()?.GetManufacturerDataByCompanyId(76)?;
                for i in 0..parts.Size()? {
                    let data = parts.GetAt(i)?.Data()?;
                    if data.Length()? < 27 {
                        continue;
                    }
                    let mut header = [0; 11];
                    DataReader::FromBuffer(&data)?.ReadBytes(&mut header)?;
                    if let Some(levels) = decode(&header) {
                        DATA.lock().unwrap().update(
                            evt.BluetoothAddress()?,
                            levels,
                            header[7] & 0x40 != 0,
                            header[10],
                        );
                    }
                }
            }
            Ok(())
        },
    ))?;
    watcher.Start()?;
    Ok(watcher)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn charger_and_address_rotation() {
        let mut r = Reading::default();
        r.update(1, [6, 7, 15], false, 0);
        r.update(2, [6, 7, 4], true, 0);
        assert!(r.line().ends_with("Doosje 40% ⚡"));
        r.seen = None;
        r.update(3, [7, 8, 15], false, 0);
        assert!(r.line().ends_with("Doosje 40% (<1m geleden)"));
        r.cells[2] = Some((40, Instant::now() - std::time::Duration::from_secs(600)));
        assert!(r.line().ends_with("Doosje 40% (10m geleden)"));
        r.update(3, [8, 9, 6], false, 0);
        assert!(r.line().ends_with("Doosje 60%"));
    }
    #[test]
    fn connection_expires_independently_of_battery() {
        let mut r = Reading::default();
        for code in [0, 4, 5, 6, 7, 8] {
            r.update(1, [6, 8, 7], false, code);
            assert_eq!(r.connected(), matches!(code, 4..=7));
        }
        r.update(1, [6, 8, 7], false, 5);
        r.seen = Some(Instant::now() - std::time::Duration::from_secs(16));
        assert!(!r.connected());
        assert!(r.line().contains("80%"));
    }
    #[test]
    fn sides() {
        assert_eq!(decode(&[7, 25, 1, 39, 32, 0, 0x89, 0xd3]), Some([8, 9, 3]));
        assert_eq!(
            decode(&[7, 25, 1, 39, 32, 32, 0x89, 0xdf]),
            Some([9, 8, 15])
        );
        assert_eq!(decode(&[7, 25, 1, 14, 32, 0, 0x89, 0xd3]), None);
        assert_eq!(decode(&[]), None);
    }
    #[test]
    fn unavailable() {
        let mut r = Reading::default();
        r.update(1, [0, 10, 15], false, 0);
        r.update(2, [8, 9, 15], false, 0);
        assert_eq!(r.line(), "Links 0%   Rechts 100%\nDoosje — open het klepje");
        r.cells[0] = Some((10, Instant::now() - std::time::Duration::from_secs(91)));
        assert!(r.line().starts_with("Links 10% (1m geleden)"));
    }
}

#[test]
#[ignore = "Live BLE test with nearby AirPods Pro 3"]
fn live() {
    unsafe {
        use windows::Win32::System::Com::*;
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap()
    }
    let watcher = start().unwrap();
    for _ in 0..45 {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let status = line();
        if status.contains('%') {
            println!("{status}");
            if !status.contains('—') {
                return;
            }
        }
    }
    panic!("No complete reading. Watcher status {:?}", watcher.Status());
}
