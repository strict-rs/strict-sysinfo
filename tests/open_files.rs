// Take a look at the license at the top of the repository in the LICENSE file.

// This file must hold only one test. The test compares `Process::open_files` for this very
// process with a direct count of its descriptors, and that only works if nothing else in the
// process opens or closes files meanwhile. Each file in `tests/` is built as its own program,
// so a test that is alone in its file is alone in its process.

#![cfg(all(feature = "system", unix))]

use sysinfo::{ProcessesToUpdate, System};

/// The number of file descriptors this process has open, counted by asking about each
/// descriptor number in turn. Slow, but it does not depend on how sysinfo counts.
fn count_open_descriptors() -> usize {
    // Descriptor numbers stay below the open-file limit of the process, which `sysconf`
    // reports. That limit can be "none" or in the millions. This test process only has a
    // few descriptors, so stop at 65536 to keep the walk short.
    const CAP: libc::c_int = 1 << 16;
    let limit = match libc::c_int::try_from(unsafe { libc::sysconf(libc::_SC_OPEN_MAX) }) {
        Ok(n) if n > 0 => n.min(CAP),
        _ => CAP,
    };
    (0..limit)
        // `F_GETFD` only reads the descriptor's flags, and fails with `EBADF` if no such
        // descriptor is open.
        .filter(|&fd| unsafe { libc::fcntl(fd, libc::F_GETFD) } != -1)
        .count()
}

/// What the FreeBSD kernel lists for this process under `kern.proc.filedesc`: one line per
/// record, with its descriptor number, type, and path. Shown when the count is wrong.
#[cfg(target_os = "freebsd")]
fn describe_kernel_file_table() -> String {
    let mib = [
        libc::CTL_KERN,
        libc::KERN_PROC,
        libc::KERN_PROC_FILEDESC,
        unsafe { libc::getpid() },
    ];
    let Ok(mib_len) = libc::c_uint::try_from(mib.len()) else {
        return "kern.proc.filedesc MIB length out of range".to_owned();
    };
    let mut len: libc::size_t = 0;
    let mut out = String::new();
    unsafe {
        if libc::sysctl(
            mib.as_ptr(),
            mib_len,
            std::ptr::null_mut(),
            &mut len,
            std::ptr::null_mut(),
            0,
        ) != 0
        {
            return "kern.proc.filedesc: the size query failed".to_string();
        }
        // Room for descriptors opened between the two calls, as libutil's `kinfo_getfile` does.
        let Some(capacity) = len.checked_add(len / 3) else {
            return "kern.proc.filedesc buffer length out of range".to_owned();
        };
        let mut buf = Vec::new();
        if buf.try_reserve_exact(capacity).is_err() {
            return "kern.proc.filedesc buffer allocation failed".to_owned();
        }
        buf.resize(capacity, 0u8);
        len = capacity;
        if libc::sysctl(
            mib.as_ptr(),
            mib_len,
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        ) != 0
        {
            return "kern.proc.filedesc: the read failed".to_string();
        }
        buf.truncate(len);
        let mut records = buf.as_slice();
        const PATH_OFFSET: usize = std::mem::offset_of!(libc::kinfo_file, kf_path);
        while records.len() >= PATH_OFFSET {
            let record = records.as_ptr().cast::<libc::kinfo_file>();
            let Ok(size) = usize::try_from((&raw const (*record).kf_structsize).read_unaligned())
            else {
                break;
            };
            let Some(path) = records.get(PATH_OFFSET..size) else {
                break;
            };
            let fd = (&raw const (*record).kf_fd).read_unaligned();
            let kind = (&raw const (*record).kf_type).read_unaligned();
            let path = std::ffi::CStr::from_bytes_until_nul(path).unwrap_or_default();
            out.push_str(&format!(
                "  kf_fd={fd:>3} kf_type={kind} path={:?}\n",
                path.to_string_lossy()
            ));
            records = records.get(size..).unwrap_or_default();
        }
    }
    out
}

#[cfg(not(target_os = "freebsd"))]
fn describe_kernel_file_table() -> String {
    String::new()
}

// `Process::open_files` must report the number of file descriptors the process has open, no
// more and no less.
//
// Where the count comes from listing `/proc/<pid>/fd`, the handle on that directory is a
// descriptor of this process too for the moment of the count, so one more is expected.
#[test]
fn open_files_counts_the_open_descriptors() -> Result<(), (usize, usize, String)> {
    if cfg!(any(
        target_os = "ios",
        all(target_os = "macos", feature = "apple-sandbox")
    )) {
        return Ok(());
    }
    let Ok(pid) = sysinfo::get_current_pid() else {
        return Ok(());
    };
    let Ok(mut s) = System::new() else {
        return Ok(());
    };
    let probe = usize::from(cfg!(any(
        target_os = "linux",
        target_os = "android",
        target_os = "netbsd"
    )));
    // Refresh once before counting. sysinfo may open handles of its own on the first refresh
    // and keep them for the life of `System`: on FreeBSD, `kvm_openfiles` opens `/dev/null`
    // twice. Those are descriptors of this process as well, so they must be open already
    // when the direct count is taken.
    s.refresh_processes(ProcessesToUpdate::Some(&[pid]), false);
    let expected = count_open_descriptors().saturating_add(probe);
    s.refresh_processes(ProcessesToUpdate::Some(&[pid]), false);
    let Some(reported) = s.process(pid).and_then(|p| p.open_files()) else {
        // Not supported on this system.
        return Ok(());
    };
    if reported == expected {
        Ok(())
    } else {
        Err((reported, expected, describe_kernel_file_table()))
    }
}
