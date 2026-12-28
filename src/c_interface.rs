// Take a look at the license at the top of the repository in the LICENSE file.

use crate::{
    DiskRefreshInclude, Disks, Motherboard, Networks, Pid, Process, ProcessesToUpdate, Product,
    System,
};
use libc::{self, c_char, c_float, c_uint, c_void, size_t};
use std::borrow::BorrowMut;
use std::ffi::CString;

/// on windows, libc has not include pid_t.
#[cfg(target_os = "windows")]
pub type PID = usize;

/// other platforms, use libc::pid_t
#[cfg(not(target_os = "windows"))]
pub type PID = libc::pid_t;

/// Equivalent of [`System`][crate::System] struct.
pub type CSystem = *mut c_void;
/// Equivalent of [`Process`][crate::Process] struct.
pub type CProcess = *const c_void;
/// C string returned from `CString::into_raw`.
pub type RString = *const c_char;
/// Callback used by [`processes`][crate::System#method.processes].
pub type ProcessLoop = extern "C" fn(pid: PID, process: CProcess, data: *mut c_void) -> bool;
/// Callback used by [`tasks`][crate::Process#method.tasks].
pub type ProcessPidLoop = extern "C" fn(pid: PID, data: *mut c_void) -> bool;
/// Equivalent of [`Networks`][crate::Networks] struct.
pub type CNetworks = *mut c_void;
/// Equivalent of [`Disks`][crate::Disks] struct.
pub type CDisks = *mut c_void;

/// Each destructor recovers a box of the concrete object behind its opaque handle.
fn into_handle<T>(initialized: Result<T, crate::Error>) -> *mut c_void {
    match initialized {
        Ok(value) => Box::into_raw(Box::new(value)).cast(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Creates a system handle, or returns null if [`System::new`] fails.
/// Release a successful handle once with [`sysinfo_destroy`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_init() -> CSystem {
    into_handle(System::new())
}

/// Equivalent of `System::drop()`. Important in C to cleanup memory.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_destroy(system: CSystem) {
    assert!(!system.is_null());
    unsafe {
        drop(Box::from_raw(system as *mut System));
    }
}

/// Equivalent of [`System::refresh_memory()`][crate::System#method.refresh_memory].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_refresh_memory(system: CSystem) {
    assert!(!system.is_null());
    unsafe {
        let mut system: Box<System> = Box::from_raw(system as *mut System);
        {
            let system: &mut System = system.borrow_mut();
            system.refresh_memory();
        }
        let _ = Box::into_raw(system);
    }
}

/// Equivalent of [`System::refresh_cpu_usage()`][crate::System#method.refresh_cpu_usage].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_refresh_cpu(system: CSystem) {
    assert!(!system.is_null());
    unsafe {
        let mut system: Box<System> = Box::from_raw(system as *mut System);
        {
            let system: &mut System = system.borrow_mut();
            system.refresh_cpu_usage();
        }
        let _ = Box::into_raw(system);
    }
}

/// Equivalent of [`System::refresh_all()`][crate::System#method.refresh_all].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_refresh_all(system: CSystem) {
    assert!(!system.is_null());
    unsafe {
        let mut system: Box<System> = Box::from_raw(system as *mut System);
        {
            let system: &mut System = system.borrow_mut();
            system.refresh_all();
        }
        let _ = Box::into_raw(system);
    }
}

/// Equivalent of [`System::refresh_processes(ProcessesToUpdate::All)`].
///
/// [`System::refresh_processes(ProcessesToUpdate::All)`]: crate::System#method.refresh_processes
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_refresh_processes(system: CSystem) {
    assert!(!system.is_null());
    unsafe {
        let mut system: Box<System> = Box::from_raw(system as *mut System);
        {
            let system: &mut System = system.borrow_mut();
            system.refresh_processes(ProcessesToUpdate::All, true);
        }
        let _ = Box::into_raw(system);
    }
}

/// Equivalent of [`System::refresh_processes(ProcessesToUpdate::Some(pid))`].
///
/// [`System::refresh_processes(ProcessesToUpdate::Some(pid))`]: crate::System#method.refresh_processes
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_refresh_process(system: CSystem, pid: PID) {
    assert!(!system.is_null());
    unsafe {
        let mut system: Box<System> = Box::from_raw(system as *mut System);
        {
            let system: &mut System = system.borrow_mut();
            system.refresh_processes(ProcessesToUpdate::Some(&[Pid::from_u32(pid as _)]), true);
        }
        let _ = Box::into_raw(system);
    }
}

/// Creates a disk handle, or returns null if [`Disks::new`] fails.
/// Release a successful handle once with [`sysinfo_disks_destroy`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_disks_init() -> CDisks {
    into_handle(Disks::new())
}

/// Equivalent of `Disks::drop()`. Important in C to cleanup memory.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_disks_destroy(disks: CDisks) {
    assert!(!disks.is_null());
    unsafe {
        drop(Box::from_raw(disks as *mut Disks));
    }
}

/// Equivalent of [`Disks::refresh()`][crate::Disks#method.refresh].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_disks_refresh(disks: CDisks) {
    assert!(!disks.is_null());
    unsafe {
        let mut disks: Box<Disks> = Box::from_raw(disks as *mut Disks);
        {
            let disks: &mut Disks = disks.borrow_mut();
            disks.refresh(DiskRefreshInclude {
                remove_not_listed_disks: true,
                ..DiskRefreshInclude::default()
            });
        }
        let _ = Box::into_raw(disks);
    }
}

/// Equivalent of [`System::total_memory()`][crate::System#method.total_memory].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_total_memory(system: CSystem) -> size_t {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = system.total_memory() as size_t;
        let _ = Box::into_raw(system);
        ret
    }
}

/// Equivalent of [`System::free_memory()`][crate::System#method.free_memory].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_free_memory(system: CSystem) -> size_t {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = system.free_memory() as size_t;
        let _ = Box::into_raw(system);
        ret
    }
}

/// Equivalent of [`System::used_memory()`][crate::System#method.used_memory].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_used_memory(system: CSystem) -> size_t {
    assert!(!system.is_null());
    let system: Box<System> = unsafe { Box::from_raw(system as *mut System) };
    let ret = system.used_memory() as size_t;
    let _ = Box::into_raw(system);
    ret
}

/// Equivalent of [`System::total_swap()`][crate::System#method.total_swap].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_total_swap(system: CSystem) -> size_t {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = system.total_swap() as size_t;
        let _ = Box::into_raw(system);
        ret
    }
}

/// Equivalent of [`System::free_swap()`][crate::System#method.free_swap].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_free_swap(system: CSystem) -> size_t {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = system.free_swap() as size_t;
        let _ = Box::into_raw(system);
        ret
    }
}

/// Equivalent of [`System::used_swap()`][crate::System#method.used_swap].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_used_swap(system: CSystem) -> size_t {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = system.used_swap() as size_t;
        let _ = Box::into_raw(system);
        ret
    }
}

/// If [`System::cgroup_limits()`][crate::System#method.cgroup_limits] is available, set the
/// corresponding output parameters and return true. Otherwise, return false. The output parameters
/// may be null pointers, in which case they are ignored.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_cgroup_limits(
    system: CSystem,
    total_memory: *mut size_t,
    free_memory: *mut size_t,
    free_swap: *mut size_t,
    rss: *mut size_t,
) -> bool {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = if let Some(cgroup_limits) = system.cgroup_limits() {
            if !total_memory.is_null() {
                *total_memory = cgroup_limits.total_memory as size_t;
            }
            if !free_memory.is_null() {
                *free_memory = cgroup_limits.free_memory as size_t;
            }
            if !free_swap.is_null() {
                *free_swap = cgroup_limits.free_swap as size_t;
            }
            if !rss.is_null() {
                *rss = cgroup_limits.rss as size_t;
            }
            true
        } else {
            false
        };
        let _ = Box::into_raw(system);
        ret
    }
}

/// Creates a network handle, or returns null if [`Networks::new`] fails.
/// Release a successful handle once with [`sysinfo_networks_destroy`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_networks_init() -> CNetworks {
    into_handle(Networks::new())
}

/// Equivalent of `Networks::drop()`. Important in C to cleanup memory.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_networks_destroy(networks: CNetworks) {
    assert!(!networks.is_null());
    unsafe {
        drop(Box::from_raw(networks as *mut Networks));
    }
}

/// Equivalent of [`Networks::refresh()`][crate::Networks#method.refresh].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_networks_refresh(networks: CNetworks) {
    assert!(!networks.is_null());
    unsafe {
        let mut networks: Box<Networks> = Box::from_raw(networks as *mut Networks);
        {
            let networks: &mut Networks = networks.borrow_mut();
            networks.refresh(true);
        }
        let _ = Box::into_raw(networks);
    }
}

/// Equivalent of
/// `system::networks().iter().fold(0, |acc, (_, data)| acc + data.received() as size_t)`.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_networks_received(networks: CNetworks) -> size_t {
    assert!(!networks.is_null());
    unsafe {
        let networks: Box<Networks> = Box::from_raw(networks as *mut Networks);
        let ret = networks.iter().fold(0, |acc: size_t, (_, data)| {
            acc.saturating_add(data.received() as size_t)
        });
        let _ = Box::into_raw(networks);
        ret
    }
}

/// Equivalent of
/// `system::networks().iter().fold(0, |acc, (_, data)| acc + data.transmitted() as size_t)`.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_networks_transmitted(networks: CNetworks) -> size_t {
    assert!(!networks.is_null());
    unsafe {
        let networks: Box<Networks> = Box::from_raw(networks as *mut Networks);
        let ret = networks.iter().fold(0, |acc: size_t, (_, data)| {
            acc.saturating_add(data.transmitted() as size_t)
        });
        let _ = Box::into_raw(networks);
        ret
    }
}

/// Copies [`crate::Cpu::usage`] for each entry in [`System::cpus`].
///
/// Supply writable slots for `length` and `procs`. A null slot pointer skips the operation.
/// Initialize `*procs` to null to request an allocation and call C's `free` when done.
/// A caller-supplied buffer must have space for the current CPU count on every call.
/// The output `*length` is the number of samples written, or zero if no samples are
/// available, the count cannot be represented, or allocation fails.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_cpus_usage(
    system: CSystem,
    length: *mut c_uint,
    procs: *mut *mut c_float,
) {
    assert!(!system.is_null());
    if procs.is_null() || length.is_null() {
        return;
    }
    unsafe {
        let cpus = (&*system.cast::<System>()).cpus();
        *length = 0;
        let Ok(count) = c_uint::try_from(cpus.len()) else {
            return;
        };
        if cpus.is_empty() {
            return;
        }
        if (*procs).is_null() {
            let Ok(layout) = std::alloc::Layout::array::<c_float>(cpus.len()) else {
                return;
            };
            let samples = libc::malloc(layout.size()).cast::<c_float>();
            if samples.is_null() {
                return;
            }
            *procs = samples;
        }
        for (pos, cpu) in cpus.iter().enumerate() {
            (*procs).add(pos).write(cpu.usage());
        }
        *length = count;
    }
}

/// Visits [`System::processes`] until the callback returns false. Returns the full process
/// count, or zero for a missing callback. Process handles borrow the system. Never free
/// them or refresh or destroy the system while using them.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_processes(
    system: CSystem,
    fn_pointer: Option<ProcessLoop>,
    data: *mut c_void,
) -> size_t {
    assert!(!system.is_null());
    if let Some(fn_pointer) = fn_pointer {
        unsafe {
            let system: Box<System> = Box::from_raw(system as *mut System);
            let len = {
                let entries = system.processes();
                for (pid, process) in entries {
                    if !fn_pointer(pid.0 as _, process as *const Process as CProcess, data) {
                        break;
                    }
                }
                entries.len() as size_t
            };
            let _ = Box::into_raw(system);
            len
        }
    } else {
        0
    }
}

/// Borrows the process from [`System::process`], or returns null if the PID is absent.
/// Stop using the handle before refreshing or destroying its system.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_by_pid(system: CSystem, pid: PID) -> CProcess {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let ret = if let Some(process) = system.process(Pid(pid as _)) {
            process as *const Process as CProcess
        } else {
            std::ptr::null()
        };
        let _ = Box::into_raw(system);
        ret
    }
}

/// Equivalent of iterating over [`Process::tasks()`][crate::Process#method.tasks].
///
/// # ⚠️ WARNING ⚠️
///
/// While having this method processes, you should *never* call any refresh method!
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_tasks(
    process: CProcess,
    fn_pointer: Option<ProcessPidLoop>,
    data: *mut c_void,
) -> size_t {
    assert!(!process.is_null());
    if let Some(fn_pointer) = fn_pointer {
        unsafe {
            let process = process as *const Process;
            if let Some(tasks) = (*process).tasks() {
                for pid in tasks {
                    if !fn_pointer(pid.0 as _, data) {
                        break;
                    }
                }
                tasks.len() as size_t
            } else {
                0
            }
        }
    } else {
        0
    }
}

/// Equivalent of [`Process::pid()`][crate::Process#method.pid].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_pid(process: CProcess) -> PID {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe { (*process).pid().0 as _ }
}

/// Equivalent of [`Process::parent()`][crate::Process#method.parent].
///
/// In case there is no known parent, it returns `0`.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_parent_pid(process: CProcess) -> PID {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe { (*process).parent().unwrap_or(Pid(0)).0 as _ }
}

/// Equivalent of [`Process::cpu_usage()`][crate::Process#method.cpu_usage].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_cpu_usage(process: CProcess) -> c_float {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe { (*process).cpu_usage() }
}

/// Equivalent of [`Process::memory()`][crate::Process#method.memory].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_memory(process: CProcess) -> size_t {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe { (*process).memory() as usize }
}

/// Equivalent of [`Process::virtual_memory()`][crate::Process#method.virtual_memory].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_virtual_memory(process: CProcess) -> size_t {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe { (*process).virtual_memory() as usize }
}

/// Equivalent of [`Process::exe()`][crate::Process#method.exe].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_executable_path(process: CProcess) -> RString {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe {
        if let Some(p) = (*process).exe().and_then(|exe| exe.to_str()) {
            if let Ok(c) = CString::new(p) {
                return c.into_raw() as _;
            }
        }
        std::ptr::null()
    }
}

/// Equivalent of [`Process::root()`][crate::Process#method.root].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_root_directory(process: CProcess) -> RString {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe {
        if let Some(p) = (*process).root().and_then(|root| root.to_str()) {
            if let Ok(c) = CString::new(p) {
                return c.into_raw() as _;
            }
        }
        std::ptr::null()
    }
}

/// Equivalent of [`Process::cwd()`][crate::Process#method.cwd].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_process_current_directory(process: CProcess) -> RString {
    assert!(!process.is_null());
    let process = process as *const Process;
    unsafe {
        if let Some(p) = (*process).cwd().and_then(|cwd| cwd.to_str()) {
            if let Ok(c) = CString::new(p) {
                return c.into_raw() as _;
            }
        }
        std::ptr::null()
    }
}

/// Frees a C string created with `CString::into_raw()`.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_rstring_free(s: RString) {
    if !s.is_null() {
        unsafe {
            let _ = CString::from_raw(s as usize as *mut _);
        }
    }
}

/// Returns [`crate::Cpu::vendor_id`] for the first CPU, or null when unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_cpu_vendor_id(system: CSystem) -> RString {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let c_string = if let Some(c) = system
            .cpus()
            .first()
            .and_then(|cpu| CString::new(cpu.vendor_id()).ok())
        {
            c.into_raw() as RString
        } else {
            std::ptr::null()
        };
        let _ = Box::into_raw(system);
        c_string
    }
}

/// Returns [`crate::Cpu::brand`] for the first CPU, or null when unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_cpu_brand(system: CSystem) -> RString {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let c_string = if let Some(c) = system
            .cpus()
            .first()
            .and_then(|cpu| CString::new(cpu.brand()).ok())
        {
            c.into_raw() as RString
        } else {
            std::ptr::null()
        };
        let _ = Box::into_raw(system);
        c_string
    }
}

/// Returns [`crate::Cpu::frequency`] for the first CPU, or zero when unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_cpu_frequency(system: CSystem) -> u64 {
    assert!(!system.is_null());
    unsafe {
        let system: Box<System> = Box::from_raw(system as *mut System);
        let freq = system
            .cpus()
            .first()
            .map(|cpu| cpu.frequency())
            .unwrap_or(0);
        let _ = Box::into_raw(system);
        freq
    }
}

/// Equivalent of [`System::name()`][crate::System#method.name].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_system_name() -> RString {
    if let Some(c) = System::name().ok().and_then(|p| CString::new(p).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Returns [`System::os_version`], or null when unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_system_version() -> RString {
    if let Some(c) = System::os_version().ok().and_then(|c| CString::new(c).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`System::kernel_version()`][crate::System#method.kernel_version].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_system_kernel_version() -> RString {
    if let Some(c) = System::kernel_version()
        .ok()
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`System::host_name()`][crate::System#method.host_name].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_system_host_name() -> RString {
    if let Some(c) = System::host_name().ok().and_then(|c| CString::new(c).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`System::long_os_version()`][crate::System#method.long_os_version].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_system_long_version() -> RString {
    if let Some(c) = System::long_os_version()
        .ok()
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Returns [`System::physical_core_count`], or zero when unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_cpu_physical_cores() -> u32 {
    System::physical_core_count().unwrap_or(0) as u32
}

/// Equivalent of [`Motherboard::asset_tag()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_motherboard_asset_tag() -> RString {
    if let Some(c) = Motherboard::new()
        .ok()
        .and_then(|m| m.asset_tag())
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Motherboard::name()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_motherboard_name() -> RString {
    if let Some(c) = Motherboard::new()
        .ok()
        .and_then(|m| m.name())
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Entry point declared in the C header. Rust callers use [`sysinfo_motherboard_vendor`].
#[unsafe(no_mangle)]
extern "C" fn sysinfo_motherboard_vendor_name() -> RString {
    sysinfo_motherboard_vendor()
}

/// Equivalent of [`Motherboard::vendor_name()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_motherboard_vendor() -> RString {
    if let Some(c) = Motherboard::new()
        .ok()
        .and_then(|m| m.vendor_name())
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Motherboard::version()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_motherboard_version() -> RString {
    if let Some(c) = Motherboard::new()
        .ok()
        .and_then(|m| m.version())
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Motherboard::serial_number()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_motherboard_serial_number() -> RString {
    if let Some(c) = Motherboard::new()
        .ok()
        .and_then(|m| m.serial_number())
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::family()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_family() -> RString {
    if let Some(c) = Product::family().ok().and_then(|c| CString::new(c).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::name()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_name() -> RString {
    if let Some(c) = Product::name().ok().and_then(|c| CString::new(c).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::serial_number()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_serial_number() -> RString {
    if let Some(c) = Product::serial_number()
        .ok()
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::stock_keeping_unit()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_stock_keeping_unit() -> RString {
    if let Some(c) = Product::stock_keeping_unit()
        .ok()
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::uuid()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_uuid() -> RString {
    if let Some(c) = Product::uuid().ok().and_then(|c| CString::new(c).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::version()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_version() -> RString {
    if let Some(c) = Product::version().ok().and_then(|c| CString::new(c).ok()) {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}

/// Equivalent of [`Product::vendor_name()`].
#[unsafe(no_mangle)]
pub extern "C" fn sysinfo_product_vendor_name() -> RString {
    if let Some(c) = Product::vendor_name()
        .ok()
        .and_then(|c| CString::new(c).ok())
    {
        c.into_raw() as _
    } else {
        std::ptr::null()
    }
}
