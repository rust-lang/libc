#![allow(clippy::declare_interior_mutable_const)]

use core::mem::ManuallyDrop;
use core::ptr;
use core::sync::atomic::*;

use crate::prelude::*;
use crate::*;

cfg_if! {
    if #[cfg(target_arch = "aarch64")] {
        mod aarch64;
        pub use aarch64::*;
    } else if #[cfg(target_arch = "x86_64")] {
        mod x86_64;
        pub use x86_64::*;
    }
}

pub type wchar_t = c_int;
pub type errno_t = c_int;

// libc/bsdstdlib.h

extern "C" {
    pub fn arc4random() -> u32;
    pub fn arc4random_buf(buf: *mut c_void, size: size_t);
    pub fn arc4random_uniform(l: u32) -> u32;

    pub fn strtonum(
        nptr: *const c_char,
        minval: c_longlong,
        maxval: c_longlong,
        errstr: *mut *const c_char,
    ) -> c_longlong;
}

// libc/calls/calls.h
pub const NSIG: usize = 64;

pub const SEEK_SET: c_int = 0;
pub const SEEK_CUR: c_int = 1;
pub const SEEK_END: c_int = 2;
pub const __WALL: c_int = 0x40000000;
pub const __WCLONE: c_int = u32_cast_int(0x80000000);

pub const MAP_FAILED: *mut c_void = !0 as *mut c_void;

pub type sig_atomic_t = c_int;

f! {
    pub const safe fn WEXITSTATUS(status: c_int) -> c_int {
        status >> 8
    }

    pub const safe fn WTERMSIG(status: c_int) -> c_int {
        status & 0x7f
    }

    pub const safe fn WSTOPSIG(status: c_int) -> c_int {
        (status & 0xff00) >> 8
    }

    pub const safe fn WIFEXITED(status: c_int) -> bool {
        WTERMSIG(status) == 0
    }

    pub const safe fn WIFSTOPPED(status: c_int) -> bool {
        (status & 0xff) == 0x7f
    }

    pub const safe fn WIFSIGNALED(status: c_int) -> bool {
        ((((status & 0x7F) + 1) as c_schar) >> 1) > 0
    }

    pub const safe fn WCOREDUMP(status: c_int) -> bool {
        (status & 0x80) != 0
    }

    pub const safe fn WIFCONTINUED(status: c_int) -> bool {
        (status & 0xffff) == 0xffff
    }

    pub const safe fn W_STOPCODE(sig: c_int) -> c_int {
        (sig << 8) | 0x7f
    }
}

extern "C" {
    pub fn dup3(oldfd: c_int, newfd: c_int, flags: c_int) -> c_int;
    pub fn faccessat(dirfd: c_int, pathname: *const c_char, mode: c_int, flags: c_int) -> c_int;
    pub fn fdatasync(fd: c_int) -> c_int;
    pub fn fexecve(fd: c_int, argv: *const *mut c_char, envp: *const *mut c_char) -> c_int;
    pub fn getdomainname(name: *mut c_char, len: size_t) -> c_int;
    pub fn getloadavg(loadavg: *mut c_double, nelem: c_int) -> c_int;
    pub fn getpriority(which: c_int, who: c_uint) -> c_int;
    pub fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub fn issetugid() -> c_int;
    pub fn lchmod(path: *const c_char, mode: c_uint) -> c_int;
    pub fn mincore(addr: *mut c_void, len: size_t, vec: *mut c_uchar) -> c_int;
    pub fn pipe2(fds: *mut c_int, flags: c_int) -> c_int;
    pub fn posix_fadvise(fd: c_int, offset: i64, len: i64, advise: c_int) -> c_int;
    pub fn posix_madvise(addr: *mut c_void, len: u64, advice: c_int) -> c_int;
    pub fn reboot(mode: c_int) -> c_int;
    pub fn setfsgid(gid: c_uint) -> c_int;
    pub fn setfsuid(uid: c_uint) -> c_int;
    pub fn setgroups(ngroups: c_int, ptr: *const c_uint) -> c_int;
    pub fn setpgrp() -> pid_t;
    pub fn setpriority(which: c_int, who: c_uint, prio: c_int) -> c_int;
    pub fn shm_open(name: *const c_char, oflag: c_int, mode: c_uint) -> c_int;
    pub fn shm_unlink(name: *const c_char) -> c_int;
    pub fn sigignore(sig: c_int) -> c_int;
    pub fn siginterrupt(sig: c_int, flag: c_int) -> c_int;
    // pub fn vfork() -> c_int; needs returns_twice
    pub fn clock() -> i64;
    pub fn copy_file_range(
        infd: c_int,
        inoffp: *mut i64,
        outfd: c_int,
        outoffp: *mut i64,
        len: size_t,
        flags: c_uint,
    ) -> ssize_t;
    pub fn ualarm(usecs: c_uint, interval: c_uint) -> c_uint;
    pub fn sync();

    pub fn madvise(addr: *mut c_void, len: size_t, advice: c_int) -> c_int;
    pub fn closefrom(lowfd: c_int);

    pub fn syncfs(fd: c_int) -> c_int;
    pub fn prctl(option: c_int, ...) -> c_int;
    pub fn gettid() -> c_int;
    pub fn setresgid(rgid: c_uint, egid: c_uint, sgid: c_uint) -> c_int;
    pub fn setresuid(ruid: c_uint, euid: c_uint, suid: c_uint) -> c_int;
    pub fn getresgid(rgid: *mut c_uint, egid: *mut c_uint, sgid: *mut c_uint) -> c_int;
    pub fn getresuid(ruid: *mut c_uint, euid: *mut c_uint, suid: *mut c_uint) -> c_int;
    #[must_use]
    pub fn get_current_dir_name() -> *mut c_char;
    pub fn splice(
        fd_in: c_int,
        off_in: *mut i64,
        fd_out: c_int,
        off_out: *mut i64,
        len: size_t,
        flags: c_uint,
    ) -> ssize_t;
    pub fn execvpe(
        file: *const c_char,
        argv: *const *const c_char,
        envp: *const *const c_char,
    ) -> c_int;
    pub fn euidaccess(pathname: *const c_char, mode: c_int) -> c_int;
    pub fn eaccess(pathname: *const c_char, mode: c_int) -> c_int;
    pub fn getcpu(cpu: *mut c_uint, node: *mut c_uint) -> c_int;
    pub fn close_range(first: c_uint, last: c_uint, flags: c_uint) -> c_int;
    #[link_name = "__commandv"]
    pub fn commandv(name: *const c_char, pathbuf: *mut c_char, pathbufsz: size_t) -> *mut c_char;
    pub fn __clone(
        func: *mut c_void,
        stk: *mut c_void,
        stksz: size_t,
        flags: c_int,
        arg: *mut c_void,
        ptid: *mut c_void,
        tls: *mut c_void,
        ctid: *mut c_void,
    ) -> c_int;
    pub fn __getcwd(buf: *mut c_char, size: size_t) -> c_int;
    #[link_name = "__makedirs"]
    pub fn makedirs(path: *const c_char, mode: c_uint) -> c_int;
    pub fn pivot_root(new_root: *const c_char, put_old: *const c_char) -> c_int;
    pub fn pledge(promises: *const c_char, execpromises: *const c_char) -> c_int;
    pub fn seccomp(operation: c_uint, flags: c_uint, args: *mut c_void) -> c_int;
    pub fn sys_iopl(level: c_int) -> c_int;
    pub fn sys_ioprio_get(which: c_int, who: c_int) -> c_int;
    pub fn sys_ioprio_set(which: c_int, who: c_int, ioprio: c_int) -> c_int;
    pub fn sys_mlock(addr: *const c_void, len: size_t) -> c_int;
    pub fn sys_mlock2(addr: *const c_void, len: size_t, flags: c_int) -> c_int;
    pub fn sys_mlockall(flags: c_int) -> c_int;
    pub fn sys_munlock(addr: *const c_void, len: size_t) -> c_int;
    pub fn sys_munlockall() -> c_int;
    pub fn sys_personality(persona: u64) -> c_int;
    pub fn sysctl(
        name: *mut c_int,
        namelen: c_uint,
        oldp: *mut c_void,
        oldlenp: *mut size_t,
        newp: *mut c_void,
        newlen: size_t,
    ) -> c_int;
    pub fn sysctlbyname(
        name: *const c_char,
        oldp: *mut c_void,
        oldlenp: *mut size_t,
        newp: *mut c_void,
        newlen: size_t,
    ) -> c_int;
    pub fn sysctlnametomib(sname: *const c_char, name: *mut c_int, namelenp: *mut size_t) -> c_int;
    #[link_name = "__tmpfd"]
    pub fn tmpfd() -> c_int;
    pub fn unveil(path: *const c_char, permissions: *const c_char) -> c_int;
    #[link_name = "__copyfd"]
    pub fn copyfd(r#in: c_int, out: c_int, n: size_t) -> ssize_t;
    pub fn readansi(fd: c_int, p: *mut c_char, n: size_t) -> ssize_t;
    pub fn tinyprint(fd: c_int, s: *const c_char, ...) -> ssize_t;
    pub fn shm_path_np(name: *const c_char, buf: *mut c_char);
}

pub use crate::{
    lockf as lockf64,
    lseek as lseek64,
    pread as pread64,
    pwrite as pwrite64,
    truncate as truncate64,
};

// libc/calls/ipc.h

pub const IPC_PRIVATE: key_t = 0;
pub const IPC_RMID: key_t = 0;
pub const IPC_SET: key_t = 1;
pub const IPC_STAT: key_t = 2;
pub const IPC_INFO: key_t = 3;
pub const IPC_CREAT: key_t = 0o1000;
pub const IPC_EXCL: key_t = 0o2000;
pub const IPC_NOWAIT: key_t = 0o4000;

extern "C" {
    pub fn ftok(pathname: *const c_char, proj_id: c_int) -> crate::key_t;
}

// libc/calls/makedev.h
unsafe extern "C" {
    pub safe fn major(dev: u64) -> u32;
    pub safe fn minor(dev: u64) -> u32;
    pub safe fn makedev(major: u32, minor: u32) -> u64;
}

// libc/calls/mount.h
extern "C" {
    pub fn mount(
        src: *const c_char,
        target: *const c_char,
        fstype: *const c_char,
        flags: c_ulong,
        data: *const c_void,
    ) -> c_int;
    pub fn unmount(target: *const c_char, arg: c_int) -> c_int;

    pub fn umount(target: *const c_char) -> c_int;
    pub fn umount2(target: *const c_char, flags: c_int) -> c_int;
}

// libc/calls/siginfo.h

s_no_extra_traits! {
    pub struct siginfo {
        pub si_signo: i32,
        pub si_errno: i32,
        pub si_code: i32,
        // FIXME: anonymous union
        __ignoreme: [i64; 14],
    }
}

pub use self::siginfo as siginfo_t;

extern "C" {
    pub fn __minicrash(sig: c_int, si: *mut siginfo_t, arg: *mut c_void);
    pub fn __is_stack_overflow(si: *mut siginfo_t, arg: *mut c_void) -> c_char;
}

// libc/calls/sigtimedwait.h
extern "C" {
    pub fn sigwait(set: *const sigset_t, sig: *mut c_int) -> c_int;
    pub fn sigtimedwait(
        set: *const sigset_t,
        opt_info: *const siginfo_t,
        opt_timeout: *const timespec,
    ) -> c_int;
    pub fn sigwaitinfo(mask: *const sigset_t, si: *mut siginfo_t) -> c_int;
}

// libc/calls/struct/cpuset.h

s! {
    pub struct cpu_set_t {
        __bits: [u64; 16],
    }
}

extern "C" {
    pub fn sched_getcpu() -> c_int;
    pub fn sched_getaffinity(pid: c_int, cpusetsize: size_t, cpuset: *mut cpu_set_t) -> c_int;
    pub fn sched_setaffinity(pid: c_int, cpusetsize: size_t, cpuset: *const cpu_set_t) -> c_int;
}

f! {
    pub unsafe fn CPU_SET(i: usize, s: &mut cpu_set_t) -> () {
        s.__bits[i / 64] |= 1 << (i % 64)
    }

    pub unsafe fn CPU_CLR(i: usize, s: &mut cpu_set_t) -> () {
        s.__bits[i / 64] &= !(1 << (i % 64))
    }

    pub unsafe fn CPU_ISSET(i: usize, s: &cpu_set_t) -> bool {
        (s.__bits[i / 64] & (1 << (i % 64))) != 0
    }

    pub unsafe fn CPU_ZERO(set: &mut cpu_set_t) -> () {
        set.__bits.fill(0);
    }

    pub unsafe fn CPU_COUNT(set: &cpu_set_t) -> c_int {
        set.__bits.iter().map(|b| b.count_ones()).sum::<u32>() as c_int
    }

    pub unsafe fn CPU_EQUAL(x: &cpu_set_t, y: &cpu_set_t) -> bool {
        x.__bits == y.__bits
    }

    pub unsafe fn CPU_AND(d: &mut cpu_set_t, x: &cpu_set_t, y: &cpu_set_t) -> () {
        for i in 0..d.__bits.len() {
            d.__bits[i] = x.__bits[i] & y.__bits[i];
        }
    }

    pub unsafe fn CPU_OR(d: &mut cpu_set_t, x: &cpu_set_t, y: &cpu_set_t) -> () {
        for i in 0..d.__bits.len() {
            d.__bits[i] = x.__bits[i] | y.__bits[i];
        }
    }

    pub unsafe fn CPU_XOR(d: &mut cpu_set_t, x: &cpu_set_t, y: &cpu_set_t) -> () {
        for i in 0..d.__bits.len() {
            d.__bits[i] = x.__bits[i] ^ y.__bits[i];
        }
    }

    pub unsafe fn CPU_COUNT_S(size: usize, set: &cpu_set_t) -> c_int {
        set.__bits[..(size / size_of_val(&set.__bits[0]))]
            .iter()
            .map(|b| b.count_ones())
            .sum::<u32>() as c_int
    }

    pub unsafe fn CPU_ALLOC_SIZE(n: c_int) -> size_t {
        ((((n as isize) + (8 * size_of::<c_long>() as isize - 1))
            & -(8 * size_of::<c_long>() as isize))
            / size_of::<c_long>() as isize) as size_t
    }
}

// libc/calls/struct/dirent.h
s! {
    pub struct dirent {
        pub d_ino: u64,
        pub d_off: i64,
        pub d_reclen: u16,
        pub d_type: u8,
        pub d_name: [c_char; 256],
    }
}

extern "C" {
    pub fn dirfd(dirp: *mut DIR) -> c_int;
    pub fn telldir(dirp: *mut DIR) -> c_long;
    pub fn seekdir(dirp: *mut DIR, loc: c_long);
}

// libc/calls/struct/flock.h

s! {
    pub struct flock {
        pub l_type: i16,
        pub l_whence: i16,
        pub l_start: i64,
        pub l_len: i64,
        pub l_pid: i32,
        pub l_sysid: i32,
    }
}

// libc/calls/struct/fsid.h

s! {
    pub struct fsid_t {
        __val: [u32; 2],
    }
}

// libc/calls/struct/iovec.h
extern "C" {
    pub fn preadv(fd: c_int, iov: *const iovec, iovcnt: c_int, offset: i64) -> ssize_t;
    pub fn pwritev(fd: c_int, iov: *const iovec, iovcnt: c_int, offset: i64) -> ssize_t;
    pub fn readv(fd: c_int, iov: *const iovec, iovcnt: c_int) -> ssize_t;
    pub fn writev(fd: c_int, iov: *const iovec, iovcnt: c_int) -> ssize_t;
}

// libc/calls/struct/itimerval.h
extern "C" {
    pub fn getitimer(which: c_int, curr_value: *mut itimerval) -> c_int;
    pub fn setitimer(which: c_int, new_value: *const itimerval, old_value: *mut itimerval)
        -> c_int;
}

// libc/calls/struct/rlimit.h

pub const RLIMIT_CPU: c_int = 0;
pub const RLIMIT_FSIZE: c_int = 1;
pub const RLIMIT_DATA: c_int = 2;
pub const RLIMIT_STACK: c_int = 3;
pub const RLIMIT_CORE: c_int = 4;
pub const RLIMIT_RSS: c_int = 5;
pub const RLIMIT_NPROC: c_int = 6;
pub const RLIMIT_NOFILE: c_int = 7;
pub const RLIMIT_MEMLOCK: c_int = 8;
pub const RLIMIT_AS: c_int = 9;
pub const RLIM_NLIMITS: rlim_t = 10;

pub const RLIM_INFINITY: rlim_t = !0;
pub use self::{
    RLIM_INFINITY as RLIM_SAVED_CUR,
    RLIM_INFINITY as RLIM_SAVED_MAX,
};

extern "C" {
    pub fn getrlimit(resource: c_int, rlim: *mut rlimit) -> c_int;
    pub fn setrlimit(resource: c_int, rlim: *const rlimit) -> c_int;
}

// libc/calls/struct/rusage.h
extern "C" {
    pub fn wait3(opt_out_wstatus: *mut c_int, options: c_int, opt_out_rusage: *mut rusage)
        -> c_int;
    pub fn wait4(
        pid: c_int,
        opt_out_wstatus: *mut c_int,
        options: c_int,
        opt_out_rusage: *mut rusage,
    ) -> c_int;
    pub fn rusage_add(x: *mut rusage, y: *const rusage);
}

// libc/calls/struct/sched_param.h
s! {
    pub struct sched_param {
        sched_priority: i32,
    }
}

extern "C" {
    pub fn sched_get_priority_max(policy: c_int) -> c_int;
    pub fn sched_get_priority_min(policy: c_int) -> c_int;
    pub fn sched_getparam(pid: c_int, param: *mut sched_param) -> c_int;
    pub fn sched_getscheduler(pid: c_int) -> c_int;
    pub fn sched_rr_get_interval(pid: c_int, tp: *mut timespec) -> c_int;
    pub fn sched_setparam(pid: c_int, param: *const sched_param) -> c_int;
    pub fn sched_setscheduler(pid: c_int, policy: c_int, param: *const sched_param) -> c_int;
}

// libc/calls/struct/sigaction.h

pub type sigaction_f = Option<unsafe extern "C" fn(c_int, *mut siginfo_t, *mut c_void)>;

s_no_extra_traits! {
    pub struct sigaction {
        // FIXME anonymous union
        pub sa_handler: Option<unsafe extern "C" fn(c_int)>,
        pub sa_flags: u32,
        pub sa_restorer: Option<unsafe extern "C" fn()>,
        pub sa_mask: sigset_t,
    }
}

// libc/calls/struct/sigaltstack.h

s! {
    pub struct sigaltstack {
        pub ss_sp: *mut c_void,
        pub ss_flags: c_int,
        pub ss_size: size_t,
    }
}

pub type stack_t = sigaltstack;

extern "C" {
    pub fn sigaltstack(neu: *const sigaltstack, old: *mut sigaltstack) -> c_int;
}

// libc/calls/struct/sigset.h
pub type sigset_t = u64;

extern "C" {
    pub fn sigandset(set: *mut sigset_t, x: *const sigset_t, y: *const sigset_t) -> c_int;
    pub fn sigorset(set: *mut sigset_t, x: *const sigset_t, y: *const sigset_t) -> c_int;
    pub fn sigisemptyset(set: *const sigset_t) -> c_int;
    pub fn sigcountset(set: *const sigset_t) -> c_int;
    pub fn sigsuspend(ignore: *const sigset_t) -> c_int;
}

// libc/calls/struct/stat.h
s! {
    pub struct stat {
        pub st_dev: u64,
        pub st_ino: u64,
        pub st_nlink: u64,
        pub st_mode: u32,
        pub st_uid: u32,
        pub st_gid: u32,
        pub st_flags: u32,
        pub st_rdev: u64,
        pub st_size: i64,
        pub st_blksize: i64,
        pub st_blocks: i64,
        pub st_atim: timespec,
        pub st_mtim: timespec,
        pub st_ctim: timespec,
        pub st_birthtim: timespec,
        pub st_gen: u64,
    }
}

// libc/calls/struct/statfs.h

s! {
    pub struct statfs {
        pub f_type: i64,
        pub f_bsize: i64,
        pub f_blocks: i64,
        pub f_bfree: i64,
        pub f_bavail: i64,
        pub f_files: i64,
        pub f_ffree: i64,
        pub f_fsid: fsid_t,
        pub f_namelen: i64,
        pub f_frsize: i64,
        pub f_flags: i64,
        pub f_spare: [i64; 4],
        pub f_owner: u32,
        pub f_fstypename: [c_char; 16],
    }
}

extern "C" {
    pub fn statfs(path: *const c_char, buf: *mut statfs) -> c_int;
    pub fn fstatfs(fd: c_int, buf: *mut statfs) -> c_int;
}

// libc/calls/struct/statvfs.h

s! {
    pub struct statvfs {
        pub f_bsize: c_ulong,
        pub f_frsize: c_ulong,
        pub f_blocks: u64,
        pub f_bfree: u64,
        pub f_bavail: u64,
        pub f_files: u64,
        pub f_ffree: u64,
        pub f_favail: u64,
        pub f_fsid: c_ulong,
        pub f_flag: c_ulong,
        pub f_namemax: c_ulong,
    }
}

// libc/calls/struct/sysinfo.h

s! {
    pub struct sysinfo {
        pub uptime: i64,
        pub loads: [u64; 3],
        pub totalram: u64,
        pub freeram: u64,
        pub sharedram: u64,
        pub bufferram: u64,
        pub totalswap: u64,
        pub freeswap: u64,
        pub procs: u16,
        __ignore1: i16,
        __ignore2: i32,
        pub totalhigh: u64,
        pub freehigh: u64,
        pub mem_unit: u32,
    }
}

unsafe extern "C" {
    pub fn sysinfo(info: *mut sysinfo) -> c_int;
}

// libc/calls/struct/termios.h

pub const NCCS: usize = 20;

s! {
    pub struct termios {
        pub c_iflag: u32,
        pub c_oflag: u32,
        pub c_cflag: u32,
        pub c_lflag: u32,
        pub c_cc: [u8; NCCS],
        _c_ispeed: u32,
        _c_ospeed: u32,
    }
}

// libc/calls/struct/timespec.h

extern "C" {
    pub fn clock_getres(clk_id: c_int, tp: *mut timespec) -> c_int;
    pub fn clock_gettime(clk_id: c_int, tp: *mut timespec) -> c_int;
    pub fn clock_settime(clk_id: c_int, tp: *const timespec) -> c_int;
    pub fn clock_nanosleep(
        clk_id: c_int,
        flags: c_int,
        rqtp: *const timespec,
        rmtp: *mut timespec,
    ) -> c_int;
    pub fn futimens(fd: c_int, times: *const timespec) -> c_int;
    pub fn utimensat(
        dirfd: c_int,
        path: *const c_char,
        times: *const timespec,
        flag: c_int,
    ) -> c_int;
    pub fn timespec_getres(ts: *mut timespec, base: c_int) -> c_int;
    pub fn timespec_get(ts: *mut timespec, base: c_int) -> c_int;
}

// libc/calls/struct/timeval.h
extern "C" {
    pub fn futimes(fd: c_int, times: *const timeval) -> c_int;
    pub fn futimesat(fd: c_int, path: *const c_char, times: *const timeval) -> c_int;
    pub fn gettimeofday(tp: *mut timeval, tz: *mut timezone) -> c_int;
    pub fn settimeofday(tp: *const timeval, tz: *const timezone) -> c_int;
    pub fn lutimes(file: *const c_char, times: *const timeval) -> c_int;
}

// libc/calls/struct/struct/utsname.h
pub const SYS_NMLN: usize = 150;

s! {
    pub struct utsname {
        pub sysname: [c_char; SYS_NMLN],
        pub nodename: [c_char; SYS_NMLN],
        pub release: [c_char; SYS_NMLN],
        pub version: [c_char; SYS_NMLN],
        pub machine: [c_char; SYS_NMLN],
        pub domainname: [c_char; SYS_NMLN],
    }
}

extern "C" {
    pub fn uname(buf: *mut utsname) -> c_int;
}

// libc/calls/termios.h

extern "C" {
    pub fn openpty(
        amaster: *mut c_int,
        aslave: *mut c_int,
        name: *mut c_char,
        termp: *mut termios,
        winp: *mut winsize,
    ) -> c_int;

    pub fn forkpty(
        amaster: *mut c_int,
        name: *mut c_char,
        termp: *const termios,
        winp: *const winsize,
    ) -> c_int;
    pub fn ptsname_r(fd: c_int, buf: *mut c_char, buflen: size_t) -> errno_t;

    pub fn tcsetsid(fd: c_int, pid: c_int) -> c_int;
    pub fn tcsetwinsize(fd: c_int, ws: *const winsize) -> c_int;
    pub fn tcgetwinsize(fd: c_int, ws: *mut winsize) -> c_int;
}

// libc/calls/weirdtypes.h

pub type blkcnt_t = i64;
pub type clock_t = i64;
pub type dev_t = u64;
pub type fsblkcnt_t = u64;
pub type fsfilcnt_t = i64;
pub type id_t = i32;
pub type ino_t = u64;
pub type key_t = i32;
pub type loff_t = i64;
pub type mode_t = u32;
pub type nfds_t = u64;
pub type off_t = i64;
pub type register_t = i64;
pub type sa_family_t = u16;
pub type socklen_t = u32;
pub type speed_t = u32;
pub type suseconds_t = i64;
pub type useconds_t = u64;
pub type syscall_arg_t = i64;
pub type tcflag_t = u32;
pub type time_t = i64;
pub type timer_t = *mut c_void;
pub type rlim_t = u64;
pub type clockid_t = i32;
pub type caddr_t = *mut c_char;

pub use crate::{
    blkcnt_t as blkcnt64_t,
    dirent as dirent64,
    flock as flock64,
    fsfilcnt_t as fsfilcnt64_t,
    fstat as fstat64,
    fstatat as fstatat64,
    fstatfs as fstatfs64,
    fstatvfs as fstatvfs64,
    getrlimit as getrlimit64,
    ino_t as ino64_t,
    lstat as lstat64,
    mmap as mmap64,
    off_t as off64_t,
    open as open64,
    openat as openat64,
    posix_fadvise as posix_fadvise64,
    readdir as readdir64,
    readdir_r as readdir64_r,
    rlim_t as rlim64_t,
    rlimit as rlimit64,
    sendfile as sendfile64,
    setrlimit as setrlimit64,
    stat as stat64,
    statfs as statfs64,
    statvfs as statvfs64,
    F_GETLK as F_GETLK64,
    F_SETLK as F_SETLK64,
    F_SETLKW as F_SETLKW64,
    RLIM_INFINITY as RLIM64_INFINITY,
    RLIM_SAVED_CUR as RLIM64_SAVED_CUR,
    RLIM_SAVED_MAX as RLIM64_SAVED_MAX,
};

// libc/cosmo.h

extern "C" {
    pub fn cosmo_once(once: *const AtomicU32, init: Option<unsafe extern "C" fn()>) -> errno_t;

    pub fn cosmo_cpu_count() -> c_int;
    pub fn cosmo_warmup_directory(path: *const c_char, isrecursive: c_int);
    pub fn systemvpe(
        prog: *const c_char,
        argv: *const *mut c_char,
        envp: *const *mut c_char,
    ) -> c_int;
    pub fn GetProgramExecutableName() -> *mut c_char;
    pub fn IsLinuxModern() -> i32;
    pub fn AssertNoLocksAreHeld();
    pub fn CheckForMemoryLeaks();
    pub fn cosmo_entropy(p: *const c_char, n: size_t) -> c_double;

    pub fn cosmo_demangle(buf: *mut c_char, org: *const c_char, buflen: size_t) -> c_int;
    pub fn cosmo_is_mangled(org: *const c_char) -> c_int;

    pub fn cosmo_args(path: *const c_char, argv: *mut *mut *mut c_char) -> c_int;

    pub fn cosmo_futex_wake(w: *mut AtomicI32, count: c_int, pshare: c_char) -> c_int;
    pub fn cosmo_futex_wait(
        w: *mut AtomicI32,
        expect: c_int,
        pshare: c_char,
        clock: c_int,
        abstime: *const timespec,
    ) -> c_int;

    pub fn cosmo_permalloc(size: size_t) -> *mut c_void;

    pub fn cosmo_stack_alloc(
        inout_stacksize: *mut size_t,
        inout_guardsize: *mut size_t,
        out_stackaddr: *mut *mut c_void,
    ) -> errno_t;

    pub fn cosmo_stack_free(
        stackaddr: *mut c_void,
        stacksize: size_t,
        guardsize: size_t,
    ) -> errno_t;
    pub fn cosmo_stack_clear();
    pub fn cosmo_stack_setmaxstacks(maxstacks: c_int);
    pub fn cosmo_stack_getmaxstacks() -> c_int;

    pub fn __deadlock_check(lock: *mut c_void, notrap: c_int) -> c_int;
    pub fn __deadlock_tracked(lock: *mut c_void) -> c_int;
    pub fn __deadlock_record(lock: *mut c_void, notrap: c_int);
    pub fn __deadlock_track(lock: *mut c_void, notrap: c_int);
    pub fn __deadlock_untrack(lock: *mut c_void);

    pub fn cosmo_leak_track(p: *mut c_void) -> *mut c_void;
    pub fn cosmo_leak_untrack(p: *mut c_void) -> *mut c_void;
    pub fn cosmo_leak_finalize();
    pub fn cosmo_leak_print(sel: Option<unsafe extern "C" fn(*mut c_void) -> c_int>) -> c_int;
}

// libc/dce.h

// FIXME account for `Supports*`

f! {
    pub safe fn IsLinux() -> bool {
        (__hostos & 1) != 0
    }

    pub safe fn IsMetal() -> bool {
        (__hostos & 2) != 0
    }

    pub safe fn IsWindows() -> bool {
        (__hostos & 4) != 0
    }

    pub safe fn IsXnu() -> bool {
        (__hostos & 8) != 0
    }

    pub safe fn IsFreebsd() -> bool {
        (__hostos & 32) != 0
    }

    pub safe fn IsOpenbsd() -> bool {
        (__hostos & 16) != 0
    }

    pub safe fn IsNetbsd() -> bool {
        (__hostos & 64) != 0
    }

    pub safe fn IsBsd() -> bool {
        IsXnu() || IsFreebsd() || IsOpenbsd() || IsNetbsd()
    }
}

unsafe extern "C" {
    safe static __hostos: c_int;
}

extern "C" {
    pub fn IsQemuUser() -> c_int;
}

// libc/dlopen/dlfcn.h

pub const RTLD_LOCAL: c_int = 0;
pub const RTLD_LAZY: c_int = 1;
pub const RTLD_NOW: c_int = 2;
pub const RTLD_GLOBAL: c_int = 256;

pub const RTLD_NEXT: *mut c_void = -1isize as *mut c_void;
pub const RTLD_DEFAULT: *mut c_void = ptr::null_mut();

s! {
    pub struct Dl_info {
        pub dli_fname: *const c_char,
        pub dli_fbase: *mut c_void,
        pub dli_sname: *const c_char,
        pub dli_saddr: *mut c_void,
    }
}

extern "C" {
    pub fn dlinfo(handle: *mut c_void, request: c_int, info: *mut c_void) -> c_int;

    pub fn cosmo_dlerror() -> *mut c_char;
    pub fn cosmo_dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    pub fn cosmo_dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    pub fn cosmo_dltramp(foreign_func: *mut c_void) -> *mut c_void;
    pub fn cosmo_dlclose(handle: *mut c_void) -> c_int;
}

// libc/errno.h
pub const EPERM: c_int = 1;
pub const ENOENT: c_int = 2;
pub const ESRCH: c_int = 3;
pub const EINTR: c_int = 4;
pub const EIO: c_int = 5;
pub const ENXIO: c_int = 6;
pub const E2BIG: c_int = 7;
pub const ENOEXEC: c_int = 8;
pub const EBADF: c_int = 9;
pub const ECHILD: c_int = 10;
pub const EAGAIN: c_int = 11;
pub const ENOMEM: c_int = 12;
pub const EACCES: c_int = 13;
pub const EFAULT: c_int = 14;
pub const ENOTBLK: c_int = 15;
pub const EBUSY: c_int = 16;
pub const EEXIST: c_int = 17;
pub const EXDEV: c_int = 18;
pub const ENODEV: c_int = 19;
pub const ENOTDIR: c_int = 20;
pub const EISDIR: c_int = 21;
pub const EINVAL: c_int = 22;
pub const ENFILE: c_int = 23;
pub const EMFILE: c_int = 24;
pub const ENOTTY: c_int = 25;
pub const ETXTBSY: c_int = 26;
pub const EFBIG: c_int = 27;
pub const ENOSPC: c_int = 28;
pub const ESPIPE: c_int = 29;
pub const EROFS: c_int = 30;
pub const EMLINK: c_int = 31;
pub const EPIPE: c_int = 32;
pub const EDOM: c_int = 33;
pub const ERANGE: c_int = 34;
pub const EDEADLK: c_int = 35;
pub const ENAMETOOLONG: c_int = 36;
pub const ENOLCK: c_int = 37;
pub const ENOSYS: c_int = 38;
pub const ENOTEMPTY: c_int = 39;
pub const ELOOP: c_int = 40;
pub const ENOMSG: c_int = 42;
pub const EIDRM: c_int = 43;
pub const ENOSTR: c_int = 60;
pub const ENODATA: c_int = 61;
pub const ETIME: c_int = 62;
pub const ENOSR: c_int = 63;
pub const ENONET: c_int = 64;
pub const EREMOTE: c_int = 66;
pub const ENOLINK: c_int = 67;
pub const EPROTO: c_int = 71;
pub const EMULTIHOP: c_int = 72;
pub const EBADMSG: c_int = 74;
pub const EOVERFLOW: c_int = 75;
pub const EBADFD: c_int = 77;
pub const EFTYPE: c_int = 79;
pub const _ELIBBAD: c_int = 80;
pub const EILSEQ: c_int = 84;
pub const ERESTART: c_int = 85;
pub const EUSERS: c_int = 87;
pub const ENOTSOCK: c_int = 88;
pub const EDESTADDRREQ: c_int = 89;
pub const EMSGSIZE: c_int = 90;
pub const EPROTOTYPE: c_int = 91;
pub const ENOPROTOOPT: c_int = 92;
pub const EPROTONOSUPPORT: c_int = 93;
pub const ESOCKTNOSUPPORT: c_int = 94;
pub const ENOTSUP: c_int = 95;
pub const EPFNOSUPPORT: c_int = 96;
pub const EAFNOSUPPORT: c_int = 97;
pub const EADDRINUSE: c_int = 98;
pub const EADDRNOTAVAIL: c_int = 99;
pub const ENETDOWN: c_int = 100;
pub const ENETUNREACH: c_int = 101;
pub const ENETRESET: c_int = 102;
pub const ECONNABORTED: c_int = 103;
pub const ECONNRESET: c_int = 104;
pub const ENOBUFS: c_int = 105;
pub const EISCONN: c_int = 106;
pub const ENOTCONN: c_int = 107;
pub const ESHUTDOWN: c_int = 108;
pub const ETOOMANYREFS: c_int = 109;
pub const ETIMEDOUT: c_int = 110;
pub const ECONNREFUSED: c_int = 111;
pub const EHOSTDOWN: c_int = 112;
pub const EHOSTUNREACH: c_int = 113;
pub const EALREADY: c_int = 114;
pub const EINPROGRESS: c_int = 115;
pub const ESTALE: c_int = 116;
pub const EDQUOT: c_int = 122;
pub const ENOMEDIUM: c_int = 123;
pub const EMEDIUMTYPE: c_int = 124;
pub const ECANCELED: c_int = 125;
pub const EOWNERDEAD: c_int = 130;
pub const ENOTRECOVERABLE: c_int = 131;
pub const ERFKILL: c_int = 132;
pub const EHWPOISON: c_int = 133;

pub const EWOULDBLOCK: c_int = EAGAIN;
pub const EOPNOTSUPP: c_int = ENOTSUP;

extern "C" {
    pub fn __errno_location() -> *mut errno_t;
}

f! {
    pub unsafe fn errno() -> c_int {
        *__errno_location()
    }
}

// libc/fmt/libgen.h

extern "C" {
    pub fn dirname(path: *mut c_char) -> *mut c_char;
    pub fn basename(path: *mut c_char) -> *mut c_char;
}

// libc/limits.h

pub const PATH_MAX: c_int = 1024;
pub const NAME_MAX: c_int = 255;
pub const ARG_MAX: c_int = 131074;

// libc/mem/mem.h

extern "C" {
    pub fn memalign(align: size_t, size: size_t) -> *mut c_void;
    pub fn realloc_in_place(p: *mut c_void, size: size_t) -> *mut c_void;
    pub fn reallocarray(ptr: *mut c_void, nmemb: size_t, size: size_t) -> *mut c_void;
    pub fn valloc(numBytes: size_t) -> *mut c_void;
    pub fn pvalloc(numBytes: size_t) -> *mut c_void;
    pub fn mallopt(param: c_int, value: c_int) -> c_int;
    pub fn malloc_trim(pad: size_t) -> c_int;
    pub fn malloc_usable_size(ptr: *mut c_void) -> size_t;
}

s! {
    pub struct mallinfo {
        pub arena: size_t,
        pub ordblks: size_t,
        pub smblks: size_t,
        pub hblks: size_t,
        pub hblkhd: size_t,
        pub usmblks: size_t,
        pub fsmblks: size_t,
        pub uordblks: size_t,
        pub fordblks: size_t,
        pub keepcost: size_t,
    }
}

extern "C" {
    pub fn mallinfo() -> mallinfo;
}

// libc/paths.h

pub const _PATH_DEFPATH: *const c_char = cstr!("/usr/local/bin:/bin:/usr/bin");
pub const _PATH_STDPATH: *const c_char = cstr!("/bin:/usr/bin:/sbin:/usr/sbin");

pub const _PATH_BSHELL: *const c_char = cstr!("/bin/sh");
pub const _PATH_CONSOLE: *const c_char = cstr!("/dev/console");
pub const _PATH_DEVNULL: *const c_char = cstr!("/dev/null");
pub const _PATH_KLOG: *const c_char = cstr!("/proc/kmsg");
pub const _PATH_LASTLOG: *const c_char = cstr!("/var/log/lastlog");
pub const _PATH_MAILDIR: *const c_char = cstr!("/var/mail");
pub const _PATH_MAN: *const c_char = cstr!("/usr/share/man");
pub const _PATH_MNTTAB: *const c_char = cstr!("/etc/fstab");
pub const _PATH_MOUNTED: *const c_char = cstr!("/etc/mtab");
pub const _PATH_NOLOGIN: *const c_char = cstr!("/etc/nologin");
pub const _PATH_SENDMAIL: *const c_char = cstr!("/usr/sbin/sendmail");
pub const _PATH_SHADOW: *const c_char = cstr!("/etc/shadow");
pub const _PATH_SHELLS: *const c_char = cstr!("/etc/shells");
pub const _PATH_TTY: *const c_char = cstr!("/dev/tty");
pub const _PATH_UTMP: *const c_char = cstr!("/dev/null/utmp");
pub const _PATH_VI: *const c_char = cstr!("/usr/bin/vi");
pub const _PATH_WTMP: *const c_char = cstr!("/dev/null/wtmp");

pub const _PATH_DEV: *const c_char = cstr!("/dev/");
pub const _PATH_TMP: *const c_char = cstr!("/tmp/");
pub const _PATH_VARDB: *const c_char = cstr!("/var/lib/misc/");
pub const _PATH_VARRUN: *const c_char = cstr!("/var/run/");
pub const _PATH_VARTMP: *const c_char = cstr!("/var/tmp/");

// libc/runtime/pathconf.h
pub const _PC_LINK_MAX: c_int = 0;
pub const _PC_MAX_CANON: c_int = 1;
pub const _PC_MAX_INPUT: c_int = 2;
pub const _PC_NAME_MAX: c_int = 3;
pub const _PC_PATH_MAX: c_int = 4;
pub const _PC_PIPE_BUF: c_int = 5;
pub const _PC_CHOWN_RESTRICTED: c_int = 6;
pub const _PC_NO_TRUNC: c_int = 7;
pub const _PC_VDISABLE: c_int = 8;
pub const _PC_SYNC_IO: c_int = 9;
pub const _PC_ASYNC_IO: c_int = 10;
pub const _PC_PRIO_IO: c_int = 11;
pub const _PC_SOCK_MAXBUF: c_int = 12;
pub const _PC_FILESIZEBITS: c_int = 13;
pub const _PC_REC_INCR_XFER_SIZE: c_int = 14;
pub const _PC_REC_MAX_XFER_SIZE: c_int = 15;
pub const _PC_REC_MIN_XFER_SIZE: c_int = 16;
pub const _PC_REC_XFER_ALIGN: c_int = 17;
pub const _PC_ALLOC_SIZE_MIN: c_int = 18;
pub const _PC_SYMLINK_MAX: c_int = 19;
pub const _PC_2_SYMLINKS: c_int = 20;

// libc/runtime/runtime.h
unsafe extern "C" {
    pub fn daemon(nochdir: c_int, noclose: c_int) -> c_int;
    pub fn getauxval(at: c_ulong) -> c_ulong;
    pub fn clearenv() -> c_int;
    pub fn cosmo_mremap(
        old_addr: *mut c_void,
        old_size: size_t,
        new_size: size_t,
        flags: c_int,
        ...
    ) -> *mut c_void;
    pub fn mprotect(addr: *mut c_void, len: size_t, prot: c_int) -> c_int;
    pub fn msync(addr: *mut c_void, len: size_t, flags: c_int) -> c_int;
    pub fn getlogin_r(buf: *mut c_char, size: size_t) -> c_int;
    pub fn getpagesize() -> c_int;
    pub fn getgransize() -> c_int;
    pub fn vhangup() -> c_int;
    pub fn getdtablesize() -> c_int;
    pub fn sethostname(name: *const c_char, len: size_t) -> c_int;
    pub fn acct(filename: *const c_char) -> c_int;

    pub fn secure_getenv(name: *const c_char) -> *mut c_char;

    pub fn ShowCrashReports();

    pub fn GetInterpreterExecutableName(p: *mut c_char, n: size_t) -> *mut c_char;

    pub fn verynice() -> c_int;

    pub fn CheckForFileLeaks();

    pub fn IsGenuineBlink() -> i32;
    pub fn IsCygwin() -> i32;
    pub fn GetCpuidOs() -> *const c_char;
    pub fn GetCpuidEmulator() -> *const c_char;
    //pub fn GetCpuidBrand(_: *mut c_char, _: u32); // undocumented

    pub fn __get_tmpdir() -> *mut c_char;
}

// libc/runtime/sysconf.h
pub const _SC_ARG_MAX: c_int = 0;
pub const _SC_CHILD_MAX: c_int = 1;
pub const _SC_CLK_TCK: c_int = 2;
pub const _SC_NGROUPS_MAX: c_int = 3;
pub const _SC_OPEN_MAX: c_int = 4;
pub const _SC_STREAM_MAX: c_int = 5;
pub const _SC_TZNAME_MAX: c_int = 6;
pub const _SC_JOB_CONTROL: c_int = 7;
pub const _SC_SAVED_IDS: c_int = 8;
pub const _SC_REALTIME_SIGNALS: c_int = 9;
pub const _SC_PRIORITY_SCHEDULING: c_int = 10;
pub const _SC_TIMERS: c_int = 11;
pub const _SC_ASYNCHRONOUS_IO: c_int = 12;
pub const _SC_PRIORITIZED_IO: c_int = 13;
pub const _SC_SYNCHRONIZED_IO: c_int = 14;
pub const _SC_FSYNC: c_int = 15;
pub const _SC_MAPPED_FILES: c_int = 16;
pub const _SC_MEMLOCK: c_int = 17;
pub const _SC_MEMLOCK_RANGE: c_int = 18;
pub const _SC_MEMORY_PROTECTION: c_int = 19;
pub const _SC_MESSAGE_PASSING: c_int = 20;
pub const _SC_SEMAPHORES: c_int = 21;
pub const _SC_SHARED_MEMORY_OBJECTS: c_int = 22;
pub const _SC_AIO_LISTIO_MAX: c_int = 23;
pub const _SC_AIO_MAX: c_int = 24;
pub const _SC_AIO_PRIO_DELTA_MAX: c_int = 25;
pub const _SC_DELAYTIMER_MAX: c_int = 26;
pub const _SC_MQ_OPEN_MAX: c_int = 27;
pub const _SC_MQ_PRIO_MAX: c_int = 28;
pub const _SC_VERSION: c_int = 29;
pub const _SC_PAGE_SIZE: c_int = 30;
pub const _SC_PAGESIZE: c_int = 30;
pub const _SC_GRAN_SIZE: c_int = 3000;
pub const _SC_GRANSIZE: c_int = 3000;
pub const _SC_RTSIG_MAX: c_int = 31;
pub const _SC_SEM_NSEMS_MAX: c_int = 32;
pub const _SC_SEM_VALUE_MAX: c_int = 33;
pub const _SC_SIGQUEUE_MAX: c_int = 34;
pub const _SC_TIMER_MAX: c_int = 35;
pub const _SC_BC_BASE_MAX: c_int = 36;
pub const _SC_BC_DIM_MAX: c_int = 37;
pub const _SC_BC_SCALE_MAX: c_int = 38;
pub const _SC_BC_STRING_MAX: c_int = 39;
pub const _SC_COLL_WEIGHTS_MAX: c_int = 40;
pub const _SC_EXPR_NEST_MAX: c_int = 42;
pub const _SC_LINE_MAX: c_int = 43;
pub const _SC_RE_DUP_MAX: c_int = 44;
pub const _SC_2_VERSION: c_int = 46;
pub const _SC_2_C_BIND: c_int = 47;
pub const _SC_2_C_DEV: c_int = 48;
pub const _SC_2_FORT_DEV: c_int = 49;
pub const _SC_2_FORT_RUN: c_int = 50;
pub const _SC_2_SW_DEV: c_int = 51;
pub const _SC_2_LOCALEDEF: c_int = 52;
pub const _SC_UIO_MAXIOV: c_int = 60;
pub const _SC_IOV_MAX: c_int = 60;
pub const _SC_THREADS: c_int = 67;
pub const _SC_THREAD_SAFE_FUNCTIONS: c_int = 68;
pub const _SC_GETGR_R_SIZE_MAX: c_int = 69;
pub const _SC_GETPW_R_SIZE_MAX: c_int = 70;
pub const _SC_LOGIN_NAME_MAX: c_int = 71;
pub const _SC_TTY_NAME_MAX: c_int = 72;
pub const _SC_THREAD_DESTRUCTOR_ITERATIONS: c_int = 73;
pub const _SC_THREAD_KEYS_MAX: c_int = 74;
pub const _SC_THREAD_STACK_MIN: c_int = 75;
pub const _SC_THREAD_THREADS_MAX: c_int = 76;
pub const _SC_THREAD_ATTR_STACKADDR: c_int = 77;
pub const _SC_THREAD_ATTR_STACKSIZE: c_int = 78;
pub const _SC_THREAD_PRIORITY_SCHEDULING: c_int = 79;
pub const _SC_THREAD_PRIO_INHERIT: c_int = 80;
pub const _SC_THREAD_PRIO_PROTECT: c_int = 81;
pub const _SC_THREAD_PROCESS_SHARED: c_int = 82;
pub const _SC_NPROCESSORS_CONF: c_int = 83;
pub const _SC_NPROCESSORS_ONLN: c_int = 84;
pub const _SC_PHYS_PAGES: c_int = 85;
pub const _SC_AVPHYS_PAGES: c_int = 86;
pub const _SC_ATEXIT_MAX: c_int = 87;
pub const _SC_PASS_MAX: c_int = 88;
pub const _SC_XOPEN_VERSION: c_int = 89;
pub const _SC_XOPEN_XCU_VERSION: c_int = 90;
pub const _SC_XOPEN_UNIX: c_int = 91;
pub const _SC_XOPEN_CRYPT: c_int = 92;
pub const _SC_XOPEN_ENH_I18N: c_int = 93;
pub const _SC_XOPEN_SHM: c_int = 94;
pub const _SC_2_CHAR_TERM: c_int = 95;
pub const _SC_2_UPE: c_int = 97;
pub const _SC_XOPEN_XPG2: c_int = 98;
pub const _SC_XOPEN_XPG3: c_int = 99;
pub const _SC_XOPEN_XPG4: c_int = 100;
pub const _SC_NZERO: c_int = 109;
pub const _SC_XBS5_ILP32_OFF32: c_int = 125;
pub const _SC_XBS5_ILP32_OFFBIG: c_int = 126;
pub const _SC_XBS5_LP64_OFF64: c_int = 127;
pub const _SC_XBS5_LPBIG_OFFBIG: c_int = 128;
pub const _SC_XOPEN_LEGACY: c_int = 129;
pub const _SC_XOPEN_REALTIME: c_int = 130;
pub const _SC_XOPEN_REALTIME_THREADS: c_int = 131;
pub const _SC_ADVISORY_INFO: c_int = 132;
pub const _SC_BARRIERS: c_int = 133;
pub const _SC_CLOCK_SELECTION: c_int = 137;
pub const _SC_CPUTIME: c_int = 138;
pub const _SC_THREAD_CPUTIME: c_int = 139;
pub const _SC_MONOTONIC_CLOCK: c_int = 149;
pub const _SC_READER_WRITER_LOCKS: c_int = 153;
pub const _SC_SPIN_LOCKS: c_int = 154;
pub const _SC_REGEXP: c_int = 155;
pub const _SC_SHELL: c_int = 157;
pub const _SC_SPAWN: c_int = 159;
pub const _SC_SPORADIC_SERVER: c_int = 160;
pub const _SC_THREAD_SPORADIC_SERVER: c_int = 161;
pub const _SC_TIMEOUTS: c_int = 164;
pub const _SC_TYPED_MEMORY_OBJECTS: c_int = 165;
pub const _SC_2_PBS: c_int = 168;
pub const _SC_2_PBS_ACCOUNTING: c_int = 169;
pub const _SC_2_PBS_LOCATE: c_int = 170;
pub const _SC_2_PBS_MESSAGE: c_int = 171;
pub const _SC_2_PBS_TRACK: c_int = 172;
pub const _SC_SYMLOOP_MAX: c_int = 173;
pub const _SC_STREAMS: c_int = 174;
pub const _SC_2_PBS_CHECKPOINT: c_int = 175;
pub const _SC_V6_ILP32_OFF32: c_int = 176;
pub const _SC_V6_ILP32_OFFBIG: c_int = 177;
pub const _SC_V6_LP64_OFF64: c_int = 178;
pub const _SC_V6_LPBIG_OFFBIG: c_int = 179;
pub const _SC_HOST_NAME_MAX: c_int = 180;
pub const _SC_TRACE: c_int = 181;
pub const _SC_TRACE_EVENT_FILTER: c_int = 182;
pub const _SC_TRACE_INHERIT: c_int = 183;
pub const _SC_TRACE_LOG: c_int = 184;
pub const _SC_IPV6: c_int = 235;
pub const _SC_RAW_SOCKETS: c_int = 236;
pub const _SC_V7_ILP32_OFF32: c_int = 237;
pub const _SC_V7_ILP32_OFFBIG: c_int = 238;
pub const _SC_V7_LP64_OFF64: c_int = 239;
pub const _SC_V7_LPBIG_OFFBIG: c_int = 240;
pub const _SC_SS_REPL_MAX: c_int = 241;
pub const _SC_TRACE_EVENT_NAME_MAX: c_int = 242;
pub const _SC_TRACE_NAME_MAX: c_int = 243;
pub const _SC_TRACE_SYS_MAX: c_int = 244;
pub const _SC_TRACE_USER_EVENT_MAX: c_int = 245;
pub const _SC_XOPEN_STREAMS: c_int = 246;
pub const _SC_THREAD_ROBUST_PRIO_INHERIT: c_int = 247;
pub const _SC_THREAD_ROBUST_PRIO_PROTECT: c_int = 248;
pub const _SC_SIGSTKSZ: c_int = 249;
pub const _SC_MINSIGSTKSZ: c_int = 250;

// libc/runtime/utmp.h

pub const ACCOUNTING: c_short = 9;
pub const UT_NAMESIZE: usize = 32;

pub const UT_LINESIZE: usize = 32;
pub const UT_HOSTSIZE: usize = 256;

s! {
    pub struct lastlog {
        pub ll_time: time_t,
        pub ll_line: [c_char; UT_LINESIZE],
        pub ll_host: [c_char; UT_HOSTSIZE],
    }
}

pub use self::utmpx as utmp;

extern "C" {
    pub fn login_tty(fd: c_int) -> c_int;
    pub fn utmpname(name: *const c_char) -> c_int;
    pub fn getutent() -> *mut utmp;
    pub fn getutid(u: *const utmp) -> *mut utmp;
    pub fn getutline(u: *const utmp) -> *mut utmp;
    pub fn pututline(u: *const utmp) -> *mut utmp;
    pub fn endutent();
    pub fn setutent();
    pub fn updwtmp(file: *const c_char, u: *const utmp);
}

pub use self::{
    _PATH_UTMP as UTMP_FILE,
    _PATH_UTMP as UTMP_FILENAME,
    _PATH_WTMP as WTMP_FILE,
    _PATH_WTMP as WTMP_FILENAME,
};

// libc/runtime/utmpx.h
s! {
    pub struct __c_anonymous_ut_exit {
        pub e_termination: c_short,
        pub e_exit: c_short,
    }

    pub struct utmpx {
        pub ut_type: c_short,
        pub ut_pid: pid_t,
        pub ut_line: [c_char; 32],
        pub ut_id: [c_char; 4],
        pub ut_user: [c_char; 32],
        pub ut_host: [c_char; 256],
        pub ut_exit: __c_anonymous_ut_exit,
        pub ut_session: c_long,
        pub ut_tv: timeval,
        pub ut_addr_v6: [c_uint; 4],
        __unused: [c_char; 20],
    }
}

extern "C" {
    pub fn endutxent();
    pub fn getutxent() -> *mut utmpx;
    pub fn getutxid(ut: *const utmpx) -> *mut utmpx;
    pub fn getutxline(ut: *const utmpx) -> *mut utmpx;
    pub fn pututxline(ut: *const utmpx) -> *mut utmpx;
    pub fn setutxent();

    pub fn updwtmpx(file: *const c_char, ut: *const utmpx);
    pub fn utmpxname(file: *const c_char) -> c_int;
}

pub const EMPTY: u16 = 0;
pub const RUN_LVL: u16 = 1;
pub const BOOT_TIME: u16 = 2;
pub const NEW_TIME: u16 = 3;
pub const OLD_TIME: u16 = 4;
pub const INIT_PROCESS: u16 = 5;
pub const LOGIN_PROCESS: u16 = 6;
pub const USER_PROCESS: u16 = 7;
pub const DEAD_PROCESS: u16 = 8;

// libc/sock/ifaddrs.h

s! {
    pub struct ifaddrs {
        pub ifa_next: *mut ifaddrs,
        pub ifa_name: *mut c_char,
        pub ifa_flags: c_uint,
        pub ifa_addr: *mut sockaddr,
        pub ifa_netmask: *mut sockaddr,
        // FIXME anonymous union
        pub ifa_dstaddr: *mut sockaddr,
        pub ifa_data: *mut c_void,
    }
}

extern "C" {
    pub fn freeifaddrs(ifp: *mut ifaddrs);
    pub fn getifaddrs(out_ifpp: *mut *mut ifaddrs) -> c_int;
}

// libc/sock/select.h

pub const FD_SETSIZE: usize = 1024;

s! {
    pub struct fd_set {
        pub fds_bits: [c_ulong; FD_SETSIZE / 64],
    }
}

f! {
    pub unsafe fn FD_ISSET(fd: c_int, set: *const fd_set) -> bool {
        let fd = fd as usize;
        (((*set).fds_bits[(fd as usize) >> 6] >> (fd & 63)) & 1) != 0
    }

    pub unsafe fn FD_SET(fd: c_int, set: *mut fd_set) -> () {
        (*set).fds_bits[(fd as usize) >> 6] |= 1 << (fd & 63)
    }

    pub unsafe fn FD_CLR(fd: c_int, set: *mut fd_set) -> () {
        (*set).fds_bits[(fd as usize) >> 6] &= !(1 << (fd & 63))
    }

    pub unsafe fn FD_ZERO(set: *mut fd_set) -> () {
        (*set).fds_bits.fill(0);
    }
}

// libc/sock/sock.h

unsafe extern "C" {
    pub fn sendfile(out_fd: c_int, in_fd: c_int, offset: *mut i64, count: size_t) -> ssize_t;
    pub fn sockatmark(fd: c_int) -> c_int;
}

// libc/sock/struct/arphdr.h
s! {
    pub struct arphdr {
        pub ar_hrd: u16,
        pub ar_pro: u16,
        pub ar_hln: u8,
        pub ar_pln: u8,
        pub ar_op: u16,
    }
}

// libc/sock/struct/arpreq.h
s! {
    pub struct arpreq {
        pub arp_pa: sockaddr,
        pub arp_ha: sockaddr,
        pub arp_flags: c_int,
        pub arp_netmask: sockaddr,
        pub arp_dev: [c_char; 16],
    }
}

// libc/sock/struct/cmsghdr.h

s! {
    pub struct cmsghdr {
        pub cmsg_len: u32,
        __pad1: Padding<u32>,
        pub cmsg_level: i32,
        pub cmsg_type: i32,
    }
}

f! {
    pub unsafe fn CMSG_DATA(cmsg: *const cmsghdr) -> *mut c_uchar {
        cmsg.offset(1) as *mut c_uchar
    }

    pub unsafe fn CMSG_FIRSTHDR(mhdr: *const msghdr) -> *mut cmsghdr {
        if (*mhdr).msg_controllen as usize >= size_of::<cmsghdr>() {
            (*mhdr).msg_control.cast()
        } else {
            ptr::null_mut()
        }
    }

    pub unsafe fn CMSG_NXTHDR(mhdr: *const msghdr, cmsg: *const cmsghdr) -> *mut cmsghdr {
        if ((*cmsg).cmsg_len as usize) < size_of::<cmsghdr>()
            || (__CMSG_LEN(cmsg) + size_of::<cmsghdr>()) as isize
                >= __MHDR_END(mhdr).offset_from(cmsg as *mut c_uchar)
        {
            ptr::null_mut()
        } else {
            __CMSG_NEXT(cmsg).cast()
        }
    }

    pub const unsafe fn CMSG_ALIGN(len: usize) -> usize {
        (len + size_of::<size_t>() - 1) & !(size_of::<size_t>() - 1)
    }

    pub const unsafe fn CMSG_SPACE(len: usize) -> usize {
        CMSG_ALIGN(len) + CMSG_ALIGN(size_of::<cmsghdr>())
    }

    pub const unsafe fn CMSG_LEN(len: usize) -> usize {
        CMSG_ALIGN(size_of::<cmsghdr>()) + len
    }
}

unsafe fn __CMSG_LEN(cmsg: *const cmsghdr) -> usize {
    ((*cmsg).cmsg_len as usize + size_of::<c_long>() - 1) & !(size_of::<c_long>() - 1)
}

unsafe fn __CMSG_NEXT(cmsg: *const cmsghdr) -> *mut c_uchar {
    (cmsg as *mut c_uchar).add(__CMSG_LEN(cmsg))
}

unsafe fn __MHDR_END(mhdr: *const msghdr) -> *mut c_uchar {
    ((*mhdr).msg_control.cast::<c_uchar>()).add((*mhdr).msg_controllen as usize)
}

// libc/sock/struct/in_pktinfo.h
s! {
    pub struct in_pktinfo {
        pub ipi_ifindex: c_int,
        pub ipi_spec_dst: in_addr,
        pub ipi_addr: in_addr,
    }
}

// libc/sock/struct/in6_pktinfo.h
s! {
    pub struct in6_pktinfo {
        pub ipi6_addr: in6_addr,
        pub ipi6_ifindex: c_uint,
    }
}

// libc/sock/struct/ip_mreq.h
s! {
    pub struct ip_mreq {
        pub imr_multiaddr: in_addr,
        pub imr_interface: in_addr,
    }
}

// libc/sock/struct/msghdr.h
s! {
    pub struct msghdr {
        pub msg_name: *mut c_void,
        pub msg_namelen: u32,
        pub msg_iov: *mut iovec,
        pub msg_iovlen: u64,
        pub msg_control: *mut c_void,
        pub msg_controllen: u64,
        pub msg_flags: u32,
    }
}

unsafe extern "C" {
    pub fn recvmsg(fd: c_int, msg: *mut msghdr, flags: c_int) -> ssize_t;
    pub fn sendmsg(fd: c_int, msg: *const msghdr, flags: c_int) -> ssize_t;
}

// libc/sock/struct/pollfd.h
unsafe extern "C" {
    pub fn ppoll(
        fds: *mut pollfd,
        nfds: u64,
        timeout: *const timespec,
        sigmask: *const sigset_t,
    ) -> c_int;
}

// libc/sock/struct/sockaddr.h

s! {
    pub struct sockaddr {
        pub sa_family: u16,
        pub sa_data: [c_char; 14],
    }

    pub struct in_addr {
        pub s_addr: u32,
    }

    pub struct sockaddr_in {
        pub sin_family: u16,
        pub sin_port: u16,
        pub sin_addr: in_addr,
        pub sin_zero: [u8; 8],
    }

    pub struct sockaddr_un {
        pub sun_family: u16,
        pub sun_path: [c_char; 108],
    }

    pub struct sockaddr_storage {
        pub ss_family: u16,
        __ss_pad2: Padding<[u8; 128 - 2 - size_of::<intptr_t>()]>,
        __ss_align: Padding<intptr_t>,
    }
}

unsafe extern "C" {
    pub fn accept4(fd: c_int, addr: *mut sockaddr, len: *mut u32, flg: c_int) -> c_int;
    pub fn bind(socket: c_int, address: *const sockaddr, address_len: u32) -> c_int;
    pub fn recvfrom(
        socket: c_int,
        buf: *mut c_void,
        len: size_t,
        flags: c_int,
        addr: *mut sockaddr,
        addrlen: *mut u32,
    ) -> ssize_t;
}

// libc/sock/struct/sockaddr6.h

s! {
    pub struct sockaddr_in6 {
        pub sin6_family: u16,
        pub sin6_port: u16,
        pub sin6_flowinfo: u32,
        pub sin6_addr: in6_addr,
        pub sin6_scope_id: u32,
    }
}

// libc/stdio/rand.h

extern "C" {
    pub fn rand() -> c_int;
    pub fn srand(seed: c_uint);
    pub fn getentropy(buf: *mut c_void, buflen: size_t) -> c_int;
    pub fn getrandom(buf: *mut c_void, buflen: size_t, flags: c_uint) -> ssize_t;
    pub fn initstate(seed: c_uint, state: *mut c_char, size: size_t) -> *mut c_char;
    pub fn setstate(state: *mut c_char) -> *mut c_char;
    pub fn random() -> c_long;
    pub fn srandom(seed: c_uint);
    pub fn rand_r(a: *mut c_uint) -> c_int;
}

// libc/stdio/stdio.h
pub type fpos_t = u64;

// libc/stdlib.h

extern "C" {
    pub fn quick_exit(a: c_int) -> !;
    pub fn at_quick_exit(arg1: Option<unsafe extern "C" fn()>) -> c_int;
}

// libc/str/str.h

extern "C" {
    pub fn timingsafe_bcmp(a: *const c_void, b: *const c_void, len: size_t) -> c_int;
    pub fn timingsafe_memcmp(a: *const c_void, b: *const c_void, len: size_t) -> c_int;

    pub fn strerror_r(err: c_int, buf: *mut c_char, size: size_t) -> errno_t;

    pub fn explicit_bzero(s: *mut c_void, len: size_t);
}

// libc/str/unicode.h

s! {
    pub struct lconv {
        pub decimal_point: *mut c_char,
        pub thousands_sep: *mut c_char,
        pub grouping: *mut c_char,
        pub int_curr_symbol: *mut c_char,
        pub currency_symbol: *mut c_char,
        pub mon_decimal_point: *mut c_char,
        pub mon_thousands_sep: *mut c_char,
        pub mon_grouping: *mut c_char,
        pub positive_sign: *mut c_char,
        pub negative_sign: *mut c_char,
        pub int_frac_digits: c_char,
        pub frac_digits: c_char,
        pub p_cs_precedes: c_char,
        pub p_sep_by_space: c_char,
        pub n_cs_precedes: c_char,
        pub n_sep_by_space: c_char,
        pub p_sign_posn: c_char,
        pub n_sign_posn: c_char,
        pub int_p_cs_precedes: c_char,
        pub int_n_cs_precedes: c_char,
        pub int_p_sep_by_space: c_char,
        pub int_n_sep_by_space: c_char,
        pub int_p_sign_posn: c_char,
        pub int_n_sign_posn: c_char,
    }
}

// libc/sysv/consts/af.h
unsafe extern "C" {
    pub safe static AF_ALG: c_int;
    pub safe static AF_APPLETALK: c_int;
    pub safe static AF_ASH: c_int;
    pub safe static AF_ATMPVC: c_int;
    pub safe static AF_ATMSVC: c_int;
    pub safe static AF_AX25: c_int;
    pub safe static AF_BLUETOOTH: c_int;
    pub safe static AF_BRIDGE: c_int;
    pub safe static AF_CAIF: c_int;
    pub safe static AF_CAN: c_int;
    pub safe static AF_ECONET: c_int;
    pub safe static AF_FILE: c_int;
    pub safe static AF_IB: c_int;
    pub safe static AF_IEEE802154: c_int;
    pub safe static AF_INET6: c_int;
    pub safe static AF_IPX: c_int;
    pub safe static AF_IRDA: c_int;
    pub safe static AF_ISDN: c_int;
    pub safe static AF_IUCV: c_int;
    pub safe static AF_KCM: c_int;
    pub safe static AF_KEY: c_int;
    pub safe static AF_LINK: c_int;
    pub safe static AF_LLC: c_int;
    pub safe static AF_LOCAL: c_int;
    pub safe static AF_MAX: c_int;
    pub safe static AF_MPLS: c_int;
    pub safe static AF_NETBEUI: c_int;
    pub safe static AF_NETLINK: c_int;
    pub safe static AF_NETROM: c_int;
    pub safe static AF_NFC: c_int;
    pub safe static AF_PACKET: c_int;
    pub safe static AF_PHONET: c_int;
    pub safe static AF_PPPOX: c_int;
    pub safe static AF_ROSE: c_int;
    pub safe static AF_ROUTE: c_int;
    pub safe static AF_RXRPC: c_int;
    pub safe static AF_SECURITY: c_int;
    pub safe static AF_SNA: c_int;
    pub safe static AF_TIPC: c_int;
    pub safe static AF_VSOCK: c_int;
    pub safe static AF_WANPIPE: c_int;
    pub safe static AF_X25: c_int;
}

pub const AF_INET: c_int = 2;
pub const AF_UNIX: c_int = 1;
pub const AF_UNSPEC: c_int = 0;

// libc/sysv/consts/arp.h
pub const ARPHRD_ETHER: c_int = 1;

// libc/sysv/consts/at.h
unsafe extern "C" {
    pub safe static AT_FDCWD: c_int;
    pub safe static AT_SYMLINK_FOLLOW: c_int;
    pub safe static AT_SYMLINK_NOFOLLOW: c_int;
    pub safe static AT_REMOVEDIR: c_int;
    pub safe static AT_EACCESS: c_int;
    pub safe static _AT_EMPTY_PATH: c_int;
}

// libc/sysv/consts/auxv.h

pub const AT_PHDR: c_int = 3;
pub const AT_PHENT: c_int = 4;
pub const AT_PHNUM: c_int = 5;
pub const AT_PAGESZ: c_int = 6;
pub const AT_BASE: c_int = 7;
pub const AT_FLAGS: c_int = 8;
pub const AT_FLAGS_PRESERVE_ARGV0_BIT: c_int = 0;
pub const AT_FLAGS_PRESERVE_ARGV0: c_int = 1 << AT_FLAGS_PRESERVE_ARGV0_BIT;
pub const AT_ENTRY: c_int = 9;

unsafe extern "C" {
    pub safe static AT_EXECFN: c_ulong;
    pub safe static AT_SECURE: c_ulong;
    pub safe static AT_RANDOM: c_ulong;
    pub safe static AT_HWCAP: c_ulong;
    pub safe static AT_HWCAP2: c_ulong;
    pub safe static AT_UID: c_ulong;
    pub safe static AT_EUID: c_ulong;
    pub safe static AT_GID: c_ulong;
    pub safe static AT_EGID: c_ulong;

    pub safe static AT_BASE_PLATFORM: c_ulong;
    pub safe static AT_CANARY: c_ulong;
    pub safe static AT_CANARYLEN: c_ulong;
    pub safe static AT_CLKTCK: c_ulong;
    pub safe static AT_DCACHEBSIZE: c_ulong;
    pub safe static AT_EHDRFLAGS: c_ulong;
    pub safe static AT_EXECFD: c_ulong;
    pub safe static AT_EXECPATH: c_ulong;
    pub safe static AT_ICACHEBSIZE: c_ulong;
    pub safe static AT_MINSIGSTKSZ: c_ulong;
    pub safe static AT_NCPUS: c_ulong;
    pub safe static AT_NOTELF: c_ulong;
    pub safe static AT_NO_AUTOMOUNT: c_ulong;
    pub safe static AT_OSRELDATE: c_ulong;
    pub safe static AT_PAGESIZES: c_ulong;
    pub safe static AT_PAGESIZESLEN: c_ulong;
    pub safe static AT_PLATFORM: c_ulong;
    pub safe static AT_STACKBASE: c_ulong;
    pub safe static AT_STACKPROT: c_ulong;
    pub safe static AT_SYSINFO_EHDR: c_ulong;
    pub safe static AT_TIMEKEEP: c_ulong;
    pub safe static AT_UCACHEBSIZE: c_ulong;
}

// libc/sysv/consts/baud.internal.h

pub const B0: u32 = 0;
unsafe extern "C" {
    pub safe static B50: u32;
    pub safe static B75: u32;
    pub safe static B110: u32;
    pub safe static B134: u32;
    pub safe static B150: u32;
    pub safe static B200: u32;
    pub safe static B300: u32;
    pub safe static B600: u32;
    pub safe static B1200: u32;
    pub safe static B1800: u32;
    pub safe static B2400: u32;
    pub safe static B4800: u32;
    pub safe static B9600: u32;
    pub safe static B19200: u32;
    pub safe static B38400: u32;
    pub safe static B57600: u32;
    pub safe static B115200: u32;
    pub safe static B230400: u32;
    pub safe static B500000: u32;
    pub safe static B576000: u32;
    pub safe static B1000000: u32;
    pub safe static B1152000: u32;
    pub safe static B1500000: u32;
    pub safe static B2000000: u32;
    pub safe static B2500000: u32;
    pub safe static B3000000: u32;
    pub safe static B3500000: u32;
    pub safe static B4000000: u32;
}

// libc/sysv/consts/clock.h
unsafe extern "C" {
    pub safe static CLOCK_MONOTONIC: c_int;
    pub safe static CLOCK_THREAD_CPUTIME_ID: c_int;
    pub safe static CLOCK_PROCESS_CPUTIME_ID: c_int;
    pub safe static CLOCK_BOOTTIME: c_int;
}

pub const CLOCK_REALTIME: c_int = 0;

/* // libc/sysv/consts/clone.h

pub const CSIGNAL: c_int = 0x000000ff;
pub const CLONE_VM: c_int = 0x00000100;
pub const CLONE_FS: c_int = 0x00000200;
pub const CLONE_FILES: c_int = 0x00000400;
pub const CLONE_SIGHAND: c_int = 0x00000800;
pub const CLONE_PIDFD: c_int = 0x00001000;
pub const CLONE_PTRACE: c_int = 0x00002000;
pub const CLONE_VFORK: c_int = 0x00004000;
pub const CLONE_PARENT: c_int = 0x00008000;
pub const CLONE_THREAD: c_int = 0x00010000;
pub const CLONE_NEWNS: c_int = 0x00020000;
pub const CLONE_SYSVSEM: c_int = 0x00040000;
pub const CLONE_SETTLS: c_int = 0x00080000;
pub const CLONE_PARENT_SETTID: c_int = 0x00100000;
pub const CLONE_CHILD_CLEARTID: c_int = 0x00200000;
pub const CLONE_DETACHED: c_int = 0x00400000;
pub const CLONE_UNTRACED: c_int = 0x00800000;
pub const CLONE_CHILD_SETTID: c_int = 0x01000000;
pub const CLONE_NEWCGROUP: c_int = 0x02000000;
pub const CLONE_NEWUTS: c_int = 0x04000000;
pub const CLONE_NEWIPC: c_int = 0x08000000;
pub const CLONE_NEWUSER: c_int = 0x10000000;
pub const CLONE_NEWPID: c_int = 0x20000000;
pub const CLONE_NEWNET: c_int = 0x40000000;
pub const CLONE_IO: c_int = u32_cast_int(0x80000000);
*/

/* // libc/sysv/consts/close.h
unsafe extern "C" {
    pub safe static CLOSE_RANGE_UNSHARE: c_uint;
    pub safe static CLOSE_RANGE_CLOEXEC: c_uint;
}
*/

// libc/sysv/consts/exit.h
pub const EXIT_FAILURE: c_int = 1;
pub const EXIT_SUCCESS: c_int = 0;

// libc/sysv/consts/f.h
pub const F_GETFL: c_int = 3;
pub const F_SETFL: c_int = 4;
pub const F_GETFD: c_int = 1;
pub const F_SETFD: c_int = 2;
pub const F_DUPFD: c_int = 0;
pub const F_DUPFD_CLOEXEC: c_int = 0x0406;

unsafe extern "C" {
    pub safe static F_SETLK: c_int;
    pub safe static F_SETLKW: c_int;
    pub safe static F_GETLK: c_int;
    pub safe static F_RDLCK: c_int;
    pub safe static F_WRLCK: c_int;
}
pub const F_UNLCK: c_int = 2;

// libc/sysv/consts/fio.h
unsafe extern "C" {
    pub safe static FIONREAD: u32;
    pub safe static FIONBIO: u32;
    pub safe static FIOCLEX: u32;
    pub safe static FIONCLEX: u32;
    pub safe static FIOASYNC: u32;
}

// libc/sysv/consts/futex.h

unsafe extern "C" {
    pub safe static FUTEX_WAIT: c_int;
    pub safe static FUTEX_WAKE: c_int;
    pub safe static FUTEX_REQUEUE: c_int;
}

pub const FUTEX_PRIVATE_FLAG: c_int = 128;

pub const FUTEX_WAIT_BITSET: c_int = 9;
pub const FUTEX_CLOCK_REALTIME: c_int = 256;
pub const FUTEX_BITSET_MATCH_ANY: c_int = u32_cast_int(0xffffffff);

// libc/sysv/consts/grnd.h
pub const GRND_NONBLOCK: c_uint = 1;
pub const GRND_RANDOM: c_uint = 2;

/* // libc/sysv/consts/icmp6.h
unsafe extern "C" {
    pub safe static ICMP6_DST_UNREACH: u8;
    pub safe static ICMP6_DST_UNREACH_ADDR: u8;
    pub safe static ICMP6_DST_UNREACH_ADMIN: u8;
    pub safe static ICMP6_DST_UNREACH_BEYONDSCOPE: u8;
    pub safe static ICMP6_DST_UNREACH_NOPORT: u8;
    pub safe static ICMP6_DST_UNREACH_NOROUTE: u8;
    pub safe static ICMP6_ECHO_REPLY: u8;
    pub safe static ICMP6_ECHO_REQUEST: u8;
    pub safe static ICMP6_FILTER: u8;
    pub safe static ICMP6_INFOMSG_MASK: u8;
    pub safe static ICMP6_PACKET_TOO_BIG: u8;
    pub safe static ICMP6_PARAMPROB_HEADER: u8;
    pub safe static ICMP6_PARAMPROB_NEXTHEADER: u8;
    pub safe static ICMP6_PARAMPROB_OPTION: u8;
    pub safe static ICMP6_PARAM_PROB: u8;
    pub safe static ICMP6_ROUTER_RENUMBERING: u8;
    pub safe static ICMP6_RR_FLAGS_FORCEAPPLY: u8;
    pub safe static ICMP6_RR_FLAGS_PREVDONE: u8;
    pub safe static ICMP6_RR_FLAGS_REQRESULT: u8;
    pub safe static ICMP6_RR_FLAGS_SPECSITE: u8;
    pub safe static ICMP6_RR_FLAGS_TEST: u8;
    pub safe static ICMP6_RR_PCOUSE_FLAGS_DECRPLTIME: u8;
    pub safe static ICMP6_RR_PCOUSE_FLAGS_DECRVLTIME: u8;
    pub safe static ICMP6_RR_PCOUSE_RAFLAGS_AUTO: u8;
    pub safe static ICMP6_RR_PCOUSE_RAFLAGS_ONLINK: u8;
    pub safe static ICMP6_RR_RESULT_FLAGS_FORBIDDEN: u8;
    pub safe static ICMP6_RR_RESULT_FLAGS_OOB: u8;
    pub safe static ICMP6_TIME_EXCEEDED: u8;
    pub safe static ICMP6_TIME_EXCEED_REASSEMBLY: u8;
    pub safe static ICMP6_TIME_EXCEED_TRANSIT: u8;
}
*/

// libc/sysv/consts/iff.h
unsafe extern "C" {
    //pub safe static IFF_UP: c_int;
    pub safe static IFF_ALLMULTI: c_int;
    pub safe static IFF_AUTOMEDIA: c_int;
    //pub safe static IFF_BROADCAST: c_int;
    //pub safe static IFF_DEBUG: c_int;
    pub safe static IFF_DYNAMIC: c_int;
    //pub safe static IFF_LOOPBACK: c_int;
    pub safe static IFF_MASTER: c_int;
    pub safe static IFF_MULTICAST: c_int;
    pub safe static IFF_NOARP: c_int;
    pub safe static IFF_NOTRAILERS: c_int;
    pub safe static IFF_POINTOPOINT: c_int;
    pub safe static IFF_PORTSEL: c_int;
    pub safe static IFF_PROMISC: c_int;
    pub safe static IFF_RUNNING: c_int;
    pub safe static IFF_SLAVE: c_int;
}

pub const IFF_UP: c_int = 0x1;
pub const IFF_BROADCAST: c_int = 0x2;
pub const IFF_DEBUG: c_int = 0x4;
pub const IFF_LOOPBACK: c_int = 0x8;

// libc/sysv/consts/in.h

pub const IN_ACCESS: u32 = 1;
pub const IN_ALL_EVENTS: u32 = 0x0fff;
pub const IN_ATTRIB: u32 = 4;
pub const IN_CLOEXEC: u32 = 0x080000;
pub const IN_CLOSE: u32 = 24;
pub const IN_CLOSE_NOWRITE: u32 = 0x10;
pub const IN_CLOSE_WRITE: u32 = 8;
pub const IN_CREATE: u32 = 0x0100;
pub const IN_DELETE: u32 = 0x0200;
pub const IN_DELETE_SELF: u32 = 0x0400;
pub const IN_DONT_FOLLOW: u32 = 0x02000000;
pub const IN_EXCL_UNLINK: u32 = 0x04000000;
pub const IN_IGNORED: u32 = 0x8000;
pub const IN_ISDIR: u32 = 0x40000000;
pub const IN_MASK_ADD: u32 = 0x20000000;
pub const IN_MODIFY: u32 = 2;
pub const IN_MOVE: u32 = 192;
pub const IN_MOVED_FROM: u32 = 0x40;
pub const IN_MOVED_TO: u32 = 0x80;
pub const IN_MOVE_SELF: u32 = 0x0800;
pub const IN_NONBLOCK: u32 = 0x0800;
pub const IN_ONESHOT: u32 = 0x80000000;
pub const IN_ONLYDIR: u32 = 0x01000000;
pub const IN_OPEN: u32 = 0x20;
pub const IN_Q_OVERFLOW: u32 = 0x4000;
pub const IN_UNMOUNT: u32 = 0x2000;
pub const IN_CLASSA_NSHIFT: u32 = 24;

// libc/sysv/consts/inet6.h
pub const INET6_ADDRSTRLEN: usize = 48;

// libc/sysv/consts/iov.h
unsafe extern "C" {
    pub safe static IOV_MAX: c_int;
}

// libc/sysv/consts/ip.h
unsafe extern "C" {
    pub safe static IP_TOS: c_int;
    pub safe static IP_TTL: c_int;
    pub safe static IP_MTU: c_int;
    pub safe static IP_HDRINCL: c_int;
    pub safe static IP_OPTIONS: c_int;
    pub safe static IP_RECVTTL: c_int;
    pub safe static IP_ADD_MEMBERSHIP: c_int;
    pub safe static IP_DROP_MEMBERSHIP: c_int;
    pub safe static IP_MULTICAST_IF: c_int;
    pub safe static IP_MULTICAST_LOOP: c_int;
    pub safe static IP_MULTICAST_TTL: c_int;
    pub safe static IP_PKTINFO: c_int;
    pub safe static IP_RECVTOS: c_int;
}

pub const IP_DEFAULT_MULTICAST_TTL: c_int = 1;
pub const IP_DEFAULT_MULTICAST_LOOP: c_int = 1;

// libc/sysv/consts/ipproto.h
pub const IPPROTO_RAW: c_int = 255;
pub const IPPROTO_MAX: c_int = 263;

// libc/sysv/consts/ipv6.h
unsafe extern "C" {
    pub safe static IPV6_V6ONLY: c_int;
    pub safe static IPV6_CHECKSUM: c_int;
    pub safe static IPV6_JOIN_GROUP: c_int;
    pub safe static IPV6_LEAVE_GROUP: c_int;
    pub safe static IPV6_MULTICAST_HOPS: c_int;
    pub safe static IPV6_MULTICAST_IF: c_int;
    pub safe static IPV6_MULTICAST_LOOP: c_int;
    pub safe static IPV6_UNICAST_HOPS: c_int;
    pub safe static IPV6_RECVTCLASS: c_int;
    pub safe static IPV6_TCLASS: c_int;
    pub safe static IPV6_DONTFRAG: c_int;
    pub safe static IPV6_HOPLIMIT: c_int;
    pub safe static IPV6_HOPOPTS: c_int;
    pub safe static IPV6_PKTINFO: c_int;
    pub safe static IPV6_RECVRTHDR: c_int;
    pub safe static IPV6_RTHDR: c_int;
}

// libc/sysv/consts/itimer.h

pub const ITIMER_REAL: c_int = 0;
pub const ITIMER_VIRTUAL: c_int = 1;
pub const ITIMER_PROF: c_int = 2;

// libc/sysv/consts/l.h
pub use self::{
    SEEK_CUR as L_INCR,
    SEEK_END as L_XTND,
    SEEK_SET as L_SET,
};

// libc/sysv/consts/limits.h
unsafe extern "C" {
    pub safe static NGROUPS_MAX: c_int;
    pub safe static SOMAXCONN: c_int;
    pub safe static LINK_MAX: c_int;
    pub safe static MAX_CANON: c_int;
    pub safe static MAX_INPUT: c_int;
}

pub const PIPE_BUF: usize = 512;

/* // libc/sysv/consts/lio.h
unsafe extern "C" {
    pub safe static LIO_NOP: c_int;
    pub safe static LIO_NOWAIT: c_int;
    pub safe static LIO_READ: c_int;
    pub safe static LIO_WAIT: c_int;
    pub safe static LIO_WRITE: c_int;
}
*/

// libc/sysv/consts/lock.h

pub const LOCK_EX: c_int = 2;

unsafe extern "C" {
    pub safe static LOCK_NB: c_int;
    pub safe static LOCK_SH: c_int;
    pub safe static LOCK_UN: c_int;
}

// libc/sysv/consts/log.h
pub const LOG_CRON: c_int = 0o110;
pub const LOG_AUTHPRIV: c_int = 0o120;
pub const LOG_FTP: c_int = 0o130;

pub const LOG_PERROR: c_int = 32;

pub const LOG_NFACILITIES: c_int = 24;

// libc/sysv/consts/madv.h
pub const MADV_NORMAL: c_int = 0;
pub const MADV_RANDOM: c_int = 1;
pub const MADV_SEQUENTIAL: c_int = 2;
pub const MADV_WILLNEED: c_int = 3;
pub const MADV_DONTNEED: c_int = 4;

// libc/sysv/consts/map.h
unsafe extern "C" {
    pub safe static MAP_32BIT: c_int;
    pub safe static MAP_ANONYMOUS: c_int;
    pub safe static MAP_CONCEAL: c_int;
    pub safe static MAP_DENYWRITE: c_int;
    pub safe static MAP_EXECUTABLE: c_int;
    pub safe static MAP_FIXED_NOREPLACE: c_int;
    pub safe static MAP_HASSEMAPHORE: c_int;
    pub safe static MAP_HUGETLB: c_int;
    pub safe static MAP_INHERIT: c_int;
    pub safe static MAP_JIT: c_int;
    pub safe static MAP_LOCKED: c_int;
    pub safe static MAP_NOCACHE: c_int;
    pub safe static MAP_NOEXTEND: c_int;
    pub safe static MAP_NONBLOCK: c_int;
    pub safe static MAP_NORESERVE: c_int;
    pub safe static MAP_NOSYNC: c_int;
    pub safe static MAP_POPULATE: c_int;
    pub safe static MAP_SHARED_VALIDATE: c_int;
}

pub const MAP_FILE: c_int = 0;
pub const MAP_SHARED: c_int = 1;
pub const MAP_PRIVATE: c_int = 2;
pub const MAP_TYPE: c_int = 15;
pub const MAP_FIXED: c_int = 16;

pub use self::{
    MAP_ANONYMOUS as MAP_ANON,
    MAP_CONCEAL as MAP_NOCORE,
};

// libc/sysv/consts/mfd.h
pub const MFD_CLOEXEC: c_uint = 1;
pub const MFD_ALLOW_SEALING: c_uint = 2;

// libc/sysv/consts/mlock.h

pub const MCL_CURRENT: c_int = 1;
pub const MCL_FUTURE: c_int = 2;

unsafe extern "C" {
    pub safe static MCL_ONFAULT: c_int;
}

// libc/sysv/consts/modem.h
unsafe extern "C" {
    pub safe static TIOCMGET: u64;
    pub safe static TIOCMSET: u64;
    pub safe static TIOCMBIC: u64;
    pub safe static TIOCMBIS: u64;
}

pub const TIOCM_LE: c_int = 0x01;
pub const TIOCM_DTR: c_int = 0x02;
pub const TIOCM_RTS: c_int = 0x04;
pub const TIOCM_ST: c_int = 0x08;
pub const TIOCM_SR: c_int = 0x10;
pub const TIOCM_CTS: c_int = 0x20;
pub const TIOCM_CAR: c_int = 0x40;
pub const TIOCM_CD: c_int = 0x40;
pub const TIOCM_RI: c_int = 0x80;
pub const TIOCM_RNG: c_int = 0x80;
pub const TIOCM_DSR: c_int = 0x0100;

// libc/sysv/consts/mount.h
unsafe extern "C" {
    pub safe static MS_NOSUID: c_ulong;
    pub safe static MNT_NOSUID: c_int;
    pub safe static MS_NODEV: c_ulong;
    pub safe static MNT_NODEV: c_int;
    pub safe static MS_NOEXEC: c_ulong;
    pub safe static MNT_NOEXEC: c_int;
    pub safe static MS_SYNCHRONOUS: c_ulong;
    pub safe static MNT_SYNCHRONOUS: c_int;
    pub safe static MS_REMOUNT: c_ulong;
    pub safe static MNT_UPDATE: c_int;
    pub safe static MS_MANDLOCK: c_ulong;
    pub safe static MS_DIRSYNC: c_ulong;
    pub safe static MS_NOATIME: c_ulong;
    pub safe static MNT_NOATIME: c_int;
    pub safe static MS_NODIRATIME: c_ulong;
    pub safe static MS_BIND: c_ulong;
    pub safe static MS_MOVE: c_ulong;
    pub safe static MS_REC: c_ulong;
    pub safe static MS_SILENT: c_ulong;
    pub safe static MS_POSIXACL: c_ulong;
    pub safe static MS_UNBINDABLE: c_ulong;
    pub safe static MS_PRIVATE: c_ulong;
    pub safe static MS_SLAVE: c_ulong;
    pub safe static MS_SHARED: c_ulong;
    pub safe static MS_RELATIME: c_ulong;
    pub safe static MNT_RELATIME: c_int;
    pub safe static MS_KERNMOUNT: c_ulong;
    pub safe static MS_I_VERSION: c_ulong;
    pub safe static MS_STRICTATIME: c_ulong;
    pub safe static MNT_STRICTATIME: c_int;
    pub safe static MS_LAZYTIME: c_ulong;
    pub safe static MS_ACTIVE: c_ulong;
    pub safe static MS_NOUSER: c_ulong;
    pub safe static MS_RMT_MASK: c_ulong;
    pub safe static MS_MGC_VAL: c_ulong;
    pub safe static MS_MGC_MSK: c_ulong;
    pub safe static MNT_ASYNC: c_int;
    pub safe static MNT_RELOAD: c_int;
    pub safe static MNT_SUIDDIR: c_int;
    pub safe static MNT_NOCLUSTERR: c_int;
    pub safe static MNT_NOCLUSTERW: c_int;
    pub safe static MNT_SNAPSHOT: c_int;
}

pub const MS_RDONLY: c_ulong = 0x00000001;
pub const MNT_RDONLY: c_int = 0x00000001;

// libc/sysv/consts/mremap.h
pub const MREMAP_MAYMOVE: c_int = 1;
pub const MREMAP_FIXED: c_int = 2;

// libc/sysv/consts/msg.h

unsafe extern "C" {
    pub safe static MSG_DONTWAIT: c_int;
    pub safe static MSG_WAITALL: c_int;
    pub safe static MSG_NOSIGNAL: c_int;
    pub safe static MSG_TRUNC: c_int;
    pub safe static MSG_CTRUNC: c_int;
    pub safe static MSG_FASTOPEN: c_int;
}

pub const MSG_OOB: c_int = 1;
pub const MSG_PEEK: c_int = 2;
pub const MSG_DONTROUTE: c_int = 4;

// libc/sysv/consts/msync.h
unsafe extern "C" {
    pub safe static MS_SYNC: c_int;
    pub safe static MS_ASYNC: c_int;
    pub safe static MS_INVALIDATE: c_int;
}

// libc/sysv/consts/o.h

pub const O_RDONLY: c_int = 0;
pub const O_WRONLY: c_int = 1;
pub const O_RDWR: c_int = 2;
pub const O_ACCMODE: c_int = 3;

pub const O_CREAT: c_int = 0x00000040;
pub const O_EXCL: c_int = 0x00000080;
pub const O_NOCTTY: c_int = 0x00000100;
pub const O_TRUNC: c_int = 0x00000200;
pub const O_APPEND: c_int = 0x00000400;
pub const O_NONBLOCK: c_int = 0x00000800;
pub const O_DSYNC: c_int = 0x00001000;
pub const O_NOATIME: c_int = 0x00040000;
pub const O_CLOEXEC: c_int = 0x00080000;
pub const O_SYNC: c_int = 0x00101000;
pub const O_RSYNC: c_int = 0x00101000;
pub const _O_PATH: c_int = 0x00200000;
pub const _O_TMPFILE: c_int = 0x00400000;
pub const O_UNLINK: c_int = 0x10000000;

// libc/sysv/consts/ok.h
pub const F_OK: c_int = 0;
pub const X_OK: c_int = 1;
pub const W_OK: c_int = 2;
pub const R_OK: c_int = 4;

/* // libc/sysv/consts/personality.h
pub const ADDR_COMPAT_LAYOUT: c_int = 0x0200000;
pub const READ_IMPLIES_EXEC: c_int = 0x0400000;
pub const ADDR_LIMIT_3GB: c_int = 0x8000000;
pub const FDPIC_FUNCPTRS: c_int = 0x0080000;
pub const STICKY_TIMEOUTS: c_int = 0x4000000;
pub const MMAP_PAGE_ZERO: c_int = 0x0100000;
pub const ADDR_LIMIT_32BIT: c_int = 0x0800000;
pub const WHOLE_SECONDS: c_int = 0x2000000;
pub const ADDR_NO_RANDOMIZE: c_int = 0x0040000;
pub const SHORT_INODE: c_int = 0x1000000;
pub const UNAME26: c_int = 0x0020000;
*/

// libc/sysv/consts/pf.h
unsafe extern "C" {
    pub safe static PF_ALG: c_int;
    pub safe static PF_APPLETALK: c_int;
    pub safe static PF_ASH: c_int;
    pub safe static PF_ATMPVC: c_int;
    pub safe static PF_ATMSVC: c_int;
    pub safe static PF_AX25: c_int;
    pub safe static PF_BLUETOOTH: c_int;
    pub safe static PF_BRIDGE: c_int;
    pub safe static PF_CAIF: c_int;
    pub safe static PF_CAN: c_int;
    pub safe static PF_ECONET: c_int;
    pub safe static PF_FILE: c_int;
    pub safe static PF_IB: c_int;
    pub safe static PF_IEEE802154: c_int;
    pub safe static PF_INET6: c_int;
    pub safe static PF_INET: c_int;
    pub safe static PF_IPX: c_int;
    pub safe static PF_IRDA: c_int;
    pub safe static PF_ISDN: c_int;
    pub safe static PF_IUCV: c_int;
    pub safe static PF_KCM: c_int;
    pub safe static PF_KEY: c_int;
    pub safe static PF_LLC: c_int;
    pub safe static PF_LOCAL: c_int;
    pub safe static PF_MAX: c_int;
    pub safe static PF_MPLS: c_int;
    pub safe static PF_NETBEUI: c_int;
    pub safe static PF_NETLINK: c_int;
    pub safe static PF_NETROM: c_int;
    pub safe static PF_NFC: c_int;
    pub safe static PF_PACKET: c_int;
    pub safe static PF_PHONET: c_int;
    pub safe static PF_PPPOX: c_int;
    pub safe static PF_RDS: c_int;
    pub safe static PF_ROSE: c_int;
    pub safe static PF_ROUTE: c_int;
    pub safe static PF_RXRPC: c_int;
    pub safe static PF_SECURITY: c_int;
    pub safe static PF_SNA: c_int;
    pub safe static PF_TIPC: c_int;
    pub safe static PF_UNIX: c_int;
    pub safe static PF_UNSPEC: c_int;
    pub safe static PF_VSOCK: c_int;
    pub safe static PF_WANPIPE: c_int;
    pub safe static PF_X25: c_int;
}

// libc/sysv/consts/poll.h
unsafe extern "C" {
    pub safe static POLLERR: i16;
    pub safe static POLLHUP: i16;
    pub safe static POLLIN: i16;
    pub safe static POLLNVAL: i16;
    pub safe static POLLOUT: i16;
    pub safe static POLLPRI: i16;
    pub safe static POLLRDBAND: i16;
    pub safe static POLLRDHUP: i16;
    pub safe static POLLRDNORM: i16;
    pub safe static POLLWRBAND: i16;
    pub safe static POLLWRNORM: i16;
}

// libc/sysv/consts/posix.h
pub const POSIX_FADV_NORMAL: c_int = 0;
pub const POSIX_FADV_RANDOM: c_int = 1;
pub const POSIX_FADV_SEQUENTIAL: c_int = 2;
pub const POSIX_FADV_WILLNEED: c_int = 3;
pub const POSIX_FADV_DONTNEED: c_int = 4;
pub const POSIX_FADV_NOREUSE: c_int = 5;

pub const POSIX_MADV_NORMAL: c_int = 0;
pub const POSIX_MADV_RANDOM: c_int = 1;
pub const POSIX_MADV_SEQUENTIAL: c_int = 2;
pub const POSIX_MADV_WILLNEED: c_int = 3;
pub const POSIX_MADV_DONTNEED: c_int = 4;

// libc/sysv/consts/prio.h
pub const PRIO_PROCESS: c_int = 0;
pub const PRIO_PGRP: c_int = 1;
pub const PRIO_USER: c_int = 2;

// libc/sysv/consts/prot.h
pub const PROT_NONE: c_int = 0;
pub const PROT_READ: c_int = 1;
pub const PROT_WRITE: c_int = 2;
pub const PROT_EXEC: c_int = 4;

// libc/sysv/consts/pty.h

unsafe extern "C" {
    pub safe static TIOCPKT: c_int;
}

pub const TIOCPKT_DATA: c_int = 0x00;
pub const TIOCPKT_DOSTOP: c_int = 0x01;
pub const TIOCPKT_FLUSHREAD: c_int = 0x02;
pub const TIOCPKT_FLUSHWRITE: c_int = 0x04;
pub const TIOCPKT_IOCTL: c_int = 0x08;
pub const TIOCPKT_NOSTOP: c_int = 0x10;
pub const TIOCPKT_START: c_int = 0x20;
pub const TIOCPKT_STOP: c_int = 0x40;

// libc/sysv/consts/reboot.h
unsafe extern "C" {
    pub safe static RB_AUTOBOOT: c_uint;
    pub safe static RB_POWER_OFF: c_uint;
    pub safe static RB_POWERDOWN: c_uint;
    pub safe static RB_POWEROFF: c_uint;
    pub safe static RB_HALT_SYSTEM: c_uint;
    pub safe static RB_HALT: c_uint;
    pub safe static RB_SW_SUSPEND: c_uint;
    pub safe static RB_KEXEC: c_uint;
    pub safe static RB_ENABLE_CAD: c_uint;
    pub safe static RB_DISABLE_CAD: c_uint;
    pub safe static RB_NOSYNC: c_uint;
}

// libc/sysv/consts/rusage.h

unsafe extern "C" {
    pub safe static RUSAGE_THREAD: c_int;
    pub safe static RUSAGE_CHILDREN: c_int;
    pub safe static RUSAGE_BOTH: c_int;
}

pub const RUSAGE_SELF: c_int = 0;

// libc/sysv/consts/s.h

pub const S_IFIFO: mode_t = 0o010000;
pub const S_IFCHR: mode_t = 0o020000;
pub const S_IFDIR: mode_t = 0o040000;
pub const S_IFBLK: mode_t = 0o060000;
pub const S_IFREG: mode_t = 0o100000;
pub const S_IFLNK: mode_t = 0o120000;
pub const S_IFSOCK: mode_t = 0o140000;
pub const S_IFMT: mode_t = 0o170000;

pub const S_IXUSR: mode_t = 0o000100;
pub const S_IWUSR: mode_t = 0o000200;
pub const S_IRUSR: mode_t = 0o000400;
pub const S_IRWXU: mode_t = 0o000700;
pub const S_IXGRP: mode_t = 0o000010;
pub const S_IWGRP: mode_t = 0o000020;
pub const S_IRGRP: mode_t = 0o000040;
pub const S_IRWXG: mode_t = 0o000070;
pub const S_IXOTH: mode_t = 0o000001;
pub const S_IWOTH: mode_t = 0o000002;
pub const S_IROTH: mode_t = 0o000004;
pub const S_IRWXO: mode_t = 0o000007;
pub const S_IREAD: mode_t = 0o000400;
pub const S_IEXEC: mode_t = 0o000100;
pub const S_IWRITE: mode_t = 0o000200;
pub const S_ISTXT: mode_t = 0o001000;

// libc/sysv/consts/sa.h

unsafe extern "C" {
    pub safe static SA_NOCLDSTOP: c_uint;
    pub safe static SA_NOCLDWAIT: c_uint;
    pub safe static SA_NODEFER: c_uint;
    pub safe static SA_ONSTACK: c_uint;
    pub safe static SA_RESETHAND: c_uint;
    pub safe static SA_RESTART: c_uint;
    pub safe static SA_SIGINFO: c_uint;
}

pub use self::{
    SA_NODEFER as SA_NOMASK,
    SA_RESETHAND as SA_ONESHOT,
};

// libc/sysv/consts/sched.h
unsafe extern "C" {
    pub safe static SCHED_BATCH: c_int;
    pub safe static SCHED_DEADLINE: c_int;
    pub safe static SCHED_FIFO: c_int;
    pub safe static SCHED_IDLE: c_int;
    pub safe static SCHED_OTHER: c_int;
    pub safe static SCHED_RESET_ON_FORK: c_int;
    pub safe static SCHED_RR: c_int;
}

// libc/sysv/consts/scm.h

pub const SCM_RIGHTS: c_int = 1;

unsafe extern "C" {
    pub safe static SCM_TIMESTAMP: c_int;
    pub safe static SCM_CREDENTIALS: c_int;
    pub safe static SCM_TIMESTAMPING: c_int;
    pub safe static SCM_TIMESTAMPNS: c_int;
    pub safe static SCM_WIFI_STATUS: c_int;
}

/* // libc/sysv/consts/seek.h
unsafe extern "C" {
    pub safe static SEEK_DATA: c_int;
    pub safe static SEEK_HOLE: c_int;
}
*/

/* // libc/sysv/consts/sf.h

s! {
    pub struct sf_hdtr {
        pub headers: *mut iovec,
        pub hdr_cnt: c_int,
        pub trailers: *mut iovec,
        pub tlr_cnt: c_int,
    }
}

unsafe extern "C" {
    pub safe static SF_MNOWAIT: c_int;
    pub safe static SF_NODISKIO: c_int;
    pub safe static SF_SYNC: c_int;
}
*/

/* // libc/sysv/consts/shm.h
unsafe extern "C" {
    pub safe static SHM_ANON: *mut c_char;
    pub safe static SHM_DEST: c_int;
    pub safe static SHM_EXEC: c_int;
    pub safe static SHM_HUGETLB: c_int;
    pub safe static SHM_INFO: c_int;
    pub safe static SHM_LOCK: c_int;
    pub safe static SHM_LOCKED: c_int;
    pub safe static SHM_NORESERVE: c_int;
    pub safe static SHM_R: c_int;
    pub safe static SHM_RDONLY: c_int;
    pub safe static SHM_REMAP: c_int;
    pub safe static SHM_RND: c_int;
    pub safe static SHM_STAT: c_int;
    pub safe static SHM_UNLOCK: c_int;
    pub safe static SHM_W: c_int;
}
*/

// libc/sysv/consts/shut.h

pub const SHUT_RD: c_int = 0;
pub const SHUT_WR: c_int = 1;
pub const SHUT_RDWR: c_int = 2;

// libc/sysv/consts/sicode.h
unsafe extern "C" {
    pub safe static SI_USER: i32;
    pub safe static SI_QUEUE: i32;
    pub safe static SI_TIMER: i32;
    pub safe static SI_MESGQ: i32;
    pub safe static SI_ASYNCIO: i32;
    pub safe static SI_TKILL: i32;
    pub safe static SI_ASYNCNL: i32;
    pub safe static SI_KERNEL: i32;
    pub safe static SI_NOINFO: i32;
    pub safe static SEGV_PKUERR: i32;
    pub safe static FPE_INTDIV: i32;
    pub safe static FPE_INTOVF: i32;
    pub safe static FPE_FLTDIV: i32;
    pub safe static FPE_FLTOVF: i32;
    pub safe static FPE_FLTUND: i32;
    pub safe static FPE_FLTRES: i32;
    pub safe static FPE_FLTINV: i32;
    pub safe static FPE_FLTSUB: i32;
    pub safe static ILL_ILLOPN: i32;
    pub safe static ILL_ILLADR: i32;
    pub safe static ILL_ILLTRP: i32;
    pub safe static ILL_PRVOPC: i32;
    pub safe static BUS_MCEERR_AR: i32;
    pub safe static BUS_MCEERR_AO: i32;
    pub safe static BUS_OOMERR: i32;
    pub safe static SYS_SECCOMP: i32;
    pub safe static SYS_USER_DISPATCH: i32;
}

pub const CLD_EXITED: i32 = 1;
pub const CLD_KILLED: i32 = 2;
pub const CLD_DUMPED: i32 = 3;
pub const CLD_TRAPPED: i32 = 4;
pub const CLD_STOPPED: i32 = 5;
pub const CLD_CONTINUED: i32 = 6;
pub const TRAP_BRKPT: i32 = 1;
pub const TRAP_TRACE: i32 = 2;
pub const SEGV_MAPERR: i32 = 1;
pub const SEGV_ACCERR: i32 = 2;
pub const ILL_ILLOPC: i32 = 1;
pub const ILL_PRVREG: i32 = 6;
pub const ILL_COPROC: i32 = 7;
pub const ILL_BADSTK: i32 = 8;
pub const BUS_ADRALN: i32 = 1;
pub const BUS_ADRERR: i32 = 2;
pub const BUS_OBJERR: i32 = 3;
pub const POLL_IN: i32 = 1;
pub const POLL_OUT: i32 = 2;
pub const POLL_MSG: i32 = 3;
pub const POLL_ERR: i32 = 4;
pub const POLL_PRI: i32 = 5;
pub const POLL_HUP: i32 = 6;

// libc/sysv/consts/sig.h

pub const SIGHUP: c_int = 1;
pub const SIGINT: c_int = 2;
pub const SIGQUIT: c_int = 3;
pub const SIGILL: c_int = 4;
pub const SIGTRAP: c_int = 5;
pub const SIGABRT: c_int = 6;
pub const SIGBUS: c_int = 7;
pub const SIGFPE: c_int = 8;
pub const SIGKILL: c_int = 9;
pub const SIGUSR1: c_int = 10;
pub const SIGSEGV: c_int = 11;
pub const SIGUSR2: c_int = 12;
pub const SIGPIPE: c_int = 13;
pub const SIGALRM: c_int = 14;
pub const SIGTERM: c_int = 15;
pub const SIGCHLD: c_int = 17;
pub const SIGCONT: c_int = 18;
pub const SIGSTOP: c_int = 19;
pub const SIGTSTP: c_int = 20;
pub const SIGTTIN: c_int = 21;
pub const SIGTTOU: c_int = 22;
pub const SIGURG: c_int = 23;
pub const SIGXCPU: c_int = 24;
pub const SIGXFSZ: c_int = 25;
pub const SIGVTALRM: c_int = 26;
pub const SIGPROF: c_int = 27;
pub const SIGWINCH: c_int = 28;
pub const SIGSYS: c_int = 31;
pub const SIGTHR: c_int = 32;

unsafe extern "C" {
    pub safe static SIG_BLOCK: c_int;
    pub safe static SIG_SETMASK: c_int;
    pub safe static SIG_UNBLOCK: c_int;
}

// libc/sysv/consts/sio.h
unsafe extern "C" {
    pub safe static SIOCADDDLCI: c_ulong;
    pub safe static SIOCADDMULTI: c_ulong;
    pub safe static SIOCADDRT: c_ulong;
    pub safe static SIOCDARP: c_ulong;
    pub safe static SIOCDELDLCI: c_ulong;
    pub safe static SIOCDELMULTI: c_ulong;
    pub safe static SIOCDELRT: c_ulong;
    pub safe static SIOCDEVPRIVATE: c_ulong;
    pub safe static SIOCDIFADDR: c_ulong;
    pub safe static SIOCDRARP: c_ulong;
    pub safe static SIOCGARP: c_ulong;
    pub safe static SIOCGIFADDR: c_ulong;
    pub safe static SIOCGIFBR: c_ulong;
    pub safe static SIOCGIFBRDADDR: c_ulong;
    pub safe static SIOCGIFCONF: c_ulong;
    pub safe static SIOCGIFCOUNT: c_ulong;
    pub safe static SIOCGIFDSTADDR: c_ulong;
    pub safe static SIOCGIFENCAP: c_ulong;
    pub safe static SIOCGIFFLAGS: c_ulong;
    pub safe static SIOCGIFHWADDR: c_ulong;
    pub safe static SIOCGIFINDEX: c_ulong;
    pub safe static SIOCGIFMAP: c_ulong;
    pub safe static SIOCGIFMEM: c_ulong;
    pub safe static SIOCGIFMETRIC: c_ulong;
    pub safe static SIOCGIFMTU: c_ulong;
    pub safe static SIOCGIFNAME: c_ulong;
    pub safe static SIOCGIFNETMASK: c_ulong;
    pub safe static SIOCGIFPFLAGS: c_ulong;
    pub safe static SIOCGIFSLAVE: c_ulong;
    pub safe static SIOCGIFTXQLEN: c_ulong;
    pub safe static SIOCGPGRP: c_ulong;
    pub safe static SIOCGRARP: c_ulong;
    pub safe static SIOCGSTAMP: c_ulong;
    pub safe static SIOCGSTAMPNS: c_ulong;
    pub safe static SIOCPROTOPRIVATE: c_ulong;
    pub safe static SIOCRTMSG: c_ulong;
    pub safe static SIOCSARP: c_ulong;
    pub safe static SIOCSIFADDR: c_ulong;
    pub safe static SIOCSIFBR: c_ulong;
    pub safe static SIOCSIFBRDADDR: c_ulong;
    pub safe static SIOCSIFDSTADDR: c_ulong;
    pub safe static SIOCSIFENCAP: c_ulong;
    pub safe static SIOCSIFFLAGS: c_ulong;
    pub safe static SIOCSIFHWADDR: c_ulong;
    pub safe static SIOCSIFHWBROADCAST: c_ulong;
    pub safe static SIOCSIFLINK: c_ulong;
    pub safe static SIOCSIFMAP: c_ulong;
    pub safe static SIOCSIFMEM: c_ulong;
    pub safe static SIOCSIFMETRIC: c_ulong;
    pub safe static SIOCSIFMTU: c_ulong;
    pub safe static SIOCSIFNAME: c_ulong;
    pub safe static SIOCSIFNETMASK: c_ulong;
    pub safe static SIOCSIFPFLAGS: c_ulong;
    pub safe static SIOCSIFSLAVE: c_ulong;
    pub safe static SIOCSIFTXQLEN: c_ulong;
    pub safe static SIOCSPGRP: c_ulong;
    pub safe static SIOCSRARP: c_ulong;
    pub safe static SIOGIFINDEX: c_ulong;
}

// libc/sysv/consts/so.h

pub const SO_DEBUG: c_int = 1;

unsafe extern "C" {
    pub safe static SO_TYPE: c_int;
    pub safe static SO_ERROR: c_int;
    pub safe static SO_ACCEPTCONN: c_int;
    pub safe static SO_REUSEADDR: c_int;
    pub safe static SO_KEEPALIVE: c_int;
    pub safe static SO_DONTROUTE: c_int;
    pub safe static SO_BROADCAST: c_int;
    pub safe static SO_USELOOPBACK: c_int;
    pub safe static SO_LINGER: c_int;
    pub safe static SO_OOBINLINE: c_int;
    pub safe static SO_SNDBUF: c_int;
    pub safe static SO_RCVBUF: c_int;
    pub safe static SO_RCVTIMEO: c_int;
    pub safe static SO_SNDTIMEO: c_int;
    pub safe static SO_RCVLOWAT: c_int;
    pub safe static SO_SNDLOWAT: c_int;

    pub safe static SO_REUSEPORT: c_int;
}

// libc/sysv/consts/sock.h

unsafe extern "C" {
    pub safe static SOCK_CLOEXEC: c_int;
    pub safe static SOCK_NONBLOCK: c_int;
}

pub const SOCK_STREAM: c_int = 1;
pub const SOCK_DGRAM: c_int = 2;
pub const SOCK_RAW: c_int = 3;
pub const SOCK_RDM: c_int = 4;
pub const SOCK_SEQPACKET: c_int = 5;

// libc/sysv/consts/sol.h
pub const SOL_IP: c_int = 0;
pub const SOL_ICMP: c_int = 1;
pub const SOL_TCP: c_int = 6;
pub const SOL_UDP: c_int = 17;
pub const SOL_IPV6: c_int = 41;
pub const SOL_ICMPV6: c_int = 58;
pub const SOL_RAW: c_int = 255;

unsafe extern "C" {
    pub safe static SOL_SOCKET: c_int;
}

// libc/sysv/consts/splice.h
unsafe extern "C" {
    pub safe static SPLICE_F_GIFT: c_uint;
    pub safe static SPLICE_F_MORE: c_uint;
    pub safe static SPLICE_F_MOVE: c_uint;
    pub safe static SPLICE_F_NONBLOCK: c_uint;
}

// libc/sysv/consts/ss.h
unsafe extern "C" {
    pub safe static SS_DISABLE: c_int;
}

pub const SIGSTKSZ: size_t = 32768;
pub const MINSIGSTKSZ: size_t = 32768;
pub const SS_ONSTACK: c_int = 1;

// libc/sysv/consts/st.h
unsafe extern "C" {
    pub safe static ST_APPEND: c_int;
    pub safe static ST_IMMUTABLE: c_int;
    pub safe static ST_MANDLOCK: c_int;
    pub safe static ST_NOATIME: c_int;
    pub safe static ST_NODEV: c_int;
    pub safe static ST_NODIRATIME: c_int;
    pub safe static ST_NOEXEC: c_int;
    pub safe static ST_NOSUID: c_int;
    pub safe static ST_RDONLY: c_int;
    pub safe static ST_RELATIME: c_int;
    pub safe static ST_SYNCHRONOUS: c_int;
    pub safe static ST_WRITE: c_int;
}

// libc/sysv/consts/tcp.h

unsafe extern "C" {
    pub safe static TCP_CC_INFO: c_int;
    pub safe static TCP_CONGESTION: c_int;
    pub safe static TCP_COOKIE_TRANSACTIONS: c_int;
    pub safe static TCP_CORK: c_int;
    pub safe static TCP_DEFER_ACCEPT: c_int;
    pub safe static TCP_FASTOPEN: c_int;
    pub safe static TCP_FASTOPEN_CONNECT: c_int;
    pub safe static TCP_INFO: c_int;
    pub safe static TCP_KEEPCNT: c_int;
    pub safe static TCP_KEEPIDLE: c_int;
    pub safe static TCP_KEEPINTVL: c_int;
    pub safe static TCP_LINGER2: c_int;
    pub safe static TCP_MAXSEG: c_int;
    pub safe static TCP_MD5SIG: c_int;
    pub safe static TCP_MD5SIG_MAXKEYLEN: c_int;
    pub safe static TCP_NOTSENT_LOWAT: c_int;
    pub safe static TCP_QUEUE_SEQ: c_int;
    pub safe static TCP_QUICKACK: c_int;
    pub safe static TCP_REPAIR: c_int;
    pub safe static TCP_REPAIR_OPTIONS: c_int;
    pub safe static TCP_REPAIR_QUEUE: c_int;
    pub safe static TCP_SAVED_SYN: c_int;
    pub safe static TCP_SAVE_SYN: c_int;
    pub safe static TCP_SYNCNT: c_int;
    pub safe static TCP_THIN_DUPACK: c_int;
    pub safe static TCP_THIN_LINEAR_TIMEOUTS: c_int;
    pub safe static TCP_TIMESTAMP: c_int;
    pub safe static TCP_ULP: c_int;
    pub safe static TCP_USER_TIMEOUT: c_int;
    pub safe static TCP_WINDOW_CLAMP: c_int;
}

pub const TCP_NODELAY: c_int = 1;

// libc/sysv/consts/termios.h

pub use self::{
    B19200 as EXTA,
    B38400 as EXTB,
};

unsafe extern "C" {
    pub safe static _POSIX_VDISABLE: c_int;
    pub safe static BS1: u32;
    pub safe static BS2: u32;
    pub safe static BSDLY: u32;
    pub safe static CLOCAL: u32;
    pub safe static CMSPAR: u32;
    pub safe static CR1: u32;
    pub safe static CR2: u32;
    pub safe static CR3: u32;
    pub safe static CRDLY: u32;
    pub safe static CREAD: u32;
    pub safe static CS5: u32;
    pub safe static CS6: u32;
    pub safe static CS7: u32;
    pub safe static CS8: u32;
    pub safe static CSIZE: u32;
    pub safe static CSTOPB: u32;
    pub safe static ECHOCTL: u32;
    pub safe static ECHOE: u32;
    pub safe static ECHOK: u32;
    pub safe static ECHOKE: u32;
    pub safe static ECHONL: u32;
    pub safe static ECHOPRT: u32;
    pub safe static EXTPROC: c_long;
    pub safe static FF1: u32;
    pub safe static FF2: u32;
    pub safe static FFDLY: u32;
    pub safe static FLUSHO: u32;
    pub safe static HUPCL: u32;
    pub safe static ICANON: u32;
    pub safe static IEXTEN: u32;
    pub safe static ISIG: u32;
    pub safe static IUCLC: u32;
    pub safe static IUTF8: u32;
    pub safe static IXOFF: u32;
    pub safe static IXON: u32;
    pub safe static NL1: u32;
    pub safe static NL2: u32;
    pub safe static NL3: u32;
    pub safe static NLDLY: u32;
    pub safe static NOFLSH: u32;
    pub safe static OCRNL: u32;
    pub safe static OFDEL: u32;
    pub safe static OFILL: u32;
    pub safe static OLCUC: u32;
    pub safe static ONLCR: u32;
    pub safe static ONLRET: u32;
    pub safe static ONOCR: u32;
    pub safe static PARENB: u32;
    pub safe static PARODD: u32;
    pub safe static PENDIN: u32;
    pub safe static TAB1: u32;
    pub safe static TAB2: u32;
    pub safe static TAB3: u32;
    pub safe static TABDLY: u32;
    pub safe static TIOCCONS: u64;
    pub safe static TIOCGETD: u64;
    pub safe static TIOCGWINSZ: u64;
    pub safe static TIOCNOTTY: u64;
    pub safe static TIOCNXCL: u64;
    pub safe static TIOCOUTQ: u64;
    pub safe static TIOCSCTTY: u64;
    pub safe static TIOCSETD: u64;
    pub safe static TIOCSIG: u64;
    pub safe static TIOCSPGRP: u64;
    pub safe static TIOCSTI: u64;
    pub safe static TIOCSWINSZ: u64;
    pub safe static TOSTOP: c_long;
    pub safe static VDISCARD: u8;
    pub safe static VEOF: u8;
    pub safe static VEOL2: u8;
    pub safe static VEOL: u8;
    pub safe static VERASE: u8;
    pub safe static VINTR: u8;
    pub safe static VKILL: u8;
    pub safe static VLNEXT: u8;
    pub safe static VMIN: u8;
    pub safe static VQUIT: u8;
    pub safe static VREPRINT: u8;
    pub safe static VSTART: u8;
    pub safe static VSTOP: u8;
    pub safe static VSUSP: u8;
    pub safe static VSWTC: u8;
    pub safe static VT1: u32;
    pub safe static VT2: u32;
    pub safe static VTDLY: u32;
    pub safe static VTIME: u8;
    pub safe static VWERASE: u8;
    pub safe static XCASE: u32;
    pub safe static XTABS: u32;
    pub safe static CRTSCTS: u32;
}

pub const BRKINT: u32 = 0x02;
pub const ICRNL: u32 = 0x0100;
pub const IGNBRK: u32 = 0x01;
pub const IGNCR: u32 = 0x80;
pub const IGNPAR: u32 = 0x04;
pub const IMAXBEL: u32 = 0x2000;
pub const INLCR: u32 = 0x40;
pub const INPCK: u32 = 0x10;
pub const ISTRIP: u32 = 0x20;
pub const IXANY: u32 = 0x0800;
pub const OPOST: u32 = 0x01;
pub const PARMRK: u32 = 0x08;

pub const NL0: u32 = 0;
pub const CR0: u32 = 0;
pub const TAB0: u32 = 0;
pub const BS0: u32 = 0;
pub const VT0: u32 = 0;
pub const FF0: u32 = 0;

pub const ECHO: u32 = 8;

pub const TCSANOW: c_int = 0;
pub const TCSAFLUSH: c_int = 2;
pub const TCSADRAIN: c_int = 1;

unsafe extern "C" {
    pub safe static TCGETS: c_ulong;
    pub safe static TCSETS: c_ulong;

    pub safe static TCIFLUSH: c_int;
    pub safe static TCOFLUSH: c_int;
    pub safe static TCIOFLUSH: c_int;
}

pub const TCOOFF: c_int = 0;
pub const TCOON: c_int = 1;
pub const TCIOFF: c_int = 2;
pub const TCION: c_int = 3;

// libc/sysv/consts/timer.h

pub const TIMER_ABSTIME: c_int = 1;

// libc/sysv/consts/unmount.h
unsafe extern "C" {
    pub safe static MNT_FORCE: c_int;
    pub safe static MNT_DETACH: c_int;
    pub safe static MNT_EXPIRE: c_int;
    pub safe static UMOUNT_NOFOLLOW: c_int;
    pub safe static MNT_BYFSID: c_int;
}

// libc/sysv/consts/utime.h
unsafe extern "C" {
    pub safe static UTIME_NOW: c_uint;
    pub safe static UTIME_OMIT: c_uint;
}

// libc/sysv/consts/w.h
unsafe extern "C" {
    pub safe static WCONTINUED: c_int;
}

pub const WNOHANG: c_int = 1;
pub const WUNTRACED: c_int = 2;

// libc/sysv/consts/waitid.h
unsafe extern "C" {
    pub safe static WEXITED: c_int;
    pub safe static WSTOPPED: c_int;
    pub safe static WNOWAIT: c_int;
}

// libc/temp.h

extern "C" {
    pub fn mktemp(arg1: *mut c_char) -> *mut c_char;
    pub fn mkstemps(template: *mut c_char, suffixlen: c_int) -> c_int;

    pub fn mkostemp(template: *mut c_char, flags: c_uint) -> c_int;
    pub fn mkostemps(template: *mut c_char, suffixlen: c_int, flags: c_uint) -> c_int;

    pub fn openatemp(
        dirfd: c_int,
        template: *mut c_char,
        suffixlen: c_int,
        flags: c_int,
        mode: c_int,
    ) -> c_int;
}

// libc/thread/semaphore.h

// FIXME(1.0) this is actually a union,
// and contains `_Atomic`
#[allow(missing_copy_implementations)]
#[repr(C)]
pub struct sem_t {
    sem_space: [*mut c_void; 32],
}

impl ::core::fmt::Debug for sem_t {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("sem_t").finish_non_exhaustive()
    }
}

// libc/thread/thread.h

pub const PTHREAD_STACK_MIN: size_t = 32768;

pub const PTHREAD_MUTEX_DEFAULT: c_int = 0;
pub const PTHREAD_MUTEX_NORMAL: c_int = 1;
pub const PTHREAD_MUTEX_RECURSIVE: c_int = 2;
pub const PTHREAD_MUTEX_ERRORCHECK: c_int = 3;

pub const PTHREAD_MUTEX_STALLED: c_int = 0;
pub const PTHREAD_MUTEX_ROBUST: c_int = 2048;

pub const PTHREAD_PROCESS_PRIVATE: c_int = 0;
pub const PTHREAD_PROCESS_SHARED: c_int = 4;

pub const PTHREAD_CREATE_JOINABLE: c_int = 0;
pub const PTHREAD_CREATE_DETACHED: c_int = 1;

pub const PTHREAD_ONCE_INIT: pthread_once_t = pthread_once_t {
    _lock: AtomicU32::new(0),
};
pub const PTHREAD_COND_INITIALIZER: pthread_cond_t = pthread_cond_t {
    _pshared: 0,
    _clock: 0,
    _footek: 0,
    _waited: AtomicI8::new(0),
    _sequence: AtomicU32::new(0),
    _waiters: AtomicU32::new(0),
    _nsync: [ptr::null_mut(); 2],
};
pub const PTHREAD_RWLOCK_INITIALIZER: pthread_rwlock_t = pthread_rwlock_t {
    __anonymous: __c_anonymous_pthread_rwlock_t_union {
        _nsync: [ptr::null_mut(); 2],
    },
};

pub const PTHREAD_MUTEX_INITIALIZER: pthread_mutex_t = pthread_mutex_t {
    _edges: ptr::null_mut(),
    _word: AtomicU64::new(PTHREAD_MUTEX_DEFAULT as u64),
    _futex: AtomicI32::new(0),
    _pid: 0,
    _nsync: [ptr::null_mut(); 2],
    _lock: None,
    _unlock: None,
    _extra: ptr::null_mut(),
};

pub type pthread_t = uintptr_t;
pub type pthread_id_np_t = c_int;
pub type pthread_rwlockattr_t = c_char;
pub type pthread_barrierattr_t = c_char;
pub type pthread_key_t = c_uint;

#[repr(C)]
#[derive(Debug)]
pub struct pthread_once_s {
    // FIXME: should be `Atomic<c_uint>` or some such
    // (in C, is `_Atomic(u32)`)
    _lock: AtomicU32,
}

pub type pthread_once_t = pthread_once_s;

#[repr(C)]
#[derive(Debug)]
pub struct pthread_spinlock_s {
    // FIXME: should be `Atomic<c_int>` or some such
    // (in C, is `_Atomic(i32)`)
    _lock: AtomicI32,
}

pub type pthread_spinlock_t = pthread_spinlock_s;

#[repr(C)]
#[derive(Debug)]
pub struct pthread_mutex_s {
    _edges: *mut c_void,
    _word: AtomicU64,
    // FIXME: should be `Atomic<c_int>` or some such
    _futex: AtomicI32,
    _pid: c_int,
    _nsync: [*mut c_void; 2],
    _lock: Option<unsafe extern "C" fn(*mut pthread_mutex_t) -> c_int>,
    _unlock: Option<unsafe extern "C" fn(*mut pthread_mutex_t) -> c_int>,
    _extra: *mut c_void,
}

pub type pthread_mutex_t = pthread_mutex_s;

s! {
    pub struct pthread_mutexattr_s {
        _word: c_uint,
    }
}

pub type pthread_mutexattr_t = pthread_mutexattr_s;

s! {
    pub struct pthread_condattr_s {
        _pshared: c_char,
        _clock: c_char,
    }
}

pub type pthread_condattr_t = pthread_condattr_s;

#[repr(C)]
#[derive(Debug)]
pub struct pthread_cond_s {
    _pshared: c_char,
    _clock: c_char,
    _footek: c_char,
    // FIXME: should be `Atomic<c_char>` or some such
    _waited: AtomicI8,
    _sequence: AtomicU32,
    _waiters: AtomicU32,
    _nsync: [*mut c_void; 2],
}

pub type pthread_cond_t = pthread_cond_s;

#[repr(C)]
struct __c_anonymous_pthread_rwlock_t_union_struct {
    _nsync_word: u32,
    _pshared: c_char,
    _iswrite: c_char,
    _word: AtomicU32,
    _waiters: AtomicU32,
}

#[repr(C)]
union __c_anonymous_pthread_rwlock_t_union {
    _nsync: [*mut c_void; 2],
    __anonymous: ManuallyDrop<__c_anonymous_pthread_rwlock_t_union_struct>,
}

#[repr(C)]
pub struct pthread_rwlock_s {
    __anonymous: __c_anonymous_pthread_rwlock_t_union,
}

pub type pthread_rwlock_t = pthread_rwlock_s;

impl core::fmt::Debug for pthread_rwlock_t {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("pthread_rwlock_t").finish_non_exhaustive()
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct pthread_barrier_s {
    // FIXME: should be `Atomic<c_uint>` or some such
    _entered: AtomicU32,
    // FIXME: should be `Atomic<c_uint>` or some such
    _exited: AtomicU32,
    // FIXME: should be `Atomic<c_uint>` or some such
    _round: AtomicU32,
    _count: c_uint,
    _pshared: c_int,
}

pub type pthread_barrier_t = pthread_barrier_s;

s! {
    pub struct pthread_attr_s {
        __detachstate: c_char,
        __inheritsched: c_char,
        __havesigmask: c_char,
        __schedparam: c_int,
        __schedpolicy: c_int,
        __contentionscope: c_int,
        __sigaltstacksize: c_int,
        __sigmask: u64,
        __guardsize: size_t,
        __stacksize: size_t,
        __stackaddr: *mut c_void,
        __sigaltstackaddr: *mut c_void,
    }
}

pub type pthread_attr_t = pthread_attr_s;

extern "C" {
    pub fn pthread_setname_np(thread: pthread_t, name: *const c_char) -> c_int;
}

// libc/time.h

s! {
    pub struct tm {
        pub tm_sec: i32,
        pub tm_min: i32,
        pub tm_hour: i32,
        pub tm_mday: i32,
        pub tm_mon: i32,
        pub tm_year: i32,
        pub tm_wday: i32,
        pub tm_yday: i32,
        pub tm_isdst: i32,
        pub tm_gmtoff: i64,
        pub tm_zone: *const c_char,
    }

    pub struct timezone {
        pub tz_minuteswest: i32,
        pub tz_dsttime: i32,
    }
}

extern "C" {
    pub fn asctime(tm: *const tm) -> *mut c_char;
    pub fn asctime_r(tm: *const tm, buf: *mut c_char) -> *mut c_char;
    pub fn strptime(s: *const c_char, format: *const c_char, tm: *mut tm) -> *mut c_char;
    pub fn strftime(
        buf: *mut c_char,
        maxsize: size_t,
        format: *const c_char,
        tm: *const tm,
    ) -> size_t;
    pub fn wcsftime(wcs: *mut wchar_t, n: size_t, f: *const wchar_t, tm: *const tm) -> size_t;

    pub fn ctime(clock: *const i64) -> *mut c_char;
    pub fn ctime_r(timep: *const i64, buf: *mut c_char) -> *mut c_char;
    pub fn stime(t: *const i64) -> c_int;
}

// third_party/musl/fnmatch.h

pub const FNM_LEADING_DIR: c_int = 0x8;
pub use crate::FNM_LEADING_DIR as FNM_FILE_NAME;

pub const FNM_NOSYS: c_int = -1;

// third_party/musl/glob.h

pub const GLOB_ERR: c_int = 1 << 0;
pub const GLOB_MARK: c_int = 1 << 1;
pub const GLOB_NOSORT: c_int = 1 << 2;
pub const GLOB_DOOFFS: c_int = 1 << 3;
pub const GLOB_NOCHECK: c_int = 1 << 4;
pub const GLOB_APPEND: c_int = 1 << 5;
pub const GLOB_NOESCAPE: c_int = 1 << 6;
pub const GLOB_PERIOD: c_int = 1 << 7;

pub const GLOB_TILDE: c_int = 1 << 12;
pub const GLOB_TILDE_CHECK: c_int = 1 << 14;

pub const GLOB_NOSPACE: c_int = 1;
pub const GLOB_ABORTED: c_int = 2;
pub const GLOB_NOMATCH: c_int = 3;
pub const GLOB_NOSYS: c_int = 4;

s! {
    pub struct glob_t {
        pub gl_pathc: size_t,
        pub gl_pathv: *mut *mut c_char,
        pub gl_offs: size_t,
        __dummy1: c_int,
        __dummy2: [*mut c_void; 5],
    }
}

extern "C" {
    pub fn glob(
        pat: *const c_char,
        flags: c_int,
        errfunc: Option<unsafe extern "C" fn(path: *const c_char, err: c_int)>,
        g: *mut glob_t,
    ) -> c_int;

    pub fn globfree(glob: *mut glob_t);
}

pub use self::{
    glob as glob64,
    glob_t as glob64_t,
    globfree as globfree64,
};

// third_party/musl/lockf.h
pub const F_ULOCK: c_int = 0;
pub const F_LOCK: c_int = 1;
pub const F_TLOCK: c_int = 2;
pub const F_TEST: c_int = 3;

// third_party/musl/mntent.h

pub const MOUNTED: *const c_char = cstr!("/etc/mtab");

pub const MNTTYPE_IGNORE: *const c_char = cstr!("ignore");
pub const MNTTYPE_NFS: *const c_char = cstr!("nfs");
pub const MNTTYPE_SWAP: *const c_char = cstr!("swap");
pub const MNTOPT_DEFAULTS: *const c_char = cstr!("defaults");
pub const MNTOPT_RO: *const c_char = cstr!("ro");
pub const MNTOPT_RW: *const c_char = cstr!("rw");
pub const MNTOPT_SUID: *const c_char = cstr!("suid");
pub const MNTOPT_NOSUID: *const c_char = cstr!("nosuid");
pub const MNTOPT_NOAUTO: *const c_char = cstr!("noauto");

s! {
    pub struct mntent {
        pub mnt_fsname: *mut c_char,
        pub mnt_dir: *mut c_char,
        pub mnt_type: *mut c_char,
        pub mnt_opts: *mut c_char,
        pub mnt_freq: c_int,
        pub mnt_passno: c_int,
    }
}

extern "C" {
    pub fn setmntent(name: *const c_char, mode: *const c_char) -> *mut FILE;
    pub fn endmntent(f: *mut FILE) -> c_int;
    pub fn getmntent(f: *mut FILE) -> *mut mntent;
    pub fn getmntent_r(
        f: *mut FILE,
        mnt: *mut mntent,
        linebuf: *mut c_char,
        buflen: c_int,
    ) -> *mut mntent;
    pub fn addmntent(f: *mut FILE, mnt: *const mntent) -> c_int;
    pub fn hasmntopt(mnt: *const mntent, opt: *const c_char) -> *mut c_char;
}

// third_party/musl/netdb.h

s! {
    pub struct addrinfo {
        pub ai_flags: c_int,
        pub ai_family: c_int,
        pub ai_socktype: c_int,
        pub ai_protocol: c_int,
        pub ai_addrlen: u32,
        pub ai_addr: *mut sockaddr,
        pub ai_canonname: *mut c_char,
        pub ai_next: *mut addrinfo,
    }
}

pub const AI_PASSIVE: c_int = 0x01;
pub const AI_CANONNAME: c_int = 0x02;
pub const AI_NUMERICHOST: c_int = 0x04;
pub const AI_V4MAPPED: c_int = 0x08;
pub const AI_ALL: c_int = 0x10;
pub const AI_ADDRCONFIG: c_int = 0x20;
pub const AI_NUMERICSERV: c_int = 0x400;

pub const NI_NUMERICHOST: c_int = 0x01;
pub const NI_NUMERICSERV: c_int = 0x02;
pub const NI_NOFQDN: c_int = 0x04;
pub const NI_NAMEREQD: c_int = 0x08;
pub const NI_DGRAM: c_int = 0x010;
pub const NI_NUMERICSCOPE: c_int = 0x100;

pub const EAI_BADFLAGS: c_int = -1;
pub const EAI_NONAME: c_int = -2;
pub const EAI_AGAIN: c_int = -3;
pub const EAI_FAIL: c_int = -4;
pub const EAI_FAMILY: c_int = -6;
pub const EAI_SOCKTYPE: c_int = -7;
pub const EAI_SERVICE: c_int = -8;
pub const EAI_MEMORY: c_int = -10;
pub const EAI_SYSTEM: c_int = -11;
pub const EAI_OVERFLOW: c_int = -12;

extern "C" {
    pub fn getnameinfo(
        sa: *const sockaddr,
        sl: u32,
        node: *mut c_char,
        nodelen: u32,
        serv: *mut c_char,
        servlen: u32,
        flags: c_int,
    ) -> c_int;
}

s! {
    pub struct netent {
        pub n_name: *mut c_char,
        pub n_aliases: *mut *mut c_char,
        pub n_addrtype: c_int,
        pub n_net: u32,
    }
}

pub const NI_MAXHOST: socklen_t = 255;
pub const NI_MAXSERV: socklen_t = 32;

pub const HOST_NOT_FOUND: c_int = 1;
pub const TRY_AGAIN: c_int = 2;
pub const NO_RECOVERY: c_int = 3;
pub const NO_DATA: c_int = 4;
pub use self::NO_DATA as NO_ADDRESS;

pub const EAI_NODATA: c_int = -5;
pub const EAI_ADDRFAMILY: c_int = -9;
pub const EAI_INPROGRESS: c_int = -100;
pub const EAI_CANCELED: c_int = -101;
pub const EAI_NOTCANCELED: c_int = -102;
pub const EAI_ALLDONE: c_int = -103;
pub const EAI_INTR: c_int = -104;
pub const EAI_IDN_ENCODE: c_int = -105;

// third_party/musl/passwd.h

s! {
    pub struct passwd {
        pub pw_name: *mut c_char,
        pub pw_passwd: *mut c_char,
        pub pw_uid: crate::uid_t,
        pub pw_gid: crate::gid_t,
        pub pw_gecos: *mut c_char,
        pub pw_dir: *mut c_char,
        pub pw_shell: *mut c_char,
    }
}

extern "C" {
    pub fn setpwent();
    pub fn endpwent();
    pub fn getpwent() -> *mut passwd;
    pub fn getpwuid_r(
        uid: uid_t,
        pwd: *mut passwd,
        buf: *mut c_char,
        buflen: size_t,
        result: *mut *mut passwd,
    ) -> c_int;
    pub fn getpwnam_r(
        name: *const c_char,
        pwd: *mut passwd,
        buf: *mut c_char,
        buflen: size_t,
        result: *mut *mut passwd,
    ) -> c_int;
    pub fn fgetpwent(f: *mut FILE) -> *mut passwd;
    pub fn putpwent(pw: *mut passwd, f: *mut FILE) -> c_int;

    pub fn getgrgid(gid: gid_t) -> *mut group;
    pub fn getgrnam(name: *const c_char) -> *mut group;
    pub fn getgrgid_r(
        gid: gid_t,
        grp: *mut group,
        buf: *mut c_char,
        buflen: size_t,
        result: *mut *mut group,
    ) -> c_int;
    pub fn getgrnam_r(
        name: *const c_char,
        grp: *mut group,
        buf: *mut c_char,
        buflen: size_t,
        result: *mut *mut group,
    ) -> c_int;
    pub fn getgrent() -> *mut group;
    pub fn endgrent();
    pub fn setgrent();
    pub fn fgetgrent(f: *mut FILE) -> *mut group;
    pub fn putgrent(gr: *mut group, f: *mut FILE) -> c_int;
    pub fn getgrouplist(
        user: *const c_char,
        group: gid_t,
        groups: *mut gid_t,
        ngroups: *mut c_int,
    ) -> c_int;
    pub fn initgroups(user: *const c_char, group: gid_t) -> c_int;
}

// third_party/musl/rand48.h
extern "C" {

    pub fn drand48() -> c_double;
    pub fn erand48(xseed: *mut c_ushort) -> c_double;
    pub fn lrand48() -> c_long;
    pub fn nrand48(xseed: *mut c_ushort) -> c_long;
    pub fn mrand48() -> c_long;
    pub fn jrand48(xseed: *mut c_ushort) -> c_long;
    pub fn srand48(seed: c_long);
    pub fn seed48(xseed: *mut c_ushort) -> *mut c_ushort;
    pub fn lcong48(p: *mut c_ushort);
}

// third_party/musl/shadow.h

pub const SHADOW: *const c_char = cstr!("/etc/shadow");

s! {
    pub struct spwd {
        pub sp_namp: *mut c_char,
        pub sp_pwdp: *mut c_char,
        pub sp_lstchg: c_long,
        pub sp_min: c_long,
        pub sp_max: c_long,
        pub sp_warn: c_long,
        pub sp_inact: c_long,
        pub sp_expire: c_long,
        pub sp_flag: c_ulong,
    }
}

extern "C" {
    pub fn setspent();
    pub fn endspent();
    pub fn getspent() -> *mut spwd;
    pub fn fgetspent(f: *mut FILE) -> *mut spwd;
    pub fn sgetspent(s: *const c_char) -> *mut spwd;
    pub fn putspent(sp: *const spwd, f: *mut FILE) -> c_int;

    pub fn getspnam(name: *const c_char) -> *mut spwd;
    pub fn getspnam_r(
        name: *const c_char,
        sp: *mut spwd,
        buf: *mut c_char,
        size: size_t,
        res: *mut *mut spwd,
    ) -> c_int;

    pub fn lckpwdf() -> c_int;
    pub fn ulckpwdf() -> c_int;
}
