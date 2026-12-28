// Take a look at the license at the top of the repository in the LICENSE file.

#![cfg(all(
    feature = "c-interface",
    any(target_os = "linux", feature = "unknown-ci")
))]

use sysinfo::{sysinfo_disks_init, sysinfo_init, sysinfo_networks_init};

#[cfg(all(target_os = "linux", not(feature = "unknown-ci")))]
#[test]
fn cpu_outputs_distinguish_missing_slots_from_an_empty_sample()
-> Result<(), Option<(u32, u32, *mut f32)>> {
    use std::ptr::null_mut;
    use sysinfo::{sysinfo_cpus_usage, sysinfo_destroy};

    let system = sysinfo_init();
    let result = (!system.is_null()).then(|| {
        let mut count = u32::MAX;
        let mut samples = null_mut();
        sysinfo_cpus_usage(system, &raw mut count, null_mut());
        let untouched = count;
        sysinfo_cpus_usage(system, null_mut(), &raw mut samples);
        sysinfo_cpus_usage(system, &raw mut count, &raw mut samples);
        sysinfo_destroy(system);
        (untouched, count, samples)
    });
    match result {
        Some((u32::MAX, 0, samples)) if samples.is_null() => Ok(()),
        other => Err(other),
    }
}

#[cfg(feature = "unknown-ci")]
#[test]
fn unsupported_backends_return_no_handles() -> Result<(), [*mut std::ffi::c_void; 3]> {
    let handles = [
        sysinfo_init(),
        sysinfo_networks_init(),
        sysinfo_disks_init(),
    ];
    if handles.iter().all(|handle| handle.is_null()) {
        Ok(())
    } else {
        Err(handles)
    }
}

#[cfg(all(target_os = "linux", not(feature = "unknown-ci")))]
#[test]
fn native_handles_survive_refresh_and_release()
-> Result<(), (Option<(usize, usize)>, Option<(usize, usize)>, bool)> {
    use sysinfo::{
        sysinfo_destroy, sysinfo_disks_destroy, sysinfo_disks_refresh, sysinfo_networks_destroy,
        sysinfo_networks_received, sysinfo_networks_refresh, sysinfo_networks_transmitted,
        sysinfo_refresh_memory, sysinfo_total_memory,
    };

    let system = sysinfo_init();
    let memory = (!system.is_null()).then(|| {
        let before = sysinfo_total_memory(system);
        sysinfo_refresh_memory(system);
        let after = sysinfo_total_memory(system);
        sysinfo_destroy(system);
        (before, after)
    });

    let networks = sysinfo_networks_init();
    let counters = (!networks.is_null()).then(|| {
        let received = sysinfo_networks_received(networks);
        let transmitted = sysinfo_networks_transmitted(networks);
        sysinfo_networks_refresh(networks);
        sysinfo_networks_destroy(networks);
        (received, transmitted)
    });

    let disks = sysinfo_disks_init();
    let has_disks = !disks.is_null();
    if has_disks {
        sysinfo_disks_refresh(disks);
        sysinfo_disks_destroy(disks);
    }

    let observations = (memory, counters, has_disks);
    match observations {
        (Some((0, 1..)), Some((0, 0)), true) => Ok(()),
        other => Err(other),
    }
}
