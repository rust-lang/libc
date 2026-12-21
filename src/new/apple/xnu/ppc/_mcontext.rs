//! Header: `ppc/_structs.h` and `mach/ppc/_structs.h` (32-bit; Mac OS X 10.5, the last
//! release for PowerPC)
//!
//! <https://github.com/apple-oss-distributions/xnu/blob/xnu-1228.15.4/bsd/ppc/_structs.h>
//! <https://github.com/apple-oss-distributions/xnu/blob/xnu-1228.15.4/osfmk/mach/ppc/_structs.h>

s! {
    pub struct __darwin_ppc_exception_state {
        pub __dar: crate::c_ulong,
        pub __dsisr: crate::c_ulong,
        pub __exception: crate::c_ulong,
        pub __pad0: crate::c_ulong,
        pub __pad1: [crate::c_ulong; 4],
    }

    pub struct __darwin_ppc_thread_state {
        pub __srr0: crate::c_uint,
        pub __srr1: crate::c_uint,
        pub __r: [crate::c_uint; 32],
        pub __cr: crate::c_uint,
        pub __xer: crate::c_uint,
        pub __lr: crate::c_uint,
        pub __ctr: crate::c_uint,
        pub __mq: crate::c_uint,
        pub __vrsave: crate::c_uint,
    }

    pub struct __darwin_ppc_float_state {
        /// The 32 FPRs as raw IEEE 754 bit patterns (keeps the struct `Eq`/`Hash`).
        pub __fpregs: [u64; 32],
        pub __fpscr_pad: crate::c_uint,
        pub __fpscr: crate::c_uint,
    }

    pub struct __darwin_ppc_vector_state {
        pub __save_vr: [[crate::c_ulong; 4]; 32],
        pub __save_vscr: [crate::c_ulong; 4],
        pub __save_pad5: [crate::c_uint; 4],
        pub __save_vrvalid: crate::c_uint,
        pub __save_pad6: [crate::c_uint; 7],
    }

    pub struct __darwin_mcontext {
        pub __es: __darwin_ppc_exception_state,
        pub __ss: __darwin_ppc_thread_state,
        pub __fs: __darwin_ppc_float_state,
        pub __vs: __darwin_ppc_vector_state,
    }
}

pub type mcontext_t = *mut __darwin_mcontext;
