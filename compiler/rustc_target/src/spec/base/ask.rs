use crate::spec::{Cc, LinkerFlavor, Lld, Os, PanicStrategy, StackProbeType, TargetOptions};

pub(crate) fn opts() -> TargetOptions {
    TargetOptions {
        os: Os::Ask,
        executables: true,
        // Executables stay static and non-PIE: the ask kernel's ELF loader
        // maps their PT_LOAD segments verbatim. Shared objects (cdylib/dylib)
        // are loaded and relocated by askdl inside the process, binding their
        // C and `__askrust_*` imports to the resident `libc.so`.
        dynamic_linking: true,
        position_independent_executables: false,
        static_position_independent_executables: false,
        linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::Yes),
        linker: Some("rust-lld".into()),
        // Userspace uses the ordinary x86_64 hard-float/SSE2 ABI. The
        // kernel remains soft-float, but saves and restores each process's
        // FXSAVE area at every context switch.
        // No ELF TLS: the kernel sets no thread pointer yet (docs/02's open
        // question); thread-locals go through std's OS-level fallback.
        has_thread_local: false,
        panic_strategy: PanicStrategy::Abort,
        stack_probes: StackProbeType::Inline,
        ..Default::default()
    }
}
