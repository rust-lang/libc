#![allow(clippy::match_like_matches_macro)]

mod linux_version;
mod semver;
mod target;

use std::env;
use std::env::VarError;
use std::io::Write;
use std::process::Stdio;
use std::sync::LazyLock;

use regex::Regex;

use crate::target::PointerWidth::P32;
use crate::target::Target;

fn do_cc(t: &Target) {
    if t.families.iter().any(|x| x == "unix") || t.cygwin() {
        let exclude = t.redox() || t.wasi() || t.wali() || t.qurt();
        if !exclude {
            let mut cmsg = cc::Build::new();

            cmsg.file("src/cmsg.c");

            if t.solaris() || t.illumos() {
                cmsg.define("_XOPEN_SOURCE", "700");
            }
            cmsg.compile("cmsg");
        }

        if t.linux()
            || t.android()
            || t.emscripten()
            || t.fuchsia()
            || t.dragonfly()
            || t.triple.contains("bsd")
            || t.cygwin()
            || t.hurd()
        {
            cc::Build::new().file("src/makedev.c").compile("makedev");
        }
    }
    if (t.android() || t.linux()) && !t.wali() {
        cc::Build::new().file("src/errqueue.c").compile("errqueue");
    }
    if (t.linux() && !t.wali()) || t.android() || t.cygwin() || t.hurd() {
        cc::Build::new().file("src/cpuset.c").compile("cpuset");
    }
    if t.linux() && !t.wali() {
        cc::Build::new().file("src/nlmsg.c").compile("nlmsg");
    }
    if t.linux() && (t.gnu() || t.musl()) && !t.wali() {
        cc::Build::new().file("src/sun_len.c").compile("sun_len");
    }
    if (t.linux()
        || t.l4re()
        || t.android()
        || t.emscripten()
        || t.solaris()
        || t.illumos()
        || t.hurd())
        && !t.wali()
    {
        cc::Build::new().file("src/sigrt.c").compile("sigrt");
    }
    if (t.linux() && !t.wali())
        || t.android()
        || t.apple()
        || t.dragonfly()
        || t.emscripten()
        || t.freebsd()
        || t.illumos()
        || t.netbsd()
        || t.openbsd()
        || t.solaris()
    {
        cc::Build::new()
            .file("src/icmp6_filter.c")
            .compile("icmp6_filter");
    }
}

fn do_ctest(t: &Target) {
    match t {
        t if t.android() => test_android(t),
        t if t.apple() => test_apple(t),
        t if t.cosmo() => test_cosmo(t),
        t if t.dragonfly() => test_dragonflybsd(t),
        t if t.emscripten() => test_emscripten(t),
        t if t.freebsd() => test_freebsd(t),
        t if t.haiku() => test_haiku(t),
        t if t.l4re() => test_linux(t),
        t if t.linux() => test_linux(t),
        t if t.netbsd() => test_netbsd(t),
        t if t.openbsd() => test_openbsd(t),
        t if t.cygwin() => test_cygwin(t),
        t if t.redox() => test_redox(t),
        t if t.solaris() => test_solarish(t),
        t if t.illumos() => test_solarish(t),
        t if t.wasi() => test_wasi(t),
        t if t.win() => test_windows(t),
        t if t.vxworks() => test_vxworks(t),
        t if t.nto() => test_neutrino(t),
        // QuRT ctest requires a sched_yield stub (static inline in SDK).
        t if t.qurt() => return,
        t if t.aix() => return test_aix(t),
        t if t.hurd() => return test_hurd(t),
        t => panic!("unknown target {t:?}"),
    }
}

fn ctest_cfg() -> ctest::TestGenerator {
    let mut cfg = ctest::TestGenerator::new();
    cfg.skip_private(true);

    // Skip anonymous unions/structs.
    cfg.skip_union(|u| u.ident().starts_with("__c_anonymous_"));
    cfg.skip_struct(|s| s.ident().starts_with("__c_anonymous_"));
    cfg.skip_alias(|ty| ty.ident().starts_with("__c_anonymous_"));

    // __uint128 is not declared in C, but is an alias we export.
    // FIXME(1.0): These aliases will eventually be removed.
    cfg.skip_alias(|ty| ty.ident() == "__uint128");

    if env::var("LIBC_CI_ZBUILD_STD").is_ok() {
        *cfg.expansion_cargo_args_mut() = vec!["-Zbuild-std=core,std".into()];
    }
    cfg.crate_name("libc".into());

    cfg
}

fn main() {
    // Avoid unnecessary re-building.
    println!("cargo:rerun-if-changed=.");
    let t = Target::from_env();

    // Ensure version checking works, even if we don't use it.
    LazyLock::force(&VERSIONS);

    do_cc(&t);
    do_ctest(&t);
    semver::do_semver();
}

macro_rules! headers {
    (
        $cfg:ident,
        $(
            // Allow a simple header
            $($header:literal)?
            // As well as a style that is conditionally applied.
            $(($pred:expr, $pred_header:literal))?
            ,
        )+
    ) => {
        $(
            $( $cfg.header($header); )?
            $(
                if $pred {
                    $cfg.header($pred_header);
                }
            )?
        )+
    };
}

fn test_apple(t: &Target) {
    assert!(t.apple());
    let x86_64 = t.x86_64();
    let x86_32 = t.x86_32();
    let macos = t.macos();
    let tvos = t.tvos();
    let watchos = t.watchos();
    let apple = VERSIONS.apple;

    let mut cfg = ctest_cfg();

    cfg.flag("-Wno-deprecated-declarations");
    cfg.define("__APPLE_USE_RFC_3542", None);

    headers!(
        cfg,
        "aio.h",
        "CommonCrypto/CommonCrypto.h",
        "CommonCrypto/CommonRandom.h",
        "copyfile.h",
        "crt_externs.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "errno.h",
        "execinfo.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        "grp.h",
        "iconv.h",
        "ifaddrs.h",
        "langinfo.h",
        "libgen.h",
        (macos, "libproc.h"),
        "limits.h",
        "locale.h",
        "mach/mach.h",
        "malloc/malloc.h",
        (macos, "net/bpf.h"),
        (macos, "net/dlil.h"),
        "net/if.h",
        (macos, "net/if_arp.h"),
        "net/if_dl.h",
        (macos, "net/if_mib.h"),
        (macos, "net/if_utun.h"),
        "net/if_var.h",
        (macos, "net/ndrv.h"),
        (macos, "net/route.h"),
        "netdb.h",
        (macos, "netinet/if_ether.h"),
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "netinet6/scope6_var.h",
        (macos, "netinet6/in6_var.h"),
        "os/clock.h",
        "os/lock.h",
        "os/signpost.h",
        "os/os_sync_wait_on_address.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pthread_spis.h",
        "pthread/introspection.h",
        "pthread/spawn.h",
        "pthread/stack_np.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sysdir.h",
        "sys/appleapiopts.h",
        "sys/attr.h",
        "sys/clonefile.h",
        "sys/event.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        (macos, "sys/kern_control.h"),
        "sys/mman.h",
        "sys/mount.h",
        (macos, "sys/proc_info.h"),
        (macos, "sys/ptrace.h"),
        "sys/quota.h",
        (macos, "sys/random.h"),
        "sys/resource.h",
        "sys/sem.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/sockio.h",
        "sys/stat.h",
        "sys/statvfs.h",
        (macos, "sys/sys_domain.h"),
        "sys/sysctl.h",
        "sys/time.h",
        "sys/times.h",
        "sys/timex.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/vsock.h",
        "sys/wait.h",
        "sys/xattr.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "unistd.h",
        "util.h",
        "utime.h",
        "utmpx.h",
        "wchar.h",
        "xlocale.h",
        "crt_externs.h",
    );

    cfg.skip_struct(move |s| {
        match s.ident() {
            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" | "_opaque_pthread_t" => true,

            // FIXME(macos): The size is changed in recent macOSes.
            "malloc_zone_t" => true,
            // it is a moving target, changing through versions
            // also contains bitfields members
            "tcp_connection_info" => true,

            // FIXME(macos): The size is changed in recent macOSes.
            "malloc_introspection_t" if x86_64 => true,

            // FIXME(macos): The size is changed in macOS 26.
            "vm_statistics64" => true,
            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // FIXME(deprecated): Removed since 12.0.1 / xnu-8019.41.5. See `ttycom.h` at
            // https://github.com/apple-oss-distributions/xnu/commit/e6231be02a03711ca404e5121a151b24afbff733
            "TIOCREMOTE" => true,

            // FIXME(macos): bumped up on macOS 26
            // https://github.com/apple-oss-distributions/xnu/commit/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea
            "ELAST" => true,

            // FIXME(macos): bumped up on macOS/iOS/... 27, it's sizeof `vm_statistics64_data_t`
            "HOST_VM_INFO64_COUNT" => apple.unwrap() < (27, 0),

            // FIXME(macos): bumped up on macOS/iOS/... 27, from 16 to 32
            "AIO_LISTIO_MAX" => apple.unwrap() < (27, 0),

            _ => false,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // FIXME(macos): The size is changed in macOS/iOS/... 27.
            "vm_statistics64_data_t" => apple.unwrap() < (27, 0),
            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // close calls the close_nocancel system call on x86
            "close" if x86_64 => true,
            "dup3" | "fchflagsat" | "getumask" | "pipe2" => apple.unwrap() < (27, 0),
            // FIXME(1.0): std removed libresolv support: https://github.com/rust-lang/rust/pull/102766
            "res_init" => true,
            // https://github.com/rust-lang/libc/issues/5409
            "getentropy" => !macos,
            // https://github.com/rust-lang/libc/issues/5410
            ident if ident.starts_with("posix_spawn") => tvos || watchos,
            _ => false,
        }
    });

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // Anonymous ADT fields
            ("ifreq", "ifr_ifru") => true,
            ("in6_ifreq", "ifr_ifru") => true,
            ("ifkpi", "ifk_data") => true,
            ("ifconf", "ifc_ifcu") => true,
            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        // The type of `bfl_u` is an anonymous union
        (struct_.ident(), field.ident()) == ("bpf_dltlist", "bfl_u")
    });

    cfg.volatile_struct_field(|s, f| s.ident() == "aiocb" && f.ident() == "aio_buf");

    cfg.rename_struct_ty(move |ty| {
        // Just pass all these through, no need for a "struct" prefix
        ["FILE", "DIR", "Dl_info"]
            .contains(&ty)
            .then_some(ty.to_string())
    });

    // OSX calls this something else
    cfg.rename_type(|ty| (ty == "sighandler_t").then_some("sig_t".to_string()));

    cfg.rename_struct_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()));
    cfg.rename_union_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()));

    cfg.rename_struct_field(|s, f| {
        match f.ident() {
            n if n.ends_with("_nsec") && s.ident().starts_with("stat") => {
                Some(n.replace("e_nsec", "espec.tv_nsec"))
            }
            // FIXME(macos): sigaction actually contains a union with two variants:
            // a sa_sigaction with type: (*)(int, struct __siginfo *, void *)
            // a sa_handler with type sig_t
            "sa_sigaction" if s.ident() == "sigaction" => Some("sa_handler".to_string()),
            _ => None,
        }
    });

    cfg.skip_roundtrip(move |s| match s {
        // FIXME(macos): this type has the wrong ABI
        "max_align_t" if x86_32 => true,
        _ => false,
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_openbsd(t: &Target) {
    assert!(t.openbsd());

    let mut cfg = ctest_cfg();
    cfg.flag("-Wno-deprecated-declarations");

    let x86_64 = t.x86_64();
    let openbsd = VERSIONS.openbsd.unwrap();

    headers!(
        cfg,
        "elf.h",
        "errno.h",
        "execinfo.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "libgen.h",
        "limits.h",
        "link.h",
        "locale.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "sys/stat.h",
        "sys/types.h",
        "time.h",
        "wchar.h",
        "ctype.h",
        "dirent.h",
        "sys/sensors.h",
        "sys/socket.h",
        (x86_64, "machine/fpu.h"),
        "net/if.h",
        "net/route.h",
        "net/if_arp.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "net/bpf.h",
        "regex.h",
        "resolv.h",
        "pthread.h",
        "dlfcn.h",
        "search.h",
        "spawn.h",
        "signal.h",
        "string.h",
        "sys/file.h",
        "sys/futex.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/param.h",
        "sys/resource.h",
        "sys/sched.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/time.h",
        "sys/uio.h",
        "sys/ktrace.h",
        "sys/un.h",
        "sys/wait.h",
        "unistd.h",
        "utime.h",
        "pwd.h",
        "grp.h",
        "sys/utsname.h",
        "sys/ptrace.h",
        "sys/mount.h",
        "sys/uio.h",
        "sched.h",
        "termios.h",
        "poll.h",
        "syslog.h",
        "semaphore.h",
        "sys/statvfs.h",
        "sys/times.h",
        "glob.h",
        "ifaddrs.h",
        "langinfo.h",
        "sys/sysctl.h",
        "utmp.h",
        "sys/event.h",
        "net/if_dl.h",
        "util.h",
        "ufs/ufs/quota.h",
        "pthread_np.h",
        "sys/reboot.h",
        "sys/syscall.h",
        "sys/shm.h",
        "sys/param.h",
        "sys/auxv.h",
        "paths.h",
        "uvm/uvmexp.h",
        "sys/select.h",
        "netinet/if_ether.h",
    );

    cfg.rename_type(|ty| match ty {
        // FIXME(openbsd): https://github.com/rust-lang/libc/issues/1273
        "sighandler_t" => Some("sig_t".to_string()),
        _ => None,
    });

    cfg.rename_struct_ty(move |ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE" | "DIR" | "Dl_info" | "Elf32_Phdr" | "Elf64_Phdr" => Some(ty.to_string()),

            _ => None,
        }
    });

    cfg.rename_struct_field(|struct_, field_| {
        let struct_ = struct_.ident();
        let replacement = match field_.ident() {
            "st_birthtime" if struct_.starts_with("stat") => "__st_birthtime".to_string(),
            "st_birthtime_nsec" if struct_.starts_with("stat") => "__st_birthtimensec".to_string(),

            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            s if s.ends_with("_nsec") && struct_.starts_with("stat") => {
                s.replace("e_nsec", ".tv_nsec")
            }

            "sa_sigaction" if struct_ == "sigaction" => "sa_handler".to_string(),

            // Field is named `type` in C but that is a Rust keyword,
            // so these fields are translated to `type_` in the bindings.
            "type_" if struct_ == "sensor" => "type".to_string(),

            _ => return None,
        };
        Some(replacement)
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // Removed in OpenBSD 7.7 (unused since 1991)
            "ATF_COM" | "ATF_PERM" | "ATF_PUBL" | "ATF_USETRAILERS" => true,

            // Removed in OpenBSD 7.8
            "CTL_FS" | "SO_NETPROC" => true,

            // Remove in OpenBSD 8.0
            "KERN_STACKGAPRANDOM" => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        match func.ident() {
            // Added in OpenBSD 8.0
            "getexecpath" => openbsd < (8, 0),

            _ => false,
        }
    });

    cfg.rename_struct_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()));
    cfg.rename_union_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()));

    cfg.alias_is_c_enum(move |ty| match ty {
        "sensor_type" | "sensor_status" => true,
        _ => false,
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // Extern types
            "DIR" | "FILE" | "fpos_t" | "sem" | "timezone" => true,

            _ => false,
        }
    });

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // conflicting with `p_type` macro from <resolve.h>.
            ("Elf32_Phdr", "p_type") => true,
            ("Elf64_Phdr", "p_type") => true,

            // type siginfo_t.si_addr changed from OpenBSD 6.0 to 6.1
            ("siginfo_t", "si_addr") => true,

            // ifr_ifru is an union
            ("ifreq", "ifr_ifru") => true,

            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_cygwin(t: &Target) {
    assert!(t.cygwin());

    let mut cfg = ctest_cfg();
    cfg.define("_GNU_SOURCE", None);

    headers!(
        cfg,
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "grp.h",
        "iconv.h",
        "langinfo.h",
        "limits.h",
        "locale.h",
        "net/if.h",
        "netdb.h",
        "netinet/tcp.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pty.h",
        "pwd.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdlib.h",
        "stdio.h",
        "string.h",
        "sys/cpuset.h",
        "sys/ioctl.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/param.h",
        "sys/quota.h",
        "sys/random.h",
        "sys/resource.h",
        "sys/select.h",
        "sys/socket.h",
        "sys/statvfs.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/vfs.h",
        "syslog.h",
        "termios.h",
        "unistd.h",
        "utime.h",
        "utmpx.h",
        "wait.h",
        "wchar.h",
    );

    cfg.rename_type(|ty| match ty {
        "Ioctl" => Some("int".to_string()),
        _ => None,
    });

    cfg.rename_struct_ty(move |ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE" | "DIR" | "Dl_info" | "fd_set" => Some(ty.to_string()),
            t if t.ends_with("_t") => Some(t.to_string()),
            _ => None,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // FIXME(cygwin): these constants do not exist on Cygwin
            "ARPOP_REQUEST" | "ARPOP_REPLY" | "ATF_COM" | "ATF_PERM" | "ATF_PUBL"
            | "ATF_USETRAILERS" => true,

            // not defined on Cygwin, but [get|set]priority is, so they are
            // useful
            "PRIO_MIN" | "PRIO_MAX" => true,

            // The following does not exist on Cygwin but is required by
            // several crates
            "FIOCLEX" | "SA_NOCLDWAIT" => true,

            _ => false,
        }
    });

    cfg.skip_signededness(move |c| match c {
        n if n.starts_with("pthread") => true,

        // For consistency with other platforms. Actually a function ptr.
        "sighandler_t" => true,

        _ => false,
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // Extern types
            "DIR" | "FILE" | "fpos_t" => true,

            _ => false,
        }
    });

    cfg.rename_struct_field(move |struct_, field| {
        match field.ident() {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            s if s.ends_with("_nsec") && struct_.ident().starts_with("stat") => {
                Some(s.replace("e_nsec", ".tv_nsec"))
            }

            // FIXME(cygwin): sigaction actually contains a union with two variants:
            // a sa_sigaction with type: (*)(int, struct __siginfo *, void *)
            // a sa_handler with type sig_t
            "sa_sigaction" if struct_.ident() == "sigaction" => Some("sa_handler".to_string()),

            _ => None,
        }
    });

    cfg.skip_struct_field(|struct_, field| {
        match (struct_.ident(), field.ident()) {
            // this is actually a union on linux, so we can't represent it well and
            // just insert some padding.
            ("ifreq", "ifr_ifru") => true,
            ("ifconf", "ifc_ifcu") => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // There are two versions of the sterror_r function, see
            //
            // https://linux.die.net/man/3/strerror_r
            //
            // An XSI-compliant version provided if:
            //
            // (_POSIX_C_SOURCE >= 200112L || _XOPEN_SOURCE >= 600) && ! _GNU_SOURCE
            //
            // and a GNU specific version provided if _GNU_SOURCE is defined.
            //
            // libc provides bindings for the XSI-compliant version, which is
            // preferred for portable applications.
            //
            // We skip the test here since here _GNU_SOURCE is defined, and
            // test the XSI version below.
            "strerror_r" => true,

            // FIXME(cygwin): does not exist on Cygwin
            "mlockall" | "munlockall" => true,

            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_windows(t: &Target) {
    assert!(t.win());
    let gnu = t.gnu();
    let x86_32 = t.x86_32();

    let mut cfg = ctest_cfg();

    if t.msvc() {
        cfg.flag("/wd4324");
    }
    cfg.define("_WIN32_WINNT", Some("0x8000"));

    let time64 = env_flag("CARGO_CFG_LIBC_UNSTABLE_TIME64");
    let mut win_gnu_x86_time64 = match env::var("CARGO_CFG_LIBC_UNSTABLE_GNU_TIME_BITS") {
        Ok(v) if v == "64" => true,
        Ok(v) if v == "32" => false,
        Ok(_) => {
            panic!("Invalid value for `libc_unstable_gnu_time_bits`. Must be 32, 64 or unset.");
        }
        Err(_) => false,
    };
    win_gnu_x86_time64 |= time64;

    // Needed for the Windows `time_t` test.
    println!("cargo::rustc-check-cfg=cfg(gnu_time_bits64)");

    if x86_32 && gnu && win_gnu_x86_time64 {
        cfg.cfg("gnu_time_bits64", None);
        println!("cargo::rustc-cfg=gnu_time_bits64");
    }

    headers!(
        cfg,
        "direct.h",
        "errno.h",
        "fcntl.h",
        "io.h",
        "limits.h",
        "locale.h",
        "process.h",
        "signal.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "sys/stat.h",
        "sys/types.h",
        "sys/utime.h",
        "time.h",
        "wchar.h",
        (gnu, "ws2tcpip.h"),
        (!gnu, "Winsock2.h"),
    );

    cfg.rename_struct_ty(|ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE" | "DIR" | "Dl_info" => ty.to_string().into(),
            t if t.ends_with("_t") => t.to_string().into(),
            // Windows uppercase structs don't have `struct` in fr.into()ont:
            t if ty.chars().next().unwrap().is_uppercase() => t.to_string().into(),
            "stat" => "struct __stat64".to_string().into(),
            "utimbuf" => "struct __utimbuf64".to_string().into(),
            _ => None,
        }
    });
    cfg.rename_type(move |ty| {
        match ty {
            // FIXME(windows): these don't exist:
            "time64_t" => "__time64_t".to_string().into(),
            "ssize_t" => "SSIZE_T".to_string().into(),

            "sighandler_t" if !gnu => "_crt_signal_t".to_string().into(),
            "sighandler_t" if gnu => "__p_sig_fn_t".to_string().into(),
            _ => None,
        }
    });

    cfg.rename_fn(move |func| {
        func.link_name()
            .map(|l| l.to_string())
            .or(func.ident().to_string().into())
    });

    cfg.skip_alias(move |alias| match alias.ident() {
        "SSIZE_T" if !gnu => true,
        "ssize_t" if !gnu => true,
        // FIXME(windows): The size and alignment of this type are incorrect
        "time_t" if gnu && x86_32 && !win_gnu_x86_time64 => true,
        _ => false,
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // FIXME(windows): The size and alignment of this struct are incorrect
            "timespec" if gnu && x86_32 => true,
            // Extern types
            "FILE" | "fpos_t" | "timezone" => true,
            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // FIXME(windows): API error:
            // SIG_ERR type is "void (*)(int)", not "int"
            "SIG_ERR" |
            // Similar for SIG_DFL/IGN/GET/SGE/ACK
            "SIG_DFL" | "SIG_IGN" | "SIG_GET" | "SIG_SGE" | "SIG_ACK" => true,
            // FIXME(windows): newer windows-gnu environment on CI?
            "_O_OBTAIN_DIR" if gnu => true,
            _ => false,
        }
    });

    cfg.skip_struct_field(move |s, field| s.ident() == "CONTEXT" && field.ident() == "Fp");
    // FIXME(windows): All functions point to the wrong addresses?
    cfg.skip_fn_ptrcheck(|_| true);

    cfg.skip_signededness(move |c| {
        match c {
            // windows-isms
            n if n.starts_with("P") => true,
            n if n.starts_with("H") => true,
            n if n.starts_with("LP") => true,
            "sighandler_t" if gnu => true,
            _ => false,
        }
    });

    cfg.skip_fn(|_| false);

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_redox(t: &Target) {
    assert!(t.redox());

    let mut cfg = ctest_cfg();
    cfg.flag("-Wno-deprecated-declarations");

    headers!(
        cfg,
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "grp.h",
        "limits.h",
        "link.h",
        "locale.h",
        "net/if.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "paths.h",
        "poll.h",
        "pwd.h",
        "semaphore.h",
        "string.h",
        "strings.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/mman.h",
        "sys/ptrace.h",
        "sys/resource.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/time.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "termios.h",
        "time.h",
        "unistd.h",
        "utime.h",
        "wchar.h",
    );

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_solarish(t: &Target) {
    let solaris = t.solaris();
    let illumos = t.illumos();
    assert!(solaris || illumos);

    // ctest generates arguments supported only by clang, so make sure to run with CC=clang.
    // While debugging, "CFLAGS=-ferror-limit=<large num>" is useful to get more error output.
    let mut cfg = ctest_cfg();
    cfg.flag("-Wno-deprecated-declarations");

    cfg.define("_XOPEN_SOURCE", Some("700"));
    cfg.define("__EXTENSIONS__", None);
    cfg.define("_LCONV_C99", None);

    // FIXME(solaris): This should be removed once new Nix crate is released.
    // See comment in src/unix/solarish/solaris.rs for these.
    if solaris {
        cfg.define("O_DIRECT", Some("0x2000000"));
        cfg.define("SIGINFO", Some("41"));
    }

    headers!(
        cfg,
        "aio.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "door.h",
        "errno.h",
        "execinfo.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        "grp.h",
        "ifaddrs.h",
        "langinfo.h",
        "limits.h",
        "link.h",
        "locale.h",
        "mqueue.h",
        "net/if.h",
        "net/if_arp.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "paths.h",
        "poll.h",
        "port.h",
        "pthread.h",
        "pwd.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/auxv.h",
        "sys/file.h",
        "sys/filio.h",
        "sys/ioctl.h",
        "sys/lgrp_user.h",
        "sys/loadavg.h",
        "sys/mkdev.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/priv.h",
        "sys/pset.h",
        "sys/random.h",
        "sys/resource.h",
        "sys/sendfile.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/stropts.h",
        "sys/shm.h",
        "sys/systeminfo.h",
        "sys/time.h",
        "sys/times.h",
        "sys/timex.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "thread.h",
        "time.h",
        "priv.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmpx.h",
        "wchar.h",
    );

    if illumos {
        headers!(cfg, "sys/epoll.h", "sys/eventfd.h", "sys/timerfd.h",);
    }

    if solaris {
        headers!(cfg, "sys/lgrp_user_impl.h",);
    }

    cfg.skip_alias(move |ty| match ty.ident() {
        "sighandler_t" => true,
        _ => false,
    });

    cfg.rename_union_ty(|ty| match ty {
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.rename_struct_ty(move |ty| match ty {
        "FILE" => Some("__FILE".to_string()),
        "DIR" | "Dl_info" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.rename_struct_field(move |struct_, field| {
        match struct_.ident() {
            // rust struct was committed with typo for Solaris
            "door_arg_t" if field.ident() == "dec_num" => Some("desc_num".to_string()),
            "stat" if field.ident().ends_with("_nsec") => {
                // expose stat.Xtim.tv_nsec fields
                Some(field.ident().trim_end_matches("e_nsec").to_string() + ".tv_nsec")
            }
            _ => None,
        }
    });

    cfg.skip_const(move |constant| match constant.ident() {
        "DT_FIFO" | "DT_CHR" | "DT_DIR" | "DT_BLK" | "DT_REG" | "DT_LNK" | "DT_SOCK"
        | "USRQUOTA" | "GRPQUOTA" | "PRIO_MIN" | "PRIO_MAX" => true,

        // skip sighandler_t assignments
        "SIG_DFL" | "SIG_ERR" | "SIG_IGN" => true,

        "DT_UNKNOWN" => true,

        "_UTX_LINESIZE" | "_UTX_USERSIZE" | "_UTX_PADSIZE" | "_UTX_IDSIZE" | "_UTX_HOSTSIZE" => {
            true
        }

        "EADI" | "EXTPROC" | "IPC_SEAT" => true,

        // This evaluates to a sysconf() call rather than a constant
        "PTHREAD_STACK_MIN" => true,

        // EPOLLEXCLUSIVE is a relatively recent addition to the epoll interface and may not be
        // defined on older systems.  It is, however, safe to use on systems which do not
        // explicitly support it. (A no-op is an acceptable implementation of EPOLLEXCLUSIVE.)
        "EPOLLEXCLUSIVE" if illumos => true,

        // FIXME(illumos)
        // illumos has changed this constant, see https://www.illumos.org/issues/16200 for details.
        // We would like to keep this header value in sync with what is present in the illumos
        // sysroot that rustc is cross compiled with. There is an in progress bump in
        // https://github.com/illumos/sysroot/pull/5, however this will still predate the new value.
        // When this does eventually make it to the sysroot we should update it in this crate and
        // remove this test skip.
        "PTHREAD_MUTEX_DEFAULT" if illumos => true,

        _ => false,
    });

    cfg.skip_union(|union_| {
        // the union handling is a mess
        if union_.ident().contains("door_desc_t_") {
            return true;
        }
        false
    });
    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // the union handling is a mess
            x if x.contains("door_desc_t_") => true,

            // a bunch of solaris-only fields
            "utmpx" if illumos => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" | "ucred_t" => true,

            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        // aio_buf is "volatile void*"
        struct_.ident() == "aiocb" && field.ident() == "aio_buf"
    });

    cfg.skip_struct_field(move |s, field| {
        match (s.ident(), field.ident()) {
            // C99 sizing on this is tough
            ("dirent", "d_name") => true,
            // the union/macro makes this rough
            ("sigaction", "sa_sigaction") => true,
            // Missing in illumos
            ("sigevent", "ss_sp") => true,
            // const issues
            ("sigevent", "sigev_notify_attributes") => true,

            // Avoid const and union issues
            ("door_arg", "desc_ptr") => true,
            ("door_desc_t", "d_data") => true,
            ("door_arg_t", f) if f.ends_with("_ptr") => true,
            ("door_arg_t", f) if f.ends_with("rbuf") => true,

            // anonymous union challenges
            ("fpregset_t", "fp_reg_set") => true,

            // The LX brand (integrated into some illumos distros) commandeered several of the
            // `uc_filler` fields to use for brand-specific state.
            ("ucontext_t", "uc_filler" | "uc_brand_data") if illumos => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // const-ness only added recently
            "dladdr" => true,

            // Definition of those functions as changed since unified headers
            // from NDK r14b These changes imply some API breaking changes but
            // are still ABI compatible. We can wait for the next major release
            // to be compliant with the new API.
            //
            // FIXME(solarish): unskip these for next major release
            "setpriority" | "personality" => true,

            // signal is defined in terms of sighandler_t, so ignore
            "signal" => true,

            // Currently missing
            "cfmakeraw" | "cfsetspeed" => true,

            // const-ness issues
            "settimeofday" | "sethostname" => true,

            // Solaris-different
            "getpwent_r" | "getgrent_r" | "updwtmpx" if illumos => true,
            "madvise" | "mprotect" if illumos => true,
            "door_call" | "door_return" | "door_create" if illumos => true,

            // The compat functions use these "native" functions linked to their
            // non-prefixed implementations in libc.
            "native_getpwent_r" | "native_getgrent_r" => true,

            // Not visible when build with _XOPEN_SOURCE=700
            "mmapobj" | "mmap64" | "meminfo" | "getpagesizes" | "getpagesizes2" => true,

            // These functions may return int or void depending on the exact
            // configuration of the compilation environment, but the return
            // value is not useful (always 0) so we can ignore it:
            "setservent" | "endservent" => true,

            // Following illumos#3729, getifaddrs was changed to a
            // redefine_extname symbol in order to preserve compatibility.
            // Until better symbol binding story is figured out, it must be
            // excluded from the tests.
            "getifaddrs" if illumos => true,

            // FIXME(ctest): Our API is unsound. The Rust API allows aliasing
            // pointers, but the C API requires pointers not to alias.
            // We should probably be at least using `&`/`&mut` here, see:
            // https://github.com/gnzlbg/ctest/issues/68
            "lio_listio" => true,

            // Exists on illumos too but, for now, is
            // [a recent addition](https://www.illumos.org/issues/17094).
            "secure_getenv" if illumos => true,

            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_netbsd(t: &Target) {
    assert!(t.netbsd());
    let mut cfg = ctest_cfg();

    // Assume netbsd10 but check for netbsd9 for test config.
    let netbsd9 = matches!(VERSIONS.netbsd, Some((9, _)));

    cfg.flag("-Wno-deprecated-declarations");
    cfg.define("_NETBSD_SOURCE", Some("1"));

    headers!(
        cfg,
        "elf.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "libgen.h",
        "limits.h",
        "link.h",
        "locale.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "sys/stat.h",
        "sys/types.h",
        "time.h",
        "wchar.h",
        "aio.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "execinfo.h",
        "glob.h",
        "grp.h",
        "ifaddrs.h",
        "langinfo.h",
        "lwp.h",
        "net/bpf.h",
        "net/if.h",
        "net/if_arp.h",
        "net/if_dl.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "poll.h",
        "pthread.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "string.h",
        "sys/endian.h",
        "sys/exec_elf.h",
        "sys/xattr.h",
        "sys/extattr.h",
        "sys/file.h",
        (!netbsd9, "sys/futex.h"),
        "sys/ioctl.h",
        "sys/ioctl_compat.h",
        "sys/ipc.h",
        "sys/ktrace.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/ptrace.h",
        (!netbsd9, "sys/random.h"),
        "sys/resource.h",
        "sys/sched.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/statvfs.h",
        "sys/sysctl.h",
        "sys/time.h",
        (!netbsd9, "sys/timerfd.h"),
        "sys/times.h",
        "sys/timex.h",
        "sys/ucontext.h",
        "sys/ucred.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "ufs/ufs/quota.h",
        "ufs/ufs/quota1.h",
        "unistd.h",
        "util.h",
        "utime.h",
        "mqueue.h",
        "netinet/dccp.h",
        "sys/event.h",
        (!netbsd9, "sys/eventfd.h"),
        "sys/quota.h",
        "sys/reboot.h",
        "sys/shm.h",
        "iconv.h",
        "utmp.h",
        "utmpx.h",
        "paths.h",
    );

    cfg.rename_type(move |ty| {
        match ty {
            // OSX calls this something else
            "sighandler_t" => Some("sig_t".to_string()),

            _ => None,
        }
    });

    cfg.rename_struct_ty(|ty| match ty {
        // Just pass all these through, no need for a "struct" prefix
        "FILE" | "fd_set" | "Dl_info" | "DIR" | "Elf32_Phdr" | "Elf64_Phdr" | "Elf32_Shdr"
        | "Elf64_Shdr" | "Elf32_Sym" | "Elf64_Sym" | "Elf32_Ehdr" | "Elf64_Ehdr" | "Elf32_Chdr"
        | "Elf64_Chdr" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.rename_struct_field(move |struct_, field| {
        match field.ident() {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            s if s.ends_with("_nsec") && struct_.ident().starts_with("stat") => {
                Some(s.replace("e_nsec", ".tv_nsec"))
            }
            _ => None,
        }
    });

    cfg.alias_is_c_enum(|ty| ty == "fae_action");

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // FIXME(netbsd): sighandler_t is crazy across platforms
            "sighandler_t" => true,
            // Incomplete type in C
            "cpuset_t" => true,
            "eventfd_t" if netbsd9 => true,
            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // These are tested as part of the linux_fcntl tests since there are
            // header conflicts when including them with all the other structs.
            "termios2" => true,
            // Anon struct
            "__exit_status" => true,
            // FIXME(netbsd): Should be importable but aren't for some reason.
            "Aux32Info" | "Aux64Info" => true,
            // deprecated, obsolete upstream
            "ptrace_lwpinfo" => true,
            // ABI change in NetBSD10, with symbol versioning.
            "statvfs" if !netbsd9 => true,
            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" | "_cpuset" | "sem" => true,
            _ => false,
        }
    });

    cfg.skip_signededness(move |c| {
        match c {
            "LARGE_INTEGER" | "float" | "double" => true,
            n if n.starts_with("pthread") => true,
            // sem_t is a struct or pointer
            "sem_t" => true,
            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            "SIG_DFL" | "SIG_ERR" | "SIG_IGN" => true, // sighandler_t weirdness

            // deprecated, obsolete upstream
            "PT_LWPINFO" | "PL_EVENT_NONE" | "PL_EVENT_SIGNAL" | "PL_EVENT_SUSPENDED" => true,

            // weird signed extension or something like that?
            "MS_NOUSER" => true,
            "MS_RMT_MASK" => true, // updated in glibc 2.22 and musl 1.1.13
            "BOTHER" => true,
            "GRND_RANDOM" | "GRND_INSECURE" | "GRND_NONBLOCK" => true, // netbsd 10 minimum

            // Due to the NetBSD `__BIT` macro this turns out to be an `unsigned long`, but
            // the futex syscall takes `int` ops.
            "FUTEX_CMD_MASK" => true,

            // Added in NetBSD 11.
            "MFD_CLOEXEC" | "MFD_ALLOW_SEALING" | "MFD_CLOFORK" => VERSIONS.netbsd < Some((11, 0)),

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        #[expect(clippy::wildcard_in_or_patterns)]
        match func.ident() {
            // FIXME(netbsd): Look into setting `_POSIX_C_SOURCE` to enable this
            "qsort_r" => true,

            "eventfd" | "eventfd_read" | "eventfd_write" if netbsd9 => true,

            // Added in NetBSD 11.
            "memfd_create" => VERSIONS.netbsd < Some((11, 0)),

            _ => false,
        }
    });

    cfg.skip_fn_ptrcheck(move |func| {
        match func {
            // New symbol version present in NetBSD10, but we keep the old versions for NetBSD9
            // compatibility.
            "getmntinfo" | "statvfs" | "fstatvfs" | "getvfsstat" | "sigaction" => true,
            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // This is a weird union, don't check the type.
            ("ifaddrs", "ifa_ifu") => true,
            // sighandler_t type is super weird
            ("sigaction", "sa_sigaction") => true,
            // aio_buf is "volatile void*" and Rust doesn't understand volatile
            ("aiocb", "aio_buf") => true,
            _ => false,
        }
    });

    cfg.skip_struct_field(|struct_, field| {
        match (struct_.ident(), field.ident()) {
            // conflicting with `p_type` macro from <resolve.h>.
            ("Elf32_Phdr", "p_type") => true,
            ("Elf64_Phdr", "p_type") => true,
            // pthread_spin_t is a volatile uchar
            ("pthread_spinlock_t", "pts_spin") => true,

            // `tcp_snd_wscale` and `tcp_rcv_wscale` are bitfields
            ("tcp_info", "tcp_snd_wscale") => true,
            ("tcp_info", "tcp_rcv_wscale") => true,

            // Anonymous unions
            ("ifconf", "ifc_ifcu") => true,
            ("ifreq", "ifr_ifru") => true,
            ("utmpx", "ut_exit") => true,
            ("posix_spawn_file_actions_entry_t", "fae_data") => true,
            ("kinfo_pcb", "ki_s") => true,
            ("kinfo_pcb", "ki_d") => true,

            _ => false,
        }
    });

    // Unless otherwise noted, everything in this block was an addition in NetBS 10.
    if netbsd9 {
        cfg.skip_const(move |constant| match constant.ident() {
            "EOWNERDEAD"
            | "ENOTRECOVERABLE"
            | "F_GETPATH"
            | "MNT_NFS4ACLS"
            | "MNT_POSIX1EACLS"
            | "MNT_ACLS"
            | "EVFILT_USER"
            | "EVFILT_EMPTY"
            | "REG_ILLSEQ"
            | "PT_SET_SIGPASS"
            | "PT_GET_SIGPASS"
            | "EXTATTR_NAMESPACE_EMPTY" => true,
            x if x.starts_with("FUTEX") => true,
            x if x.starts_with("NOTE_") => true,
            x if x.starts_with("PT_LWP") => true,
            x if x.starts_with("TFD_") => true,
            "ELAST" => true, // not version-stable
            _ => false,
        });

        cfg.skip_struct(move |struct_| match struct_.ident() {
            "sockaddr_dl" if !netbsd9 => true, // Last field increased size in 10
            x if x.starts_with("ptrace_lwp") => true,
            // These were packed before NetBSD 10
            "arphdr" | "in_addr" | "ip_mreq" | "sockaddr_in" => true,
            _ => false,
        });

        cfg.skip_fn(move |func| match func.ident() {
            "reallocarray" | "getentropy" | "ppoll" | "getrandom" => true,
            x if x.starts_with("timerfd_") => true,
            _ => false,
        });

        cfg.skip_struct_field(|struct_, field| match (struct_.ident(), field.ident()) {
            ("statvfs", "f_mntfromlabel") => true, // added field
            ("kevent", "udata") => true,           // changed type (ABI-compatible)
            _ => false,
        });
    }

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_dragonflybsd(t: &Target) {
    assert!(t.dragonfly());
    let mut cfg = ctest_cfg();
    cfg.flag("-Wno-deprecated-declarations");

    let dragonfly = VERSIONS.dragonfly.unwrap();

    headers!(
        cfg,
        "aio.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "errno.h",
        "execinfo.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        "grp.h",
        "ifaddrs.h",
        "kenv.h",
        "kvm.h",
        "langinfo.h",
        "libgen.h",
        "limits.h",
        "link.h",
        "locale.h",
        "mqueue.h",
        "net/bpf.h",
        "net/if.h",
        "net/if_arp.h",
        "net/if_dl.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pthread_np.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/event.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/cpuctl.h",
        "sys/eui64.h",
        "sys/extattr.h",
        "sys/ipc.h",
        "sys/kinfo.h",
        "sys/ktrace.h",
        "sys/malloc.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/procctl.h",
        "sys/ptrace.h",
        "sys/reboot.h",
        "sys/random.h",
        "sys/resource.h",
        "sys/rtprio.h",
        "sys/sched.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/sysctl.h",
        "sys/time.h",
        "sys/times.h",
        "sys/timex.h",
        "sys/types.h",
        "sys/checkpoint.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "util.h",
        "utime.h",
        "utmpx.h",
        "vm/vm.h",
        "vfs/ufs/quota.h",
        "wchar.h",
        "iconv.h",
    );

    cfg.rename_struct_ty(move |ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE" | "fd_set" | "Dl_info" | "DIR" | "Elf32_Phdr" | "Elf64_Phdr" | "Elf32_Shdr"
            | "Elf64_Shdr" | "Elf32_Sym" | "Elf64_Sym" | "Elf32_Ehdr" | "Elf64_Ehdr"
            | "Elf32_Chdr" | "Elf64_Chdr" => Some(ty.to_string()),

            t if t.ends_with("_t") => Some(t.to_string()),
            _ => None,
        }
    });

    cfg.rename_type(|ty| {
        match ty {
            // FIXME(dragonflybsd): OSX calls this something else
            "sighandler_t" => Some("sig_t".to_string()),
            "lwpstat" => Some("enum lwpstat".to_string()),
            "procstat" => Some("enum procstat".to_string()),
            "vm_map_t" => Some("struct vm_map *".to_string()),
            "vm_map_entry_t" => Some("struct vm_map_entry *".to_string()),
            _ => None,
        }
    });

    cfg.rename_struct_field(move |struct_, field| {
        match field.ident() {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            s if s.ends_with("_nsec") && struct_.ident().starts_with("stat") => {
                Some(s.replace("e_nsec", ".tv_nsec"))
            }
            // Field is named `type` in C but that is a Rust keyword,
            // so these fields are translated to `type_` in the bindings.
            "type_" if struct_.ident() == "rtprio" => Some("type".to_string()),
            _ => None,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // sighandler_t is crazy across platforms
            "sighandler_t" => true,
            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // FIXME(dragonflybsd): These are tested as part of the linux_fcntl tests since
            // there are header conflicts when including them with all the other
            // structs.
            "termios2" => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "sem" | "timezone" => true,

            _ => false,
        }
    });

    cfg.skip_signededness(move |c| {
        match c {
            "LARGE_INTEGER" | "float" | "double" => true,
            // uuid_t is a struct, not an integer.
            "uuid_t" => true,
            n if n.starts_with("pthread") => true,
            // sem_t is a struct or pointer
            "sem_t" => true,
            // mqd_t is a pointer on DragonFly
            "mqd_t" => true,
            _ => false,
        }
    });
    cfg.alias_is_c_enum(move |e| match e {
        "lwpstat" | "procstat" => true,
        _ => false,
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            "SIG_DFL" | "SIG_ERR" | "SIG_IGN" => true, // sighandler_t weirdness

            // Kernel-only symbols in DragonFly headers.
            "DTYPE_VNODE" | "DTYPE_SOCKET" | "DTYPE_PIPE" | "DTYPE_FIFO" | "DTYPE_KQUEUE"
            | "DTYPE_CRYPTO" | "DTYPE_MQUEUE" | "DTYPE_DMABUF" => true,

            // Not exposed by current DragonFly userland headers.
            "REG_DUMP"
            | "REG_ASSERT"
            | "REG_ATOI"
            | "REG_ITOA"
            | "REG_TRACE"
            | "REG_LARGE"
            | "MAP_RENAME"
            | "MAP_NORESERVE"
            | "CTL_UNSPEC"
            | "KERN_PROF"
            | "CTL_P1003_1B_UNUSED1"
            | "CTL_P1003_1B_SEM_VALUE_MAX"
            | "DOWNTIME"
            | "SF_CACHE" => true,

            // libc exposes the 6.0-compatible value for this version-dependent mask.
            "KERN_PROC_FLAGMASK" => true,

            // Renamed in current DragonFly headers.
            "CPUCTL_RSMSR" | "UTX_DB_LASTLOG" => true,

            // Introduced after DragonFly 5.8.
            "AF_ARP"
            | "PF_ARP"
            | "IP_SENDSRCADDR"
            | "F_GETPATH"
            | "ENOTRECOVERABLE"
            | "EOWNERDEAD"
            | "SO_PASSCRED"
            | "PROC_PDEATHSIG_CTL"
            | "PROC_PDEATHSIG_STATUS"
            | "KERN_STATIC_TLS_EXTRA"
            | "KERN_MAXID" => dragonfly < (6, 0),

            // weird signed extension or something like that?
            "MS_NOUSER" => true,
            "MS_RMT_MASK" => true, // updated in glibc 2.22 and musl 1.1.13

            // These are defined for Solaris 11, but the crate is tested on
            // illumos, where they are currently not defined
            "EADI" | "PORT_SOURCE_POSTWAIT" | "PORT_SOURCE_SIGNAL" | "PTHREAD_STACK_MIN" => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // non-int in 1st arg
            "getrlimit" | "getrlimit64" | "setrlimit" | "setrlimit64" => true,
            // non-int in 2nd arg
            "prlimit" | "prlimit64" => true,

            // These are exposed unconditionally by libc, but older DragonFly
            // headers cannot validate them.
            "clock_nanosleep" | "fexecve" | "pthread_getname_np" | "pthread_setname_np" => {
                dragonfly < (6, 0)
            }
            "pthread_getaffinity_np" | "pthread_setaffinity_np" => dragonfly < (6, 0),
            "fdatasync" | "getentropy" | "posix_fallocate" => dragonfly < (6, 0),
            "malloc_usable_size" => dragonfly < (6, 0),
            _ => false,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // sighandler_t is crazy across platforms
            "sighandler_t" => true,
            // Same as FreeBSD: `kvm_t` is an opaque handle used through
            // pointers, and libc does not bind the private `struct __kvm`.
            "kvm_t" => true,
            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // FIXME(dragonflybsd): These are tested as part of the linux_fcntl tests since
            // there are header conflicts when including them with all the other
            // structs.
            "termios2" => true,

            "ip_mreqn" => dragonfly < (6, 0),

            _ => false,
        }
    });

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // this is actually a union on linux, so we can't represent it well and
            // just insert some padding.
            ("siginfo_t", "_pad") => true,
            // sigev_notify_thread_id is actually part of a sigev_un union
            ("sigevent", "sigev_notify_thread_id") => true,
            // Current DragonFly headers use these names instead.
            ("kinfo_cputime", "cp_idel") => true,
            // conflicting with `p_type` macro from <resolve.h>.
            ("Elf32_Phdr", "p_type") | ("Elf64_Phdr", "p_type") => true,
            ("kinfo_lwp", "kl_stat") | ("kinfo_proc", "kp_stat") => true,
            ("utmpx", "ut_type") => true,
            ("mcontext_t", "mc_fpregs") => true,
            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // This is a weird union, don't check the type.
            ("ifaddrs", "ifa_ifu") => true,
            // sighandler_t type is super weird
            ("sigaction", "sa_sigaction") => true,
            // aio_buf is "volatile void*" and Rust doesn't understand volatile
            ("aiocb", "aio_buf") => true,
            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_wasi(t: &Target) {
    assert!(t.wasi());
    let p1 = t.wasip1();
    let wasi_sdk = VERSIONS.wasi_sdk.unwrap();

    let mut cfg = ctest_cfg();
    cfg.define("_GNU_SOURCE", None);

    headers!(
        cfg,
        "ctype.h",
        "dirent.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "langinfo.h",
        "limits.h",
        "locale.h",
        "malloc.h",
        (!p1, "netdb.h"),
        (!p1, "netinet/in.h"),
        (!p1, "netinet/tcp.h"),
        "poll.h",
        "pthread.h",
        "sched.h",
        "stdbool.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/ioctl.h",
        "sys/resource.h",
        "sys/select.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/utsname.h",
        "time.h",
        "unistd.h",
        "wasi/api.h",
        "wasi/libc-find-relpath.h",
        "wasi/libc-nocwd.h",
        "wasi/libc.h",
        "wchar.h",
    );

    cfg.rename_struct_ty(move |ty| match ty {
        "FILE" | "fd_set" | "DIR" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.rename_struct_field(move |_struct, field| {
        match field.ident() {
            // deal with fields as rust keywords
            "type_" => Some("type".to_string()),
            _ => None,
        }
    });

    // These have a different and internal type in header files and are only
    // used here to generate a pointer to them in bindings so skip these tests.
    cfg.skip_static(|s| s.ident().starts_with("_CLOCK_"));

    match wasi_sdk.1 {
        WasiVersion::P1 => {}
        // This was removed in wasip2 target for wasi-sdk-30+, but it's just a
        // typedef, so ignore it.
        _ => {
            cfg.skip_alias(|s| s.ident() == "__wasi_rights_t");
        }
    }

    cfg.skip_const(|c| match c.ident() {
        // These constants aren't yet defined in wasi-libc.
        // Exposing them is being tracked by https://github.com/WebAssembly/wasi-libc/issues/531.
        "SO_BROADCAST" | "SO_LINGER" => true,

        _ => false,
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // Extern types
            "DIR" | "FILE" | "__locale_struct" => true,
            _ => false,
        }
    });

    cfg.skip_fn(|f| match f.ident() {
        // This function doesn't actually exist in libc's header files
        "__errno_location" => true,

        // The `timeout` argument to this function is `*const` in Rust but
        // mutable in C which causes a mismatch. Avoiding breakage by changing
        // this in wasi-libc and instead accepting that this is slightly
        // different.
        "select" => true,

        _ => false,
    });

    // d_name is declared as a flexible array in WASI libc, so it
    // doesn't support sizeof.
    cfg.skip_struct_field(|s, field| s.ident() == "dirent" && field.ident() == "d_name");

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_android(t: &Target) {
    assert!(t.android());
    let x86 = t.x86();
    let aarch64 = t.aarch64();
    // The API level the NDK toolchain targets, which caps the available libc
    // API surface (see `Versions`). Detection is required, so unwrap and let a
    // toolchain we can't read fail loudly rather than silently skip every test.
    let android = VERSIONS.android.unwrap();
    let kernel = VERSIONS.linux.unwrap();

    let mut cfg = ctest_cfg();
    cfg.define("_GNU_SOURCE", None);

    // This ensure we avoid the `ioctl` overload for request parameters that use
    // an unsigned integer instead of a signed integer.
    cfg.define("BIONIC_IOCTL_NO_SIGNEDNESS_OVERLOAD", None);

    headers!(
        cfg,
        "arpa/inet.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "elf.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "grp.h",
        "ifaddrs.h",
        "libgen.h",
        "limits.h",
        "link.h",
        "linux/sysctl.h",
        "locale.h",
        "malloc.h",
        "net/ethernet.h",
        "net/if.h",
        "net/if_arp.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "netpacket/packet.h",
        "poll.h",
        "pthread.h",
        "pty.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/auxv.h",
        "sys/epoll.h",
        "sys/eventfd.h",
        "sys/file.h",
        "sys/fsuid.h",
        "sys/inotify.h",
        "sys/ioctl.h",
        "sys/klog.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/personality.h",
        "sys/prctl.h",
        "sys/ptrace.h",
        "sys/random.h",
        "sys/reboot.h",
        "sys/resource.h",
        "sys/sendfile.h",
        "sys/signalfd.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/swap.h",
        "sys/syscall.h",
        "sys/sysinfo.h",
        "sys/system_properties.h",
        "sys/time.h",
        "sys/timerfd.h",
        "sys/times.h",
        "sys/types.h",
        "sys/ucontext.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/user.h",
        "sys/utsname.h",
        "sys/vfs.h",
        "sys/xattr.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "wchar.h",
        "xlocale.h",
        // time64_t is not defined for 64-bit targets If included it will
        // generate the error 'Your time_t is already 64-bit'
        (t.p32(), "time64.h"),
        (x86, "sys/reg.h"),
        "paths.h",
    );

    // Include linux headers at the end:
    headers!(
        cfg,
        "asm/mman.h",
        "linux/auxvec.h",
        "linux/dccp.h",
        "linux/elf.h",
        "linux/errqueue.h",
        "linux/falloc.h",
        "linux/filter.h",
        "linux/futex.h",
        "linux/fs.h",
        "linux/genetlink.h",
        "linux/if_alg.h",
        "linux/if_addr.h",
        "linux/if_ether.h",
        "linux/if_link.h",
        "linux/rtnetlink.h",
        "linux/if_tun.h",
        "linux/kexec.h",
        "linux/magic.h",
        "linux/membarrier.h",
        "linux/memfd.h",
        "linux/mempolicy.h",
        "linux/module.h",
        "linux/mount.h",
        "linux/net_tstamp.h",
        "linux/netfilter/nfnetlink.h",
        "linux/netfilter/nfnetlink_log.h",
        "linux/netfilter/nfnetlink_queue.h",
        "linux/netfilter/nf_tables.h",
        "linux/netfilter_arp.h",
        "linux/netfilter_bridge.h",
        "linux/netfilter_ipv4.h",
        "linux/netfilter_ipv6.h",
        "linux/netfilter_ipv6/ip6_tables.h",
        "linux/netlink.h",
        "linux/quota.h",
        "linux/reboot.h",
        "linux/seccomp.h",
        "linux/sched.h",
        "linux/sockios.h",
        "linux/uinput.h",
        "linux/vm_sockets.h",
        "linux/wait.h",
    );

    // Include Android-specific headers:
    headers!(cfg, "android/set_abort_message.h",);

    cfg.rename_type(move |ty| match ty {
        "Ioctl" => Some("int".to_string()),
        // `stat64` is an alias of `struct stat`, so it needs the "struct" prefix:
        // the bare name refers to the `stat64()` function in C.
        "stat64" => Some("struct stat64".to_string()),
        _ => None,
    });

    cfg.rename_struct_ty(|ty| match ty {
        // Just pass all these through, no need for a "struct" prefix
        "FILE" | "fd_set" | "Dl_info" | "Elf32_Phdr" | "Elf64_Phdr" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.rename_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            ("stat" | "statfs" | "statvfs" | "stat64" | "statfs64" | "statvfs64", f)
                if f.ends_with("_nsec") =>
            {
                Some(f.to_string())
            }
            // The following structs have a field called `type` in C,
            // but `type` is a Rust keyword, so these fields are translated
            // to `type_` in Rust.
            ("input_event" | "input_mask" | "ff_effect", "type_") => Some("type".to_string()),
            _ => None,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // FIXME(android): `sighandler_t` type is incorrect, see:
            // https://github.com/rust-lang/libc/issues/1359
            "sighandler_t" => true,

            // These are tested in the `linux_elf.rs` file.
            "Elf64_Phdr" | "Elf32_Phdr" => true,

            // These are intended to be opaque
            "posix_spawn_file_actions_t" => true,
            "posix_spawnattr_t" => true,

            "if_nameindex" if android < 24 => true,

            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            "procmap_query" => kernel < (6, 11),

            // These are tested as part of the linux_fcntl tests since there are
            // header conflicts when including them with all the other structs.
            "termios2" => true,

            // These are tested in the `linux_elf.rs` file.
            "Elf64_Phdr" | "Elf32_Phdr" => true,

            // FIXME(android): The type of `iv` has been changed.
            "af_alg_iv" => true,

            // FIXME(android): The size of struct has been changed:
            "inotify_event" => true,
            // FIXME(android): The field has been changed:
            "sockaddr_vm" => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" | "prop_info" => true,

            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            "PAGE_IS_SOFT_DIRTY" => kernel < (6, 8),
            n if n.starts_with("PROCMAP_QUERY") => kernel < (6, 11),

            // The IPV6 constants are tested in the `linux_ipv6.rs` tests:
            | "IPV6_FLOWINFO"
            | "IPV6_FLOWLABEL_MGR"
            | "IPV6_FLOWINFO_SEND"
            | "IPV6_FLOWINFO_FLOWLABEL"
            | "IPV6_FLOWINFO_PRIORITY"
            // The F_ fnctl constants are tested in the `linux_fnctl.rs` tests:
            | "F_CANCELLK"
            | "F_ADD_SEALS"
            | "F_GET_SEALS"
            | "F_SEAL_SEAL"
            | "F_SEAL_SHRINK"
            | "F_SEAL_GROW"
            | "F_SEAL_WRITE" => true,

            // The `ARPHRD_CAN` is tested in the `linux_if_arp.rs` tests:
            "ARPHRD_CAN" => true,

            // FIXME(android): still necessary?
            "SIG_DFL" | "SIG_ERR" | "SIG_IGN" => true, // sighandler_t weirdness

            // Needs a newer Android SDK for the definition
            "P_PIDFD" => true,

            // FIXME(android): conflicts with standard C headers and is tested in
            // `linux_termios.rs` below:
            "BOTHER" => true,
            "IBSHIFT" => true,
            "TCGETS2" | "TCSETS2" | "TCSETSW2" | "TCSETSF2" => true,

            // is a private value for kernel usage normally
            "FUSE_SUPER_MAGIC" => true,

            // GRND_INSECURE was added in platform-tools-30.0.0
            "GRND_INSECURE" => true,

            // FIXME(android): NDK r22 minimum required
            | "FDB_NOTIFY_BIT"
            | "FDB_NOTIFY_INACTIVE_BIT"
            | "IFLA_ALT_IFNAME"
            | "IFLA_PERM_ADDRESS"
            | "IFLA_PROP_LIST"
            | "IFLA_PROTO_DOWN_REASON"
            | "NDA_FDB_EXT_ATTRS"
            | "NDA_NH_ID"
            | "NFEA_ACTIVITY_NOTIFY"
            | "NFEA_DONT_REFRESH"
            | "NFEA_UNSPEC" => true,

            // FIXME(android): NDK r23 minimum required
            | "IFLA_PARENT_DEV_BUS_NAME"
            | "IFLA_PARENT_DEV_NAME" => true,

            // FIXME(android): NDK r25 minimum required
            | "IFLA_GRO_MAX_SIZE"
            | "NDA_FLAGS_EXT"
            | "NTF_EXT_MANAGED" => true,

            // FIXME(android): NDK above r25 required
            | "IFLA_ALLMULTI"
            | "IFLA_DEVLINK_PORT"
            | "IFLA_GRO_IPV4_MAX_SIZE"
            | "IFLA_GSO_IPV4_MAX_SIZE"
            | "IFLA_TSO_MAX_SEGS"
            | "IFLA_TSO_MAX_SIZE"
            | "NDA_NDM_STATE_MASK"
            | "NDA_NDM_FLAGS_MASK"
            | "NDTPA_INTERVAL_PROBE_TIME_MS"
            | "NFQA_UNSPEC"
            | "NTF_EXT_LOCKED"
            | "ALG_SET_DRBG_ENTROPY" => true,

            // FIXME(android): NDK r28 minimum required
            | "STATX_SUBVOL"
            | "STATX_WRITE_ATOMIC"
            | "STATX_ATTR_WRITE_ATOMIC" => true,

            // FIXME(android): Something has been changed on r26b:
            | "NFNL_SUBSYS_COUNT"
            | "NF_NETDEV_NUMHOOKS"
            | "NFT_MSG_MAX"
            | "SW_MAX"
            | "SW_CNT" => true,

            // FIXME(android): aarch64 env cannot find it:
            | "PTRACE_GETREGS"
            | "PTRACE_SETREGS" if aarch64 => true,
            // FIXME(android): The value has been changed on r26b:
            | "SYS_syscalls" if aarch64 => true,

            // From `<include/linux/sched.h>`.
            | "PF_VCPU"
            | "PF_IDLE"
            | "PF_EXITING"
            | "PF_POSTCOREDUMP"
            | "PF_IO_WORKER"
            | "PF_WQ_WORKER"
            | "PF_FORKNOEXEC"
            | "PF_MCE_PROCESS"
            | "PF_SUPERPRIV"
            | "PF_DUMPCORE"
            | "PF_SIGNALED"
            | "PF_MEMALLOC"
            | "PF_NPROC_EXCEEDED"
            | "PF_USED_MATH"
            | "PF_USER_WORKER"
            | "PF_NOFREEZE"
            | "PF_KSWAPD"
            | "PF_MEMALLOC_NOFS"
            | "PF_MEMALLOC_NOIO"
            | "PF_LOCAL_THROTTLE"
            | "PF_KTHREAD"
            | "PF_RANDOMIZE"
            | "PF_NO_SETAFFINITY"
            | "PF_MCE_EARLY"
            | "PF_MEMALLOC_PIN"
            | "PF_BLOCK_TS"
            | "PF_SUSPEND_TASK" => true,

            // FIXME(android): Requires >= 6.12 kernel headers.
            "SOF_TIMESTAMPING_OPT_RX_FILTER" => true,

            // FIXME(android): Requires >= 6.9 kernel headers.
            "AT_HWCAP3" | "AT_HWCAP4" | "RWF_NOAPPEND" => true,

            // FIXME(android): Requires >= 6.10 kernel headers.
            "BCACHEFS_SUPER_MAGIC" => true,

            // FIXME(android): Requires >= 6.11 kernel headers.
            "RWF_ATOMIC" => true,

            // FIXME(android): Requires >= 6.14 kernel headers.
            "RWF_DONTCACHE" => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // FIXME(android): for unknown reasons linker unable to find "fexecve"
            "fexecve" => true,

            // There are two versions of the sterror_r function, see
            //
            // https://linux.die.net/man/3/strerror_r
            //
            // An XSI-compliant version provided if:
            //
            // (_POSIX_C_SOURCE >= 200112L || _XOPEN_SOURCE >= 600) && ! _GNU_SOURCE
            //
            // and a GNU specific version provided if _GNU_SOURCE is defined.
            //
            // libc provides bindings for the XSI-compliant version, which is
            // preferred for portable applications.
            //
            // We skip the test here since here _GNU_SOURCE is defined, and
            // test the XSI version below.
            "strerror_r" => true,
            "reallocarray" => true,
            "__system_property_wait" => true,

            "memfd_create" | "mlock2" | "renameat2" | "statx" | "statx_timestamp"
                if android < 30 =>
            {
                true
            }

            // Added in API level 33, but tests use level 28.
            "preadv2" | "pwritev2" => true,

            // Added in glibc 2.25.
            "getentropy" => true,

            "getrandom" | "syncfs" | "aligned_alloc" if android < 28 => true,

            "pthread_attr_getinheritsched" | "pthread_attr_setinheritsched" if android < 28 => true,

            "fread_unlocked" | "fwrite_unlocked" | "fgets_unlocked" | "fflush_unlocked"
                if android < 28 =>
            {
                true
            }

            "getgrent" | "setgrent" | "endgrent" | "getpwent" | "setpwent" | "endpwent"
                if android < 26 =>
            {
                true
            }

            "getdomainname" | "setdomainname" if android < 26 => true,
            "mallopt" if android < 26 => true,

            // FIXME(android): bad function pointers:
            "isalnum" | "isalpha" | "iscntrl" | "isdigit" | "isgraph" | "islower" | "isprint"
            | "ispunct" | "isspace" | "isupper" | "isxdigit" | "isblank" | "tolower"
            | "toupper" => true,

            // Added in API level 24
            "if_nameindex" | "if_freenameindex" => true,

            _ => false,
        }
    });

    cfg.skip_fn_ptrcheck(move |func| {
        match func {
            // termios functions are <termios.h> inlines below API 28, so
            // their C-side address never matches the symbol Rust links.
            "tcdrain" | "tcflow" | "tcflush" | "tcgetattr" | "tcgetsid" | "tcsendbreak"
            | "tcsetattr" | "cfgetispeed" | "cfgetospeed" | "cfmakeraw" | "cfsetispeed"
            | "cfsetospeed" | "cfsetspeed"
                if android < 28 =>
            {
                true
            }
            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // This is a weird union, don't check the type.
            ("ifaddrs", "ifa_ifu") => true,
            // this one is an anonymous union
            ("ff_effect", "u") => true,
            // FIXME(android): `sa_sigaction` has type `sighandler_t` but that type is
            // incorrect, see: https://github.com/rust-lang/libc/issues/1359
            ("sigaction", "sa_sigaction") => true,
            // signalfd had SIGSYS fields added in Android 4.19, but CI does not have that version yet.
            ("signalfd_siginfo", "ssi_call_addr") => true,
            // FIXME(android): Seems the type has been changed on NDK r26b
            ("flock64", "l_start" | "l_len") => true,
            _ => false,
        }
    });

    cfg.skip_struct_field(|struct_, field| {
        match (struct_.ident(), field.ident()) {
            // conflicting with `p_type` macro from <resolve.h>.
            ("Elf32_Phdr", "p_type") => true,
            ("Elf64_Phdr", "p_type") => true,

            // _sigev_un is an anonymous union
            ("sigevent", "_sigev_un") => true,

            // this is actually a union on linux, so we can't represent it well and
            // just insert some padding.
            ("siginfo_t", "_pad") => true,
            ("ifreq", "ifr_ifru") => true,
            ("ifconf", "ifc_ifcu") => true,

            // uc_sigmask and uc_sigmask64 are an anonymous union
            ("ucontext_t", "uc_sigmask" | "uc_sigmask64" | "uc_sigmask__c_anonymous_union") => true,

            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");

    test_linux_like_apis(t);
}

fn test_cosmo(t: &Target) {
    assert!(t.cosmo());

    let mut cfg = ctest_cfg();

    cfg.define("_GNU_SOURCE", None);
    cfg.define("_BSD_SOURCE", None);
    cfg.define("_COSMO_SOURCE", None);
    cfg.define("_XOPEN_SOURCE", None);

    // `libc/thread/thread.h` trips this
    cfg.flag("-Wno-missing-field-initializers");

    headers!(
        cfg,
        "arpa/inet.h",
        "cosmo.h",
        "cpio.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "err.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        "grp.h",
        "inttypes.h",
        "ifaddrs.h",
        "libgen.h",
        "limits.h",
        "linux/futex.h",
        "locale.h",
        "malloc.h",
        "memory.h",
        "mntent.h",
        "net/if.h",
        "net/if_arp.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pty.h",
        "pwd.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "shadow.h",
        "signal.h",
        "spawn.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "strings.h",
        "sys/auxv.h",
        "sys/cdefs.h",
        "sys/dir.h",
        "sys/errno.h",
        "sys/event.h",
        "sys/fcntl.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/msg.h",
        "sys/param.h",
        "sys/poll.h",
        "sys/prctl.h",
        "sys/procfs.h",
        "sys/random.h",
        "sys/reboot.h",
        "sys/resource.h",
        "sys/select.h",
        "sys/sendfile.h",
        "sys/signal.h",
        "sys/socket.h",
        "sys/statfs.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/syscall.h",
        "sys/sysinfo.h",
        "sys/sysmacros.h",
        "sys/termios.h",
        "sys/time.h",
        "sys/times.h",
        "sys/ttydefaults.h",
        "sys/types.h",
        "sys/ucontext.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/user.h",
        "sys/utsname.h",
        "sys/vfs.h",
        "sys/wait.h",
        "syscall.h",
        "syslog.h",
        "termios.h",
        "threads.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "utmpx.h",
        "wait.h",
        "wchar.h",
    );

    // Skip anonymous unions/structs.
    cfg.skip_union(|u| u.ident().starts_with("__c_anonymous_"));
    cfg.skip_struct(|s| s.ident().starts_with("__c_anonymous_"));
    cfg.skip_alias(|ty| ty.ident().starts_with("__c_anonymous_"));

    cfg.skip_struct(move |s| {
        match s.ident() {
            // Extern types
            "DIR" | "FILE" => true,
            // https://github.com/jart/cosmopolitan/pull/1569
            "timeval" => true,
            _ => false,
        }
    });

    cfg.skip_alias(move |s| {
        match s.ident() {
            // FIXME(sighandler): `sighandler_t` type is incorrect, see:
            // https://github.com/rust-lang/libc/issues/1359
            "sighandler_t" => true,
            // https://github.com/jart/cosmopolitan/pull/1569
            "suseconds_t" => true,
            _ => false,
        }
    });

    cfg.rename_struct_ty(move |ty| match ty {
        "DIR" | "Dl_info" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.skip_fn(|f| {
        match f.ident() {
            // https://github.com/jart/cosmopolitan/issues/1568
            "umount" | "umount2" | "acct" | "sethostname" | "vhangup" => true,
            // https://github.com/jart/cosmopolitan/issues/1550
            "fgetpwent" | "putpwent" | "fgetgrent" | "putgrent" => true,
            // https://github.com/jart/cosmopolitan/issues/1567
            "setspent" | "endspent" | "getspent" | "sgetspent" => true,
            _ => false,
        }
    });

    cfg.skip_static(|s| {
        match s.ident() {
            // https://github.com/jart/cosmopolitan/issues/1568
            "MCL_ONFAULT" | "BS2" | "FF2" | "VT2" => true,
            // https://github.com/jart/cosmopolitan/pull/1570
            "MNT_FORCE" | "MNT_DETACH" | "MNT_EXPIRE" | "UMOUNT_NOFOLLOW" | "MNT_BYFSID" => true,
            _ => false,
        }
    });

    cfg.skip_struct_field_type(|s, f| {
        match (s.ident(), f.ident()) {
            // anonymous struct type
            ("utmpx", "ut_exit") => true,
            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_freebsd(t: &Target) {
    assert!(t.freebsd());
    let mut cfg = ctest_cfg();
    let freebsd = VERSIONS.freebsd.unwrap();
    match freebsd {
        (12, _) => cfg.cfg("freebsd12", None),
        (13, _) => cfg.cfg("freebsd13", None),
        (14, _) => cfg.cfg("freebsd14", None),
        (15, _) => cfg.cfg("freebsd15", None),
        // Until we have a need to treat them separately, treat FreeBSD 16 like 15
        (16, _) => cfg.cfg("freebsd15", None),
        _ => panic!("unknown FreeBSD version {freebsd:?}"),
    };

    // For sched linux compat fn
    cfg.define("_WITH_CPU_SET_T", None);
    // Required for `getline`:
    cfg.define("_WITH_GETLINE", None);
    // Required for making freebsd11_stat available in the headers
    cfg.define("_WANT_FREEBSD11_STAT", None);

    let freebsd_ge_13 = matches!(freebsd, (n, _) if n >= 13);
    let freebsd_ge_14 = matches!(freebsd, (n, _) if n >= 14);
    let freebsd_ge_15 = matches!(freebsd, (n, _) if n >= 15);

    headers!(
        cfg,
        "aio.h",
        "arpa/inet.h",
        "bsm/audit.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "elf.h",
        "errno.h",
        "execinfo.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        "grp.h",
        "iconv.h",
        "ifaddrs.h",
        "kenv.h",
        "langinfo.h",
        "libgen.h",
        "libutil.h",
        "limits.h",
        "link.h",
        "locale.h",
        "machine/elf.h",
        "machine/reg.h",
        "malloc_np.h",
        "memstat.h",
        "mqueue.h",
        "net/bpf.h",
        "net/if.h",
        "net/if_arp.h",
        "net/if_dl.h",
        "net/if_mib.h",
        "net/route.h",
        "netdb.h",
        "netinet/ip.h",
        "netinet/in.h",
        "netinet/sctp.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "netinet6/in6_var.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pthread_np.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/capsicum.h",
        "sys/auxv.h",
        "sys/cpuset.h",
        "sys/domainset.h",
        "sys/eui64.h",
        "sys/event.h",
        (freebsd_ge_13, "sys/eventfd.h"),
        "sys/extattr.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/jail.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/msg.h",
        "sys/procctl.h",
        "sys/procdesc.h",
        "sys/ptrace.h",
        "sys/queue.h",
        "sys/random.h",
        "sys/reboot.h",
        "sys/resource.h",
        "sys/rtprio.h",
        "sys/sem.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/socketvar.h",
        (freebsd_ge_15, "sys/ktls.h"),
        "netinet/in_pcb.h", // must be after sys/socketvar.h, sys/ktls.h
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/sysctl.h",
        "sys/thr.h",
        "sys/time.h",
        (freebsd_ge_14 || freebsd_ge_15, "sys/timerfd.h"),
        (
            freebsd_ge_13 || freebsd_ge_14 || freebsd_ge_15,
            "dev/evdev/input.h"
        ),
        "sys/times.h",
        "sys/timex.h",
        "sys/types.h",
        "sys/proc.h",
        "kvm.h", // must be after "sys/types.h"
        "sys/ucontext.h",
        "sys/uio.h",
        "sys/ktrace.h",
        "sys/umtx.h",
        "sys/un.h",
        "sys/user.h",
        "sys/utsname.h",
        "sys/uuid.h",
        "sys/vmmeter.h",
        "sys/wait.h",
        "libprocstat.h",
        "devstat.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "ufs/ufs/quota.h",
        "unistd.h",
        "utime.h",
        "utmpx.h",
        "wchar.h",
    );

    cfg.rename_type(|ty| match ty {
        // FIXME(freebsd): https://github.com/rust-lang/libc/issues/1273
        "sighandler_t" => Some("sig_t".to_string()),
        _ => None,
    });

    cfg.rename_struct_ty(|ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE"
            | "fd_set"
            | "Dl_info"
            | "DIR"
            | "Elf32_Phdr"
            | "Elf64_Phdr"
            | "Elf32_Auxinfo"
            | "Elf64_Auxinfo"
            | "devstat_select_mode"
            | "devstat_support_flags"
            | "devstat_type_flags"
            | "devstat_match_flags"
            | "devstat_priority" => Some(ty.to_string()),

            t if t.ends_with("_t") => Some(t.to_string()),
            _ => None,
        }
    });

    cfg.rename_struct_field(|struct_, field_| {
        let struct_ = struct_.ident();
        let replacement = match field_.ident() {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            s if s.ends_with("_nsec") && struct_.starts_with("stat") => {
                s.replace("e_nsec", ".tv_nsec")
            }
            // Field is named `type` in C but that is a Rust keyword,
            // so these fields are translated to `type_` in the bindings.
            "type_" if struct_ == "rtprio" => "type".to_string(),
            "type_" if struct_ == "sockstat" => "type".to_string(),
            "type_" if struct_ == "devstat_match_table" => "type".to_string(),
            "type_" if struct_ == "input_event" => "type".to_string(),
            // Field is named `gennum` in Rust because `gen` is a keyword
            "gennum" if struct_ == "xktls_session_onedir" => "gen".to_string(),
            _ => return None,
        };
        Some(replacement)
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // These constants were introduced in FreeBSD 13:
            "F_ADD_SEALS" | "F_GET_SEALS" | "F_SEAL_SEAL" | "F_SEAL_SHRINK" | "F_SEAL_GROW"
            | "F_SEAL_WRITE" => freebsd < (13, 0),

            // These constants were introduced in FreeBSD 13:
            "EFD_CLOEXEC" | "EFD_NONBLOCK" | "EFD_SEMAPHORE" => freebsd < (13, 0),

            // These constants were introduced in FreeBSD 12:
            "AT_RESOLVE_BENEATH" | "O_RESOLVE_BENEATH" => freebsd < (12, 0),

            // These constants were introduced in FreeBSD 13:
            "O_DSYNC" | "O_PATH" | "O_EMPTY_PATH" | "AT_EMPTY_PATH" => freebsd < (13, 0),

            // These constants were introduced in FreeBSD 15.1:
            "AT_RENAME_NOREPLACE" | "RENAME_NOREPLACE" => freebsd < (15, 1),

            // These constants were introduced in FreeBSD 15.2:
            "AT_RENAME_EXCHANGE" | "RENAME_EXCHANGE" => freebsd < (15, 2),

            // These aliases were introduced in FreeBSD 13:
            // (note however that the constants themselves work on any version)
            "CLOCK_REALTIME_COARSE" | "CLOCK_MONOTONIC_COARSE" => freebsd < (13, 0),

            // FIXME(deprecated): This is deprecated - remove in a couple of releases.
            // This was removed in FreeBSD 14 (git 1b4701fe1e8) and never
            // should've been used anywhere anyway.
            "TDF_UNUSED23" => true,

            // Removed in FreeBSD 15
            "TDF_CANSWAP" | "TDF_SWAPINREQ" => true,

            // Unaccessible in FreeBSD 15
            "TDI_SWAPPED" | "P_SWAPPINGOUT" | "P_SWAPPINGIN" | "P_UNUSED3" => true,

            // Removed in FreeBSD 14 (git a6b55ee6be1)
            "IFF_KNOWSEPOCH" => true,

            // Removed in FreeBSD 14 (git 7ff9ae90f0b)
            "IFF_NOGROUP" => true,

            // FIXME(deprecated): These are deprecated - remove in a couple of releases.
            // These symbols are not stable across OS-versions.  They were
            // changed for FreeBSD 14 in git revisions b62848b0c3f and
            // 2cf7870864e.
            "PRI_MAX_ITHD" | "PRI_MIN_REALTIME" | "PRI_MAX_REALTIME" | "PRI_MIN_KERN"
            | "PRI_MAX_KERN" | "PSWP" | "PVM" | "PINOD" | "PRIBIO" | "PVFS" | "PZERO" | "PSOCK"
            | "PWAIT" | "PLOCK" | "PPAUSE" | "PRI_MIN_TIMESHARE" | "PUSER" | "PI_AV" | "PI_NET"
            | "PI_DISK" | "PI_TTY" | "PI_DULL" | "PI_SOFT" => true,

            // This constant changed in FreeBSD 15 (git 3458bbd397783).  It was never intended to
            // be stable, and probably shouldn't be bound by libc at all.
            "RLIM_NLIMITS" => true,

            // This constant was never intended to be stable, probably shouldn't have been bound by
            // libc at all, and was changed for FreeBSD 15.2 (git 2bacbbecb16 and 547751e4efcef)
            "NOTE_PCTRLMASK" => true,

            // This symbol changed in FreeBSD 14 (git 051e7d78b03), but the new
            // version should be safe to use on older releases.
            "IFCAP_CANTCHANGE" => true,

            // These were removed in FreeBSD 14 (git c6d31b8306e)
            "TDF_ASTPENDING" | "TDF_NEEDSUSPCHK" | "TDF_NEEDRESCHED" | "TDF_NEEDSIGCHK"
            | "TDF_ALRMPEND" | "TDF_PROFPEND" | "TDF_MACPEND" => true,

            // This constant was removed in FreeBSD 13 (svn r363622), and never
            // had any legitimate use outside of the base system anyway.
            "CTL_P1003_1B_MAXID" => true,

            // This was changed to 96(0x60) in FreeBSD 13:
            // https://github.com/freebsd/freebsd/
            // commit/06b00ceaa914a3907e4e27bad924f44612bae1d7
            "MINCORE_SUPER" => freebsd < (13, 0),

            // Added in FreeBSD 13.0 (r356667)
            "GRND_INSECURE" => freebsd < (13, 0),

            // Added in FreeBSD 13.0 (r349609)
            "PROC_PROTMAX_CTL"
            | "PROC_PROTMAX_STATUS"
            | "PROC_PROTMAX_FORCE_ENABLE"
            | "PROC_PROTMAX_FORCE_DISABLE"
            | "PROC_PROTMAX_NOFORCE"
            | "PROC_PROTMAX_ACTIVE"
            | "PROC_NO_NEW_PRIVS_CTL"
            | "PROC_NO_NEW_PRIVS_STATUS"
            | "PROC_NO_NEW_PRIVS_ENABLE"
            | "PROC_NO_NEW_PRIVS_DISABLE"
            | "PROC_WXMAP_CTL"
            | "PROC_WXMAP_STATUS"
            | "PROC_WX_MAPPINGS_PERMIT"
            | "PROC_WX_MAPPINGS_DISALLOW_EXEC"
            | "PROC_WXORX_ENFORCE" => freebsd < (13, 0),

            // Added in FreeBSD 13.0 (r367776 and r367287)
            "SCM_CREDS2" | "LOCAL_CREDS_PERSISTENT" => freebsd < (13, 0),

            // Added in FreeBSD 14
            "SPACECTL_DEALLOC" => freebsd < (14, 0),

            // Added in FreeBSD 13.
            "KERN_PROC_SIGFASTBLK"
            | "USER_LOCALBASE"
            | "TDP_SIGFASTBLOCK"
            | "TDP_UIOHELD"
            | "TDP_SIGFASTPENDING"
            | "TDP2_COMPAT32RB"
            | "P2_PROTMAX_ENABLE"
            | "P2_PROTMAX_DISABLE"
            | "CTLFLAG_NEEDGIANT"
            | "CTL_SYSCTL_NEXTNOSKIP" => freebsd < (13, 0),
            // Added in freebsd 14.
            "IFCAP_MEXTPG" => freebsd < (14, 0),
            // Added in freebsd 13.
            "IFCAP_TXTLS4" | "IFCAP_TXTLS6" | "IFCAP_VXLAN_HWCSUM" | "IFCAP_VXLAN_HWTSO"
            | "IFCAP_TXTLS_RTLMT" | "IFCAP_TXTLS" => freebsd < (13, 0),

            // Added in FreeBSD 13.
            "PS_FST_TYPE_EVENTFD" => freebsd < (13, 0),

            // Added in FreeBSD 14.
            "MNT_RECURSE" | "MNT_DEFERRED" => freebsd < (14, 0),

            // Added in FreeBSD 13.
            "MNT_EXTLS" | "MNT_EXTLSCERT" | "MNT_EXTLSCERTUSER" | "MNT_NOCOVER"
            | "MNT_EMPTYDIR" => freebsd < (13, 0),

            // Added in FreeBSD 14.
            "PT_COREDUMP" | "PC_ALL" | "PC_COMPRESS" | "PT_GETREGSET" | "PT_SETREGSET"
            | "PT_SC_REMOTE" => freebsd < (14, 0),

            // Added in FreeBSD 14.
            "F_KINFO" => true, // FIXME(freebsd): depends how frequent freebsd 14 is updated on CI, this addition went this week only.
            "SHM_RENAME_NOREPLACE"
            | "SHM_RENAME_EXCHANGE"
            | "SHM_LARGEPAGE_ALLOC_DEFAULT"
            | "SHM_LARGEPAGE_ALLOC_NOWAIT"
            | "SHM_LARGEPAGE_ALLOC_HARD"
            | "MFD_CLOEXEC"
            | "MFD_ALLOW_SEALING"
            | "MFD_HUGETLB"
            | "MFD_HUGE_MASK"
            | "MFD_HUGE_64KB"
            | "MFD_HUGE_512KB"
            | "MFD_HUGE_1MB"
            | "MFD_HUGE_2MB"
            | "MFD_HUGE_8MB"
            | "MFD_HUGE_16MB"
            | "MFD_HUGE_32MB"
            | "MFD_HUGE_256MB"
            | "MFD_HUGE_512MB"
            | "MFD_HUGE_1GB"
            | "MFD_HUGE_2GB"
            | "MFD_HUGE_16GB" => freebsd < (13, 0),

            // Flags introduced in FreeBSD 14.
            "TCP_MAXUNACKTIME"
            | "TCP_IDLE_REDUCE"
            | "TCP_REMOTE_UDP_ENCAPS_PORT"
            | "TCP_DELACK"
            | "TCP_FIN_IS_RST"
            | "TCP_LOG_LIMIT"
            | "TCP_SHARED_CWND_ALLOWED"
            | "TCP_PROC_ACCOUNTING"
            | "TCP_USE_CMP_ACKS"
            | "TCP_PERF_INFO" => freebsd < (14, 0),

            // Introduced in FreeBSD 14 then removed ?
            "TCP_LRD" => freebsd.0 != 14,

            // Added in FreeBSD 14
            "LIO_READV" | "LIO_WRITEV" | "LIO_VECTORED" => freebsd < (14, 0),

            // Added in FreeBSD 13
            "FIOSSHMLPGCNF" => freebsd < (13, 0),

            // Added in FreeBSD 14
            "IFCAP_NV" => freebsd < (14, 0),

            // FIXME(freebsd): Removed in https://reviews.freebsd.org/D38574 and https://reviews.freebsd.org/D38822
            // We maybe should deprecate them once a stable release ships them.
            "IP_BINDMULTI" | "IP_RSS_LISTEN_BUCKET" => true,

            // FIXME(freebsd): Removed in https://reviews.freebsd.org/D39127.
            "KERN_VNODE" => true,

            // Added in FreeBSD 14
            "EV_KEEPUDATA" => freebsd < (14, 0),

            // Added in FreeBSD 13.2
            "AT_USRSTACKBASE" | "AT_USRSTACKLIM" => freebsd < (13, 0),

            // Added in FreeBSD 14
            "TFD_CLOEXEC" | "TFD_NONBLOCK" | "TFD_TIMER_ABSTIME" | "TFD_TIMER_CANCEL_ON_SET" => {
                freebsd < (14, 0)
            }

            // Added in FreeBSD 14.1
            "KCMP_FILE" | "KCMP_FILEOBJ" | "KCMP_FILES" | "KCMP_SIGHAND" | "KCMP_VM" => {
                freebsd < (14, 0)
            }

            // FIXME(freebsd): Removed in FreeBSD 15:
            "LOCAL_CONNWAIT" => true,

            // FIXME(freebsd): The values has been changed in FreeBSD 15:
            "CLOCK_BOOTTIME" => freebsd < (13, 0) || freebsd >= (15, 0),

            // Added in FreeBSD 14.0
            "TCP_FUNCTION_ALIAS" => freebsd < (14, 0),

            // FIXME(freebsd): Removed in FreeBSD 15, deprecated in libc
            "TCP_PCAP_OUT" | "TCP_PCAP_IN" => true,

            // Added in FreeBSD 14.2
            "SO_SPLICE" => freebsd < (14, 2),

            // Added in FreeBSD 15
            "AT_HWCAP3" | "AT_HWCAP4" => freebsd < (15, 0),

            // Added in FreeBSD 15
            "DTYPE_INOTIFY" | "DTYPE_JAILDESC" => freebsd < (15, 0),

            // Added in FreeBSD 15
            "PROC_LOGSIGEXIT_CTL"
            | "PROC_LOGSIGEXIT_STATUS"
            | "PROC_LOGSIGEXIT_CTL_NOFORCE"
            | "PROC_LOGSIGEXIT_CTL_FORCE_ENABLE"
            | "PROC_LOGSIGEXIT_CTL_FORCE_DISABLE" => freebsd < (15, 0),

            // Removed in FreeBSD 15.1
            "SF_SYNC" => freebsd >= (15, 1),

            // Removed in FreeBSD 16
            "IFF_RENAMING" | "IPPROTO_OLD_DIVERT" | "IPPROTO_DIVERT" => freebsd >= (16, 0),

            _ => false,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // the struct "__kvm" is quite tricky to bind so since we only use a pointer to it
            // for now, it doesn't matter too much...
            "kvm_t" => true,
            // `eventfd(2)` and things come with it are added in FreeBSD 13
            "eventfd_t" => freebsd < (13, 0),

            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // `procstat` is a private struct
            "procstat" => true,

            // `spacectl_range` was introduced in FreeBSD 14
            "spacectl_range" => freebsd < (14, 0),

            // `ptrace_coredump` introduced in FreeBSD 14.
            "ptrace_coredump" => freebsd < (14, 0),
            // `ptrace_sc_remote` introduced in FreeBSD 14.
            "ptrace_sc_remote" => freebsd < (14, 0),

            // `sockcred2` is not available in FreeBSD 12.
            "sockcred2" => freebsd < (13, 0),
            // `shm_largepage_conf` was introduced in FreeBSD 13.
            "shm_largepage_conf" => freebsd < (13, 0),

            // Those are private types
            "memory_type" => true,
            "memory_type_list" => true,
            "pidfh" => true,
            "sctp_gen_error_cause"
            | "sctp_error_missing_param"
            | "sctp_remote_error"
            | "sctp_assoc_change"
            | "sctp_send_failed_event"
            | "sctp_stream_reset_event" => true,

            // FIXME(freebsd): Changed in FreeBSD 15
            "tcp_info" | "sockstat" => freebsd >= (15, 0),

            // `splice` introduced in FreeBSD 14.2
            "splice" => freebsd < (14, 2),

            // Those are introduced in FreeBSD 15.
            "xktls_session_onedir" | "xktls_session" => freebsd < (15, 0),

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" => true,

            // The definition changed in FreeBSD 16.  These structs no longer exist, but their
            // parent (in_conninfo) still does, and is binary-compatible.
            "in_endpoints" | "in_addr_4in6" => freebsd >= (16, 0),

            // FreeBSD 16 relaxed the alignment of this struct, and renamed some fields
            "ifi2creq" => freebsd >= (16, 0),
            // FreeBSD 16 changed the size of this struct, but its size doesn't matter.  Only its
            // alignment does.
            "max_align_t" => freebsd >= (16, 0),

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // This is introduced in FreeBSD 14.1
            "execvpe" => true,

            // The `uname` function in the `utsname.h` FreeBSD header is a C
            // inline function (has no symbol) that calls the `__xuname` symbol.
            // Therefore the function pointer comparison does not make sense for it.
            "uname" => true,

            // FIXME(ctest): Our API is unsound. The Rust API allows aliasing
            // pointers, but the C API requires pointers not to alias.
            // We should probably be at least using `&`/`&mut` here, see:
            // https://github.com/gnzlbg/ctest/issues/68
            "lio_listio" => true,

            // Those are introduced in FreeBSD 12.
            "clock_nanosleep" | "getrandom" | "elf_aux_info" | "setproctitle_fast"
            | "timingsafe_bcmp" | "timingsafe_memcmp" => freebsd < (12, 0),

            // Those are introduced in FreeBSD 13.
            "memfd_create"
            | "shm_create_largepage"
            | "shm_rename"
            | "getentropy"
            | "eventfd"
            | "SOCKCRED2SIZE"
            | "getlocalbase"
            | "aio_readv"
            | "aio_writev"
            | "copy_file_range"
            | "eventfd_read"
            | "eventfd_write" => freebsd < (13, 0),

            // Those are introduced in FreeBSD 14.
            "sched_getaffinity" | "sched_setaffinity" | "sched_getcpu" | "fspacectl" => {
                freebsd < (14, 0)
            }

            // Those are introduced in FreeBSD 14.
            "timerfd_create" | "timerfd_gettime" | "timerfd_settime" => freebsd < (14, 0),

            // Those are introduced in FreeBSD 14.1.
            "kcmp" => freebsd < (14, 1),

            // Those are introduced in FreeBSD 15.1.
            "renameat2" => freebsd < (15, 1),

            _ => false,
        }
    });

    // aio_buf is a volatile void* but since we cannot express that in
    // Rust types, we have to explicitly tell the checker about it here:
    cfg.volatile_struct_field(|s, f| s.ident() == "aiocb" && f.ident() == "aio_buf");

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // FIXME(freebsd): `sa_sigaction` has type `sighandler_t` but that type is
            // incorrect, see: https://github.com/rust-lang/libc/issues/1359
            ("sigaction", "sa_sigaction") => true,

            // conflicting with `p_type` macro from <resolve.h>.
            ("Elf32_Phdr", "p_type") => true,
            ("Elf64_Phdr", "p_type") => true,

            // not available until FreeBSD 12, and is an anonymous union there.
            ("xucred", "cr_pid__c_anonymous_union") => true,

            // Anonymous union
            ("sigevent", "_sigev_un") => true,

            // m_owner field is a volatile __lwpid_t
            ("umutex", "m_owner") => true,
            // c_has_waiters field is a volatile int32_t
            ("ucond", "c_has_waiters") => true,

            // a_un field is a union
            ("Elf32_Auxinfo", "a_un") => true,
            ("Elf64_Auxinfo", "a_un") => true,

            // union fields
            ("if_data", "__ifi_epoch") => true,
            ("if_data", "__ifi_lastchange") => true,
            ("ifreq", "ifr_ifru") => true,
            ("in6_ifreq", "ifr_ifru") => true,
            ("ifconf", "ifc_ifcu") => true,

            // anonymous struct
            ("devstat", "dev_links") => true,

            // FIXME(freebsd): structs too complicated to bind for now...
            ("kinfo_proc", "ki_paddr") => true,
            ("kinfo_proc", "ki_addr") => true,
            ("kinfo_proc", "ki_tracep") => true,
            ("kinfo_proc", "ki_textvp") => true,
            ("kinfo_proc", "ki_fd") => true,
            ("kinfo_proc", "ki_vmspace") => true,
            ("kinfo_proc", "ki_pcb") => true,
            ("kinfo_proc", "ki_tdaddr") => true,
            ("kinfo_proc", "ki_pd") => true,

            // Anonymous type.
            ("filestat", "next") => true,

            // `__sem_base` is a private struct field
            ("semid_ds", "__sem_base") => true,

            // `snap_time` is a `long double`, but it's a nightmare to bind correctly in rust
            // for the moment, so it's a best effort thing...
            ("statinfo", "snap_time") => true,
            ("sctp_sndrcvinfo", "__reserve_pad") => true,
            ("sctp_extrcvinfo", "__reserve_pad") => true,
            // `tcp_snd_wscale` and `tcp_rcv_wscale` are bitfields
            ("tcp_info", "tcp_snd_wscale") => true,
            ("tcp_info", "tcp_rcv_wscale") => true,
            // mc_spare can change in size between OS releases.  It's a spare field, after all.
            ("__mcontext", "mc_spare") => true,

            // The definition changed in FreeBSD 16 but in a binary-compatible way
            ("in_conninfo", "inc_ie") => freebsd >= (16, 0),

            // Field was widened in FreeBSD 14.0 (git 2ecbbcc7cab)
            ("gpregs", "gp_spsr") => freebsd < (14, 0),

            _ => false,
        }
    });

    cfg.skip_union(move |union_| {
        match union_.ident() {
            // Removed in FreeBSD 16
            "in_dependaddr" => freebsd >= (16, 0),

            _ => false,
        }
    });

    if t.arm32() {
        cfg.skip_roundtrip(move |s| match s {
            // Can't return an array from a C function.
            "__gregset_t" => true,
            _ => false,
        });
    }

    cfg.alias_is_c_enum(|ty| ty == "dot3Vendors");

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_emscripten(t: &Target) {
    assert!(t.emscripten());
    let emscripten = VERSIONS.emscripten.unwrap();

    let mut cfg = ctest_cfg();
    cfg.define("_GNU_SOURCE", None); // FIXME(emscripten): ??

    headers!(
        cfg,
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "glob.h",
        "grp.h",
        "ifaddrs.h",
        "langinfo.h",
        "limits.h",
        "locale.h",
        "malloc.h",
        "mntent.h",
        "mqueue.h",
        "net/ethernet.h",
        "net/if.h",
        "net/if_arp.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "netpacket/packet.h",
        "poll.h",
        "pthread.h",
        "pty.h",
        "pwd.h",
        "resolv.h",
        "sched.h",
        "sched.h",
        "semaphore.h",
        "shadow.h",
        "signal.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        // `sys/epoll.h` was restored in Emscripten 6.0.2
        // https://github.com/emscripten-core/emscripten/pull/27206
        (emscripten >= (6, 0, 2), "sys/epoll.h"),
        "sys/file.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/msg.h",
        "sys/resource.h",
        "sys/sem.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/syscall.h",
        "sys/sysinfo.h",
        "sys/time.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/user.h",
        "sys/utsname.h",
        "sys/vfs.h",
        "sys/wait.h",
        "sys/xattr.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "utmpx.h",
        "wchar.h",
        "paths.h",
    );

    cfg.rename_struct_ty(move |ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE" | "fd_set" | "Dl_info" | "DIR" => Some(ty.to_string()),

            // LFS64 types have been removed in Emscripten 3.1.44
            // https://github.com/emscripten-core/emscripten/pull/19812
            "off64_t" => Some("off_t".to_string()),

            // typedefs don't need any keywords
            t if t.ends_with("_t") => Some(t.to_string()),
            _ => None,
        }
    });

    cfg.rename_struct_field(move |struct_, field| {
        match field.ident() {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct
            s if s.ends_with("_nsec") && struct_.ident().starts_with("stat") => {
                Some(s.replace("e_nsec", ".tv_nsec"))
            }
            _ => None,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // sighandler_t is crazy across platforms
            // FIXME(emscripten): is this necessary?
            "sighandler_t" => true,

            // LFS64 types have been removed in Emscripten 3.1.44
            // https://github.com/emscripten-core/emscripten/pull/19812
            t => t.ends_with("64") || t.ends_with("64_t"),
        }
    });

    cfg.skip_union(move |union_| {
        match union_.ident() {
            // FIXME(emscripten): Investigate why the test fails.
            // Skip for now to unblock CI.
            "sigval" => true,

            // `sys/epoll.h` was restored in Emscripten 6.0.2
            // https://github.com/emscripten-core/emscripten/pull/27206
            ty if ty.starts_with("epoll") => emscripten < (6, 0, 2),

            _ => false,
        }
    });

    cfg.skip_alias(|ty| {
        match ty.ident() {
            // LFS64 types have been removed in Emscripten 3.1.44
            // https://github.com/emscripten-core/emscripten/pull/19812
            ty => ty.ends_with("64") || ty.ends_with("64_t"),
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // FIXME(emscripten): Investigate why the test fails.
            // Skip for now to unblock CI.
            "pthread_condattr_t" => true,
            "pthread_mutexattr_t" => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "fpos64_t" | "timezone" => true,

            // `sys/epoll.h` was restored in Emscripten 6.0.2
            // https://github.com/emscripten-core/emscripten/pull/27206
            ty if ty.starts_with("epoll") => emscripten < (6, 0, 2),

            ty if ty.starts_with("signalfd") => true,
            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        match func.ident() {
            // Emscripten does not support fork/exec/wait or any kind of multi-process support
            // https://github.com/emscripten-core/emscripten/blob/3.1.68/tools/system_libs.py#L1100
            "execv" | "execve" | "execvp" | "execvpe" | "fexecve" | "wait4" => true,

            // Emscripten's `pthread_kill` used to only be linkable when building with `-pthread`
            "pthread_kill" if emscripten < (6, 0, 0) => true,

            // epoll support was added in Emscripten 6.0.8
            // https://github.com/emscripten-core/emscripten/pull/27207
            "epoll_create" | "epoll_create1" | "epoll_ctl" | "epoll_wait" | "epoll_pwait"
                if emscripten < (6, 0, 8) =>
            {
                true
            }

            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // FIXME(emscripten): emscripten uses different constants to constructs these
            n if n.contains("__SIZEOF_PTHREAD") => true,

            // `sys/epoll.h` was restored in Emscripten 6.0.2
            // https://github.com/emscripten-core/emscripten/pull/27206
            n if n.starts_with("EPOLL") => emscripten < (6, 0, 2),

            // No ptrace.h
            // https://github.com/emscripten-core/emscripten/pull/17704
            n if n.starts_with("PTRACE_") => true,

            // No quota.h
            // https://github.com/emscripten-core/emscripten/pull/17704
            n if n.starts_with("QIF_") => true,
            "USRQUOTA" | "GRPQUOTA" | "Q_GETFMT" | "Q_GETINFO" | "Q_SETINFO" | "Q_SYNC"
            | "Q_QUOTAON" | "Q_QUOTAOFF" | "Q_GETQUOTA" | "Q_SETQUOTA" => true,

            // `SYS_gettid` was removed in Emscripten v1.39.9
            // https://github.com/emscripten-core/emscripten/pull/10439
            "SYS_gettid" => true,

            // No personality.h
            // https://github.com/emscripten-core/emscripten/pull/17704
            "ADDR_NO_RANDOMIZE" | "MMAP_PAGE_ZERO" | "ADDR_COMPAT_LAYOUT" | "READ_IMPLIES_EXEC"
            | "ADDR_LIMIT_32BIT" | "SHORT_INODE" | "WHOLE_SECONDS" | "STICKY_TIMEOUTS"
            | "ADDR_LIMIT_3GB" => true,

            // `SIG_IGN` has been changed to -2 since 1 is a valid function address
            // https://github.com/emscripten-core/emscripten/pull/14883
            "SIG_IGN" => true,

            // Constants present in other linuxes but not emscripten
            "SI_DETHREAD" | "TRAP_PERF" => true,

            // LFS64 types have been removed in Emscripten 3.1.44
            // https://github.com/emscripten-core/emscripten/pull/19812
            n if n.starts_with("RLIM64") => true,

            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // This is a weird union, don't check the type.
            ("ifaddrs", "ifa_ifu") => true,
            // sighandler_t type is super weird
            ("sigaction", "sa_sigaction") => true,
            _ => false,
        }
    });

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // _sigev_un is an anonymous union
            ("sigevent", "_sigev_un") => true,
            // this is actually a union on linux, so we can't represent it well and
            // just insert some padding.
            ("siginfo_t", "_pad") => true,
            // musl names this __dummy1 but it's still there
            ("glob_t", "gl_flags") => true,
            // FIXME(emscripten): After musl 1.1.24, it have only one field `sched_priority`,
            // while other fields become reserved.
            (
                "sched_param",
                "sched_ss_low_priority"
                | "sched_ss_repl_period"
                | "sched_ss_init_budget"
                | "sched_ss_max_repl",
            ) => true,
            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_neutrino(t: &Target) {
    assert!(t.nto());

    let mut cfg = ctest_cfg();
    if t.nto_iosock() {
        let qnx_target_val = env::var("QNX_TARGET")
            .unwrap_or_else(|_| "QNX_TARGET_not_set_please_source_qnxsdp".into());

        cfg.include(qnx_target_val + "/usr/include/io-sock");
        headers!(
            cfg,
            "io-sock.h",
            "sys/types.h",
            "sys/socket.h",
            "sys/sysctl.h",
            "net/if.h",
            "net/if_arp.h",
        );
    }

    headers!(
        cfg,
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "sys/elf.h",
        "fcntl.h",
        "fnmatch.h",
        "glob.h",
        "grp.h",
        "iconv.h",
        "ifaddrs.h",
        "limits.h",
        "sys/link.h",
        "locale.h",
        "rcheck/malloc.h",
        "malloc.h",
        "mqueue.h",
        "net/if.h",
        "net/if_arp.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/ip_var.h",
        "sys/poll.h",
        "pthread.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sys/sched.h",
        "sched.h",
        "semaphore.h",
        "shadow.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/sysctl.h",
        "sys/file.h",
        "sys/inotify.h",
        "sys/ioctl.h",
        "sys/iomgr.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/mount.h",
        "sys/msg.h",
        "sys/resource.h",
        "sys/sem.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/swap.h",
        "sys/termio.h",
        "sys/time.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "sys/time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "wchar.h",
        "aio.h",
        "nl_types.h",
        "langinfo.h",
        "unix.h",
        "aio.h",
        "net/bpf.h",
        "net/if_dl.h",
        "sys/syspage.h",
        // TODO: The following header file doesn't appear as part of the default headers
        //       found in a standard installation of Neutrino 7.1 SDP.  The structures/
        //       functions dependent on it are currently commented out.
        //"sys/asyncmsg.h",
    );

    // add QNX version specific header files
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    match target_os.as_str() {
        "nto" => {
            headers!(cfg, "sys/malloc.h", "nbutil.h",);
        }
        "qnx" => {
            headers!(cfg, "sys/neutrino.h",);
        }
        _ => {
            panic!("unexpected QNX target_os value: {target_os}")
        }
    }

    // Create and include a header file containing
    // items which are not included in any official
    // header file.
    let internal_header = "internal.h";
    let out_dir = env::var("OUT_DIR").unwrap();
    cfg.header(internal_header);
    cfg.include(&out_dir);
    std::fs::write(
        out_dir.to_owned() + "/" + internal_header,
        "#ifndef __internal_h__
        #define __internal_h__
        void __my_thread_exit(const void **);
        #endif",
    )
    .unwrap();

    cfg.rename_struct_ty(move |ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "FILE" | "fd_set" | "Dl_info" | "DIR" | "Elf32_Phdr" | "Elf64_Phdr" | "Elf32_Shdr"
            | "Elf64_Shdr" | "Elf32_Sym" | "Elf64_Sym" | "Elf32_Ehdr" | "Elf64_Ehdr"
            | "Elf32_Chdr" | "Elf64_Chdr" | "aarch64_qreg_t" | "syspage_entry_info"
            | "syspage_array_info" => Some(ty.to_string()),

            t if t.ends_with("_t") => Some(t.to_string()),
            _ => None,
        }
    });

    cfg.rename_type(|ty| match ty {
        "Ioctl" => Some("int".to_string()),
        _ => None,
    });

    cfg.rename_struct_field(move |_struct_, field| match field.ident() {
        "type_" => Some("type".to_string()),
        _ => None,
    });

    cfg.volatile_struct_field(|s, f| match (s.ident(), f.ident()) {
        ("aiocb", "aio_buf") => true,
        ("qtime_entry", "nsec_tod_adjust") => true,
        ("qtime_entry", "nsec") => true,
        ("qtime_entry", "nsec_stable") => true,
        ("intrspin", "value") => true,
        _ => false,
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // FIXME(sighandler): `sighandler_t` type is incorrect, see:
            // https://github.com/rust-lang/libc/issues/1359
            "sighandler_t" => true,

            // Does not exist in Neutrino
            "locale_t" => true,

            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            "Elf64_Phdr" | "Elf32_Phdr" => true,

            // union
            "_channel_connect_attr" => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" => true,

            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // These signal "functions" are actually integer values that are casted to a fn ptr
            // This causes the compiler to err because of "illegal cast of int to ptr".
            "SIG_DFL" => true,
            "SIG_IGN" => true,
            "SIG_ERR" => true,

            // On QNX7.x these constants are defined in `pcap/bpf.h` but we pass `net/bpf.h` to
            // `ctest`. Both header files cannot be included at the same time because of
            // `ifdef` include guards. As `ctest` only produces one test program we cannot
            // test `pcap/bpf.h` separately
            "BPF_MOD" | "BPF_XOR" => target_os == "nto",
            // The value of this constant can changed from one QNX patchset to the next one so we
            // skip it. The corresponding Rust binding is also marked as `#[deprecated]`
            "RLIM_NLIMITS" => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // wrong signature
            "signal" => true,

            // wrong signature of callback ptr
            "__cxa_atexit" => true,

            // FIXME(ctest): Our API is unsound. The Rust API allows aliasing
            // pointers, but the C API requires pointers not to alias.
            // We should probably be at least using `&`/`&mut` here, see:
            // https://github.com/gnzlbg/ctest/issues/68
            "lio_listio" => true,

            // 2 fields are actually unions which we're simply representing
            // as structures.
            "ChannelConnectAttr" => true,

            // fields contains unions
            "SignalKillSigval" => true,
            "SignalKillSigval_r" => true,

            // Not defined in any headers.  Defined to work around a
            // stack unwinding bug.
            "__my_thread_exit" => true,

            // Wrong const-ness
            "dl_iterate_phdr" => true,

            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        // Anonymous structures
        struct_.ident() == "_idle_hook" && field.ident() == "time"
    });

    cfg.skip_struct_field(|struct_, field| {
        matches!(
            (struct_.ident(), field.ident()),
            ("__sched_param", "reserved")
            | ("sched_param", "reserved")
            | ("sigevent", "__padding1") // ensure alignment
            | ("sigaction", "sa_sigaction") // sighandler_t type is super weird
            | ("syspage_entry", "__reserved") // does not exist
            | ("ifreq", "ifr_ifru") // ifr_ifru is an anonymous union
        )
    });

    cfg.skip_static(move |static_| static_.ident() == "__dso_handle");

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn which_vxworks() -> Option<(u32, u32)> {
    let version = env::var("WIND_RELEASE_ID").ok()?; // When in VxWorks setup, WIND_RELEASE_ID is
                                                     // always set as the version of the release.

    let mut pieces = version.trim().split(['.']);

    let major: u32 = pieces.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let minor: u32 = pieces.next().and_then(|x| x.parse().ok()).unwrap_or(0);

    Some((major, minor))
}

fn test_vxworks(t: &Target) {
    assert!(t.vxworks());

    let mut cfg = ctest_cfg();

    let vxworks_ver = which_vxworks();

    if vxworks_ver < Some((25, 9)) {
        cfg.cfg("vxworks_lt_25_09", None);
    }

    headers!(
        cfg,
        "vxWorks.h",
        "semLibCommon.h",
        "yvals.h",
        "nfs/nfsCommon.h",
        "rtpLibCommon.h",
        "randomNumGen.h",
        "taskLib.h",
        "sysLib.h",
        "ioLib.h",
        "inetLib.h",
        "socket.h",
        "errnoLib.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "elf.h",
        "fcntl.h",
        "grp.h",
        "ifaddrs.h",
        "langinfo.h",
        "limits.h",
        "link.h",
        "locale.h",
        "netdb.h",
        "pthread.h",
        "pwd.h",
        "sched.h",
        "semaphore.h",
        "signal.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/select.h",
        "sys/stat.h",
        "sys/poll.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/socket.h",
        "sys/time.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "sys/ttycom.h",
        "sys/utsname.h",
        "sys/resource.h",
        "sys/mman.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/in.h",
        "netinet6/in6.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "wchar.h",
        "errno.h",
        "pathLib.h",
        "mqueue.h",
        "fnmatch.h",
        "sioLibCommon.h",
        "net/if.h",
    );
    // FIXME(vxworks)
    cfg.skip_const(move |constant| match constant.ident() {
        // sighandler_t weirdness
        "SIG_DFL" | "SIG_ERR" | "SIG_IGN"
        // These are not defined in VxWorks
        | "RTLD_DEFAULT" | "PRIO_PROCESS"
        // Sticky bits not supported
        | "S_ISVTX"
        // The following are obsolete for VxWorks
        | "SIGIO" | "SIGWINCH" | "SIGLOST" => true,
        _ => false,
    });
    // FIXME(vxworks)
    cfg.skip_alias(move |ty| match ty.ident() {
        "stat64" | "sighandler_t" | "off64_t" => true,
        _ => false,
    });

    cfg.skip_struct_field_type(
        move |struct_, field| match (struct_.ident(), field.ident()) {
            ("siginfo_t", "si_value")
            | ("stat", "st_size")
            // sighandler_t type is super weird
            | ("sigaction", "sa_sigaction")
            // sa_u_t type is not defined in vxworks
            | ("sigaction", "sa_u") => true,
            _ => false,
        },
    );

    cfg.skip_roundtrip(|_| false);

    cfg.rename_struct_ty(move |ty| match ty {
        "DIR" | "FILE" | "Dl_info" | "RTP_DESC" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    // FIXME(vxworks)
    cfg.skip_fn(move |func| match func.ident() {
        // sighandler_t
        "signal"
        // This is used a realpath and not _realpath
        | "_realpath"
        // not used in static linking by default
        | "dlerror" => true,
        _ => false,
    });

    // Not defined in vxworks. Just a crate specific union type.
    cfg.skip_union(move |u| u.ident() == "sa_u_t");

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn config_gnu_bits(t: &Target, cfg: &mut ctest::TestGenerator) {
    if t.gnu() && t.linux() && !t.x32() && !t.riscv32() && t.pointer_width == P32 {
        let defaultbits = "32";
        let mut tb_env = env::var("CARGO_CFG_LIBC_UNSTABLE_GNU_TIME_BITS");
        let time64 = env_flag("CARGO_CFG_LIBC_UNSTABLE_TIME64");

        // FIXME: remove these fallbacks in a few releases
        if let Ok(old_tb_env) = env::var("RUST_LIBC_UNSTABLE_GNU_TIME_BITS") {
            println!(
                "cargo:warning=RUST_LIBC_UNSTABLE_GNU_TIME_BITS will be removed; \
                set `--cfg=libc_unstable_gnu_time_bits=\"...\"` via RUSTFLAGS instead"
            );
            tb_env = tb_env.or(Ok(old_tb_env));
        }

        if env::var("RUST_LIBC_UNSTABLE_GNU_FILE_OFFSET_BITS").is_ok()
            || env::var("CARGO_CFG_LIBC_UNSTABLE_GNU_FILE_OFFSET_BITS").is_ok()
        {
            println!(
                "cargo:warning=glibc file offset can no longer be set independently of \
                `gnu_time_bits`"
            );
        }

        let timebits = match tb_env.as_deref() {
            Err(_) => defaultbits,
            Ok(tb) if tb == "64" => tb,
            Ok(tb) if tb == "32" => tb,
            Ok(_) => {
                panic!("Invalid value for libc_unstable_gnu_time_bits. Must be 32, 64, or unset.")
            }
        };

        if timebits == "64" || time64 {
            cfg.define("_TIME_BITS", Some("64"));
            cfg.define("_FILE_OFFSET_BITS", Some("64"));
            cfg.cfg("linux_time_bits64", None);
            cfg.cfg("gnu_time_bits64", None);
            cfg.cfg("gnu_file_offset_bits64", None);
        }
    }
}

// This also covers the L4Re targets since they have a similar API surface
fn test_linux(t: &Target) {
    assert!(t.linux() || t.l4re());

    // target_os
    let linux = t.linux();
    let l4re = t.l4re();

    // target_env
    let gnu = t.gnu();
    let musl = t.musl();
    let uclibc = t.uclibc();

    match (l4re, gnu, musl, uclibc) {
        (false, true, false, false) => (),
        (false, false, true, false) => (),
        (false, false, false, true) => (),
        (true, false, false, true) => (),
        (_, _, _, _) => panic!(
            "{} target lib is gnu: {gnu}, musl: {musl}, uclibc: {uclibc}",
            if linux { "linux" } else { "l4re" }
        ),
    }

    let arm32 = t.arm32();
    let aarch64 = t.aarch64();
    let ppc = t.ppc();
    let ppc64 = t.ppc64();
    let ppc64le = t.ppc64le();
    let ppc32 = t.ppc32();
    let s390x = t.s390x();
    let sparc = t.sparc();
    let sparc64 = t.sparc64();
    let x32 = t.x32();
    let x86_32 = t.x86_32();
    let x86_64 = t.x86_64();
    let gnueabihf = t.eabihf() && t.gnu();
    let x86_64_gnux32 = x86_64 && t.gnu() && x32;
    let riscv64 = t.riscv64();
    let hexagon = t.hexagon();
    let loongarch64 = t.loongarch64();
    let wasm32 = t.wasm32();
    let uclibc = t.uclibc();
    let mips = t.mips();
    let mips32 = t.mips32();
    let pauthtest = t.pauthtest();
    let p64 = t.p64();
    let p32 = t.p32();
    let versions = &*VERSIONS;
    let kernel = match versions.linux {
        Some(v) => v,
        None if l4re => (0, 0),
        None => panic!("failed to detect kernel version for Linux target {t:?}",),
    };
    let glibc = versions.glibc;

    let time64 = env_flag("CARGO_CFG_LIBC_UNSTABLE_TIME64");

    let mut musl_v1_2 = env_flag("CARGO_CFG_LIBC_UNSTABLE_MUSL_V1_2");
    if musl_v1_2 {
        assert!(musl);
    }

    // Some platforms only exist with recent musl. Keep in sync with libc's build.rs.
    if musl && (loongarch64 || hexagon || pauthtest/* || ohos */ || time64) {
        musl_v1_2 = true;
    }

    let old_musl = musl && !musl_v1_2;

    let mut cfg = ctest_cfg();

    if musl && musl_v1_2 {
        cfg.cfg("musl_v1_2", None);
        cfg.cfg("linux_time_bits64", None);
        if p32 {
            cfg.cfg("musl32_time64", None);
        }
        if arm32 || ppc32 || x86_32 || mips32 {
            cfg.cfg("musl_redir_time64", None);
        }
    }

    let uclibc_time64_env = env_flag("CARGO_CFG_LIBC_UNSTABLE_UCLIBC_TIME64");
    let uclibc32_time64 = uclibc && p32 && (uclibc_time64_env || time64);

    if uclibc32_time64 {
        cfg.cfg("linux_time_bits64", None);
        cfg.cfg("uclibc32_time64", None);
    }

    if p64 {
        cfg.cfg("linux_time_bits64", None);
    }

    cfg.define("_GNU_SOURCE", None)
        // This macro re-defines fscanf,scanf,sscanf to link to the symbols that are
        // deprecated since glibc >= 2.29. This allows Rust binaries to link against
        // glibc versions older than 2.29.
        .define("__GLIBC_USE_DEPRECATED_SCANF", None);

    config_gnu_bits(t, &mut cfg);
    // The L4Re libc headers contain some L4Re helper functions which are not needed for the libc
    // interface and must not be added to the libc crate
    if l4re {
        cfg.flag("-Wno-unused-function");
    }

    headers!(
        cfg,
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "elf.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        (gnu, "gnu/libc-version.h"),
        "grp.h",
        "iconv.h",
        "ifaddrs.h",
        "langinfo.h",
        "libgen.h",
        "limits.h",
        "link.h",
        (!l4re, "linux/sysctl.h"),
        "locale.h",
        "malloc.h",
        "mntent.h",
        (!l4re, "mqueue.h"),
        "net/ethernet.h",
        "net/if.h",
        "net/if_arp.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        (gnu, "netiucv/iucv.h"),
        (l4re, "netpacket/packet.h"),
        "poll.h",
        "pthread.h",
        "pty.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "shadow.h",
        "signal.h",
        (!l4re, "spawn.h"),
        (!l4re, "stddef.h"),
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        (l4re, "sys/auxv.h"),
        (!l4re, "sys/epoll.h"),
        (!l4re, "sys/eventfd.h"),
        "sys/file.h",
        (!l4re, "sys/fsuid.h"),
        (!l4re, "sys/klog.h"),
        (!l4re, "sys/inotify.h"),
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/mount.h",
        (!l4re, "sys/msg.h"),
        (!l4re, "sys/personality.h"),
        "sys/prctl.h",
        (!l4re, "sys/ptrace.h"),
        (!l4re, "sys/quota.h"),
        (!l4re, "sys/random.h"),
        (!l4re, "sys/reboot.h"),
        "sys/resource.h",
        "sys/sem.h",
        (!l4re, "sys/sendfile.h"),
        "sys/shm.h",
        (!l4re, "sys/signalfd.h"),
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        (!l4re, "sys/swap.h"),
        "sys/syscall.h",
        "sys/time.h",
        (!l4re, "sys/timerfd.h"),
        "sys/times.h",
        (!l4re, "sys/timex.h"),
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/user.h",
        "sys/utsname.h",
        "sys/vfs.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "utmpx.h",
        "wchar.h",
        "errno.h",
        // `sys/io.h` is only available on x86*, Alpha, IA64, and 32-bit
        // ARM: https://bugzilla.redhat.com/show_bug.cgi?id=1116162
        // Also unavailable on gnueabihf with glibc 2.30.
        // https://sourceware.org/git/?p=glibc.git;a=commitdiff;h=6b33f373c7b9199e00ba5fbafd94ac9bfb4337b1
        (
            (x86_64 || x86_32 || arm32) && !gnueabihf && !l4re,
            "sys/io.h"
        ),
        // `sys/reg.h` is only available on x86 and x86_64
        ((x86_64 || x86_32) && !l4re, "sys/reg.h"),
        // sysctl system call is deprecated and not available on musl
        // It is also unsupported in x32, deprecated since glibc 2.30:
        (!(x32 || musl || gnu || l4re), "sys/sysctl.h"),
        // <execinfo.h> is not supported by musl:
        // https://www.openwall.com/lists/musl/2015/04/09/3
        // <execinfo.h> is not present on uclibc.
        (!(musl || uclibc), "execinfo.h"),
        "paths.h",
    );

    // Include linux headers at the end:
    headers!(
        cfg,
        ((loongarch64 || riscv64) && !l4re, "asm/hwcap.h"),
        (!l4re, "asm/mman.h"),
    );

    if !wasm32 && !l4re {
        headers!(
            cfg,
            (gnu, "linux/aio_abi.h"),
            "linux/can.h",
            "linux/can/bcm.h",
            "linux/can/error.h",
            "linux/can/j1939.h",
            "linux/can/netlink.h",
            "linux/can/raw.h",
            "linux/capability.h",
            "linux/cn_proc.h",
            "linux/connector.h",
            "linux/dccp.h",
            "linux/errqueue.h",
            "linux/falloc.h",
            "linux/filter.h",
            "linux/fs.h",
            "linux/fsverity.h",
            "linux/futex.h",
            "linux/genetlink.h",
            "linux/if.h",
            "linux/if_addr.h",
            "linux/if_alg.h",
            "linux/if_ether.h",
            "linux/if_packet.h",
            "linux/if_tun.h",
            "linux/if_xdp.h",
            "linux/input.h",
            "linux/ipv6.h",
            "linux/kexec.h",
            "linux/keyctl.h",
            "linux/magic.h",
            "linux/memfd.h",
            "linux/membarrier.h",
            "linux/mempolicy.h",
            "linux/mman.h",
            "linux/mmc/ioctl.h",
            "linux/module.h",
            "linux/mount.h",
            "linux/net_tstamp.h",
            "linux/netfilter/nfnetlink.h",
            "linux/netfilter/nfnetlink_log.h",
            "linux/netfilter/nfnetlink_queue.h",
            "linux/netfilter/nf_tables.h",
            "linux/netfilter_arp.h",
            "linux/netfilter_bridge.h",
            "linux/netfilter_ipv4.h",
            "linux/netfilter_ipv6.h",
            "linux/netfilter_ipv6/ip6_tables.h",
            "linux/netlink.h",
            "linux/nsfs.h",
            "linux/openat2.h",
            // FIXME(linux): some items require Linux >= 5.6:
            "linux/ptp_clock.h",
            "linux/ptrace.h",
            "linux/quota.h",
            "linux/random.h",
            "linux/reboot.h",
            "linux/rtnetlink.h",
            "linux/sched.h",
            "linux/sctp.h",
            "linux/seccomp.h",
            "linux/securebits.h",
            "linux/sock_diag.h",
            "linux/sockios.h",
            "linux/tls.h",
            "linux/uinput.h",
            "linux/vm_sockets.h",
            "linux/wait.h",
            "linux/wireless.h",
            "sys/fanotify.h",
            "sys/auxv.h",
            (gnu || musl, "linux/close_range.h"),
            (uclibc, "linux/fanotify.h"),
            (uclibc, "linux/auxvec.h"),
            (uclibc, "linux/close_range.h"),
            (uclibc, "linux/if_packet.h"),
            (uclibc, "linux/elf-em.h"),
            (uclibc, "sys/resource.h"),
        );
    }

    // note: aio.h must be included before sys/mount.h
    headers!(
        cfg,
        (!l4re, "sys/xattr.h"),
        "sys/sysinfo.h",
        // AIO is not supported by uclibc:
        (!uclibc, "aio.h"),
    );

    // Just pass all these through, no need for a "struct" prefix
    let typedef_structs = [
        "FILE",
        "fd_set",
        "Dl_info",
        "DIR",
        "Elf32_Phdr",
        "Elf64_Phdr",
        "Elf32_Shdr",
        "Elf64_Shdr",
        "Elf32_Sym",
        "Elf64_Sym",
        "Elf32_Ehdr",
        "Elf64_Ehdr",
        "Elf32_Chdr",
        "Elf64_Chdr",
    ];
    // typedefs don't need any keywords
    cfg.rename_struct_ty(move |ty| typedef_structs.contains(&ty).then_some(ty.to_string()))
        .rename_struct_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()))
        .rename_union_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()));

    cfg.rename_type(move |ty| {
        match ty {
            "Ioctl" if gnu || uclibc => Some("unsigned long".to_string()),
            "Ioctl" => Some("int".to_string()),
            // LFS64 types have been removed in musl 1.2.4+
            "off64_t" if musl => Some("off_t".to_string()),
            "__sword_type" if uclibc => Some("__SWORD_TYPE".to_string()),
            _ => None,
        }
    });

    cfg.rename_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // Our stat *_nsec fields normally don't actually exist but are part
            // of a timeval struct - this is fixed in musl_v1_2
            ("stat" | "statfs" | "statvfs" | "stat64" | "statfs64" | "statvfs64", f)
                if !musl_v1_2 && f.ends_with("_nsec") =>
            {
                Some(f.replace("e_nsec", ".tv_nsec"))
            }

            // The following structs have a field called `type` in C,
            // but `type` is a Rust keyword, so these fields are translated
            // to `type_` in Rust.
            ("input_event" | "input_mask" | "ff_effect", "type_") => Some("type".to_string()),

            // FIXME(1.0): field has a different name on loongarch
            ("ucontext_t", "uc_flags") if loongarch64 => Some("__uc_flags".to_string()),

            _ => None,
        }
    });

    cfg.skip_alias(move |alias| {
        let ty = alias.ident();
        // FIXME(musl): very recent additions to musl, not yet released.
        // also apparently some glibc versions
        if ty == "Elf32_Relr" || ty == "Elf64_Relr" {
            return true;
        }
        if sparc64 && (ty == "Elf32_Rela" || ty == "Elf64_Rela") {
            return true;
        }
        match ty {
            // FIXME(sighandler): `sighandler_t` type is incorrect, see:
            // https://github.com/rust-lang/libc/issues/1359
            "sighandler_t" => true,

            // These cannot be tested when "resolv.h" is included and are tested
            // in the `linux_elf.rs` file.
            "Elf64_Phdr" | "Elf32_Phdr" => true,

            // This type is private on Linux. It is implemented as a C `enum`
            // (`c_uint`) and this clashes with the type of the `rlimit` APIs
            // which expect a `c_int` even though both are ABI compatible.
            "__rlimit_resource_t" => true,
            // on Linux, this is a volatile int
            "pthread_spinlock_t" => true,

            // For internal use only, to define architecture specific ioctl constants with a libc
            // specific type.
            "Ioctl" => true,

            // This type was renamed to more closely match upstream's
            // `__SWORD_TYPE`; It now goes by `__sword_type`.
            "fsword_t" if uclibc => true,

            t => {
                if musl {
                    // LFS64 types have been removed in musl 1.2.4+
                    t.ends_with("64") || t.ends_with("64_t")
                } else {
                    false
                }
            }
        }
    });

    cfg.skip_struct(move |struct_| {
        let ty = struct_.ident();

        // LFS64 types have been removed in musl 1.2.4+
        if musl && (ty.ends_with("64") || ty.ends_with("64_t")) {
            return true;
        }

        // FIXME(linux): sparc64 CI has old headers
        if sparc64 && (ty == "uinput_ff_erase" || ty == "uinput_abs_setup") {
            return true;
        }

        // FIXME(rust-lang/rust#43894): pass by value for structs that are not an even 32/64 bits
        // on big-endian systems corrupts the value for unknown reasons.
        if (sparc64 || ppc || s390x)
            && (ty == "sockaddr_pkt"
                || ty == "tpacket_auxdata"
                || ty == "tpacket_hdr_variant1"
                || ty == "tpacket_req3"
                || ty == "tpacket_stats_v3"
                || ty == "tpacket_req_u")
        {
            return true;
        }

        // FIXME(musl): musl doesn't compile with `struct fanout_args` for unknown reasons.
        if musl && ty == "fanout_args" {
            return true;
        }
        if sparc64 && ty == "fanotify_event_info_error" {
            return true;
        }

        match ty {
            // These cannot be tested when "resolv.h" is included and are tested
            // in the `linux_elf.rs` file.
            "Elf64_Phdr" | "Elf32_Phdr" => true,

            // On Linux, the type of `ut_tv` field of `struct utmpx`
            // can be an anonymous struct, so an extra struct,
            // which is absent in glibc, has to be defined.
            "__timeval" => true,

            // This type is tested in the `linux_termios.rs` file since there
            // are header conflicts when including them with all the other
            // structs.
            "termios2" => true,

            // On Linux, the type of `ut_exit` field of struct `utmpx`
            // can be an anonymous struct, so an extra struct,
            // which is absent in musl, has to be defined.
            "__exit_status" if musl => true,

            // FIXME(ppc): tests fail due to a field type mismatch (`long long unsigned` vs
            // `long unsigned`).
            "clone_args" if ppc64 && gnu => true,

            // Linux >= 6.13 (pidfd_info.exit_code: Linux >= 6.15)
            // Might differ between kernel versions
            "pidfd_info" => true,

            "sctp_initmsg" | "sctp_sndrcvinfo" | "sctp_sndinfo" | "sctp_rcvinfo"
            | "sctp_nxtinfo" | "sctp_prinfo" | "sctp_authinfo" => true,

            // FIXME(musl): A field was added in linux 6.8, not yet in musl
            // FIXME(linux32): A field was added in linux 6.8
            // https://github.com/torvalds/linux/commit/341ac980eab90ac1f6c22ee9f9da83ed9604d899
            // The previous version of the struct was removed in 6.11 due to a bug.
            // https://github.com/torvalds/linux/commit/32654bbd6313b4cfc82297e6634fa9725c3c900f
            "xdp_umem_reg" if musl || p32 => true,

            // FIXME(1.0,linux): A new field was added to `xsk_tx_metadata_request` in linux 6.15.
            // https://github.com/torvalds/linux/commit/ca4419f15abd19ba8be1e109661b60f9f5b6c9f0
            // When updating, consider giving the `__c_anonymous_` prefix to the enum variants
            // `xsk_tx_metadata_request` and `xsk_tx_metadata_completion`.
            "xsk_tx_metadata" | "xsk_tx_metadata_request" | "xsk_tx_metadata_completion" => true,

            // A new field was added in kernel 5.4, this is the old version for backwards compatibility.
            // https://github.com/torvalds/linux/commit/77cd0d7b3f257fd0e3096b4fdcff1a7d38e99e10
            "xdp_ring_offset_v1" | "xdp_mmap_offsets_v1" => true,

            // Multiple new fields were added in kernel 5.9, this is the old version for backwards compatibility.
            // https://github.com/torvalds/linux/commit/77cd0d7b3f257fd0e3096b4fdcff1a7d38e99e10
            "xdp_statistics_v1" => true,

            // A new field was added in kernel 5.4, this is the old version for backwards compatibility.
            // https://github.com/torvalds/linux/commit/c05cd3645814724bdeb32a2b4d953b12bdea5f8c
            "xdp_umem_reg_v1" => true,

            // Is defined in `<linux/sched/types.h>` but if this file is included at the same time
            // as `<sched.h>`, the `struct sched_param` is defined twice, causing the compilation to
            // fail. The problem doesn't seem to be present in more recent versions of the linux
            // kernel so we can drop this and test the type once this new version is used in CI.
            "sched_attr" => true,

            // Recent additions
            "ptp_sys_offset_extended" if kernel < (6, 12) => true,
            "epoll_params" if old_musl => true,
            "epoll_params" => kernel < (6, 9),
            "procmap_query" => kernel < (6, 11),
            "page_region" | "pm_scan_arg" => kernel < (6, 7),
            "mnt_ns_info" => kernel < (6, 12),

            // FIXME(linux): Only requires >= 6.12 kernel headers, but including `uio.h` creates
            // a conflict with the `iovec` definition.
            "dmabuf_cmsg" | "dmabuf_token" => true,

            // FIXME(musl): Struct has changed for new musl versions
            "tcp_info" if musl => true,

            // Added in musl 1.2.5
            "statx" | "statx_timestamp" if old_musl => true,

            // FIXME(musl): New fields in newer versions
            "utmpx" if !old_musl => true,

            // FIXME(linux): Requires >= 6.16 kernel headers.
            // On 64 bits the size did not change, skip only for 32 bits.
            "ptrace_syscall_info" if p32 => true,

            // not in sys/fanotify.h in uclibc
            "fanotify_event_info_header" | "fanotify_event_info_fid" if uclibc => true,

            "canxl_frame"
            | "tls12_crypto_info_sm4_gcm"
            | "tls12_crypto_info_sm4_ccm"
            | "tls12_crypto_info_aria_gcm_128"
            | "tls12_crypto_info_aria_gcm_256"
                if uclibc =>
            {
                true
            }

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" => true,

            // Many more fields added in the glibc update to go with 6.17
            "tcp_info" if gnu && versions.glibc.unwrap() < (2, 43) => true,

            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        let name = constant.ident();

        // FIXME(linux): Requires newer kernel headers than CI has. These uapi/linux/mount.h
        // constants (OPEN_TREE_NAMESPACE landed in v7.0, FSCONFIG_CMD_CREATE_EXCL in v6.6)
        // aren't defined by the headers CI builds against on several targets (notably the
        // tier2 cross sysroots), so skip on every libc until CI catches up.
        if name == "OPEN_TREE_NAMESPACE" || name == "FSCONFIG_CMD_CREATE_EXCL" {
            return true;
        }

        // L4Re requires a min stack size of 64k; that isn't defined in uClibc, but
        // somewhere in the core libraries. uClibc wants 16k, but that's not enough.
        if l4re && name == "PTHREAD_STACK_MIN" {
            return true;
        }

        if !gnu {
            // Skip definitions from the kernel on non-glibc Linux targets.
            // They're libc-independent, so we only need to check them on one
            // libc. We don't want to break CI if musl or another libc doesn't
            // have the definitions yet. (We do still want to check them on
            // every glibc target, though, as some of them can vary by
            // architecture.)
            //
            // This is not an exhaustive list of kernel constants, just a list
            // of prefixes of all those that have appeared here or that get
            // updated regularly and seem likely to cause breakage.
            if name.starts_with("AF_")
                || name.starts_with("ARPHRD_")
                || name.starts_with("EPOLL")
                || name.starts_with("F_")
                || name.starts_with("FALLOC_FL_")
                || name.starts_with("FSCONFIG_")
                || name.starts_with("FSMOUNT_")
                || name.starts_with("FSOPEN_")
                || name.starts_with("FSPICK_")
                || name.starts_with("FUTEX2_")
                || name.starts_with("IFLA_")
                || name.starts_with("KEXEC_")
                || name.starts_with("MS_")
                || name.starts_with("MSG_")
                || name.starts_with("OPEN_TREE_")
                || name.starts_with("P_")
                || name.starts_with("PF_")
                || name.starts_with("PIDFD_")
                || name.starts_with("RLIMIT_")
                || name.starts_with("RTEXT_FILTER_")
                || name.starts_with("SOL_")
                || name.starts_with("STATX_")
                || name.starts_with("SW_")
                || name.starts_with("SYS_")
                || name.starts_with("SYS3264_")
                || name.starts_with("TCP_")
                || name.starts_with("UINPUT_")
                || name.starts_with("VMADDR_")
            {
                return true;
            }
        }
        if musl {
            match name {
                // LFS64 types have been removed in musl 1.2.4+
                x if x.starts_with("RLIM64") && musl_v1_2 => return true,

                // FIXME: Does not exist on non-x86 architectures, slated for removal
                // in libc in 1.0
                "MAP_32BIT" if ppc64 => return true,

                // FIXME(musl): None of these are actually defined in musl, they should be removed.
                "SO_NETNS_COOKIE"
                | "SO_BUF_LOCK"
                | "SO_RESERVE_MEM"
                | "SO_TXREHASH"
                | "SO_RCVMARK"
                | "SO_PASSPIDFD"
                | "SO_PEERPIDFD"
                | "SO_DEVMEM_LINEAR"
                | "SO_DEVMEM_DMABUF"
                | "SO_DEVMEM_DONTNEED"
                | "SCM_DEVMEM_LINEAR"
                | "SCM_DEVMEM_DMABUF"
                | "FAN_EVENT_INFO_TYPE_ERROR"
                | "FAN_EVENT_INFO_TYPE_NEW_DFID_NAME"
                | "FAN_EVENT_INFO_TYPE_OLD_DFID_NAME"
                | "FAN_FS_ERROR"
                | "FAN_INFO"
                | "FAN_MARK_EVICTABLE"
                | "FAN_MARK_IGNORE"
                | "FAN_MARK_IGNORE_SURV"
                | "FAN_RENAME"
                | "FAN_REPORT_DFID_NAME_TARGET"
                | "FAN_REPORT_TARGET_FID"
                | "FAN_RESPONSE_INFO_AUDIT_RULE"
                | "FAN_RESPONSE_INFO_NONE"
                | "PR_GET_MDWE"
                | "PR_MDWE_NO_INHERIT"
                | "PR_MDWE_REFUSE_EXEC_GAIN"
                | "PR_SET_MDWE"
                | "PR_GET_MEMORY_MERGE"
                | "PR_SET_MEMORY_MERGE"
                | "IPPROTO_ETHERNET"
                | "IPPROTO_MPTCP"
                | "SI_DETHREAD"
                | "PR_SET_VMA"
                | "PR_SET_VMA_ANON_NAME"
                | "PR_SCHED_CORE"
                | "PR_SCHED_CORE_CREATE"
                | "PR_SCHED_CORE_GET"
                | "PR_SCHED_CORE_MAX"
                | "PR_SCHED_CORE_SCOPE_PROCESS_GROUP"
                | "PR_SCHED_CORE_SCOPE_THREAD"
                | "PR_SCHED_CORE_SCOPE_THREAD_GROUP"
                | "PR_SCHED_CORE_SHARE_FROM"
                | "PR_SCHED_CORE_SHARE_TO" => return true,

                // Not present in musl, deprecated in libc.
                "NI_IDN" => return true,

                /* Added in versions more recent than what we test */
                // Since 1.2.0
                "SO_DETACH_REUSEPORT_BPF" if old_musl => return true,
                // Since 1.2.3
                "SO_BUSY_POLL_BUDGET" | "SO_PREFER_BUSY_POLL" if old_musl => return true,
                // Since 1.2.4
                "_SC_MINSIGSTKSZ" if old_musl => return true,

                // FIXME(musl): value was updated in new musl
                "RLIM_NLIMITS" => return true,

                // FIXME(musl): Values changed in newer musl versions on these arches
                "O_LARGEFILE" if riscv64 || x86_64 => return true,

                // musl 1.2.2 was the first version where this appeared at.
                "SIGEV_THREAD_ID" if old_musl => return true,

                _ => (),
            }
        }

        if uclibc {
            match name {
                // defined as a synonym for EM_ARC_COMPACT in gnu but not uclibc
                "EM_ARC_A5" => return true,

                /*
                Here are a list of kernel UAPI constants which appear in linux/ headers,
                but cannot be imported due to conflicts with the uclibc headers.
                The conflicting linux/ header is noted.
                 */
                // linux/signal.h
                "BUS_MCEERR_AO"
                | "BUS_MCEERR_AR"
                // linux/termios.h
                | "EXTPROC"
                // linux/inotify.h
                | "IN_MASK_CREATE"
                // linux/in.h
                | "IPPROTO_BEETPH"
                | "IPPROTO_ETHERNET"
                | "IPPROTO_MPLS"
                | "IPPROTO_MPTCP"
                // linux/in6.h
                | "IPV6_HDRINCL"
                | "IPV6_MULTICAST_ALL"
                | "IPV6_PMTUDISC_INTERFACE"
                | "IPV6_PMTUDISC_OMIT"
                | "IPV6_ROUTER_ALERT_ISOLATE"
                // linux/elf.h
                | "NT_PRFPREG"
                // linux/sem.h
                | "SEM_STAT_ANY"
                // linux/shm.h
                | "SHM_EXEC"
                // linux/signal.h
                | "SI_DETHREAD"
                | "TRAP_BRANCH"
                | "TRAP_HWBKPT"
                | "TRAP_UNK"
                // linux/timerfd.h
                | "TFD_TIMER_CANCEL_ON_SET"
                // linux/udp.h
                | "UDP_GRO"
                | "UDP_SEGMENT" => return true,

                // FIXME: once uclibc catches up with the kernel headers, remove.
                // See https://github.com/rust-lang/libc/issues/1896
                "IPPROTO_MAX" => return true,

                _ => (),
            }
        }

        match name {
            // These constants are not available if gnu headers have been included
            // and can therefore not be tested here
            //
            // The IPV6 constants are tested in the `linux_ipv6.rs` tests:
            "IPV6_FLOWINFO"
            | "IPV6_FLOWLABEL_MGR"
            | "IPV6_FLOWINFO_SEND"
            | "IPV6_FLOWINFO_FLOWLABEL"
            | "IPV6_FLOWINFO_PRIORITY" => true,
            // The F_ fnctl constants are tested in the `linux_fnctl.rs` tests:
            "F_CANCELLK"
            | "F_ADD_SEALS"
            | "F_GET_SEALS"
            | "F_SEAL_SEAL"
            | "F_SEAL_SHRINK"
            | "F_SEAL_GROW"
            | "F_SEAL_WRITE"
            | "F_SEAL_FUTURE_WRITE"
            | "F_SEAL_EXEC" => true,
            // The `ARPHRD_CAN` is tested in the `linux_if_arp.rs` tests
            // because including `linux/if_arp.h` causes some conflicts:
            "ARPHRD_CAN" => true,

            // FIXME(linux): conflicts with glibc headers and is tested in
            // `linux_termios.rs` below:
            "BOTHER" | "IBSHIFT" | "TCGETS2" | "TCSETS2" | "TCSETSW2" | "TCSETSF2" => true,

            // FIXME(musl): on musl the pthread types are defined a little differently
            // - these constants are used by the glibc implementation.
            n if (musl || uclibc) && n.contains("__SIZEOF_PTHREAD") => true,

            // FIXME(linux): It was extended to 4096 since glibc 2.31 (Linux 5.4).
            // We should do so after a while.
            "SOMAXCONN" if gnu => true,

            // Requires >= 6.9 kernel headers.
            n if (arm32 || ppc32) && n.starts_with("FUTEX2_") => kernel < (6, 9),

            // FIXME(linux): Not defined on ARM, gnueabihf, mips, musl, PowerPC, riscv64, s390x, and sparc64.
            "SYS_memfd_secret"
                if arm32 | gnueabihf | mips | musl | ppc | riscv64 | s390x | sparc64 =>
            {
                true
            }

            // Skip as this signal codes and trap reasons need newer headers
            "TRAP_PERF" => true,

            // FIXME(linux): linux/pidfd.h includes linux/flock.h which conflicts with flock.h,
            // so pidfd isn't currently tested.
            "PIDFD_NONBLOCK" => true,
            // Linux >= 6.9
            "PIDFD_THREAD"
            | "PIDFD_SIGNAL_THREAD"
            | "PIDFD_SIGNAL_THREAD_GROUP"
            | "PIDFD_SIGNAL_PROCESS_GROUP" => true,
            // Linux >= 6.11
            "PIDFD_GET_CGROUP_NAMESPACE"
            | "PIDFD_GET_IPC_NAMESPACE"
            | "PIDFD_GET_MNT_NAMESPACE"
            | "PIDFD_GET_NET_NAMESPACE"
            | "PIDFD_GET_PID_NAMESPACE"
            | "PIDFD_GET_PID_FOR_CHILDREN_NAMESPACE"
            | "PIDFD_GET_TIME_NAMESPACE"
            | "PIDFD_GET_TIME_FOR_CHILDREN_NAMESPACE"
            | "PIDFD_GET_USER_NAMESPACE"
            | "PIDFD_GET_UTS_NAMESPACE" => true,
            // Linux >= 6.13
            "PIDFD_GET_INFO"
            | "PIDFD_INFO_PID"
            | "PIDFD_INFO_CREDS"
            | "PIDFD_INFO_CGROUPID"
            | "PIDFD_INFO_SIZE_VER0" => true,
            // Linux >= 6.15
            "PIDFD_INFO_EXIT" | "PIDFD_SELF" | "PIDFD_SELF_PROCESS" => true,

            // is a private value for kernel usage normally
            "FUSE_SUPER_MAGIC" => true,

            // Not present in glibc
            "PR_SME_VL_LEN_MAX" | "PR_SME_SET_VL_INHERIT" | "PR_SME_SET_VL_ONE_EXEC" if gnu => true,

            // FIXME(linux): The below is no longer const in glibc 2.34:
            // https://github.com/gnutools/glibc/commit/5d98a7dae955bafa6740c26eaba9c86060ae0344
            "PTHREAD_STACK_MIN" | "SIGSTKSZ" | "MINSIGSTKSZ" if gnu => true,

            // value changed
            "NF_NETDEV_NUMHOOKS" if sparc64 => true,

            // Canonical uclibc latest from toolchains.bootlin.com is based on kernel 5.15,
            // so opt out of tests for constants which are different in later kernels.
            "NF_NETDEV_NUMHOOKS" | "RLIM_NLIMITS" | "NFT_MSG_MAX" if uclibc => true,

            // Recent additions
            "RWF_NOAPPEND" => kernel < (6, 9),
            "RWF_ATOMIC" => kernel < (6, 11),
            "RWF_DONTCACHE" => kernel < (6, 14),

            // musl doesn't use <linux/fanotify.h> in <sys/fanotify.h>
            "FAN_REPORT_PIDFD"
            | "FAN_REPORT_DIR_FID"
            | "FAN_REPORT_NAME"
            | "FAN_REPORT_DFID_NAME"
            | "FAN_EVENT_INFO_TYPE_DFID_NAME"
            | "FAN_EVENT_INFO_TYPE_DFID"
            | "FAN_EVENT_INFO_TYPE_PIDFD"
            | "FAN_NOPIDFD"
            | "FAN_EPIDFD"
                if musl =>
            {
                true
            }

            // FIXME(linux32): Requires >= 6.6 kernel headers.
            "XDP_USE_SG" | "XDP_PKT_CONTD" if p32 => kernel < (6, 6),

            // FIXME(musl): Not yet in musl
            // FIXME(linux32): Requires >= 6.8 kernel headers.
            "XDP_UMEM_TX_SW_CSUM"
            | "XDP_TXMD_FLAGS_TIMESTAMP"
            | "XDP_TXMD_FLAGS_CHECKSUM"
            | "XDP_TX_METADATA"
                if musl || p32 =>
            {
                musl || kernel < (6, 8)
            }

            "XDP_UMEM_TX_METADATA_LEN" => kernel < (6, 11),
            "NS_GET_MNTNS_ID"
            | "NS_GET_PID_FROM_PIDNS"
            | "NS_GET_TGID_FROM_PIDNS"
            | "NS_GET_PID_IN_PIDNS"
            | "NS_GET_TGID_IN_PIDNS" => kernel < (6, 11),
            "MNT_NS_INFO_SIZE_VER0" | "NS_MNT_GET_INFO" | "NS_MNT_GET_NEXT" | "NS_MNT_GET_PREV" => {
                kernel < (6, 12)
            }
            "SYS_mseal" => kernel < (6, 10),

            // FIXME(linux): seems to not be available all the time (from <include/linux/sched.h>:
            "PF_VCPU" | "PF_IDLE" | "PF_EXITING" | "PF_POSTCOREDUMP" | "PF_IO_WORKER"
            | "PF_WQ_WORKER" | "PF_FORKNOEXEC" | "PF_MCE_PROCESS" | "PF_SUPERPRIV"
            | "PF_DUMPCORE" | "PF_SIGNALED" | "PF_MEMALLOC" | "PF_NPROC_EXCEEDED"
            | "PF_USED_MATH" | "PF_USER_WORKER" | "PF_NOFREEZE" | "PF_KSWAPD"
            | "PF_MEMALLOC_NOFS" | "PF_MEMALLOC_NOIO" | "PF_LOCAL_THROTTLE" | "PF_KTHREAD"
            | "PF_RANDOMIZE" | "PF_NO_SETAFFINITY" | "PF_MCE_EARLY" | "PF_MEMALLOC_PIN"
            | "PF_BLOCK_TS" | "PF_SUSPEND_TASK" => true,

            "EPIOCSPARAMS" | "EPIOCGPARAMS" if old_musl => true,
            // Changed value
            "IPPROTO_MAX" if old_musl => true,

            // FIXME(linux): Requires >= 6.6 kernel headers.
            "SECCOMP_IOCTL_NOTIF_SET_FLAGS" => kernel < (6, 6),

            "EPIOCSPARAMS" | "EPIOCGPARAMS" => kernel < (6, 9),
            "PAGEMAP_SCAN" => kernel < (6, 7),
            "PAGE_IS_SOFT_DIRTY" => kernel < (6, 8),
            "PAGE_IS_GUARD" => kernel < (6, 16),
            "PAGE_IS_ACCESSED" => kernel < (7, 3),
            n if n.starts_with("PAGE_IS_") || n.starts_with("PM_SCAN_") => kernel < (6, 7),
            n if n.starts_with("PROCMAP_QUERY") => kernel < (6, 11),
            "MAP_DROPPABLE" => kernel < (6, 11),
            "SOF_TIMESTAMPING_OPT_RX_FILTER" => kernel < (6, 12),

            "SO_DEVMEM_LINEAR" | "SO_DEVMEM_DMABUF" | "SO_DEVMEM_DONTNEED"
            | "SCM_DEVMEM_LINEAR" | "SCM_DEVMEM_DMABUF" => kernel < (6, 12),

            "SECBIT_EXEC_DENY_INTERACTIVE"
            | "SECBIT_EXEC_DENY_INTERACTIVE_LOCKED"
            | "SECBIT_EXEC_RESTRICT_FILE"
            | "SECBIT_EXEC_RESTRICT_FILE_LOCKED"
            | "SECURE_ALL_UNPRIVILEGED" => kernel < (6, 14),

            // Value changed in 6.14
            "SECURE_ALL_BITS" | "SECURE_ALL_LOCKS" => kernel < (6, 14),

            // Recent additions
            "AT_HWCAP3" | "AT_HWCAP4" if old_musl => true,
            "AT_HWCAP3" | "AT_HWCAP4" => kernel < (6, 9),
            "BCACHEFS_SUPER_MAGIC" => kernel < (6, 10),
            "PR_MDWE_NO_INHERIT" => kernel < (6, 7),
            "PTRACE_SET_SYSCALL_INFO" => kernel < (6, 16),
            "TLS_INFO_TX_MAX_PAYLOAD_LEN" | "TLS_INFO_MAX" => kernel < (6, 19),

            // Available in fcntl since kernel 6.5 but we don't import that header, so can only
            // get it via recent glibc.
            "AT_HANDLE_FID" => kernel < (6, 5) || glibc.is_some_and(|v| v < (2, 39)) || musl,

            // statx mask and attribute bits
            "STATX_MNT_ID_UNIQUE" => kernel < (6, 8),
            "STATX_SUBVOL" => kernel < (6, 10),
            "STATX_WRITE_ATOMIC" | "STATX_ATTR_WRITE_ATOMIC" => kernel < (6, 11),
            "STATX_DIO_READ_ALIGN" => kernel < (6, 14),

            // Changed value recently
            "SW_MAX" | "SW_CNT" => kernel < (6, 16),

            // Added in kernel versions 6.12..6.14 but we can't include `linux/fcntl.h`
            // (conflicts), so these need to wait on glibc's redefinition in 2.44-2.43.
            "AT_HANDLE_CONNECTABLE" | "AT_HANDLE_MNT_ID_UNIQUE" | "AT_EXECVE_CHECK" => {
                if gnu {
                    versions.glibc.unwrap() < (2, 43)
                } else {
                    true
                }
            }

            // Added in 7.2
            "FUTEX_ROBUST_UNLOCK" => kernel < (7, 2),
            "FUTEX_ROBUST_LIST32" => kernel < (7, 2),
            // Value changed in 7.2
            "FUTEX_CMD_MASK" => kernel < (7, 2),

            _ => false,
        }
    });

    let c_enums = [
        "can_state",
        "fsconfig_command",
        "membarrier_cmd",
        "pid_type",
        "proc_cn_event",
        "proc_cn_mcast_op",
        "tpacket_versions",
    ];
    cfg.alias_is_c_enum(move |e| c_enums.contains(&e));

    // FIXME(libc): `pid_type` and `proc_cn_event` is hidden.
    cfg.skip_c_enum(|e| e == "pid_type" || e == "proc_cn_event");

    cfg.skip_signededness(move |c| match c {
        // FIXME(1.0): uses the enum default signedness
        "membarrier_cmd" => true,
        _ => false,
    });

    cfg.skip_fn(move |function| {
        let name = function.ident();
        // skip those that are manually verified
        match name {
            // There are two versions of the sterror_r function, see
            //
            // https://linux.die.net/man/3/strerror_r
            //
            // An XSI-compliant version provided if:
            //
            // (_POSIX_C_SOURCE >= 200112L || _XOPEN_SOURCE >= 600)
            //  && ! _GNU_SOURCE
            //
            // and a GNU specific version provided if _GNU_SOURCE is defined.
            //
            // libc provides bindings for the XSI-compliant version, which is
            // preferred for portable applications.
            //
            // We skip the test here since here _GNU_SOURCE is defined, and
            // test the XSI version below.
            "strerror_r" => true,

            // FIXME(linux): Our API is unsound. The Rust API allows aliasing
            // pointers, but the C API requires pointers not to alias.
            // We should probably be at least using `&`/`&mut` here, see:
            // https://github.com/gnzlbg/ctest/issues/68
            "lio_listio" if musl => true,

            // Needs glibc 2.34 or later.
            "posix_spawn_file_actions_addclosefrom_np" if gnu && sparc64 => true,
            // Needs glibc 2.35 or later.
            "posix_spawn_file_actions_addtcsetpgrp_np" if gnu && sparc64 => true,
            // Needs glibc 2.36 or later.
            "fsconfig" | "fsmount" | "fsopen" | "fspick" | "mount_setattr" | "move_mount"
            | "open_tree"
                if gnu && versions.glibc.unwrap() < (2, 36) =>
            {
                true
            }
            // Needs glibc 2.42 or later.
            "pthread_gettid_np" if gnu && versions.glibc.unwrap() < (2, 42) => true,

            // FIXME(linux): Deprecated since glibc 2.30. Remove fn once upstream does.
            "sysctl" if gnu => true,

            // FIXME(linux): It now takes c_void instead of timezone since glibc 2.31.
            "gettimeofday" if gnu => true,

            // Exported, but the C library headers have no prototype.
            "capget" | "capset" => true,

            // These are all implemented as static inline functions in uclibc, so
            // they cannot be linked against.
            // If implementations are required, they might need to be implemented
            // in this crate.
            "posix_spawnattr_init" if uclibc => true,
            "posix_spawnattr_destroy" if uclibc => true,
            "posix_spawnattr_getsigdefault" if uclibc => true,
            "posix_spawnattr_setsigdefault" if uclibc => true,
            "posix_spawnattr_getsigmask" if uclibc => true,
            "posix_spawnattr_setsigmask" if uclibc => true,
            "posix_spawnattr_getflags" if uclibc => true,
            "posix_spawnattr_setflags" if uclibc => true,
            "posix_spawnattr_getpgroup" if uclibc => true,
            "posix_spawnattr_setpgroup" if uclibc => true,
            "posix_spawnattr_getschedpolicy" if uclibc => true,
            "posix_spawnattr_setschedpolicy" if uclibc => true,
            "posix_spawnattr_getschedparam" if uclibc => true,
            "posix_spawnattr_setschedparam" if uclibc => true,
            "posix_spawn_file_actions_init" if uclibc => true,
            "posix_spawn_file_actions_destroy" if uclibc => true,

            // uclibc defines the flags type as a uint, but dependent crates
            // assume it's a int instead.
            "getnameinfo" if uclibc => true,

            // Added in musl 1.2.2
            "gettid" | "reallocarray" if old_musl => true,
            // Needs musl 1.2.3 or later.
            "pthread_getname_np" if old_musl => true,
            // Added in musl 1.2.5
            "preadv2" | "pwritev2" if old_musl => true,
            // Added in musl 1.2.5
            "statx" if old_musl => true,
            // FIXME(musl): Supported since musl 1.2.6 but not yet in CI.
            "renameat2" if musl => true,

            // Needs glibc 2.33 or later.
            "mallinfo2" => true,

            // Not defined in uclibc as of 1.0.45
            "gettid" if uclibc => true,
            "getauxval" if uclibc => true,

            // There are two versions of basename(3) on Linux with glibc, see
            //
            // https://man7.org/linux/man-pages/man3/basename.3.html
            //
            // If libgen.h is included, then the POSIX version will be available;
            // If _GNU_SOURCE is defined and string.h is included, then the GNU one
            // will be used.
            //
            // libc exposes both of them, providing a prefix to differentiate between
            // them.
            //
            // Because the name with prefix is not a valid symbol in C, we have to
            // skip the tests.
            "posix_basename" if gnu => true,
            "gnu_basename" if gnu => true,

            // FIXME(linux): function pointers changed since Ubuntu 23.10
            "strtol" | "strtoll" | "strtoul" | "strtoull" | "fscanf" | "scanf" | "sscanf" => true,

            // FIXME(ppc): function pointers changed in Ubuntu 26.04 to support IEEE binary128
            // `long double`. We should update at some point but there is no hurry.
            "printf" | "fprintf" | "sprintf" | "snprintf" | "syslog" if gnu && ppc64le => true,

            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |union_, field| {
        match (union_.ident(), field.ident()) {
            // This is a weird union, don't check the type.
            ("ifaddrs", "ifa_ifu") => true,
            // sighandler_t type is super weird
            ("sigaction", "sa_sigaction") => true,
            // __timeval type is a patch which doesn't exist in glibc
            ("utmpx", "ut_tv") => true,
            // this one is an anonymous union
            ("ff_effect", "u") => true,
            // `__exit_status` type is a patch which is absent in musl
            ("utmpx", "ut_exit") if musl => true,
            // `can_addr` is an anonymous union
            ("sockaddr_can", "can_addr") => true,
            // `anonymous_1` is an anonymous union
            ("ptp_perout_request", "anonymous_1") => true,
            // `anonymous_2` is an anonymous union
            ("ptp_perout_request", "anonymous_2") => true,
            // FIXME(linux): `adjust_phase` requires >= 5.7 kernel headers
            // FIXME(linux): `max_phase_adj` requires >= 5.19 kernel headers
            // the rsv field shrunk when those fields got added, so is omitted too
            ("ptp_clock_caps", "adjust_phase" | "max_phase_adj" | "rsv")
                if (loongarch64 || sparc64) =>
            {
                true
            }
            _ => false,
        }
    });

    cfg.volatile_struct_field(|s, f| s.ident() == "aiocb" && f.ident() == "aio_buf");

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // musl names this __dummy1 but it's still there
            ("glob_t", "gl_flags") if musl => true,
            // musl seems to define this as an *anonymous* bitfield
            ("statvfs", "__f_unused") if musl => true,
            // _sigev_un is an anonymous union
            ("sigevent", "_sigev_un") => true,
            // signalfd had SIGSYS fields added in Linux 4.18, but no libc release
            // has them yet.
            (
                "signalfd_siginfo",
                "ssi_addr_lsb" | "_pad2" | "ssi_syscall" | "ssi_call_addr" | "ssi_arch",
            ) => true,
            // FIXME(musl): After musl 1.1.24, it have only one field `sched_priority`,
            // while other fields become reserved.
            (
                "sched_param",
                "sched_ss_low_priority"
                | "sched_ss_repl_period"
                | "sched_ss_init_budget"
                | "sched_ss_max_repl",
            ) if musl => true,
            // After musl 1.1.24, the type becomes `int` instead of `unsigned short`.
            ("ipc_perm", "__seq") if old_musl && aarch64 => true,
            // glibc uses unnamed fields here and Rust doesn't support that yet
            ("timex", f) if f.starts_with("__unused") => true,
            // // FIXME(linux): It now takes mode_t since glibc 2.31 on some targets.
            ("ipc_perm", "mode")
                if ((x86_64 || x86_32 || arm32 || riscv64) && gnu || x86_64_gnux32) =>
            {
                true
            }
            // the `u` field is in fact an anonymous union
            ("ptrace_syscall_info", "u") if gnu => true,
            // FIXME(linux): `flags` requires >= 6.16 kernel headers
            ("ptrace_syscall_info", "flags") if gnu => true,
            // the vregs field is a `__uint128_t` C's type.
            ("user_fpsimd_struct", "vregs") => true,
            // Linux >= 5.11 tweaked the `svm_zero` field of the `sockaddr_vm` struct.
            // https://github.com/torvalds/linux/commit/dc8eeef73b63ed8988224ba6b5ed19a615163a7f
            ("sockaddr_vm", "svm_zero") => true,
            // Linux >= 5.11 had added the svm_flags field to the `sockaddr_vm` struct.
            ("sockaddr_vm", "svm_flags") => true,
            // the `ifr_ifru` field is an anonymous union
            ("ifreq", "ifr_ifru") => true,
            // the `ifc_ifcu` field is an anonymous union
            ("ifconf", "ifc_ifcu") => true,
            // glibc uses a single array `uregs` instead of individual fields.
            ("user_regs", _) if arm32 => true,
            // the `ifr_ifrn` field is an anonymous union
            ("iwreq", "ifr_ifrn") => true,
            // the `key` field is a zero-sized array
            ("iw_encode_ext", "key") => true,
            // the `digest` field is a zero-sized array
            ("fsverity_digest", "digest") => true,
            ("fsverity_formatted_digest", "digest") => true,
            // the `tcpi_snd_rcv_wscale` map two bitfield fields stored in a u8
            ("tcp_info", "tcpi_snd_rcv_wscale") => true,
            // glibc 2.44 made these bitfields of a u32
            ("tcp_info", "tcpi_accecn_opt_seen" | "tcpi_accecn_fail_mode")
                if gnu && versions.glibc.unwrap() >= (2, 44) =>
            {
                true
            }
            // the `tcpi_delivery_fastopen_bitfields` map two bitfield fields stored in a u8
            ("tcp_info", "tcpi_delivery_fastopen_bitfields") if musl => true,
            // either fsid_t or int[2] type
            ("fanotify_event_info_fid", "fsid") => true,
            // `handle` is a flexible array member
            ("fanotify_event_info_fid", "handle") => true,
            // `anonymous_1` is an anonymous union
            ("ptp_perout_request", "anonymous_1") => true,
            // `anonymous_2` is an anonymous union
            ("ptp_perout_request", "anonymous_2") => true,
            // FIXME(linux): `adjust_phase` requires >= 5.7 kernel headers
            // FIXME(linux): `max_phase_adj` requires >= 5.19 kernel headers
            // the rsv field shrunk when those fields got added, so is omitted too
            ("ptp_clock_caps", "adjust_phase" | "max_phase_adj" | "rsv")
                if loongarch64 || sparc64 || uclibc =>
            {
                true
            }
            // invalid application of 'sizeof' to incomplete type 'long unsigned int[]'
            ("mcontext_t", "__extcontext") if musl && loongarch64 => true,
            // glibc 2.39 took one of the six spares for `f_type`
            ("statvfs" | "statvfs64", "f_type" | "__f_spare")
                if gnu && versions.glibc.unwrap() < (2, 39) =>
            {
                true
            }
            // the `xsk_tx_metadata_union` field is an anonymous union
            ("xsk_tx_metadata", "xsk_tx_metadata_union") => true,
            // After musl 1.2.0, the type becomes `int` instead of `long`.
            ("utmpx", "ut_session") if musl => true,
            // `frames` is a flexible array member
            ("bcm_msg_head", "frames") => true,
            ("mmc_ioc_multi_cmd", "cmds") => true,
            // FAM
            ("af_alg_iv", "iv") => true,
            ("file_handle", "f_handle") if musl || uclibc => true,
            // FIXME(ctest): ctest does not translate the rust code which computes the padding size
            ("pthread_cond_t", "__padding") if l4re => true,
            (
                "statx",
                "stx_subvol"
                | "stx_atomic_write_unit_min"
                | "stx_atomic_write_unit_max"
                | "stx_atomic_write_segments_max"
                | "stx_dio_read_offset_align"
                | "stx_atomic_write_unit_max_opt"
                | "__statx_pad2"
                | "__statx_pad3",
            ) if gnu && versions.glibc.unwrap() < (2, 43) => true,
            _ => false,
        }
    });

    cfg.skip_roundtrip(move |s| match s {
        // FIXME(1.0):
        "mcontext_t" if s390x => true,

        // The following types contain Flexible Array Member fields which have unspecified calling
        // convention. The roundtripping tests deliberately pass the structs by value to check "by
        // value" layout consistency, but this would be UB for the these types.
        "inotify_event" => true,
        "fanotify_event_info_fid" => true,
        "cmsghdr" => true,
        "bcm_msg_head" => true,
        "fsverity_digest" => true,
        "fsverity_formatted_digest" => true,
        "mmc_ioc_multi_cmd" => true,

        // FIXME(linux): the call ABI of max_align_t is incorrect on these platforms:
        "max_align_t" if x86_32 => true,

        _ => false,
    });

    if gnu {
        // old constants, so tests fail if glibc is too new
        cfg.skip_const(|s| {
            // grep -E -h '^B([0-9])*$' libc-test/semver/*
            [
                "EXTA", "EXTB", "B0", "B1000000", "B110", "B115200", "B1152000", "B1200", "B134",
                "B14400", "B150", "B1500000", "B153600", "B1800", "B19200", "B200", "B2000000",
                "B230400", "B2400", "B2500000", "B28800", "B300", "B3000000", "B307200",
                "B3500000", "B38400", "B4000000", "B460800", "B4800", "B50", "B500000", "B57600",
                "B576000", "B600", "B614400", "B7200", "B75", "B76800", "B921600", "B9600",
            ]
            .contains(&s.ident())
        });
        if mips || sparc {
            cfg.skip_const(|s| s.ident() == "NCCS");
        }
        // old symbols, so tests fail if glibc is too new
        // note: `skip_fn_ptrcheck` overrides the previous function
        cfg.skip_fn_ptrcheck(move |s| {
            let mut result = false;
            result = result || s == "cfgetispeed";
            result = result || s == "cfgetospeed";
            result = result || s == "cfsetispeed";
            result = result || s == "cfsetospeed";
            result = result || s == "cfsetspeed";
            if mips || sparc {
                result = result || s == "tcgetattr";
                result = result || s == "tcsetattr";
            }
            result
        });
        // old structs, so tests fail if glibc is too new
        if mips || sparc {
            cfg.skip_struct(|s| s.ident() == "termios");
        }
    }

    cfg.build_test("../src/lib.rs", "ctest_output.rs");

    if !l4re {
        test_linux_like_apis(t);
    }
}

// This function tests APIs that are incompatible to test when other APIs
// are included (e.g. because including both sets of headers clashes)
fn test_linux_like_apis(t: &Target) {
    let gnu = t.gnu();
    let musl = t.musl();
    let linux = t.linux();
    let wali = t.wali();
    let emscripten = t.emscripten();
    let android = t.android();
    assert!(linux || android || emscripten);

    let mut cfg = ctest_cfg();
    if linux || android || emscripten {
        // test strerror_r from the `string.h` header
        config_gnu_bits(t, &mut cfg);

        cfg.header("string.h")
            .skip_alias(|_| true)
            .skip_static(|_| true)
            .skip_const(|_| true)
            .skip_struct(|_| true)
            .skip_union(|_| true)
            .skip_fn(|function| function.ident() != "strerror_r");

        cfg.build_test("../src/lib.rs", "linux_strerror_r.rs");
    }

    let mut cfg = ctest_cfg();
    if linux || android || emscripten {
        // test fcntl - see:
        // http://man7.org/linux/man-pages/man2/fcntl.2.html
        let fnctl_constants = [
            "F_CANCELLK",
            "F_ADD_SEALS",
            "F_GET_SEALS",
            "F_SEAL_SEAL",
            "F_SEAL_SHRINK",
            "F_SEAL_GROW",
            "F_SEAL_WRITE",
        ];
        cfg.skip_alias(|_| true)
            .skip_static(|_| true)
            .skip_struct(|_| true)
            .skip_union(|_| true)
            .skip_fn(|_| true)
            .skip_const(move |constant| !fnctl_constants.contains(&constant.ident()));

        config_gnu_bits(t, &mut cfg);
        if musl {
            cfg.header("fcntl.h");
        } else {
            cfg.header("linux/fcntl.h");
        }

        cfg.build_test("../src/lib.rs", "linux_fcntl.rs");
    }

    let mut cfg = ctest_cfg();
    if (linux && !wali) || android {
        // test termios
        config_gnu_bits(t, &mut cfg);

        let termios_constants = [
            "BOTHER", "IBSHIFT", "TCGETS2", "TCSETS2", "TCSETSW2", "TCSETSF2",
        ];
        cfg.header("asm/termbits.h")
            .header("linux/termios.h")
            .skip_alias(|_| true)
            .skip_static(|_| true)
            .skip_fn(|_| true)
            .skip_const(move |constant| !termios_constants.contains(&constant.ident()))
            .skip_union(|_| true)
            .skip_struct(|s| s.ident() != "termios2")
            .rename_type(move |ty| match ty {
                "Ioctl" if gnu => Some("unsigned long".to_string()),
                "Ioctl" => Some("int".to_string()),
                _ => None,
            });

        cfg.build_test("../src/lib.rs", "linux_termios.rs");
    }

    let mut cfg = ctest_cfg();
    if linux || android {
        // test IPV6_ constants:
        let ipv6_constants = [
            "IPV6_FLOWINFO",
            "IPV6_FLOWLABEL_MGR",
            "IPV6_FLOWINFO_SEND",
            "IPV6_FLOWINFO_FLOWLABEL",
            "IPV6_FLOWINFO_PRIORITY",
        ];
        cfg.skip_alias(|_| true)
            .skip_static(|_| true)
            .skip_fn(|_| true)
            .skip_struct(|_| true)
            .skip_union(|_| true)
            .skip_const(move |constant| !ipv6_constants.contains(&constant.ident()));

        config_gnu_bits(t, &mut cfg);
        headers!(cfg, "linux/in6.h",);

        cfg.build_test("../src/lib.rs", "linux_ipv6.rs");
    }

    let mut cfg = ctest_cfg();
    if (linux && !wali) || android {
        // Test Elf64_Phdr and Elf32_Phdr
        // These types have a field called `p_type`, but including
        // "resolve.h" defines a `p_type` macro that expands to `__p_type`
        // making the tests for these fails when both are included.
        let elf_structs = ["Elf64_Phdr", "Elf32_Phdr"];
        cfg.header("elf.h")
            .skip_fn(|_| true)
            .skip_static(|_| true)
            .skip_const(|_| true)
            .skip_union(|_| true)
            .rename_struct_ty(move |ty| Some(ty.to_string()))
            .skip_struct(move |struct_| !elf_structs.contains(&struct_.ident()))
            .skip_alias(move |alias| !elf_structs.contains(&alias.ident()));

        config_gnu_bits(t, &mut cfg);

        cfg.build_test("../src/lib.rs", "linux_elf.rs");
    }

    if (linux && !wali) || android {
        // Test `ARPHRD_CAN`.
        let mut cfg = ctest_cfg();
        config_gnu_bits(t, &mut cfg);
        cfg.header("linux/if_arp.h")
            .skip_fn(|_| true)
            .skip_static(|_| true)
            .skip_union(|_| true)
            .skip_struct(|_| true)
            .skip_union(|_| true)
            .skip_alias(|_| true)
            .skip_const(move |constant| constant.ident() != "ARPHRD_CAN");

        cfg.build_test("../src/lib.rs", "linux_if_arp.rs");
    }
}

fn test_haiku(t: &Target) {
    assert!(t.haiku());

    let mut cfg = ctest_cfg();
    cfg.flag("-Wno-deprecated-declarations");
    cfg.define("__USE_GNU", Some("1"));
    cfg.define("_GNU_SOURCE", None);
    cfg.language(ctest::Language::CXX);

    // POSIX API
    headers!(
        cfg,
        "alloca.h",
        "arpa/inet.h",
        "arpa/nameser.h",
        "arpa/nameser_compat.h",
        "assert.h",
        "complex.h",
        "ctype.h",
        "dirent.h",
        "div_t.h",
        "dlfcn.h",
        "endian.h",
        "errno.h",
        "fcntl.h",
        "fenv.h",
        "fnmatch.h",
        "fts.h",
        "ftw.h",
        "getopt.h",
        "glob.h",
        "grp.h",
        "inttypes.h",
        "iovec.h",
        "langinfo.h",
        "libgen.h",
        "libio.h",
        "limits.h",
        "locale.h",
        "malloc.h",
        "malloc_debug.h",
        "math.h",
        "memory.h",
        "monetary.h",
        "net/if.h",
        "net/if_dl.h",
        "net/if_media.h",
        "net/if_tun.h",
        "net/if_types.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/ip6.h",
        "netinet/ip_icmp.h",
        "netinet/ip_var.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet6/in6.h",
        "nl_types.h",
        "null.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "search.h",
        "semaphore.h",
        "setjmp.h",
        "shadow.h",
        "signal.h",
        "size_t.h",
        "spawn.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "strings.h",
        "sys/cdefs.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/msg.h",
        "sys/param.h",
        "sys/poll.h",
        "sys/resource.h",
        "sys/select.h",
        "sys/sem.h",
        "sys/socket.h",
        "sys/sockio.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/time.h",
        "sys/timeb.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/wait.h",
        "syslog.h",
        "tar.h",
        "termios.h",
        "time.h",
        "uchar.h",
        "unistd.h",
        "utime.h",
        "utmpx.h",
        "wchar.h",
        "wchar_t.h",
        "wctype.h",
    );

    // BSD Extensions
    headers!(
        cfg,
        "ifaddrs.h",
        "libutil.h",
        "link.h",
        "pty.h",
        "stdlib.h",
        "stringlist.h",
        "sys/link_elf.h",
    );

    // Native API
    headers!(
        cfg,
        "kernel/OS.h",
        "kernel/fs_attr.h",
        "kernel/fs_index.h",
        "kernel/fs_info.h",
        "kernel/fs_query.h",
        "kernel/fs_volume.h",
        "kernel/image.h",
        "kernel/scheduler.h",
        "storage/FindDirectory.h",
        "storage/StorageDefs.h",
        "support/Errors.h",
        "support/SupportDefs.h",
        "support/TypeConstants.h",
    );

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // FIXME(haiku): locale_t does not exist on Haiku
            "locale_t" => true,
            // FIXME(haiku): rusage has a different layout on Haiku
            "rusage" => true,
            // FIXME(haiku): complains that rust aligns on 4 byte boundary, but
            //         Haiku does not align it at all.
            "in6_addr" => true,
            // The d_name attribute is an array of 1 on Haiku, with the
            // intention that the developer allocates a larger or smaller
            // piece of memory depending on the expected/actual size of the name.
            // Other platforms have sensible defaults. In Rust, the d_name field
            // is sized as the _POSIX_MAX_PATH, so that path names will fit in
            // newly allocated dirent objects. This breaks the automated tests.
            "dirent" => true,
            // The following structs contain function pointers, which cannot be initialized
            // with mem::zeroed(), so skip the automated test
            "image_info" | "thread_info" => true,

            "Elf64_Phdr" => true,

            _ => false,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // FIXME(haiku): locale_t does not exist on Haiku
            "locale_t" => true,
            // These cause errors, to be reviewed in the future
            "sighandler_t" => true,
            "pthread_t" => true,
            "pthread_condattr_t" => true,
            "pthread_mutexattr_t" => true,
            "pthread_rwlockattr_t" => true,
            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        // skip those that are manually verified
        match func.ident() {
            // FIXME(haiku): does not exist on haiku
            "open_wmemstream" => true,
            "mlockall" | "munlockall" => true,
            "tcgetsid" => true,
            "cfsetspeed" => true,
            // ignore for now, will be part of Haiku R1 beta 3
            "mlock" | "munlock" => true,
            // returns const char * on Haiku
            "strsignal" => true,
            // uses an enum as a parameter argument, which is incorrectly
            // translated into a struct argument
            "find_path" => true,

            "get_cpuid" => true,

            // uses varargs parameter
            "ioctl" => true,

            _ => false,
        }
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // FIXME(haiku): these constants do not exist on Haiku
            "DT_UNKNOWN" | "DT_FIFO" | "DT_CHR" | "DT_DIR" | "DT_BLK" | "DT_REG" | "DT_LNK"
            | "DT_SOCK" => true,
            "USRQUOTA" | "GRPQUOTA" => true,
            "SIGIOT" => true,
            "ARPOP_REQUEST" | "ARPOP_REPLY" | "ATF_COM" | "ATF_PERM" | "ATF_PUBL"
            | "ATF_USETRAILERS" => true,
            // Haiku does not have MAP_FILE, but rustc requires it
            "MAP_FILE" => true,
            // The following does not exist on Haiku but is required by
            // several crates
            "FIOCLEX" => true,
            // just skip this one, it is not defined on Haiku beta 2 but
            // since it is meant as a mask and not a parameter it can exist
            // here
            "LOG_PRIMASK" => true,
            // not defined on Haiku, but [get|set]priority is, so they are
            // useful
            "PRIO_MIN" | "PRIO_MAX" => true,
            //
            _ => false,
        }
    });

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // FIXME(time): the stat struct actually has timespec members, whereas
            //        the current representation has these unpacked.
            ("stat", "st_atime") => true,
            ("stat", "st_atime_nsec") => true,
            ("stat", "st_mtime") => true,
            ("stat", "st_mtime_nsec") => true,
            ("stat", "st_ctime") => true,
            ("stat", "st_ctime_nsec") => true,
            ("stat", "st_crtime") => true,
            ("stat", "st_crtime_nsec") => true,

            // these are actually unions, but we cannot represent it well
            ("sigaction", "sa_sigaction") => true,
            ("fpu_state", "_fpreg") => true,
            // these fields have a simplified data definition in libc
            ("fpu_state", "_xmm") => true,
            ("savefpu", "_fp_ymm") => true,

            // skip these enum-type fields
            ("thread_info", "state") => true,
            ("image_info", "image_type") => true,
            _ => false,
        }
    });

    cfg.skip_roundtrip(move |s| match s {
        // FIXME(1.0): for some reason the roundtrip check fails for cpu_info
        "cpu_info" => true,
        _ => false,
    });

    let c_enums = [
        "directory_which",
        "path_base_directory",
        "cpu_platform",
        "cpu_vendor",
    ];
    cfg.alias_is_c_enum(move |e| c_enums.contains(&e));
    cfg.rename_struct_ty(move |ty| {
        match ty {
            // Just pass all these through, no need for a "struct" prefix
            "area_info"
            | "port_info"
            | "port_message_info"
            | "team_info"
            | "sem_info"
            | "team_usage_info"
            | "thread_info"
            | "cpu_info"
            | "system_info"
            | "object_wait_info"
            | "image_info"
            | "attr_info"
            | "index_info"
            | "fs_info"
            | "FILE"
            | "DIR"
            | "Dl_info"
            | "topology_level_type"
            | "cpu_topology_node_info"
            | "cpu_topology_root_info"
            | "cpu_topology_package_info"
            | "cpu_topology_core_info" => Some(ty.to_string()),

            t if t.ends_with("_t") => Some(t.to_string()),
            _ => None,
        }
    });

    cfg.rename_struct_field(move |struct_, field| {
        let struct_ = struct_.ident();
        match field.ident() {
            // Field is named `type` in C but that is a Rust keyword,
            // so these fields are translated to `type_` in the bindings.
            "type_" if struct_ == "object_wait_info" => Some("type".to_string()),
            "type_" if struct_ == "sem_t" => Some("type".to_string()),
            "type_" if struct_ == "attr_info" => Some("type".to_string()),
            "type_" if struct_ == "index_info" => Some("type".to_string()),
            "type_" if struct_ == "cpu_topology_node_info" => Some("type".to_string()),
            "image_type" if struct_ == "image_info" => Some("type".to_string()),
            _ => None,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_aix(t: &Target) {
    assert!(t.aix());

    // ctest generates arguments supported only by clang, so make sure to
    // run with CC=clang. While debugging, "CFLAGS=-ferror-limit=<large num>"
    // is useful to get more error output.
    let mut cfg = ctest_cfg();
    cfg.define("_THREAD_SAFE", None);

    // Avoid the error for definitions such as '{0, 0, 0, 1}' for
    // 'IN6ADDR_LOOPBACK_INIT' in netinent/in.h.
    cfg.flag("-Wno-missing-braces");

    headers!(
        cfg,
        "aio.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "errno.h",
        "fcntl.h",
        "fnmatch.h",
        "glob.h",
        "grp.h",
        "iconv.h",
        "langinfo.h",
        "libgen.h",
        "limits.h",
        "locale.h",
        "malloc.h",
        "mntent.h",
        "mqueue.h",
        "netinet/in.h",  // this needs be before net/if.h
        "poll.h",        // this needs be before net/if.h
        "sys/pollset.h", // this needs to be before net/if.h
        "net/if.h",
        "net/bpf.h", // this needs to be after net/if.h
        "net/if_dl.h",
        "netdb.h",
        "netinet/tcp.h",
        "netinet/sctp.h",
        "paths.h",
        "pthread.h",
        "pwd.h",
        "rpcsvc/mount.h",
        "rpcsvc/rstat.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "search.h",
        "semaphore.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "strings.h",
        "sys/aacct.h",
        "sys/acct.h",
        "sys/dr.h",
        "sys/file.h",
        "sys/io.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/ldr.h",
        "sys/mman.h",
        "sys/msg.h",
        "sys/reg.h",
        "sys/resource.h",
        "sys/sem.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statfs.h",
        "sys/statvfs.h",
        "sys/stropts.h",
        "sys/termio.h",
        "sys/time.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/user.h",
        "sys/utsname.h",
        "sys/vattr.h",
        "sys/vminfo.h",
        "sys/wait.h",
        "sys/xti.h",
        "syslog.h",
        "termios.h",
        "thread.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "utmpx.h",
        "wchar.h",
    );

    cfg.skip_alias(move |ty| match ty.ident() {
        // AIX does not define type 'sighandler_t'.
        "sighandler_t" => true,

        // The alignment of 'double' does not agree between C and Rust for AIX.
        // We are working on a resolution.
        "c_double" => true,

        _ => false,
    });

    cfg.rename_struct_ty(move |ty| match ty {
        "DIR" | "FILE" | "ACTION" => Some(ty.to_string()),
        t if t.ends_with("_t") => Some(t.to_string()),
        _ => None,
    });

    cfg.skip_const(move |constant| match constant.ident() {
        // Skip 'sighandler_t' assignments.
        "SIG_DFL" | "SIG_ERR" | "SIG_IGN" => true,

        // _ALL_SOURCE defines ENOTEMPTY as an alias of EEXIST, but POSIX
        // requires its value to be unique. Skip.
        "ENOTEMPTY" => true,

        // FIXME(ctest): These constants are intended for use as the 'int request' argument
        // to 'ioctl()'. However, the AIX headers do not explicitly define their types. If a
        // value has the sign bit set, it gets sign-extended to a 64-bit value in the 64-bit
        // mode, which fails the comparison with the Rust definitions, where the type is
        //`c_int`.
        "BIOCSETF" | "BIOCSBLEN" | "BIOCSRTIMEOUT" | "BIOCIMMEDIATE" | "BIOCSETIF" | "FIONBIO"
        | "FIOASYNC" | "FIOSETOWN" | "TIOCSETD" | "TIOCMODS" | "TIOCSETP" | "TIOCSETN"
        | "TIOCFLUSH" | "TIOCSETC" | "SIOCADDMULTI" | "SIOCADDRT" | "SIOCDARP" | "SIOCDELMULTI"
        | "SIOCGIFADDR" | "SIOCGIFBRDADDR" | "SIOCGIFCONF" | "SIOCGIFDSTADDR" | "SIOCGIFFLAGS"
        | "SIOCGIFHWADDR" | "SIOCGIFMETRIC" | "SIOCGIFMTU" | "SIOCGIFNETMASK" | "SIOCSARP"
        | "SIOCSIFADDR" | "SIOCSIFBRDADDR" | "SIOCSIFDSTADDR" | "SIOCSIFFLAGS"
        | "SIOCSIFMETRIC" | "SIOCSIFMTU" | "SIOCSIFNETMASK" | "TIOCUCNTL" | "TIOCCONS"
        | "TIOCPKT" | "TIOCSWINSZ" | "TIOCLBIS" | "TIOCLBIC" | "TIOCLSET" | "TIOCSLTC"
        | "TIOCSPGRP" | "TIOCSTI" | "TIOCMSET" | "TIOCMBIS" | "TIOCMBIC" | "TIOCREMOTE" => true,

        _ => false,
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // 'struct fpreg_t' is not defined in AIX headers. It is created to
            // allow type 'double' to be used in signal contexts.
            "fpreg_t" => true,

            // These structures are guarded by the `_KERNEL` macro in the AIX
            // header.
            "fileops_t" | "file" => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "lock_data_instrumented" => true,

            _ => false,
        }
    });

    cfg.skip_union(|union_| {
        match union_.ident() {
            // '__poll_ctl_ext_u' and '__pollfd_ext_u' are for unnamed unions.
            "__poll_ctl_ext_u" => true,
            "__pollfd_ext_u" => true,

            // This type is defined for a union used within `struct ld_info`.
            // The AIX header does not declare a separate standalone union
            // type for it.
            "__ld_info_file" => true,

            // This is a simplified version of the AIX union `_simple_lock`.
            "_kernel_simple_lock" => true,

            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // AIX does not define 'sighandler_t'.
            ("sigaction", "sa_sigaction") => true,

            // The type of 'fpr' is 'fpreg_t' which is created to allow type
            // 'double' to be used in signal contexts.
            ("__context64", "fpr") => true,
            ("__tm_context_t", "fpr") => true,

            // The _ALL_SOURCE type of 'f_fsid' differs from POSIX's on AIX.
            ("statvfs", "f_fsid") => true,

            // The type of `_file` is `__ld_info_file`, which is defined
            // specifically for the union inside `struct ld_info`. The AIX
            // header does not define a separate standalone union type for it.
            ("ld_info", "_file") => true,

            _ => false,
        }
    });

    cfg.skip_struct_field(move |s, field| {
        match s.ident() {
            // The field 'u' is actually a unnamed union in the AIX header.
            "poll_ctl_ext" if field.ident() == "u" => true,
            "pollfd_ext_t" if field.ident() == "u" => true,

            // The field 'data' is actually a unnamed union in the AIX header.
            "pollfd_ext" if field.ident() == "data" => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        match func.ident() {
            // 'sighandler_t' is not defined on AIX.
            "signal" => true,

            // The function is only available under macro _USE_IRS in 'netdb.h'.
            "hstrerror" => true,

            // _ALL_SOURCE signatures for these functions differ from POSIX's
            // on AIX.
            "poll" => true,
            "readlinkat" => true,
            "readlink" => true,
            "pselect" => true,

            // The AIX signature differs from POSIX's, issue opened.
            "gai_strerror" => true,

            // AIX implements POSIX-compliant versions of these functions
            // using 'static' wrappers in the headers, which in turn call
            // the corresponding system libc functions prefixed with '_posix_'
            // (e.g., '_posix_aio_read' for 'aio_read').
            // On the Rust side, these functions resolve directly to the
            // POSIX-compliant versions in the system libc. As a result,
            // function pointer comparisons between the C and Rust sides
            // would fail.
            "getpwuid_r" | "getpwnam_r" | "getgrgid_r" | "getgrnam_r" | "aio_cancel"
            | "aio_error" | "aio_fsync" | "aio_read" | "aio_return" | "aio_suspend"
            | "aio_write" | "select" => true,

            // 'getdtablesize' is a constant in the AIX header but it is
            // a real function in libc which the Rust side is resolved to.
            // The function pointer comparison test would fail.
            "getdtablesize" => true,

            // FIXME(ctest): Our API is unsound. The Rust API allows aliasing
            // pointers, but the C API requires pointers not to alias.
            // We should probably be at least using '&'/'&mut' here, see:
            // https://github.com/gnzlbg/ctest/issues/68.
            "lio_listio" => true,

            // The function is only available under macro _KERNEL in 'proto_uipc.h'.
            "getpeereid" => true,

            // The AIX signatures for these non-POSIX functions differ from
            // those on platforms like Linux: some arguments are not marked
            // with the 'const' qualifier, even though they are not modified.
            // To be consistent with other platforms, 'const' is added to the
            // Rust declarations. However, this causes a mismatch with the AIX
            // header signatures. Skipping.
            "setdomainname" | "settimeofday" | "statfs" | "statfs64" | "statx" | "swapoff"
            | "swapon" | "utmpname" | "setgroups" => true,

            // These non-POSIX functions are guarded by the _KERNEL macro in the AIX headers.
            "recvmmsg" | "sendmmsg" | "sethostid" | "sethostname" | "splice" => true,

            // 'mount' is available in the system's libc.a and has a man page, but it is
            // not declared in the AIX headers."
            "mount" => true,

            _ => false,
        }
    });

    cfg.volatile_struct_field(|s, f| match (s.ident(), f.ident()) {
        // 'aio_buf' is of type 'volatile void**' but since we cannot
        // express that in Rust types, we have to explicitly tell the
        // checker about it here.
        ("aiocb", "aio_buf") => true,
        _ => false,
    });

    let c_enums = ["uio_rw"];
    cfg.alias_is_c_enum(move |e| c_enums.contains(&e));

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

fn test_hurd(t: &Target) {
    assert!(t.hurd());

    let versions = &*VERSIONS;

    let mut cfg = ctest_cfg();
    cfg.define("_GNU_SOURCE", None);

    headers!(
        cfg,
        "aio.h",
        "ctype.h",
        "dirent.h",
        "dlfcn.h",
        "elf.h",
        "errno.h",
        "execinfo.h",
        "fcntl.h",
        "fnmatch.h",
        "getopt.h",
        "glob.h",
        "gnu/libc-version.h",
        "grp.h",
        "iconv.h",
        "ifaddrs.h",
        "langinfo.h",
        "libgen.h",
        "limits.h",
        "link.h",
        "locale.h",
        "malloc.h",
        "mntent.h",
        "mqueue.h",
        "net/ethernet.h",
        "net/if.h",
        "net/if_arp.h",
        "net/route.h",
        "netdb.h",
        "netinet/in.h",
        "netinet/ip.h",
        "netinet/tcp.h",
        "netinet/udp.h",
        "netinet/icmp6.h",
        "paths.h",
        "poll.h",
        "pthread.h",
        "pty.h",
        "pwd.h",
        "regex.h",
        "resolv.h",
        "sched.h",
        "semaphore.h",
        "shadow.h",
        "signal.h",
        "spawn.h",
        "stddef.h",
        "stdint.h",
        "stdio.h",
        "stdlib.h",
        "string.h",
        "sys/file.h",
        "sys/ioctl.h",
        "sys/ipc.h",
        "sys/mman.h",
        "sys/msg.h",
        "sys/random.h",
        "sys/reboot.h",
        "sys/resource.h",
        "sys/sem.h",
        "sys/sendfile.h",
        "sys/shm.h",
        "sys/socket.h",
        "sys/stat.h",
        "sys/statvfs.h",
        "sys/time.h",
        "sys/times.h",
        "sys/types.h",
        "sys/uio.h",
        "sys/un.h",
        "sys/utsname.h",
        "sys/vfs.h",
        "sys/xattr.h",
        "sys/wait.h",
        "syslog.h",
        "termios.h",
        "time.h",
        "ucontext.h",
        "unistd.h",
        "utime.h",
        "utmp.h",
        "utmpx.h",
        "wchar.h",
    );

    // Just pass all these through, no need for a "struct" prefix
    let typedef_structs = [
        "FILE",
        "fd_set",
        "Dl_info",
        "DIR",
        "Elf32_Phdr",
        "Elf64_Phdr",
        "Elf32_Shdr",
        "Elf64_Shdr",
        "Elf32_Sym",
        "Elf64_Sym",
        "Elf32_Ehdr",
        "Elf64_Ehdr",
        "Elf32_Chdr",
        "Elf64_Chdr",
    ];
    // typedefs don't need any keywords
    cfg.rename_struct_ty(move |ty| typedef_structs.contains(&ty).then_some(ty.to_string()))
        .rename_struct_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()))
        .rename_union_ty(|ty| ty.ends_with("_t").then_some(ty.to_string()));

    let c_enums = [
        "__ioctl_dir",
        "__ioctl_datum",
        "__priority_which",
        "__pthread_contentionscope",
        "__pthread_detachstate",
        "__pthread_inheritsched",
        "__pthread_mutex_protocol",
        "__pthread_mutex_robustness",
        "__pthread_mutex_type",
        "__pthread_process_shared",
        "__rlimit_resource",
        "tcp_ca_state",
    ];
    cfg.alias_is_c_enum(move |e| c_enums.contains(&e));

    cfg.volatile_struct_field(|s, f| match (s.ident(), f.ident()) {
        // 'aio_buf' is of type 'volatile void**' but since we cannot
        // express that in Rust types, we have to explicitly tell the
        // checker about it here.
        ("aiocb", "aio_buf") => true,
        _ => false,
    });

    cfg.skip_const(move |constant| {
        match constant.ident() {
            // The value of CEOL used to change depending on whether unistd.h
            // is included before or after including sys/ioctl.h or termios.h.
            // It was fixed (to 0) in glibc 2.45.
            // CBRK is a compat for CEOL, so follows the same.
            "CEOL" | "CBRK" if versions.glibc.unwrap() < (2, 45) => true,
            _ => false,
        }
    });

    cfg.skip_struct(move |struct_| {
        match struct_.ident() {
            // On Hurd, the type of `ut_tv` field of `struct utmpx`
            // can be an anonymous struct, so an extra struct,
            // which is absent in glibc, has to be defined.
            "__timeval" => true,

            // Extern types
            "DIR" | "FILE" | "fpos_t" | "timezone" => true,
            // Extern deprecated types
            "fpos64_t" => true,

            _ => false,
        }
    });

    cfg.skip_struct_field(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // These cannot be tested when "resolv.h" is included.
            ("Elf64_Phdr" | "Elf32_Phdr", "p_type") => true,

            // the `ifr_ifru` field is an anonymous union
            ("ifreq", "ifr_ifru") => true,

            // Mapped as void pointer
            ("__pthread_barrier", "__queue") => true,
            ("__pthread_cond", "__queue") => true,
            ("__pthread_rwlock", "__readerqueue") => true,
            ("__pthread_rwlock", "__writerqueue") => true,

            // FIXME(hurd): The layout of __pthread_attr is internal,
            // and exposed only to match the C type.
            ("__pthread_attr", "__schedparam") => true,

            // FIXME(hurd): Fix the type of this struct member.
            ("utmpx", "ut_session") => true,

            _ => false,
        }
    });

    cfg.skip_struct_field_type(move |struct_, field| {
        match (struct_.ident(), field.ident()) {
            // This is a weird union, don't check the type.
            ("ifaddrs", "ifa_ifu") => true,
            // sighandler_t type is super weird
            ("sigaction", "sa_sigaction") => true,
            // __timeval type is a patch which doesn't exist in glibc
            ("utmpx", "ut_tv") => true,

            _ => false,
        }
    });

    cfg.skip_fn(move |func| {
        match func.ident() {
            // There are two versions of the sterror_r function, see
            //
            // https://linux.die.net/man/3/strerror_r
            //
            // An XSI-compliant version provided if:
            //
            // (_POSIX_C_SOURCE >= 200112L || _XOPEN_SOURCE >= 600)
            //  && ! _GNU_SOURCE
            //
            // and a GNU specific version provided if _GNU_SOURCE is defined.
            //
            // libc provides bindings for the XSI-compliant version, which is
            // preferred for portable applications.
            //
            // We skip the test here since here _GNU_SOURCE is defined, and
            // test the XSI version below.
            "strerror_r" => true,

            // There are two versions of basename(3) on Hurd with glibc, see
            //
            // https://man7.org/linux/man-pages/man3/basename.3.html
            //
            // If libgen.h is included, then the POSIX version will be available;
            // If _GNU_SOURCE is defined and string.h is included, then the GNU one
            // will be used.
            //
            // libc exposes both of them, providing a prefix to differentiate between
            // them.
            //
            // Because the name with prefix is not a valid symbol in C, we have to
            // skip the tests.
            "posix_basename" => true,
            "gnu_basename" => true,

            // FIXME(hurd): function pointers changed since newer versions of GNU libc
            "strtol" | "strtoll" | "strtoul" | "strtoull" | "fscanf" | "scanf" | "sscanf" => true,

            _ => false,
        }
    });

    cfg.skip_alias(move |ty| {
        match ty.ident() {
            // FIXME(sighandler): `sighandler_t` type is incorrect, see:
            // https://github.com/rust-lang/libc/issues/1359
            "sighandler_t" => true,

            // Convenience aliases, they do not exist as C types.
            "Elf_Addr" | "Elf_Half" | "Elf_Ehdr" | "Elf_Phdr" | "Elf_Shdr" | "Elf_Sym" => true,

            // FIXME(hurd): helper internal aliases that do not exist as real C types.
            "__s16_type" => true,
            "__s32_type" => true,
            "__s64_type" => true,
            "__slong32_type" => true,
            "__slongword_type" => true,
            "__squad_type" => true,
            "__sword_type" => true,
            "__u16_type" => true,
            "__u32_type" => true,
            "__u64_type" => true,
            "__ulong32_type" => true,
            "__ulongword_type" => true,
            "__uquad_type" => true,
            "__uword_type" => true,

            _ => false,
        }
    });

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

// QuRT ctest is disabled: sched_yield is static inline in the SDK (no
// linkable symbol).  A stub or --defsym is needed.  The semver test works.
#[allow(dead_code)]
fn test_qurt(t: &Target) {
    assert!(t.qurt());

    let mut cfg = ctest_cfg();
    cfg.flag("-Wno-deprecated-declarations");

    // QuRT POSIX headers are in the SDK, include paths are set via
    // CFLAGS_hexagon_unknown_qurt in the test runner script.
    headers!(
        cfg,
        "pthread.h",
        "pthread_types.h",
        "semaphore.h",
        "signal.h",
        "time.h",
        "fcntl.h",
        "sys/types.h",
        "sys/sched.h",
        "sys/errno.h",
        "mqueue.h",
    );

    // QuRT doesn't have all the standard unix types/structs
    cfg.skip_struct(|s| {
        match s.ident() {
            // These are compatibility stubs in libc, not from QuRT headers
            "stat" | "tm" | "timespec" | "timeval" | "itimerspec" | "dirent" | "DIR"
            | "termios" | "rlimit" | "rusage" | "flock" | "div_t" | "ldiv_t" | "lldiv_t" => true,
            _ => false,
        }
    });

    cfg.skip_alias(|ty| {
        match ty.ident() {
            // Skip types not defined in QuRT POSIX headers
            "intptr_t" | "uintptr_t" | "ptrdiff_t" | "size_t" | "ssize_t" | "time_t"
            | "suseconds_t" | "useconds_t" | "timer_t" | "dev_t" | "ino_t" | "mode_t"
            | "nlink_t" | "off_t" | "blkcnt_t" | "blksize_t" | "uid_t" | "gid_t" | "socklen_t"
            | "sa_family_t" | "in_addr_t" | "in_port_t" | "fpos_t" | "clock_t" | "nfds_t"
            | "va_list" | "c_schar" | "wchar_t" | "errno_t" | "rlim_t" | "speed_t" | "tcflag_t"
            | "sighandler_t" => true,
            // fd_set is defined in mqueue.h as a struct, but libc has it as c_ulong
            "fd_set" => true,
            // sem_t is a struct in QuRT but an alias in libc
            "sem_t" => true,
            // Skip internal/compatibility types
            "FILE" => true,
            // These are libc internal types
            t if t.starts_with("__c_anonymous_") => true,
            t if t.starts_with("__uint") => true,
            _ => false,
        }
    });

    cfg.skip_const(|c| {
        let name = c.ident();
        match name {
            // Skip constants not from QuRT POSIX headers
            "EOK" | "PAGESIZE" | "PAGE_SIZE" | "L_tmpnam" | "TMP_MAX" | "FOPEN_MAX" => true,
            // Skip DT_* directory entry constants (not in QuRT POSIX headers)
            _ if name.starts_with("DT_") => true,
            // Skip CLOCK_* that aren't in the QuRT time.h directly
            "CLOCK_MONOTONIC_RAW"
            | "CLOCK_REALTIME_COARSE"
            | "CLOCK_MONOTONIC_COARSE"
            | "CLOCK_BOOTTIME" => true,
            // Skip signal constants not defined in QuRT signal.h
            _ if name.starts_with("SIG")
                && !matches!(
                    name,
                    "SIGKILL"
                        | "SIGRTMIN"
                        | "SIGRTMAX"
                        | "SIGEV_NONE"
                        | "SIGEV_SIGNAL"
                        | "SIGEV_THREAD"
                        | "SIG_BLOCK"
                        | "SIG_UNBLOCK"
                        | "SIG_SETMASK"
                ) =>
            {
                true
            }
            "SA_SIGINFO" => false,
            // Skip SIG_DFL, SIG_IGN, SIG_ERR (function pointers, not simple ints)
            "SIG_DFL" | "SIG_IGN" | "SIG_ERR" => true,
            // Skip POSIX_MSG/POSIX_NOTIF
            "POSIX_MSG" | "POSIX_NOTIF" => true,
            // Skip errno constants (they come from toolchain errno.h, not QuRT-specific)
            _ if name.starts_with("E")
                && name.len() > 1
                && name
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) =>
            {
                true
            }
            // Skip O_* constants that use POSIX_ prefix in QuRT
            _ if name.starts_with("O_") => true,
            // Skip F_* fcntl constants
            _ if name.starts_with("F_") && !name.starts_with("FD_") => true,
            "FD_CLOEXEC" => true,
            // Skip limits constants not in QuRT headers
            _ if name.starts_with("CHAR_")
                || name.starts_with("SCHAR_")
                || name.starts_with("UCHAR_") =>
            {
                true
            }
            _ if name.starts_with("INT_") || name.starts_with("UINT_") => true,
            _ if name.starts_with("LONG_") || name.starts_with("ULONG_") => true,
            _ if name.starts_with("SHRT_") || name.starts_with("USHRT_") => true,
            "CHAR_BIT" | "IOV_MAX" => true,
            _ if name.starts_with("ARG_MAX")
                || name.starts_with("CHILD_MAX")
                || name.starts_with("LINK_MAX")
                || name.starts_with("MAX_")
                || name.starts_with("NAME_MAX")
                || name.starts_with("OPEN_MAX")
                || name.starts_with("PATH_MAX")
                || name.starts_with("PIPE_BUF")
                || name.starts_with("STREAM_MAX")
                || name.starts_with("TZNAME_MAX") =>
            {
                true
            }
            // Skip stdio constants
            "BUFSIZ" | "FILENAME_MAX" | "EOF" => true,
            // Skip stdlib constants
            "EXIT_SUCCESS" | "EXIT_FAILURE" | "RAND_MAX" => true,
            // Skip dlfcn constants
            _ if name.starts_with("RTLD_") || name == "DL_LAZY" => true,
            // Skip mman constants
            _ if name.starts_with("PROT_")
                || name.starts_with("MAP_")
                || name.starts_with("MS_")
                || name.starts_with("MCL_") =>
            {
                true
            }
            // Skip stat constants
            _ if name.starts_with("S_I") || name == "S_IFMT" => true,
            // Skip unistd constants
            _ if name.starts_with("_PC_") || name.starts_with("_SC_") => true,
            "F_OK" | "X_OK" | "W_OK" | "R_OK" => true,
            "SEEK_SET" | "SEEK_CUR" | "SEEK_END" => true,
            "STDIN_FILENO" | "STDOUT_FILENO" | "STDERR_FILENO" => true,
            // Skip TIME_CONV_SCLK_FREQ (QuRT-specific, not a standard C constant)
            "TIME_CONV_SCLK_FREQ" => true,
            // Skip SEM_FAILED (null pointer constant)
            "SEM_FAILED" => true,
            // Skip MAP_FAILED
            "MAP_FAILED" => true,
            _ => false,
        }
    });

    cfg.skip_fn(|func| {
        let name = func.ident();
        match name {
            // Skip functions not from QuRT POSIX headers we're testing
            "strlen" | "strcpy" | "strncpy" | "strcat" | "strncat" | "strcmp" | "strncmp"
            | "strcoll" | "strxfrm" | "strchr" | "strrchr" | "strspn" | "strcspn" | "strpbrk"
            | "strstr" | "strtok" | "strerror" | "memchr" | "memcmp" | "memcpy" | "memmove"
            | "memset" => true,
            // Skip ctype functions
            "isalnum" | "isalpha" | "iscntrl" | "isdigit" | "isgraph" | "islower" | "isprint"
            | "ispunct" | "isspace" | "isupper" | "isxdigit" | "tolower" | "toupper" => true,
            // Skip stdio functions
            "fopen" | "freopen" | "fclose" | "fflush" | "fread" | "fwrite" | "fgetc" | "fputc"
            | "getchar" | "putchar" | "ungetc" | "fgets" | "fputs" | "gets" | "puts" | "printf"
            | "fprintf" | "sprintf" | "snprintf" | "vprintf" | "vfprintf" | "vsprintf"
            | "vsnprintf" | "scanf" | "fscanf" | "sscanf" | "fseek" | "ftell" | "rewind"
            | "fgetpos" | "fsetpos" | "clearerr" | "feof" | "ferror" | "perror" | "remove"
            | "rename" | "tmpfile" | "tmpnam" | "setvbuf" | "setbuf" => true,
            // Skip stdlib functions
            "malloc" | "calloc" | "realloc" | "free" | "abort" | "exit" | "atexit" | "getenv"
            | "setenv" | "unsetenv" | "atoi" | "atol" | "atoll" | "strtol" | "strtoul"
            | "strtoll" | "strtoull" | "strtod" | "strtof" | "rand" | "srand" | "qsort"
            | "bsearch" | "abs" | "labs" | "llabs" | "div" | "ldiv" | "lldiv" => true,
            // Skip unistd functions: QuRT has no standard unistd.h in its POSIX
            // headers; these are declared via sys/types.h -> hooks/unistd.h or the
            // toolchain's own sys/unistd.h, neither of which ctest traverses.
            "access" | "close" | "lseek" | "read" | "write" | "ftruncate" | "unlink" | "getcwd"
            | "rmdir" | "getpid" | "getppid" | "getpgid" | "getpgrp" | "getuid" | "geteuid"
            | "getgid" | "getegid" | "seteuid" | "setuid" | "setpgid" | "setpgrp" | "setsid"
            | "fsync" | "pathconf" | "sleep" | "sysconf" => true,
            // Skip dlfcn functions
            "dlopen" | "dlclose" | "dlsym" | "dlerror" => true,
            // Skip mman functions
            "mmap" | "munmap" | "mprotect" | "mlock" | "munlock" | "mlockall" | "munlockall"
            | "msync" => true,
            // Skip stat functions
            "stat" | "fstat" => true,
            // Skip time functions (some are in generic headers, not QuRT posix)
            "time" | "clock" | "difftime" | "mktime" | "gmtime" | "gmtime_r" | "localtime"
            | "localtime_r" | "asctime" | "asctime_r" | "ctime" | "ctime_r" | "strftime"
            | "strptime" | "nanosleep" | "tzset" => true,
            // Skip signal functions that use sigaction (it's a macro in QuRT)
            "sigaction" => true,
            // Skip signal functions from generic toolchain headers
            "signal" | "raise" => true,
            // Skip dir functions
            "opendir" | "readdir" | "closedir" | "mkdir" => true,
            // Skip aligned_alloc / posix_memalign
            "aligned_alloc" | "posix_memalign" => true,
            // Skip clock_getcpuclockid
            "clock_getcpuclockid" => true,
            // Skip sem_open/sem_close/sem_unlink
            "sem_open" | "sem_close" | "sem_unlink" => true,
            // Skip __errno_location (QuRT-specific)
            "__errno_location" => true,
            // Skip _sigaction (internal)
            "_sigaction" => true,
            // pthread_equal is a static inline in QuRT
            "pthread_equal" => true,
            // sigtimedwait is not in QuRT POSIX libraries
            "sigtimedwait" => true,
            _ => false,
        }
    });

    // Skip field checks for opaque types
    cfg.skip_struct_field(|s, f| {
        // pthread_attr_t bitfield can't be checked directly
        s.ident() == "pthread_attr_t" && f.ident() == "__bitfield"
    });

    cfg.skip_roundtrip(|_| true);

    cfg.build_test("../src/lib.rs", "ctest_output.rs");
}

/// Platform versions for checking expected support. These are extracted from headers so should be
/// accurate for the target we are building, rather than the host (which `uname` would provide).
static VERSIONS: LazyLock<Versions> = LazyLock::new(Versions::init_from_cc);

#[derive(Clone, Copy, Debug, Default)]
struct Versions {
    linux: Option<(u32, u32)>,
    glibc: Option<(u32, u32)>,
    dragonfly: Option<(u32, u32)>,
    freebsd: Option<(u32, u32)>,
    openbsd: Option<(u32, u32)>,
    netbsd: Option<(u32, u32)>,
    apple: Option<(u32, u32)>,
    emscripten: Option<(u32, u32, u32)>,
    wasi_sdk: Option<(u32, WasiVersion)>,
    /// Android API level (no minor version).
    android: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default)]
enum WasiVersion {
    #[default]
    P1,
    P2,
    P3,
}

impl Versions {
    fn init_from_cc() -> Self {
        let src = r#"
            #if defined(__linux__) && defined(__has_include)
            #if __has_include(<linux/version.h>)
            /* Newer headers define LINUX_VERSION_MAJOR and LINUX_VERSION_PATCHLEVEL.
             * Also supports older headers that provide only LINUX_VERSION_CODE. */
            #include "linux/version.h"
            #endif
            #endif

            /* Including a libc header will define __GLIBC__ */
            #include <stdio.h>

            #ifdef __GLIBC__
            /* Provides __GLIBC__, __GLIBC_MINOR__ (integers) */
            #include "gnu/libc-version.h"
            #endif

            #ifdef __ANDROID__
            /* The clang driver predefines __ANDROID_MIN_SDK_VERSION__ from the API level
             * in the target triple; including api-level.h ensures it is defined even on
             * toolchains that leave it to the header. */
            #include "android/api-level.h"
            #endif

            #if defined(__DragonFly__) \
                || defined(__FreeBSD__) \
                || defined(__NetBSD__) \
                || defined(__OpenBSD__)
            /* DragonFlyBSD: __DragonFly_version (Mmmmpp string, e.g. 600401)
             * FreeBSD: __FreeBSD_version (MMmmRxx string, e.g. 1600018)
             * NetBSD: __NetBSD_Version__ (MMmmrrpp00 string, e.g. 1001000000)
             * OpenBSD: OpenBSD (release date, e.g. 202510) and OpenBSDM_m (e.g. OpenBSD7_8)
             */
            #include "sys/param.h"
            #endif

            #if defined(__APPLE__)
            /* Apple: __MAC_OS_X_VERSION_MAX_ALLOWED __MAC_M_m (e.g. __MAC_26_5) */
            #include "Availability.h"
            #endif

            #ifdef __EMSCRIPTEN__
            /* Provides __EMSCRIPTEN_major__, __EMSCRIPTEN_minor__, __EMSCRIPTEN_tiny__ */
            #include "emscripten/version.h"
            #endif

            #if __has_include(<wasi/version.h>)
            /* provides __wasi_sdk_major__, __wasi_sdk_version__ */
            #include <wasi/version.h>
            #endif
        "#;

        let mut ret = Versions::default();

        let compiler = cc::Build::new().get_compiler();

        if !(compiler.is_like_gnu() || compiler.is_like_clang()) {
            println!("cargo:warning=unsupported compiler for version detection, skipping");
            return ret;
        }

        // `-dM -E` invokes the preprocessor and prints all `#define`s. `cc` automatically
        // sets target-specific flags.
        let mut cmd = compiler.to_command();
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .args(["-dM", "-E", "-"]);
        let mut child = cmd.spawn().expect("failed to spawn compiler");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(src.as_bytes())
            .expect("failed to send stdin");
        let out = child.wait_with_output().expect("failed to wait on child");
        let out = String::from_utf8_lossy(&out.stdout);

        // Allow spaces everywhere so we match things like `\n  # define foo bar \n`.
        let re = Regex::new(r"^\s*#\s*define\s+(\w+)\s+(.*?)\s*$").unwrap();
        let obsd_re = Regex::new(r"^OpenBSD(\d+)_(\d+)$").unwrap();
        let apple_re = Regex::new(r"^__[A-Z]*_(\d+)_(\d+)").unwrap();

        let mut linux_version = linux_version::LinuxVersion::default();

        for line in out.lines() {
            let Some(caps) = re.captures(line) else {
                continue;
            };
            let name = &caps[1];
            let value = &caps[2];

            match name {
                "LINUX_VERSION_CODE" | "LINUX_VERSION_MAJOR" | "LINUX_VERSION_PATCHLEVEL" => {
                    linux_version.parse_macro(name, value);
                }
                "__GLIBC__" => ret.glibc.get_or_insert_default().0 = value.parse().unwrap(),
                "__GLIBC_MINOR__" => ret.glibc.get_or_insert_default().1 = value.parse().unwrap(),
                // Clang 12+ predefines the target API level here as a plain integer.
                // Every NDK wrapper we build with carries an API level, so parse it like
                // the other version macros above and let a missing value fail loudly at
                // the unwrap in `test_android` rather than silently skipping tests.
                "__ANDROID_MIN_SDK_VERSION__" => ret.android = Some(value.parse().unwrap()),
                "__MAC_OS_X_VERSION_MAX_ALLOWED"
                | "__IPHONE_OS_VERSION_MAX_ALLOWED"
                | "__WATCH_OS_VERSION_MAX_ALLOWED"
                | "__TV_OS_VERSION_MAX_ALLOWED"
                | "__VISION_OS_VERSION_MAX_ALLOWED" => {
                    let caps = apple_re.captures(value).unwrap();
                    let major: u32 = caps[1].parse().unwrap();
                    let minor: u32 = caps[2].parse().unwrap();
                    // Override any previous value.
                    //
                    // (`__IPHONE_OS_VERSION_MAX_ALLOWED` is defined first,
                    // and is set on watchOS, tvOS and visionOS too).
                    ret.apple = Some((major, minor));
                }
                "__DragonFly_version" => {
                    // DragonFly's __DragonFly_version uses major * 100_000 + minor * 100.
                    let version = value.parse::<u32>().unwrap();
                    let major = version / 100_000;
                    let minor = (version % 100_000) / 100;
                    ret.dragonfly = Some((major, minor));
                }
                "__FreeBSD_version" => {
                    // Format: MmmRxx where M is major (possibly multi-digit), mm is minor, R
                    // indicates release status, xx is some sequence.
                    let major: u32 = value[..(value.len() - 5)].parse().unwrap();
                    let minor: u32 = value[(value.len() - 5)..(value.len() - 3)].parse().unwrap();
                    ret.freebsd = Some((major, minor));
                }
                "__NetBSD_Version__" => {
                    // Format: MMmmrrpp00 where M is major (possibly multi-digit), mm is minor, r
                    // and p are patch level.
                    let major: u32 = value[..(value.len() - 8)].parse().unwrap();
                    let minor: u32 = value[(value.len() - 8)..(value.len() - 6)].parse().unwrap();
                    ret.netbsd = Some((major, minor));
                }
                x if obsd_re.is_match(x) => {
                    let caps = obsd_re.captures(name).expect("is_match checked");
                    let major: u32 = caps[1].parse().unwrap();
                    let minor: u32 = caps[2].parse().unwrap();
                    ret.openbsd = Some((major, minor));
                }
                // Versions before 5.0.1 define the lowercase names as integers; 5.0.1 and
                // later define the uppercase names as integers and the lowercase names as
                // non-integer aliases of them.
                "__EMSCRIPTEN_major__" | "__EMSCRIPTEN_MAJOR__" => {
                    if let Ok(v) = value.parse() {
                        ret.emscripten.get_or_insert_default().0 = v;
                    }
                }
                "__EMSCRIPTEN_minor__" | "__EMSCRIPTEN_MINOR__" => {
                    if let Ok(v) = value.parse() {
                        ret.emscripten.get_or_insert_default().1 = v;
                    }
                }
                "__EMSCRIPTEN_tiny__" | "__EMSCRIPTEN_TINY__" => {
                    if let Ok(v) = value.parse() {
                        ret.emscripten.get_or_insert_default().2 = v;
                    }
                }
                "__wasi_sdk_major__" => {
                    ret.wasi_sdk.get_or_insert_default().0 = value.parse().unwrap()
                }
                "__wasip1__" => ret.wasi_sdk.get_or_insert_default().1 = WasiVersion::P1,
                "__wasip2__" => ret.wasi_sdk.get_or_insert_default().1 = WasiVersion::P2,
                "__wasip3__" => ret.wasi_sdk.get_or_insert_default().1 = WasiVersion::P3,
                _ => (),
            }
        }

        ret.linux = linux_version.get();

        println!("cargo:warning=detected versions: {ret:?}");
        ret
    }
}

/// Return true if the env is set to a value other than `0`.
fn env_flag(key: &str) -> bool {
    match env::var(key) {
        Ok(x) if x == "0" => false,
        Err(VarError::NotPresent) => false,
        Err(VarError::NotUnicode(_)) => panic!("non-unicode var for `{key}`"),
        Ok(_) => true,
    }
}
