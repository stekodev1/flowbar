//! Processor, memory, disks, network traffic. Read only while something shows them.
use std::ffi::{c_char, c_int, c_uint, c_void};
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gpu {
    pub name: String,
    /// 0–1.
    pub load: f32,
    pub vram_used: u64,
    pub vram_total: u64,
    /// Celsius.
    pub temp: Option<u32>,
    /// Watts.
    pub power_w: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
    /// How much of the time the drive it is on was at work, 0–1.
    pub busy: f32,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    /// 0–1.
    pub cpu: f32,
    pub gpu: Option<Gpu>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disks: Vec<Disk>,
    /// Bytes per second.
    pub down: f64,
    pub up: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub exe: String,
    pub cpu: f32,
    pub memory: u64,
}

#[repr(C)]
#[derive(Default)]
struct NvmlUtil {
    gpu: c_uint,
    memory: c_uint,
}
#[repr(C)]
#[derive(Default)]
struct NvmlMem {
    total: u64,
    free: u64,
    used: u64,
}

struct Nvml {
    _lib: HMODULE,
    dev: *mut c_void,
    name: String,
    shutdown: unsafe extern "C" fn() -> c_int,
    util: unsafe extern "C" fn(*mut c_void, *mut NvmlUtil) -> c_int,
    mem: Option<unsafe extern "C" fn(*mut c_void, *mut NvmlMem) -> c_int>,
    temp: Option<unsafe extern "C" fn(*mut c_void, c_uint, *mut c_uint) -> c_int>,
    power: Option<unsafe extern "C" fn(*mut c_void, *mut c_uint) -> c_int>,
}
unsafe impl Send for Nvml {}

impl Nvml {
    fn open() -> Option<Nvml> {
        unsafe {
            let lib = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            macro_rules! sym {
                ($name:expr, $ty:ty) => {
                    GetProcAddress(lib, $name).map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, $ty>(f))
                };
            }
            let init: unsafe extern "C" fn() -> c_int = sym!(s!("nvmlInit_v2"), unsafe extern "C" fn() -> c_int).or_else(|| sym!(s!("nvmlInit"), unsafe extern "C" fn() -> c_int))?;
            let shutdown = sym!(s!("nvmlShutdown"), unsafe extern "C" fn() -> c_int)?;
            let get_dev = sym!(s!("nvmlDeviceGetHandleByIndex_v2"), unsafe extern "C" fn(c_uint, *mut *mut c_void) -> c_int)
                .or_else(|| sym!(s!("nvmlDeviceGetHandleByIndex"), unsafe extern "C" fn(c_uint, *mut *mut c_void) -> c_int))?;
            let util = sym!(s!("nvmlDeviceGetUtilizationRates"), unsafe extern "C" fn(*mut c_void, *mut NvmlUtil) -> c_int)?;
            let mem = sym!(s!("nvmlDeviceGetMemoryInfo"), unsafe extern "C" fn(*mut c_void, *mut NvmlMem) -> c_int);
            let temp = sym!(s!("nvmlDeviceGetTemperature"), unsafe extern "C" fn(*mut c_void, c_uint, *mut c_uint) -> c_int);
            let power = sym!(s!("nvmlDeviceGetPowerUsage"), unsafe extern "C" fn(*mut c_void, *mut c_uint) -> c_int);
            let get_name = sym!(s!("nvmlDeviceGetName"), unsafe extern "C" fn(*mut c_void, *mut c_char, c_uint) -> c_int);
            if init() != 0 {
                let _ = FreeLibrary(lib);
                return None;
            }
            let mut dev = std::ptr::null_mut();
            if get_dev(0, &mut dev) != 0 || dev.is_null() {
                let _ = shutdown();
                let _ = FreeLibrary(lib);
                return None;
            }
            let mut name = String::from("GPU");
            if let Some(f) = get_name {
                let mut buf = [0u8; 96];
                if f(dev, buf.as_mut_ptr() as *mut c_char, buf.len() as c_uint) == 0 {
                    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
                    let s = String::from_utf8_lossy(&buf[..end]).trim().to_string();
                    if !s.is_empty() {
                        name = s;
                    }
                }
            }
            Some(Nvml { _lib: lib, dev, name, shutdown, util, mem, temp, power })
        }
    }
    fn sample(&self) -> Gpu {
        unsafe {
            let mut u = NvmlUtil::default();
            let load = if (self.util)(self.dev, &mut u) == 0 { (u.gpu as f32 / 100.0).clamp(0.0, 1.0) } else { 0.0 };
            let mut m = NvmlMem::default();
            let (vram_used, vram_total) = match self.mem {
                Some(f) if f(self.dev, &mut m) == 0 => (m.used, m.total),
                _ => (0, 0),
            };
            let mut t = 0u32;
            let temp = match self.temp {
                Some(f) if f(self.dev, 0, &mut t) == 0 => Some(t),
                _ => None,
            };
            let mut mw = 0u32;
            let power_w = match self.power {
                Some(f) if f(self.dev, &mut mw) == 0 => Some((mw + 500) / 1000),
                _ => None,
            };
            Gpu { name: self.name.clone(), load, vram_used, vram_total, temp, power_w }
        }
    }
}
impl Drop for Nvml {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.shutdown)();
            let _ = FreeLibrary(self._lib);
        }
    }
}

#[derive(Default)]
pub struct Sampler {
    cpu: (u64, u64),
    net: Option<(u64, u64, Instant)>,
    net_if: Option<(u32, Instant)>,
    /// Idle time and clock of each drive, by its number.
    drives: std::collections::HashMap<u32, (i64, i64)>,
    drive_nums: std::collections::HashMap<char, Option<u32>>,
    cached_disks: Vec<Disk>,
    disks_at: Option<Instant>,
    per_process: std::collections::HashMap<u32, u64>,
    exe_cache: std::collections::HashMap<u32, String>,
    process_total: u64,
    gpu_probed: bool,
    nvml: Option<Nvml>,
}

fn ft(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    // Kernel time includes idle time.
    (ft(i), ft(k) + ft(u))
}

impl Sampler {
    pub fn sample(&mut self) -> Stats {
        let (idle, total) = cpu_times();
        let (di, dt) = (idle.saturating_sub(self.cpu.0), total.saturating_sub(self.cpu.1));
        let first = self.cpu.1 == 0;
        self.cpu = (idle, total);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe {
            let _ = GlobalMemoryStatusEx(&mut m);
        }
        let (rx, tx) = self.traffic();
        let now = Instant::now();
        let (mut down, mut up) = (0.0, 0.0);
        if let Some((r0, t0, at)) = self.net {
            let s = (now - at).as_secs_f64().max(0.001);
            (down, up) = (rx.saturating_sub(r0) as f64 / s, tx.saturating_sub(t0) as f64 / s);
        }
        self.net = Some((rx, tx, now));
        if self.disks_at.is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(30)) {
            self.cached_disks = disks();
            self.disks_at = Some(now);
            self.drive_nums.clear();
        }
        let mut disks = self.cached_disks.clone();
        self.activity(&mut disks);
        if !self.gpu_probed {
            self.gpu_probed = true;
            self.nvml = Nvml::open();
        }
        let gpu = self.nvml.as_ref().map(Nvml::sample);
        Stats { cpu: if first || dt == 0 { 0.0 } else { 1.0 - di as f32 / dt as f32 }, gpu, mem_used: m.ullTotalPhys - m.ullAvailPhys, mem_total: m.ullTotalPhys, disks, down, up }
    }

    /// Partitions of one drive share its activity, as in Task Manager.
    fn activity(&mut self, disks: &mut [Disk]) {
        let mut seen = std::collections::HashMap::new();
        for d in disks {
            let Some(n) = *self.drive_nums.entry(d.letter).or_insert_with(|| drive(d.letter)) else { continue };
            let Some(now) = seen.get(&n).copied().or_else(|| drive_times(n)) else { continue };
            seen.insert(n, now);
            d.busy = self.drives.get(&n).map_or(0.0, |was| busy(*was, now));
        }
        self.drives = seen;
    }

    /// The hungriest programs, processes of one program added together.
    pub fn top(&mut self, n: usize, by_memory: bool) -> Vec<Process> {
        let mut out: Vec<Process> = vec![];
        let mut seen = std::collections::HashMap::new();
        let (_, total) = cpu_times();
        let dt = total.saturating_sub(self.process_total).max(1);
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                let pid = e.th32ProcessID;
                if let Some(p) = (pid > 4).then(|| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()).flatten() {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let exe = if let Some(cached) = self.exe_cache.get(&pid) {
                        cached.clone()
                    } else {
                        let (mut buf, mut len) = ([0u16; 1024], 1024u32);
                        let found = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                            .map(|_| String::from_utf16_lossy(&buf[..len as usize]))
                            .unwrap_or_default();
                        if !found.is_empty() {
                            self.exe_cache.insert(pid, found.clone());
                        }
                        found
                    };
                    let _ = CloseHandle(p);
                    let used = ft(k) + ft(u);
                    let cpu = self.per_process.get(&pid).map_or(0.0, |old| used.saturating_sub(*old) as f32 / dt as f32);
                    seen.insert(pid, used);
                    if !exe.is_empty() {
                        match out.iter_mut().find(|o| o.exe == exe) {
                            Some(o) => {
                                o.cpu += cpu;
                                o.memory += c.PrivateUsage as u64;
                            }
                            None => out.push(Process { exe, cpu, memory: c.PrivateUsage as u64 }),
                        }
                    }
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.per_process = seen;
        self.exe_cache.retain(|pid, _| self.per_process.contains_key(pid));
        self.process_total = total;
        if by_memory {
            out.sort_by_key(|p| std::cmp::Reverse(p.memory));
        } else {
            out.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
        }
        out.truncate(n);
        out
    }

    fn traffic(&mut self) -> (u64, u64) {
        unsafe {
            let now = Instant::now();
            let idx = match self.net_if {
                Some((i, at)) if now.duration_since(at) < std::time::Duration::from_secs(15) => Some(i),
                _ => {
                    let mut i = 0u32;
                    if GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut i) == 0 {
                        self.net_if = Some((i, now));
                        Some(i)
                    } else {
                        self.net_if = None;
                        None
                    }
                }
            };
            let Some(i) = idx else { return (0, 0) };
            let mut row = MIB_IF_ROW2 { InterfaceIndex: i, ..Default::default() };
            if GetIfEntry2(&mut row).is_err() {
                self.net_if = None;
                return (0, 0);
            }
            (row.InOctets, row.OutOctets)
        }
    }
}

/// The part of the time between two readings of (idle time, clock) that was not idle.
fn busy(was: (i64, i64), now: (i64, i64)) -> f32 {
    let (idle, time) = (now.0 - was.0, now.1 - was.1);
    if time <= 0 {
        return 0.0;
    }
    (1.0 - idle as f64 / time as f64).clamp(0.0, 1.0) as f32
}
/// Ask a drive something that needs no rights and does not wake it up.
fn ask<T: Default>(path: &str, code: u32) -> Option<T> {
    unsafe {
        let h = CreateFileW(&HSTRING::from(path), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let (mut out, mut n) = (T::default(), 0u32);
        let done = DeviceIoControl(h, code, None, 0, Some(&mut out as *mut T as _), size_of::<T>() as u32, Some(&mut n), None);
        let _ = CloseHandle(h);
        done.ok().map(|_| out)
    }
}
/// The number of the drive a letter is on. A volume over several drives has none.
fn drive(letter: char) -> Option<u32> {
    ask::<STORAGE_DEVICE_NUMBER>(&format!(r"\\.\{letter}:"), IOCTL_STORAGE_GET_DEVICE_NUMBER).map(|d| d.DeviceNumber)
}
fn drive_times(n: u32) -> Option<(i64, i64)> {
    ask::<DISK_PERFORMANCE>(&format!(r"\\.\PhysicalDrive{n}"), IOCTL_DISK_PERFORMANCE).map(|p| (p.IdleTime, p.QueryTime))
}

/// The letters of the disks that are built in, or behave like it.
pub(crate) fn fixed() -> Vec<char> {
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let letters = (0..26u32).filter(|i| mask & (1 << i) != 0).map(|i| (b'A' + i as u8) as char);
    letters.filter(|l| unsafe { GetDriveTypeW(&HSTRING::from(format!("{l}:\\"))) == FIXED }).collect()
}
pub fn disks() -> Vec<Disk> {
    fixed()
        .into_iter()
        .filter_map(|letter| unsafe {
            let root = HSTRING::from(format!("{letter}:\\"));
            let (mut free, mut total) = (0u64, 0u64);
            GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
            let mut b = [0u16; 64];
            let _ = GetVolumeInformationW(&root, Some(&mut b), None, None, None, None);
            (total > 0).then(|| Disk { letter, label: crate::util::text(&b), free, total, busy: 0.0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_is_the_time_not_idle() {
        assert_eq!(busy((0, 0), (75, 100)), 0.25);
        assert_eq!(busy((50, 100), (50, 200)), 1.0);
        // The two clocks are not read at the very same moment.
        assert_eq!(busy((0, 0), (101, 100)), 0.0);
        assert_eq!(busy((10, 100), (10, 100)), 0.0);
        // After a drive was taken out and another has its number.
        assert_eq!(busy((500, 900), (1, 2)), 0.0);
    }
}
