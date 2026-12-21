use std::{collections::BTreeMap, thread::sleep, time::Duration};
use windows::{
    core::*,
    Win32::{
        Devices::FunctionDiscovery::*,
        Media::{Audio::*, KernelStreaming::*},
        System::Com::*,
    },
};
unsafe fn take(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0.cast()));
    s
}
unsafe fn enumerator() -> Result<IMMDeviceEnumerator> {
    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
}
unsafe fn filter(d: &IMMDevice) -> Result<String> {
    let t: IDeviceTopology = d.Activate(CLSCTX_ALL, None)?;
    Ok(take(t.GetConnector(0)?.GetDeviceIdConnectedTo()?))
}
#[derive(Default, Clone, Debug)]
pub struct Buds {
    pub name: String,
    pub active: String,
    pub pro3: bool,
    filters: Vec<String>,
}
pub type Devices = BTreeMap<String, Buds>;
pub unsafe fn scan() -> Result<Devices> {
    let e = enumerator()?;
    let mut found = Devices::new();
    for flow in [eRender, eCapture] {
        let list = e.EnumAudioEndpoints(flow, DEVICE_STATE(9))?;
        for i in 0..list.GetCount()? {
            let Ok(d) = list.Item(i) else { continue };
            let Ok(p) = d.OpenPropertyStore(STGM_READ) else {
                continue;
            };
            let name = p
                .GetValue(&PKEY_Device_FriendlyName)
                .unwrap_or_default()
                .to_string();
            let id = p
                .GetValue(&PKEY_Device_ContainerId)
                .unwrap_or_default()
                .to_string();
            if id.len() != 38 || id == "{00000000-0000-0000-0000-000000000000}" {
                continue;
            }
            if flow == eCapture && !found.contains_key(&id) {
                continue;
            }
            let Ok(f) = filter(&d) else { continue };
            let low = f.to_lowercase();
            if !low.contains(r"\bthenum#") && !low.contains(r"\bthhfenum#") {
                continue;
            }
            let dev = found.entry(id).or_default();
            dev.pro3 |= low.contains("vid&0001004c_pid&2027");
            if flow == eRender {
                if dev.name.is_empty() || low.contains("0000110b") {
                    dev.name = name;
                }
                if d.GetState()? == DEVICE_STATE_ACTIVE
                    && (dev.active.is_empty() || low.contains("0000110b"))
                {
                    dev.active = take(d.GetId()?);
                }
            }
            if !dev.filters.contains(&f) {
                dev.filters.push(f);
            }
        }
    }
    Ok(found)
}
pub unsafe fn command(dev: &Buds, on: bool) -> Result<()> {
    let e = enumerator()?;
    let mut prop = KSIDENTIFIER::default();
    prop.Anonymous.Anonymous = KSIDENTIFIER_0_0 {
        Set: KSPROPSETID_BtAudio,
        Id: if on { 0 } else { 1 },
        Flags: KSPROPERTY_TYPE_GET,
    };
    let mut success = false;
    let mut last = Error::from_hresult(HRESULT(0x80004005u32 as i32));
    for f in &dev.filters {
        let r = e
            .GetDevice(&HSTRING::from(f))
            .and_then(|d| d.Activate::<IKsControl>(CLSCTX_ALL, None))
            .and_then(|k| {
                k.KsProperty(
                    &prop,
                    std::mem::size_of_val(&prop) as u32,
                    std::ptr::null_mut(),
                    0,
                    &mut 0,
                )
            });
        match r {
            Ok(_) => success = true,
            Err(err) => last = err,
        }
    }
    if success {
        Ok(())
    } else {
        Err(last)
    }
}
pub unsafe fn switch(id: &str, on: bool) -> bool {
    for _ in 0..2 {
        let Some(dev) = scan().ok().and_then(|mut s| s.remove(id)) else {
            return false;
        };
        if dev.active.is_empty() != on {
            return true;
        }
        let _ = command(&dev, on);
        for _ in 0..12 {
            sleep(Duration::from_millis(450));
            if scan()
                .ok()
                .and_then(|s| s.get(id).map(|d| !d.active.is_empty()))
                == Some(on)
            {
                return true;
            }
        }
    }
    false
}
// IPolicyConfig, Vista+ variant with ResetDeviceFormat. Keep communications separate.
windows::core::imp::define_interface!(Policy, PolicyVtbl, 0xf8679f50_850a_41cf_9c72_430f290290c8);
#[repr(C)]
pub struct PolicyVtbl {
    base: IUnknown_Vtbl,
    other: [usize; 10],
    set: unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, ERole) -> HRESULT,
}
unsafe fn policy() -> Result<Policy> {
    CoCreateInstance(
        &GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9),
        None,
        CLSCTX_ALL,
    )
}
pub unsafe fn output() -> Result<String> {
    Ok(take(
        enumerator()?
            .GetDefaultAudioEndpoint(eRender, eMultimedia)?
            .GetId()?,
    ))
}
pub unsafe fn route(id: &str) -> Result<()> {
    let h = HSTRING::from(id);
    if enumerator()?.GetDevice(&h)?.GetState()? != DEVICE_STATE_ACTIVE {
        return Err(Error::from_hresult(HRESULT(-1)));
    }
    let p = policy()?;
    for role in [eConsole, eMultimedia] {
        (p.vtable().set)(p.as_raw(), PCWSTR(h.as_ptr()), role).ok()?
    }
    Ok(())
}
pub unsafe fn diagnose() -> String {
    format!(
        "Devices: {:#?}\nDefault: {:?}\nPolicy: {}",
        scan(),
        output(),
        policy().is_ok()
    )
}
